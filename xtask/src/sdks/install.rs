//! Installing: from the vendor, checked, into a folder of its version's name, and beside what's there already.

use std::io::{IsTerminal as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::find::{Places, exe, inside};
use super::list::{File, FoundBy, How, RustPart, Tool, Way, tool};
use super::openharmony;
use super::{Row, State, size};
use crate::{get, ran};

pub(crate) struct Options {
    /// Goes ahead without asking. It accepts no license.
    pub(crate) yes: bool,
    /// The tools whose license the person has said they accept.
    pub(crate) accept: Vec<String>,
    /// The folder was named, and is the one from here on.
    pub(crate) remember: bool,
}

/// One thing to install, and where it goes.
struct Job {
    row: Row,
    to: PathBuf,
}

/// Installs what `rows` lack, and says what a person has to do.
pub(crate) fn install(places: &mut Places, rows: Vec<Row>, options: &Options) -> Result<(), String> {
    let mut by_hand = Vec::new();
    let mut jobs = Vec::new();
    for row in with_what_they_need(places, rows)? {
        match (&row.state, &row.way) {
            (State::Ready(_), _) | (_, Way::Elsewhere(_)) => {}
            (_, Way::Hand(steps)) => by_hand.push((row.tool, row.wanted.clone(), *steps)),
            _ => {
                let to = goes_to(places, &row)?;
                jobs.push(Job { row, to });
            }
        }
    }
    if jobs.is_empty() {
        println!("There's nothing to install.");
    } else {
        say_plan(&jobs)?;
        if !options.yes && !agreed("\nInstall this? [y/N] ")? {
            return Err("nothing was installed".into());
        }
        if let Some(sdks) = places.sdks.as_ref().filter(|_| options.remember) {
            super::remember(sdks)?;
        }
    }
    let mut failed = Vec::new();
    // Parts of Rust and of the Android SDK go to their installers together, after what those need.
    let (together, apart): (Vec<_>, Vec<_>) = jobs
        .into_iter()
        .partition(|j| matches!(j.row.way, Way::Rust(_) | Way::Android(..)));
    let (rust, android): (Vec<_>, Vec<_>) = together.iter().partition(|j| matches!(j.row.way, Way::Rust(_)));
    let (sdk, apart): (Vec<_>, Vec<_>) = apart
        .iter()
        .partition(|j| ["java", "android-tools"].contains(&j.row.tool.name));
    let mut each = |jobs: &[&Job], done: Result<(), String>, places: &Places| {
        if let Err(e) = &done {
            eprintln!("xtask: {e}");
        }
        for job in jobs {
            let (tool, wanted) = (job.row.tool, &job.row.wanted);
            let there = places.find(tool, wanted).filter(|f| Places::will_do(tool, f, wanted));
            match there {
                Some(found) => println!("✓ {} {}", tool.name, found.at.display()),
                None => failed.push(tool.name),
            }
        }
    };
    if !rust.is_empty() {
        let done = rust_parts(places, &rust);
        *places = Places::new(&places.root, places.sdks.clone());
        each(&rust, done, places);
    }
    for job in sdk {
        let done = one(places, job, options);
        *places = Places::new(&places.root, places.sdks.clone());
        each(&[job], done, places);
    }
    if !android.is_empty() {
        let done = android_parts(places, &android);
        each(&android, done, places);
    }
    for job in apart {
        let done = one(places, job, options);
        each(&[job], done, places);
    }
    if !by_hand.is_empty() {
        println!("\nFor you to do, as it takes an account, a license or the vendor's own installer:");
        for (tool, wanted, steps) in by_hand {
            println!("  {} {wanted}\n    {steps}", tool.title);
        }
    }
    match failed.is_empty() {
        true => Ok(()),
        false => Err(format!("not installed: {}", failed.join(", "))),
    }
}

/// `rows`, after the tools that install them.
fn with_what_they_need(places: &Places, rows: Vec<Row>) -> Result<Vec<Row>, String> {
    let lacks = |wanted: fn(&Row) -> bool| rows.iter().any(|r| !matches!(r.state, State::Ready(_)) && wanted(r));
    let mut first: Vec<&str> = Vec::new();
    if lacks(|r| matches!(r.way, Way::Android(..))) {
        first.extend(["java", "android-tools"]);
    }
    if lacks(|r| r.tool.name == "pebble-sdk") {
        first.extend(["uv", "pebble-tool"]);
    }
    first.retain(|name| rows.iter().all(|r| r.tool.name != *name));
    let mut all = Vec::new();
    for tool in first.into_iter().filter_map(tool) {
        let row = Row::of(places, tool)?;
        // An older one can still install the rest.
        if matches!(row.state, State::Missing) {
            all.push(row);
        }
    }
    all.extend(rows);
    Ok(all)
}

/// Where a tool will be.
fn goes_to(places: &Places, row: &Row) -> Result<PathBuf, String> {
    let sdks = || {
        places.sdks.clone().ok_or(
            "say which folder SDKs go in, with room for them: --to FOLDER. It's remembered after that, or RUIN_SDKS \
             can have it",
        )
    };
    let android = || match &places.android {
        Some(there) => Ok::<_, String>(there.clone()),
        None => Ok(sdks()?.join("android-sdk")),
    };
    Ok(match (row.tool.name, &row.way) {
        ("android-tools", _) => android()?.join("cmdline-tools").join(&row.wanted),
        (_, Way::Android(..)) => android()?,
        (_, Way::Rust(_)) => super::find::env("RUSTUP_HOME")
            .or_else(|| Some(super::find::home()?.join(".rustup")))
            .unwrap_or_default(),
        ("pebble-tool" | "pebble-sdk", _) => super::find::home().unwrap_or_default().join(".local").join("share"),
        (name, _) => sdks()?.join(name).join(&row.wanted),
    })
}

/// Says what will be downloaded, from whom and to where, and fails when it doesn't fit.
fn say_plan(jobs: &[Job]) -> Result<(), String> {
    println!("To install:");
    let mut bytes = 0;
    let mut disks: Vec<(PathBuf, u64)> = Vec::new();
    for Job { row, to } in jobs {
        let (tool, disk) = (row.tool, row.tool.disk * 1_000_000);
        let (download, from) = match row.way {
            Way::Archive(file) => (file.bytes, vendor(tool)),
            Way::Android(_, bytes) => (bytes, "dl.google.com, by Android's sdkmanager"),
            Way::Own(bytes) => (bytes, own_vendor(tool.name)),
            // rustup's downloads are compressed to about a quarter.
            _ => (disk / 4, "static.rust-lang.org, by rustup"),
        };
        bytes += download;
        println!(
            "  {:<27} {:<13} {:>7} from {from}\n  {:<27} {:<13} {:>7} in {}",
            tool.name,
            row.wanted,
            size(download),
            "",
            "",
            size(disk),
            to.display()
        );
        // The archive is there with what's in it, until it's unpacked.
        let needs = download + disk;
        let drive = drive(to);
        match disks.iter_mut().find(|(d, _)| *d == drive) {
            Some((_, all)) => *all += needs,
            None => disks.push((drive, needs)),
        }
    }
    println!("\nIn all, about {} to download.", size(bytes));
    for (drive, needs) in disks {
        let Some(free) = get::free(&drive) else { continue };
        println!(
            "{} has {} free, and this takes up to {}.",
            drive.display(),
            size(free),
            size(needs)
        );
        if needs > free {
            return Err(format!("{} has too little room", drive.display()));
        }
    }
    Ok(())
}

/// The part of `to` that says which disk it's on: the drive on Windows, or the first folder that exists.
fn drive(to: &Path) -> PathBuf {
    if cfg!(windows) {
        return to.components().take(2).collect();
    }
    to.ancestors().find(|d| d.is_dir()).unwrap_or(to).to_owned()
}

/// The server a tool's archive comes from.
fn vendor(tool: &'static Tool) -> &'static str {
    let How::Archive { from, .. } = tool.how else {
        return "";
    };
    let address = from.trim_start_matches("https://");
    match address.strip_prefix("github.com/") {
        // The owner is who it's from.
        Some(path) => {
            let owner = path.find('/').unwrap_or(path.len());
            &address[.."github.com/".len() + owner]
        }
        None => address.split('/').next().unwrap_or(address),
    }
}

fn own_vendor(name: &str) -> &'static str {
    match name {
        "mgba" => "github.com/mgba-emu, then built here",
        "melonds" => "github.com/melonDS-emu, then built here",
        "pebble-tool" => "pypi.org, by uv",
        "openharmony-sdk" => "github.com/openharmony-rs",
        "openharmony-ability" => "github.com/harmony-contrib",
        _ => "repebble.com, by Pebble's tool",
    }
}

fn agreed(question: &str) -> Result<bool, String> {
    if !std::io::stdin().is_terminal() {
        return Err("there's nobody to ask here: add --yes to install it".into());
    }
    Ok(["y", "yes"].contains(&answer(question)?.to_lowercase().as_str()))
}

fn answer(question: &str) -> Result<String, String> {
    print!("{question}");
    _ = std::io::stdout().flush();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).map_err(|e| e.to_string())?;
    Ok(line.trim().to_owned())
}

