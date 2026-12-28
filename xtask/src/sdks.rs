//! `cargo xtask sdks`: what Ruin's samples and engine integrations need on this machine, whether it's there, and
//! installing what isn't.

mod find;
mod install;
mod list;
mod openharmony;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use find::{Found, env, home};
pub(crate) use find::{Places, exe};
use list::{File, Newest, PLATFORMS, Platform, TOOLS, Tool, Version, Way, tool};

use crate::{get, newer};

pub(crate) const HELP: &str = "  sdks [NAME...]
      Says which SDKs and tools the samples and engine integrations need, and which are here: their version, where they
      are, and what's missing or old. It changes nothing. A NAME is a platform (android, godot, ...) or a tool.
  sdks install [NAME...] [--to FOLDER] [--extras] [--yes] [--accept TOOL]
      Installs what's missing, of everything or of what's named, from the vendors themselves. It says what it will
      download and how much room it takes, and asks first. What's already on the machine is used where it is. Unity,
      Unreal and Xcode want an account, so it says what to do.
        --to FOLDER       where they go. It's remembered in ~/.ruin-sdks; the variable RUIN_SDKS comes before that
                          (the variable RUIN_DOWNLOADS names a folder that keeps the downloaded files for a next time)
        --extras          emulators too, which are large
        --yes             don't ask. Licenses are still asked about
        --accept TOOL     you've read the license of this one, and accept it
  sdks update [NAME...]   (with the same options)
      Installs a newer version of what's here and older than the list has, and nothing that's missing. The older one
      stays beside it, but for the parts of the Android SDK and of Rust, which their own installers replace.
  sdks env
      Prints what tells a shell where the installed ones are:
        PowerShell        cargo xtask sdks env | Out-String | Invoke-Expression
        bash              eval \"$(cargo xtask sdks env)\"
        --github          for the next steps of a GitHub job instead
  sdks --newer
      Asks the vendors which of them has a newer version than Ruin's list (xtask/src/sdks/list.rs).
";

/// How a tool stands on this machine.
#[derive(Debug, PartialEq)]
enum State {
    Ready(Found),
    /// Older than the list has, or another version where only the one will do.
    Old(Found),
    Missing,
}

struct Row {
    tool: &'static Tool,
    wanted: String,
    way: Way,
    state: State,
}

impl Row {
    fn of(places: &Places, tool: &'static Tool) -> Result<Row, String> {
        let wanted = tool.wanted(&places.root)?;
        let state = match places.find(tool, &wanted) {
            Some(found) if Places::will_do(tool, &found, &wanted) => State::Ready(found),
            Some(found) => State::Old(found),
            None => State::Missing,
        };
        Ok(Row {
            tool,
            wanted,
            way: tool.way(std::env::consts::OS, std::env::consts::ARCH),
            state,
        })
    }

    /// Whether nothing builds until it's put right. An older version mostly does.
    fn blocks(&self) -> bool {
        self.state == State::Missing || matches!(self.tool.version, Version::Exactly(..))
    }
}

#[derive(Debug, Default, PartialEq)]
struct Args {
    task: Task,
    names: Vec<String>,
    to: Option<PathBuf>,
    extras: bool,
    yes: bool,
    accept: Vec<String>,
    github: bool,
}

#[derive(Debug, Default, PartialEq)]
enum Task {
    #[default]
    Check,
    Install,
    Update,
    Env,
    Newer,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut to = Args::default();
    let mut first = true;
    while let Some(arg) = args.next() {
        let was_first = std::mem::replace(&mut first, false);
        match arg.as_str() {
            "install" if was_first => to.task = Task::Install,
            "update" if was_first => to.task = Task::Update,
            "env" if was_first => to.task = Task::Env,
            "--newer" if was_first => to.task = Task::Newer,
            "--to" => to.to = Some(args.next().ok_or("--to needs a folder")?.into()),
            "--extras" => to.extras = true,
            "--yes" => to.yes = true,
            "--accept" => {
                let name = args.next().ok_or("--accept needs the name of a tool")?;
                match tool(&name) {
                    Some(tool) if tool.license.is_some() => to.accept.push(name),
                    _ => return Err(format!("{name} has no license to accept here")),
                }
            }
            "--github" if to.task == Task::Env => to.github = true,
            _ if arg.starts_with('-') => return Err(format!("no option {arg} here")),
            _ => to.names.push(arg),
        }
    }
    Ok(to)
}

