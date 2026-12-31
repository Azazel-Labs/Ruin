//! The fonts installed on the machine, found by family name as a browser finds them: the font directories are
//! read once, on the first look up, and only each file's table directory and its `name`, `OS/2`, `head` and
//! `fvar` tables are read then. A family's files are read whole when a page first uses it.

use ruin_css::sort::Sort as _;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use crate::text::FaceInfo;

/// A face in an installed font file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Installed {
    pub path: PathBuf,
    /// Its index in a collection; 0 in a single font.
    pub index: u32,
    pub info: FaceInfo,
}

/// Installed faces by family name, lowercase.
#[derive(Debug, Default)]
pub(crate) struct Fonts {
    families: HashMap<String, Vec<Installed>>,
}

/// How deep the font directories are searched.
const MOST_DEPTH: usize = 8;

impl Fonts {
    /// The machine's fonts, read on the first call.
    pub fn installed() -> &'static Fonts {
        static FONTS: OnceLock<Fonts> = OnceLock::new();
        FONTS.get_or_init(|| Fonts::scan(&font_dirs()))
    }

    /// The fonts in `dirs` and the directories in them.
    pub fn scan(dirs: &[PathBuf]) -> Fonts {
        let mut fonts = Fonts::default();
        let mut files = Vec::new();
        for dir in dirs {
            collect(dir, 0, &mut files);
        }
        files.order();
        files.dedup();
        for path in files {
            let Ok(mut file) = File::open(&path) else { continue };
            for (index, names, info) in describe(&mut file) {
                for name in names {
                    let faces = fonts.families.entry(name).or_default();
                    let face = Installed {
                        path: path.clone(),
                        index,
                        info,
                    };
                    if !faces.contains(&face) {
                        faces.push(face);
                    }
                }
            }
        }
        fonts
    }

    /// These, all of them faces of `family`: how a test has a platform's font without its file.
    #[cfg(test)]
    pub fn all_as(self, family: &str) -> Fonts {
        let faces = self.families.into_values().flatten().collect();
        Fonts {
            families: HashMap::from([(family.to_string(), faces)]),
        }
    }

    /// The installed faces of `family`, any case.
    pub fn faces(&self, family: &str) -> &[Installed] {
        let family = family.trim().to_lowercase();
        self.families.get(&family).map_or(&[], Vec::as_slice)
    }
}

/// The font file at `path`, whole. Everyone who has it open shares one copy, as a program has a text engine for each of
/// its pages and overlays, and a font is megabytes. The last to let go of it frees it.
pub(crate) fn read(path: &Path) -> Option<Arc<Vec<u8>>> {
    static OPEN: Mutex<Vec<(PathBuf, Weak<Vec<u8>>)>> = Mutex::new(Vec::new());
    // Reading holds the lock, so two that want a file at once read it once.
    let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
    open.retain(|(_, file)| file.strong_count() > 0);
    if let Some(file) = open
        .iter()
        .find(|(p, _)| p == path)
        .and_then(|(_, file)| file.upgrade())
    {
        return Some(file);
    }
    let file = Arc::new(std::fs::read(path).ok()?);
    open.push((path.to_owned(), Arc::downgrade(&file)));
    Some(file)
}

/// Where this platform keeps fonts, the system's and the user's.
fn font_dirs() -> Vec<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut dirs = Vec::new();
    if cfg!(windows) {
        dirs.extend(env("WINDIR").or_else(|| env("SystemRoot")).map(|w| w.join("Fonts")));
        dirs.extend(env("LOCALAPPDATA").map(|l| l.join("Microsoft").join("Windows").join("Fonts")));
    } else if cfg!(target_os = "macos") {
        dirs.extend(["/System/Library/Fonts", "/Library/Fonts", "/Network/Library/Fonts"].map(PathBuf::from));
        dirs.extend(env("HOME").map(|h| h.join("Library").join("Fonts")));
    } else if super::IOS {
        // An app in the simulator sees the Mac's files; the simulated phone's or TV's are where this says.
        let root = env("SIMULATOR_ROOT").unwrap_or_else(|| "/".into());
        dirs.push(root.join("System/Library/Fonts"));
    } else if cfg!(target_os = "android") {
        // The system's, the phone maker's, and those that arrived with an update. An app can't read the user's.
        dirs.extend(["/system/fonts", "/product/fonts", "/data/fonts/files"].map(PathBuf::from));
    } else if cfg!(target_env = "ohos") {
        dirs.push("/system/fonts".into());
    } else {
        let home = env("HOME");
        dirs.extend(
            env("XDG_DATA_HOME")
                .or_else(|| home.as_ref().map(|h| h.join(".local").join("share")))
                .map(|d| d.join("fonts")),
        );
        dirs.extend(home.map(|h| h.join(".fonts")));
        let data = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
        let data = if data.is_empty() {
            "/usr/local/share:/usr/share"
        } else {
            &data
        };
        dirs.extend(
            data.split(':')
                .filter(|d| !d.is_empty())
                .map(|d| Path::new(d).join("fonts")),
        );
    }
    dirs
}