/// Fails unless the person has accepted the license of `tool`, or does now.
fn licensed(tool: &Tool, options: &Options) -> Result<(), String> {
    let Some(license) = tool.license else { return Ok(()) };
    if options.accept.iter().any(|a| a == tool.name) {
        return Ok(());
    }
    if !std::io::stdin().is_terminal() {
        return Err(format!(
            "{0} wasn't downloaded, as nobody here can accept its license. Read it at {license} and, if you do, add \
             --accept {0}",
            tool.name
        ));
    }
    let question = format!(
        "\n{}: read the license at {license}\nType yes if you accept it: ",
        tool.title
    );
    match answer(&question)?.eq_ignore_ascii_case("yes") {
        true => Ok(()),
        false => Err(format!(
            "{} wasn't downloaded, as its license wasn't accepted",
            tool.name
        )),
    }
}

fn one(places: &Places, job: &Job, options: &Options) -> Result<(), String> {
    let tool = job.row.tool;
    licensed(tool, options)?;
    println!("\n{} {}", tool.title, job.row.wanted);
    match job.row.way {
        Way::Archive(file) => archive(tool, file, &job.row.wanted, &job.to),
        _ => own(places, tool.name, &job.row.wanted, &job.to, options),
    }
}

/// Downloads a tool's archive, checks it and unpacks it as the folder `to`.
fn archive(tool: &'static Tool, file: &File, version: &str, to: &Path) -> Result<(), String> {
    let How::Archive { from, program, .. } = tool.how else {
        return Err(format!("{} has no archive", tool.name));
    };
    let url = format!("{from}{}", file.name).replace("{v}", version);
    let failed = |e: std::io::Error| format!("{}: {e}", to.display());
    let dir = to.parent().ok_or("no folder to put it in")?;
    std::fs::create_dir_all(dir).map_err(failed)?;
    let name = url.rsplit('/').next().unwrap_or(tool.name);
    let there = dir.join(name);
    println!("{url}");
    get::download(&url, &there)?;
    let sum = match file.sum.starts_with('.') {
        true => get::hash_in(&get::text(&format!("{url}{}", file.sum))?, 64)
            .ok_or_else(|| format!("{url}{} has no checksum in it", file.sum))?,
        false => file.sum.to_owned(),
    };
    get::verify(&there, &sum)?;
    if [".zip", ".gz", ".xz"].iter().any(|e| name.ends_with(e)) {
        get::unpack(&there, to)?;
        std::fs::remove_file(&there).map_err(failed)?;
    } else {
        // It's the program itself.
        std::fs::create_dir_all(to).map_err(failed)?;
        std::fs::rename(&there, to.join(exe(program))).map_err(failed)?;
    }
    let program = inside(to, program).ok_or_else(|| format!("{name} has no {program} in it: see {}", to.display()))?;
    runnable(&program)
}