pub(crate) fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let args = parse(args)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask isn't in a workspace")?;
    if args.task == Task::Newer {
        return say_newer(root);
    }
    let sdks = match &args.to {
        Some(to) => Some(whole(to)?),
        None => folder(),
    };
    let mut places = Places::new(root, sdks);
    match args.task {
        Task::Check => check(&places, &args.names),
        Task::Env => say_env(&places, args.github),
        _ => {
            let update = args.task == Task::Update;
            let mut rows = rows(&places, chosen(&args.names, args.extras || update)?)?;
            rows.retain(|r| match r.state {
                State::Ready(_) => false,
                State::Old(_) => update || r.blocks(),
                State::Missing => !update,
            });
            let options = install::Options {
                yes: args.yes,
                accept: args.accept,
                remember: args.to.is_some(),
            };
            install::install(&mut places, rows, &options)
        }
    }
}

/// Where the tool `name` is on this machine.
pub(crate) fn at(name: &str) -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent()?;
    Some(Places::new(root, folder()).find(tool(name)?, "")?.at)
}

/// The folder of the Java that Android's tools run with.
pub(crate) fn java() -> Option<PathBuf> {
    at("java")
}

/// The version of the tool `name` to have.
#[cfg(test)]
pub(crate) fn wanted(name: &str, root: &Path) -> Result<String, String> {
    tool(name).ok_or("no such tool")?.wanted(root)
}

/// A path that means the same from any folder.
fn whole(path: &Path) -> Result<PathBuf, String> {
    std::path::absolute(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The folder that was chosen for SDKs: RUIN_SDKS, or the one that was last installed to.
pub(crate) fn folder() -> Option<PathBuf> {
    let last = || {
        let text = std::fs::read_to_string(remembered()?).ok()?;
        Some(text.trim()).filter(|t| !t.is_empty()).map(PathBuf::from)
    };
    whole(&env("RUIN_SDKS").or_else(last)?).ok()
}

fn remembered() -> Option<PathBuf> {
    Some(home()?.join(".ruin-sdks"))
}

fn remember(folder: &Path) -> Result<(), String> {
    let file = remembered().ok_or("no home directory")?;
    std::fs::write(&file, format!("{}\n", folder.display())).map_err(|e| format!("{}: {e}", file.display()))
}

impl Platform {
    fn needs(&self) -> impl Iterator<Item = &'static Tool> {
        self.needs.iter().copied().flatten().filter_map(|name| tool(name))
    }

    fn extras(&self) -> impl Iterator<Item = &'static Tool> {
        self.extras.iter().filter_map(|name| tool(name))
    }

    /// Why this system can't build it.
    fn not_here(&self) -> Option<&'static str> {
        self.needs()
            .find_map(|t| match t.way(std::env::consts::OS, std::env::consts::ARCH) {
                Way::Elsewhere(why) => Some(why),
                _ => None,
            })
    }
}

/// The tools of the platforms in `names`, and those named themselves; of all platforms when there are none. A platform
/// that this system can't build is left out.
fn chosen(names: &[String], extras: bool) -> Result<Vec<&'static Tool>, String> {
    let mut these = BTreeSet::new();
    let mut add = |platform: &'static Platform| {
        if platform.not_here().is_none() {
            these.extend(platform.needs().map(|t| t.name));
            if extras {
                these.extend(platform.extras().map(|t| t.name));
            }
        }
    };
    let mut named = Vec::new();
    if names.is_empty() {
        PLATFORMS.iter().for_each(add);
    } else {
        for name in names {
            if let Some(platform) = PLATFORMS.iter().find(|p| p.name == name) {
                if let Some(why) = platform.not_here() {
                    println!("{}: {why}.", platform.what);
                }
                add(platform);
            } else if let Some(tool) = tool(name) {
                named.push(tool.name);
            } else {
                let all: Vec<_> = PLATFORMS.iter().map(|p| p.name).collect();
                return Err(format!(
                    "there's no platform or tool {name}. The platforms are {}",
                    all.join(", ")
                ));
            }
        }
        these.extend(named);
    }
    Ok(TOOLS.iter().filter(|t| these.contains(t.name)).collect())
}