/// Adds the font files under `dir` to `files`. A link is followed to its file: Android has Roboto under three names,
/// which would be read and kept as three fonts.
fn collect(dir: &Path, depth: usize, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let mut path = entry.path();
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_symlink() {
            let Ok(file) = path.canonicalize() else { continue };
            path = file;
        }
        if kind.is_dir() || (kind.is_symlink() && path.is_dir()) {
            if depth < MOST_DEPTH {
                collect(&path, depth + 1, files);
            }
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| ["ttf", "otf", "ttc", "otc"].iter().any(|x| e.eq_ignore_ascii_case(x)))
        {
            files.push(path);
        }
    }
}

/// Reads parts of a font file.
pub(crate) trait Source {
    /// `len` bytes at `offset`, or `None` past the end.
    fn at(&mut self, offset: u32, len: u32) -> Option<Vec<u8>>;
}

impl Source for File {
    fn at(&mut self, offset: u32, len: u32) -> Option<Vec<u8>> {
        // No table this reads is near this long; a larger length is a broken file.
        if len > 1 << 20 {
            return None;
        }
        self.seek(SeekFrom::Start(u64::from(offset))).ok()?;
        let mut buf = vec![0; len as usize];
        self.read_exact(&mut buf).ok()?;
        Some(buf)
    }
}

impl Source for &[u8] {
    fn at(&mut self, offset: u32, len: u32) -> Option<Vec<u8>> {
        let start = offset as usize;
        self.get(start..start.checked_add(len as usize)?).map(<[u8]>::to_vec)
    }
}

fn u16_at(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

/// The faces in a font file: for each, its index, its family names (lowercase) and what it is. A file that isn't
/// an OpenType font or collection has none.
pub(crate) fn describe(src: &mut impl Source) -> Vec<(u32, Vec<String>, FaceInfo)> {
    let Some(head) = src.at(0, 12) else { return Vec::new() };
    let offsets = match &head[..4] {
        b"ttcf" => {
            let count = u32_at(&head, 8).unwrap_or(0).min(256);
            match src.at(12, count * 4) {
                Some(b) => (0..count as usize).filter_map(|i| u32_at(&b, i * 4)).collect(),
                None => Vec::new(),
            }
        }
        [0, 1, 0, 0] | b"OTTO" | b"true" => vec![0],
        _ => Vec::new(),
    };
    offsets
        .into_iter()
        .enumerate()
        .filter_map(|(index, offset)| {
            let (names, info) = describe_face(src, offset)?;
            Some((index as u32, names, info))
        })
        .collect()
}

/// What the first face of a font file in memory is: its weight, whether it's italic, and the weights a variable
/// font draws. `None` for what isn't a TrueType or OpenType font, or a face without a family name.
pub fn describe_font(mut bytes: &[u8]) -> Option<FaceInfo> {
    describe(&mut bytes).into_iter().next().map(|(_, _, info)| info)
}

/// A variable font's axis: its tag, how far it goes, and where the font is unless it's set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Axis {
    pub tag: [u8; 4],
    pub min: f32,
    pub default: f32,
    pub max: f32,
}