/// Lets a program run: a zip, or a download, may not say that it is one.
#[cfg(unix)]
fn runnable(program: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(program, std::fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("{}: {e}", program.display()))
}

#[cfg(not(unix))]
fn runnable(_: &Path) -> Result<(), String> {
    Ok(())
}

fn rust_parts(places: &Places, jobs: &[&Job]) -> Result<(), String> {
    let named = |part: RustPart| {
        let these = jobs
            .iter()
            .filter(move |j| matches!(j.row.way, Way::Rust(p) if p == part));
        these.map(|j| j.row.tool.name).collect::<Vec<_>>()
    };
    // In the repository, whose rust-toolchain.toml says which Rust they're for.
    let rustup = |args: &[&str], names: &[&str]| {
        ran(Command::new("rustup").current_dir(&places.root).args(args).args(names))
            .map_err(|e| format!("{e}. rustup installs Rust's parts: https://rustup.rs"))
    };
    if !named(RustPart::Itself).is_empty() {
        rustup(&["update", "stable"], &[])?;
    }
    for (part, args) in [
        (RustPart::Target, ["target", "add"]),
        (RustPart::Component, ["component", "add"]),
    ] {
        let names = named(part);
        if !names.is_empty() {
            rustup(&args, &names)?;
        }
    }
    for job in jobs {
        if matches!(job.row.way, Way::Rust(RustPart::Toolchain)) {
            let parts = ["--profile", "minimal", "--component", "rust-src,llvm-tools"];
            rustup(&["toolchain", "install", &job.row.wanted], &parts)?;
        }
    }
    Ok(())
}