/// How each of `tools` stands. They're asked at once, as many are slow to say their version.
fn rows(places: &Places, tools: Vec<&'static Tool>) -> Result<Vec<Row>, String> {
    std::thread::scope(|s| {
        let asked: Vec<_> = tools.into_iter().map(|t| s.spawn(move || Row::of(places, t))).collect();
        let rows = asked
            .into_iter()
            .map(|a| a.join().map_err(|_| "a check failed".to_owned())?);
        rows.collect()
    })
}

fn check(places: &Places, names: &[String]) -> Result<(), String> {
    let rows = rows(places, chosen(names, true)?)?;
    println!("Platforms and engines");
    for platform in PLATFORMS {
        if names.is_empty() || names.iter().any(|n| n == platform.name) {
            println!(
                "  {:<12} {:<29} {}",
                platform.name,
                platform.what,
                stands(platform, &rows)
            );
        }
    }
    println!("\nTools");
    let (mut missing, mut old) = (false, false);
    for row in &rows {
        let mut here = PLATFORMS.iter().filter(|p| p.not_here().is_none());
        let optional = !here.any(|p| p.needs().any(|t| t.name == row.tool.name));
        println!("  {}", says(row, optional));
        missing |= row.blocks() && !optional && !matches!(row.state, State::Ready(_));
        old |= matches!(row.state, State::Old(_)) && !row.blocks();
    }
    println!("\n✓ here   ! here, and older than the list has   ✗ missing   - missing, and optional");
    match &places.sdks {
        Some(dir) => {
            let free = get::free(dir)
                .map(|b| format!(", with {} free", size(b)))
                .unwrap_or_default();
            println!("New ones go in {}{free}.", dir.display());
        }
        None => println!("No folder is chosen for new ones yet: that's `cargo xtask sdks install --to FOLDER`."),
    }
    if missing {
        println!("`cargo xtask sdks install` gets what's missing, or says how.");
    }
    if old {
        println!("`cargo xtask sdks update` gets newer versions of the older ones.");
    }
    Ok(())
}

/// Whether a platform can be built, in a line.
fn stands(platform: &Platform, rows: &[Row]) -> String {
    if let Some(why) = platform.not_here() {
        return format!("- not here: {why}");
    }
    let these = |blocks: bool| {
        let these = platform
            .needs()
            .filter_map(|t| rows.iter().find(|r| r.tool.name == t.name));
        let these = these.filter(|r| !matches!(r.state, State::Ready(_)) && r.blocks() == blocks);
        these.map(|r| r.tool.name).collect::<Vec<_>>().join(", ")
    };
    match (these(true), these(false)) {
        (lacks, _) if !lacks.is_empty() => format!("✗ needs {lacks}"),
        (_, old) if !old.is_empty() => format!("✓ ready (older: {old})"),
        _ => "✓ ready".to_owned(),
    }
}

/// A tool, in a line: its version and where it is, or what it is and how to get it.
fn says(row: &Row, optional: bool) -> String {
    let Row {
        tool,
        wanted,
        way,
        state,
    } = row;
    let (mark, version, rest) = match state {
        State::Ready(found) => ("✓", found.version.clone(), found.at.display().to_string()),
        State::Old(found) => (
            "!",
            format!("{} → {wanted}", found.version),
            found.at.display().to_string(),
        ),
        State::Missing => {
            let how = match way {
                Way::Archive(File { bytes, .. }) | Way::Android(_, bytes) | Way::Own(bytes) => {
                    format!("{} to download", size(*bytes))
                }
                Way::Rust(_) => "By rustup".to_owned(),
                Way::Hand(steps) => (*steps).to_owned(),
                Way::Elsewhere(why) => format!("Not here: {why}"),
            };
            let mark = if optional { "-" } else { "✗" };
            (mark, wanted.clone(), format!("{}. {how}", tool.title))
        }
    };
    format!("{mark} {:<27} {version:<18} {rest}", tool.name)
}

/// Bytes, as a person would say them.
fn size(bytes: u64) -> String {
    let megabytes = bytes as f64 / 1e6;
    match megabytes {
        m if m >= 100_000.0 => format!("{:.0} GB", m / 1000.0),
        m if m >= 1000.0 => format!("{:.1} GB", m / 1000.0),
        m => format!("{:.0} MB", m.max(1.0)),
    }
}