/// How wide the letters of the font file `data`'s face `index` are, in percent of a normal font's, and its axes when
/// it's a variable font.
pub(crate) fn width_and_axes(data: &[u8], index: u32) -> Option<(f32, Vec<Axis>)> {
    let start = if data.get(..4)? == b"ttcf" {
        u32_at(data, 12 + index as usize * 4)? as usize
    } else {
        0
    };
    let count = usize::from(u16_at(data, start + 4)?);
    let table = |tag: &[u8; 4]| -> Option<&[u8]> {
        let mut records = data.get(start + 12..)?.as_chunks::<16>().0.iter().take(count);
        let r = records.find(|r| &r[..4] == tag)?;
        data.get(u32_at(r, 8)? as usize..)?.get(..u32_at(r, 12)? as usize)
    };
    let class = table(b"OS/2").and_then(|t| u16_at(t, 6)).unwrap_or(5).clamp(1, 9);
    let width = [50.0, 62.5, 75.0, 87.5, 100.0, 112.5, 125.0, 150.0, 200.0][usize::from(class) - 1];
    let mut axes = Vec::new();
    if let Some(fvar) = table(b"fvar") {
        let (from, count, size) = (u16_at(fvar, 4)?, u16_at(fvar, 8)?, u16_at(fvar, 10)?);
        for i in 0..usize::from(count) {
            let at = usize::from(from) + i * usize::from(size);
            let fixed = |k: usize| u32_at(fvar, at + k).map(|v| v as i32 as f32 / 65536.0);
            let axis = Axis {
                tag: fvar.get(at..at + 4)?.try_into().ok()?,
                min: fixed(4)?,
                default: fixed(8)?,
                max: fixed(12)?,
            };
            // OpenType has an axis whose least is over its most ignored.
            if axis.min <= axis.max {
                axes.push(axis);
            }
        }
    }
    Some((width, axes))
}

/// The family names and what the face at `offset` is.
fn describe_face(src: &mut impl Source, offset: u32) -> Option<(Vec<String>, FaceInfo)> {
    let header = src.at(offset, 12)?;
    let count = u32::from(u16_at(&header, 4)?);
    let records = src.at(offset.checked_add(12)?, count * 16)?;
    let mut table = |tag: &[u8; 4]| -> Option<Vec<u8>> {
        let i = (0..count as usize).find(|&i| &records[i * 16..i * 16 + 4] == tag)?;
        src.at(u32_at(&records, i * 16 + 8)?, u32_at(&records, i * 16 + 12)?)
    };
    let names = family_names(&table(b"name")?);
    if names.is_empty() {
        return None;
    }
    let mut info = FaceInfo::default();
    if let Some(os2) = table(b"OS/2") {
        let weight = u16_at(&os2, 4).unwrap_or(400);
        // Some old fonts give weights on a 1 to 9 scale.
        info.weight = if weight < 10 { weight * 100 } else { weight }.clamp(1, 1000);
        let selection = u16_at(&os2, 62).unwrap_or(0);
        // Italic, or oblique.
        info.italic = selection & 1 != 0 || selection & (1 << 9) != 0;
    } else if let Some(head) = table(b"head") {
        let style = u16_at(&head, 44).unwrap_or(0);
        info.weight = if style & 1 != 0 { 700 } else { 400 };
        info.italic = style & 2 != 0;
    }
    if let Some(fvar) = table(b"fvar") {
        info.variable_weight = weight_axis(&fvar);
    }
    Some((names, info))
}

/// A `wght` axis's range, from an `fvar` table; none if its least is over its most, as OpenType has such an axis ignored.
fn weight_axis(fvar: &[u8]) -> Option<(u16, u16)> {
    let start = usize::from(u16_at(fvar, 4)?);
    let count = usize::from(u16_at(fvar, 8)?);
    let size = usize::from(u16_at(fvar, 10)?);
    (0..count).find_map(|i| {
        let axis = start + i * size;
        if fvar.get(axis..axis + 4)? != b"wght" {
            return None;
        }
        let fixed = |at: usize| u32_at(fvar, at).map(|v| (v as i32 >> 16).clamp(1, 1000) as u16);
        let (min, max) = (fixed(axis + 4)?, fixed(axis + 12)?);
        (min <= max).then_some((min, max))
    })
}

