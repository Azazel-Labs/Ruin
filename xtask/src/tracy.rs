//! `cargo xtask tracy`: Tracy's viewer, at the version Ruin's markers talk to, and a page to look at with it.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use crate::get;

/// The Tracy that `tracy-client` in Cargo.toml is the client of (its README has the table): a viewer of another
/// version can't connect. Change the two together, and [`archive`]'s checksums with them.
const VERSION: &str = "0.14.0";

/// Where a program being profiled listens.
const HOST: &str = "127.0.0.1";

/// This system's archive in Tracy's release, and its SHA-256.
fn archive() -> Result<(&'static str, &'static str), String> {
    match std::env::consts::OS {
        "windows" => Ok((
            "windows-0.14.0.zip",
            "2b4b013b52a6473ff699c6e018566ad70e3098a14967c384d014c2c24dcf8167",
        )),
        "linux" => Ok((
            "linux-0.14.0.zip",
            "acaf3f3d5971eb5846879d28ff1b8f31d1359b6e820f6314656a84c86066892b",
        )),
        "macos" => Ok((
            "macos-0.14.0.zip",
            "74bed456be107e40f77d6d72ff840b39496aabb6c89a2004b69039a95a9c4a19",
        )),
        os => Err(format!(
            "Tracy has no {os} build to download: build {VERSION} from its source"
        )),
    }
}

#[derive(Debug, Default, PartialEq)]
struct Args {
    fetch: bool,
    capture: Option<PathBuf>,
    seconds: Option<u32>,
    /// The page, and what follows it.
    view: Vec<String>,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut to = Args::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--fetch" => to.fetch = true,
            "--capture" => to.capture = Some(args.next().ok_or("--capture needs a file")?.into()),
            "--seconds" => {
                let n = args.next().ok_or("--seconds needs a number")?;
                to.seconds = Some(n.parse().map_err(|_| format!("--seconds {n} isn't a whole number"))?);
            }
            _ if arg.starts_with('-') => return Err(format!("no option {arg} before the page")),
            _ => {
                to.view = std::iter::once(arg).chain(args.by_ref()).collect();
            }
        }
    }
    if to.seconds.is_some() && to.capture.is_none() {
        return Err("--seconds goes with --capture".into());
    }
    Ok(to)
}

pub(crate) fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let args = parse(args)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask isn't in a workspace")?;
    let tools = fetch(root)?;
    if args.fetch {
        println!("{}", tools.display());
        return Ok(());
    }
    // Built first, so a page that doesn't build opens nothing.
    let page = match args.view.is_empty() {
        true => None,
        false => Some(view(root, &args.view)?),
    };
    let Some(file) = &args.capture else {
        let mut viewer = Command::new(tool(&tools, "tracy-profiler"));
        viewer.args(["-a", HOST]).stdout(Stdio::null()).stderr(Stdio::null());
        start(&mut viewer)?;
        return match page {
            Some(mut page) => wait(start(&mut page)?, "ruin view"),
            None => Ok(()),
        };
    };
    let mut record = Command::new(tool(&tools, "tracy-capture"));
    record.args(["-f", "-a", HOST, "-o"]).arg(file);
    if let Some(n) = args.seconds {
        record.args(["-s", &n.to_string()]);
    }
    let mut page = page.map(|mut page| start(&mut page)).transpose()?;
    let recorded = start(&mut record).and_then(|c| wait(c, "tracy-capture"));
    if let Some(page) = &mut page {
        // Recorded for as long as asked, or not at all: the page has nothing left to do.
        _ = page.kill();
        _ = page.wait();
    }
    recorded
}

/// `ruin view` on a page, built for Tracy, optimized and with line tables so samples have names.
fn view(root: &Path, args: &[String]) -> Result<Command, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let build = ["-p", "ruin", "--profile", "profiling", "--features", "cli,tracy"];
    let mut cmd = Command::new(cargo);
    cmd.current_dir(root).arg("build").args(build);
    wait(start(&mut cmd)?, "cargo build")?;
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    let mut page = Command::new(tool(&target.join("profiling"), "ruin"));
    page.arg("view").args(args);
    Ok(page)
}

/// The folder of Tracy's programs, downloaded, checked and unpacked if it isn't there yet.
fn fetch(root: &Path) -> Result<PathBuf, String> {
    let dir = root.join("target").join("tracy");
    let tools = dir.join(VERSION);
    if tool(&tools, "tracy-profiler").exists() {
        return Ok(tools);
    }
    let (name, sha256) = archive()?;
    let io = |e: std::io::Error| format!("{}: {e}", dir.display());
    std::fs::create_dir_all(&dir).map_err(io)?;
    let zip = dir.join(name);
    let url = format!("https://github.com/wolfpld/tracy/releases/download/v{VERSION}/{name}");
    eprintln!("Downloading Tracy {VERSION}: {url}");
    get::download(&url, &zip)?;
    get::verify(&zip, sha256)?;
    get::unpack(&zip, &tools)?;
    _ = std::fs::remove_file(&zip);
    if !tool(&tools, "tracy-profiler").exists() {
        return Err(format!("{name} has no tracy-profiler in it: see {}", tools.display()));
    }
    Ok(tools)
}

fn tool(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

fn start(cmd: &mut Command) -> Result<Child, String> {
    cmd.spawn()
        .map_err(|e| format!("can't run {}: {e}", cmd.get_program().to_string_lossy()))
}

fn wait(mut child: Child, what: &str) -> Result<(), String> {
    match child.wait() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{what} failed: {status}")),
        Err(e) => Err(format!("{what}: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Result<Args, String> {
        parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn what_follows_the_page_is_the_viewers() {
        let a = args("--capture a.tracy --seconds 5 examples/map.html --one-thread --seconds").unwrap();
        assert_eq!(a.capture, Some("a.tracy".into()));
        assert_eq!(a.seconds, Some(5));
        assert_eq!(a.view, ["examples/map.html", "--one-thread", "--seconds"]);
        assert!(args("--seconds 5").is_err());
        assert!(args("--sideways").is_err());
    }

    /// The viewer speaks only to its own version's client.
    #[test]
    fn the_archives_are_the_versions() {
        let (name, sha256) = archive().unwrap();
        assert!(name.contains(VERSION));
        assert_eq!(sha256.len(), 64);
        assert!(include_str!("../../Cargo.toml").contains("tracy-client = \"0.18.5\""));
    }
}