fn say_env(places: &Places, github: bool) -> Result<(), String> {
    let install::ForBuilds { variables, path } = install::for_builds(places)?;
    if github {
        let append = |to: &str, lines: String| {
            use std::io::Write as _;
            let file = env(to).ok_or_else(|| format!("{to} isn't set: this isn't a GitHub job"))?;
            std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(&file)
                .and_then(|mut f| f.write_all(lines.as_bytes()))
                .map_err(|e| format!("{}: {e}", file.display()))
        };
        append(
            "GITHUB_ENV",
            variables
                .iter()
                .map(|(n, at)| format!("{n}={}\n", at.display()))
                .collect(),
        )?;
        return append(
            "GITHUB_PATH",
            path.iter().map(|p| format!("{}\n", p.display())).collect(),
        );
    }
    // Git's Bash, on Windows, says so with this.
    let powershell = cfg!(windows) && env("MSYSTEM").is_none();
    for (name, at) in &variables {
        println!("{}", set(powershell, name, &at.display().to_string()));
    }
    for dir in &path {
        println!("{}", add_to_path(powershell, &dir.display().to_string()));
    }
    Ok(())
}

fn set(powershell: bool, name: &str, value: &str) -> String {
    match powershell {
        true => format!("$env:{name} = '{}'", value.replace('\'', "''")),
        false => format!("export {name}={}", quoted(value)),
    }
}

fn add_to_path(powershell: bool, dir: &str) -> String {
    match (powershell, cfg!(windows)) {
        (true, _) => format!("$env:PATH = '{};' + $env:PATH", dir.replace('\'', "''")),
        (false, true) => format!("export PATH=\"$(cygpath -u {}):$PATH\"", quoted(dir)),
        (false, false) => format!("export PATH={}:\"$PATH\"", quoted(dir)),
    }
}

/// `text` as one word of a shell.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn say_newer(root: &Path) -> Result<(), String> {
    let index = get::text("https://dl.google.com/android/repository/repository2-3.xml");
    let mut all = true;
    for tool in TOOLS {
        let newest = match tool.newest {
            Newest::Unknown => continue,
            Newest::LeadsTo(url) => get::leads_to(url).map(|to| version_in(&to)),
            Newest::Says(url) => get::text(url).map(|v| v.trim().to_owned()),
            Newest::Android(name) => match &index {
                Ok(index) => android_newest(index, name).ok_or_else(|| format!("{name} isn't in Android's index")),
                Err(e) => Err(e.clone()),
            },
        };
        let wanted = tool.wanted(root)?;
        match newest {
            Ok(v) if newer(&v, &wanted) => {
                all = false;
                println!("{:<27} {wanted} is out of date: {v} is out", tool.name);
            }
            Ok(_) => println!("{:<27} {wanted} is the newest", tool.name),
            Err(e) => println!("{:<27} {wanted}, and nobody said what's newest: {e}", tool.name),
        }
    }
    if !all {
        println!("\nThe list is xtask/src/sdks/list.rs. Raise a version once Ruin has been tried with it.");
    }
    Ok(())
}

/// The version at the end of an address: `.../tag/v4.7.0`, `.../PlaydateSDK-3.1.2.tar.gz`.
fn version_in(address: &str) -> String {
    let name = address.trim().rsplit('/').next().unwrap_or_default();
    let from = name.find(|c: char| c.is_ascii_digit()).unwrap_or(name.len());
    let version = name[from..].split(|c: char| !c.is_ascii_digit() && c != '.').next();
    version.unwrap_or_default().trim_end_matches('.').to_owned()
}

/// The newest version of a package in Android's index that isn't a preview.
fn android_newest(index: &str, name: &str) -> Option<String> {
    let named = format!("<remotePackage path=\"{name}\"");
    let package = index
        .split(&named)
        .skip(1)
        .filter_map(|p| p.split("</remotePackage>").next())
        .find(|p| p.contains("ref=\"channel-0\""))?;
    let revision = package.split_once("<revision>")?.1.split_once("</revision>")?.0;
    let numbers = revision.split(['<', '>']).filter(|w| w.parse::<u32>().is_ok());
    Some(numbers.collect::<Vec<_>>().join("."))
}

#[cfg(test)]
mod tests;
