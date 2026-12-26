//! The part of the installer with root's rights. It has no page, no fonts and no graphics in it: it listens on a
//! socket that only the installer's group may open, and does the few things [`installer::work`] knows.

#[cfg(unix)]
fn main() {
    if let Err(e) = unix::run() {
        eprintln!("installer-worker: {e}");
        std::process::exit(1);
    }
}

#[cfg(not(unix))]
fn main() {
    eprintln!("installer-worker: the worker is for Linux. The page works without it, and does the work itself");
    std::process::exit(1);
}

#[cfg(unix)]
mod unix {
    use std::fs::{self, Permissions};
    use std::io::BufReader;
    use std::os::unix::fs::{PermissionsExt, chown};
    use std::os::unix::net::UnixListener;
    use std::path::Path;

    pub fn run() -> Result<(), String> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let [folder, group] = &args[..] else {
            return Err("installer-worker <folder for its socket> <group that may ask it>".into());
        };
        let folder = Path::new(folder);
        let group = gid(group)?;
        let said = |e: std::io::Error| format!("{}: {e}", folder.display());
        // Nobody else can open the folder until the socket in it is the group's.
        fs::create_dir_all(folder).map_err(said)?;
        fs::set_permissions(folder, Permissions::from_mode(0o700)).map_err(said)?;
        let socket = folder.join("socket");
        if socket.exists() {
            fs::remove_file(&socket).map_err(said)?;
        }
        let listener = UnixListener::bind(&socket).map_err(said)?;
        chown(&socket, None, Some(group)).map_err(said)?;
        fs::set_permissions(&socket, Permissions::from_mode(0o660)).map_err(said)?;
        chown(folder, None, Some(group)).map_err(said)?;
        fs::set_permissions(folder, Permissions::from_mode(0o750)).map_err(said)?;
        println!("listening on {}", socket.display());
        // One page at a time: there's one screen, and one disk to install on.
        for page in listener.incoming() {
            let served = page.and_then(|page| {
                let mut to = page.try_clone()?;
                installer::work::serve(&mut BufReader::new(page), &mut to, folder)
            });
            if let Err(e) = served {
                eprintln!("a page went away: {e}");
            }
        }
        Ok(())
    }

    /// The number of the group called `name`.
    fn gid(name: &str) -> Result<u32, String> {
        let groups = fs::read_to_string("/etc/group").map_err(|e| format!("/etc/group: {e}"))?;
        groups
            .lines()
            .map(|line| line.split(':').collect::<Vec<_>>())
            .find(|parts| parts.first() == Some(&name))
            .and_then(|parts| parts.get(2)?.parse().ok())
            .ok_or_else(|| format!("there's no group {name}"))
    }
}