/// Has Android's own sdkmanager install parts, which shows each license and asks about it.
fn android_parts(places: &Places, jobs: &[&Job]) -> Result<(), String> {
    let has = |name: &str| {
        let tool = tool(name)?;
        places.find(tool, &tool.wanted(&places.root).ok()?)
    };
    let tools = has("android-tools").ok_or("Android's parts need its command-line tools")?;
    let java = has("java").ok_or("Android's tools need Java")?;
    let manager = inside(&tools.at, "bin/sdkmanager").ok_or("Android's command-line tools have no sdkmanager")?;
    let sdk = jobs.first().map(|j| &j.to).ok_or("no parts")?;
    println!("\nAndroid's sdkmanager, which asks about licenses you haven't accepted:");
    let parts = jobs.iter().filter_map(|j| match j.row.way {
        Way::Android(name, _) => Some(name),
        _ => None,
    });
    ran(Command::new(manager)
        .env("JAVA_HOME", java.at)
        .arg(format!("--sdk_root={}", sdk.display()))
        .arg("--install")
        .args(parts))
}

/// The tools that take commands of their own.
fn own(places: &Places, name: &str, version: &str, to: &Path, options: &Options) -> Result<(), String> {
    let mut cmd;
    match name {
        "mgba" => {
            cmd = Command::new("bash");
            cmd.arg(places.root.join("examples").join("gba").join("mgba.sh"))
                .env("MGBA", to);
        }
        "melonds" => {
            cmd = Command::new("bash");
            cmd.arg(places.root.join("examples").join("nds").join("melonds.sh"))
                .env("MELONDS", to);
        }
        "pebble-tool" => {
            cmd = Command::new("uv");
            cmd.args(["tool", "install", "--python", "3.13"])
                .arg(format!("pebble-tool=={version}"));
        }
        "pebble-sdk" => {
            let pebble = tool("pebble-tool").and_then(|t| places.find(t, ""));
            cmd = Command::new(pebble.ok_or("Pebble's SDK needs its tool")?.at);
            cmd.args(["sdk", "install", version]);
        }
        "openharmony-sdk" => return openharmony::install_sdk(version, to),
        "openharmony-ability" => return openharmony::install_ability(version, to),
        _ => return Err(format!("nothing here installs {name}")),
    }
    if options.yes {
        cmd.stdin(Stdio::null());
    }
    ran(&mut cmd)
}

/// How builds find what's in the folder for tools.
pub(crate) struct ForBuilds {
    /// The variables to set, and to what.
    pub(crate) variables: Vec<(&'static str, PathBuf)>,
    /// The folders for the PATH.
    pub(crate) path: Vec<PathBuf>,
}

pub(crate) fn for_builds(places: &Places) -> Result<ForBuilds, String> {
    let (mut variables, mut path) = (Vec::new(), Vec::new());
    for tool in super::list::TOOLS {
        if tool.found_by == FoundBy::Itself {
            continue;
        }
        let Some(found) = places.find(tool, &tool.wanted(&places.root)?).filter(|f| f.ours) else {
            continue;
        };
        match tool.found_by {
            FoundBy::Folder(name) | FoundBy::Program(name) => variables.push((name, found.at)),
            _ => path.extend(found.at.parent().map(Path::to_owned)),
        }
    }
    if let (Some(android), Some(sdks)) = (&places.android, &places.sdks)
        && android.starts_with(sdks)
    {
        variables.push(("ANDROID_HOME", android.clone()));
        path.push(android.join("platform-tools"));
    }
    Ok(ForBuilds { variables, path })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_whose_an_archive_is() {
        let of = |name| vendor(tool(name).unwrap());
        assert_eq!(of("godot"), "github.com/godotengine");
        assert_eq!(of("android-tools"), "dl.google.com");
    }

    #[test]
    fn nobody_accepts_a_license_for_you() {
        let sdk = tool("playdate-sdk").unwrap();
        let mut options = Options {
            yes: true,
            accept: vec![],
            remember: false,
        };
        // Tests may have a terminal, where this would ask.
        if !std::io::stdin().is_terminal() {
            assert!(licensed(sdk, &options).unwrap_err().contains("--accept playdate-sdk"));
        }
        options.accept.push("playdate-sdk".into());
        assert_eq!(licensed(sdk, &options), Ok(()));
    }
}