/// The family names in a `name` table, lowercase: the typographic family (16) and the family (1), in every
/// language given, so that `Segoe UI` finds Segoe UI Semibold as well as `Segoe UI Semibold` does.
fn family_names(name: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let (Some(count), Some(strings)) = (u16_at(name, 2), u16_at(name, 4)) else {
        return names;
    };
    for i in 0..usize::from(count) {
        let r = 6 + i * 12;
        let field = |k: usize| u16_at(name, r + k * 2);
        let (Some(platform), Some(encoding), Some(id), Some(len), Some(at)) =
            (field(0), field(1), field(3), field(4), field(5))
        else {
            break;
        };
        if id != 1 && id != 16 {
            continue;
        }
        let start = usize::from(strings) + usize::from(at);
        let Some(bytes) = name.get(start..start + usize::from(len)) else {
            continue;
        };
        let text = match (platform, encoding) {
            // Unicode, or Windows' Unicode encodings: UTF-16, big-endian.
            (0, _) | (3, 0 | 1 | 10) => {
                let units: Vec<u16> = bytes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|&c| u16::from_be_bytes(c))
                    .collect();
                String::from_utf16_lossy(&units)
            }
            // Mac Roman: its ASCII half, which is what family names use.
            (1, 0) if bytes.is_ascii() => bytes.iter().map(|&b| b as char).collect(),
            _ => continue,
        };
        let text = text.trim().to_lowercase();
        if !text.is_empty() && !names.contains(&text) {
            names.push(text);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_the_built_in_fonts() {
        let faces = describe(&mut &crate::text::INTER[..]);
        assert_eq!(faces.len(), 1);
        let (index, names, info) = &faces[0];
        assert_eq!(*index, 0);
        assert!(names.iter().any(|n| n.starts_with("inter")), "{names:?}");
        assert_eq!((info.italic, info.variable_weight), (false, Some((100, 900))));
        let italic = describe(&mut &crate::text::INTER_ITALIC[..]);
        assert!(italic[0].2.italic);
    }

    #[test]
    fn turns_away_what_isnt_a_font() {
        assert!(describe(&mut &b"not a font at all"[..]).is_empty());
        assert!(describe(&mut &[0u8, 1, 0, 0, 0, 200][..]).is_empty());
        // A table directory that runs past the end.
        assert!(describe(&mut &crate::text::INTER[..40]).is_empty());
    }

    #[test]
    fn a_font_file_in_use_is_read_once() {
        let path = std::env::temp_dir().join(format!("ruin-font-once-{}.ttf", std::process::id()));
        std::fs::write(&path, "as it was").unwrap();
        let first = read(&path).unwrap();
        assert!(Arc::ptr_eq(&first, &read(&path).unwrap()));
        // Nobody has it open any more, so it's read afresh.
        drop(first);
        std::fs::write(&path, "as it is").unwrap();
        assert_eq!(*read(&path).unwrap(), b"as it is");
        std::fs::remove_file(&path).unwrap();
        assert!(read(&path).is_none());
    }

    /// Android's DroidSans.ttf and DroidSans-Bold.ttf are links to its Roboto.
    #[cfg(unix)]
    #[test]
    fn a_font_file_with_several_names_is_one_font() {
        let dir = std::env::temp_dir().join(format!("ruin-font-links-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("real")).unwrap();
        std::fs::write(dir.join("real/Inter.ttf"), crate::text::INTER).unwrap();
        for link in ["Old.ttf", "Old-Bold.ttf"] {
            std::os::unix::fs::symlink("real/Inter.ttf", dir.join(link)).unwrap();
        }
        // A link to nothing, and a folder under a second name.
        std::os::unix::fs::symlink("gone.ttf", dir.join("Gone.ttf")).unwrap();
        std::os::unix::fs::symlink("real", dir.join("again")).unwrap();
        // The system may keep its temporary files behind a link too.
        let fonts = Fonts::scan(&[dir.canonicalize().unwrap()]);
        let (_, names, _) = &describe(&mut &crate::text::INTER[..])[0];
        assert_eq!(fonts.faces(&names[0]).len(), 1, "{:?}", fonts.faces(&names[0]));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn finds_fonts_in_directories_by_family() {
        let dir = std::env::temp_dir().join(format!("ruin-fonts-{}", std::process::id()));
        let nested = dir.join("a").join("b");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(dir.join("Inter.TTF"), crate::text::INTER).unwrap();
        std::fs::write(nested.join("Inter-Italic.otf"), crate::text::INTER_ITALIC).unwrap();
        std::fs::write(dir.join("notes.txt"), "not a font").unwrap();
        std::fs::write(dir.join("broken.ttf"), "not a font").unwrap();
        let fonts = Fonts::scan(std::slice::from_ref(&dir));
        let (_, names, _) = &describe(&mut &crate::text::INTER[..])[0];
        let faces = fonts.faces(&names[0].to_uppercase());
        assert_eq!(faces.len(), 2, "{faces:?}");
        assert!(faces.iter().any(|f| f.info.italic) && faces.iter().any(|f| !f.info.italic));
        assert!(fonts.faces("no such family").is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
