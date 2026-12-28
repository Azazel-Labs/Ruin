//! What the page may ask of the part that does the work, and how both say it: lines of text, their parts between tabs.
//! The page is an ordinary user's program, so the worker, which is root's, takes nothing it's told on trust.

use std::io::{BufRead, Write};
use std::path::Path;
use std::time::Duration;

/// A disk to install on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disk {
    pub id: String,
    pub name: String,
    pub size: String,
}

/// What to install, and for whom.
#[derive(Clone, PartialEq, Eq)]
pub struct Plan {
    /// One of [`disks`].
    pub disk: String,
    pub layout: String,
    pub name: String,
    pub user: String,
    pub password: String,
}

/// What the worker tells the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// The disks there are: told first, one by one.
    Disk(Disk),
    /// How far it is, in percent, and what it's at.
    Step(u8, String),
    Done,
    /// It won't, or couldn't, and why. Nothing more is done.
    Failed(String),
}

/// The disks there are. A real worker asks the system for them.
pub fn disks() -> Vec<Disk> {
    let disk = |id: &str, name: &str, size: &str| Disk {
        id: id.into(),
        name: name.into(),
        size: size.into(),
    };
    vec![
        disk("pretend-ssd", "Pretend SSD", "512 GB"),
        disk("pretend-disk", "Pretend hard disk", "2 TB"),
    ]
}

/// A line has no tabs or line ends but its own.
fn clean(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect()
}

impl News {
    pub fn line(&self) -> String {
        match self {
            News::Disk(d) => format!("disk\t{}\t{}\t{}", clean(&d.id), clean(&d.name), clean(&d.size)),
            News::Step(percent, what) => format!("step\t{percent}\t{}", clean(what)),
            News::Done => "done".into(),
            News::Failed(why) => format!("failed\t{}", clean(why)),
        }
    }

    pub fn read(line: &str) -> Option<News> {
        let parts: Vec<_> = line.split('\t').collect();
        Some(match parts[..] {
            ["disk", id, name, size] => News::Disk(Disk {
                id: id.into(),
                name: name.into(),
                size: size.into(),
            }),
            ["step", percent, what] => News::Step(percent.parse().ok().filter(|p| *p <= 100)?, what.into()),
            ["done"] => News::Done,
            ["failed", why] => News::Failed(why.into()),
            _ => return None,
        })
    }
}

impl Plan {
    pub fn line(&self) -> String {
        let parts = [&self.disk, &self.layout, &self.name, &self.user, &self.password];
        parts
            .iter()
            .fold("install".into(), |line, part| line + "\t" + &clean(part))
    }

    /// The plan in `line`, if it's one the worker carries out: anything could have written it.
    pub fn read(line: &str) -> Result<Plan, String> {
        let parts: Vec<_> = line.split('\t').collect();
        let ["install", disk, layout, name, user, password] = parts[..] else {
            return Err("that isn't something to ask for".into());
        };
        let plan = Plan {
            disk: disk.into(),
            layout: layout.into(),
            name: name.into(),
            user: user.into(),
            password: password.into(),
        };
        plan.check()?;
        Ok(plan)
    }

    pub fn check(&self) -> Result<(), String> {
        if !disks().iter().any(|d| d.id == self.disk) {
            return Err("There is no such disk.".into());
        }
        if self.layout.is_empty() || !self.layout.chars().all(|c| c.is_ascii_lowercase()) || self.layout.len() > 8 {
            return Err("There is no such keyboard.".into());
        }
        self.check_you()
    }

    /// The part of it the user types.
    pub fn check_you(&self) -> Result<(), String> {
        if self.name.trim().is_empty() || self.name.chars().count() > 100 {
            return Err("Say what you're called.".into());
        }
        let first = self.user.chars().next().is_some_and(|c| c.is_ascii_lowercase());
        let rest = self.user.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        if !first || !rest || self.user.len() > 32 || self.user == "root" {
            return Err("A user name is small letters and digits, a letter first.".into());
        }
        if self.password.chars().count() < 8 || self.password.chars().any(char::is_control) {
            return Err("A password has eight letters or more.".into());
        }
        Ok(())
    }
}

/// Carries out `plan`, telling how far it is. It installs nothing: it writes what it would have done to
/// `installed.txt` in `target`, which only root may write to when root's worker does it.
pub fn install(plan: &Plan, target: &Path, tell: &mut dyn FnMut(News)) -> Result<(), String> {
    const STEPS: [&str; 6] = [
        "Preparing the disk",
        "Copying files",
        "Copying more files",
        "Setting up the keyboard",
        "Adding you",
        "Making it start",
    ];
    for (i, step) in STEPS.iter().enumerate() {
        for part in 0..5 {
            let percent = (i * 5 + part) * 100 / (STEPS.len() * 5);
            tell(News::Step(percent as u8, (*step).into()));
            std::thread::sleep(Duration::from_millis(120));
        }
    }
    let wrote = format!(
        "Harbor on {}, a {} keyboard, for {} ({})\n",
        plan.disk, plan.layout, plan.name, plan.user
    );
    std::fs::write(target.join("installed.txt"), wrote).map_err(|e| format!("It couldn't be written: {e}"))?;
    tell(News::Step(100, "Finished".into()));
    tell(News::Done);
    Ok(())
}

/// Serves one page: tells it the disks, and does what it asks, one thing at a time, until it's gone.
pub fn serve(from: &mut dyn BufRead, to: &mut dyn Write, target: &Path) -> std::io::Result<()> {
    for disk in disks() {
        writeln!(to, "{}", News::Disk(disk).line())?;
    }
    let mut line = String::new();
    loop {
        line.clear();
        // As much as a plan is, so a page that never ends its line doesn't fill the memory.
        let read = std::io::Read::take(&mut *from, 4096).read_line(&mut line)?;
        if read == 0 {
            return Ok(());
        }
        let done = Plan::read(line.trim_end_matches('\n')).and_then(|plan| {
            // A page that went away doesn't stop it halfway.
            install(&plan, target, &mut |news| _ = writeln!(to, "{}", news.line()))
        });
        if let Err(why) = done {
            writeln!(to, "{}", News::Failed(why).line())?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> Plan {
        Plan {
            disk: "pretend-ssd".into(),
            layout: "de".into(),
            name: "Zoë Mürré".into(),
            user: "zoe".into(),
            password: "hunter2hunter2".into(),
        }
    }

    #[test]
    fn what_is_told_is_what_is_read() {
        assert!(Plan::read(&plan().line()).is_ok_and(|p| p == plan()));
        let all = [
            News::Disk(disks()[0].clone()),
            News::Step(40, "Copying files".into()),
            News::Done,
            News::Failed("no\troom".into()),
        ];
        let read: Vec<_> = all.iter().filter_map(|n| News::read(&n.line())).collect();
        assert_eq!(read[..3], all[..3]);
        assert_eq!(read[3], News::Failed("no room".into()));
    }

    #[test]
    fn the_worker_refuses_what_the_page_would_not_ask() {
        let bad = |change: fn(&mut Plan)| {
            let mut plan = plan();
            change(&mut plan);
            Plan::read(&plan.line()).is_err()
        };
        assert!(bad(|p| p.disk = "/dev/sda".into()));
        assert!(bad(|p| p.user = "root".into()));
        assert!(bad(|p| p.user = "../etc".into()));
        assert!(bad(|p| p.layout = "de; reboot".into()));
        assert!(bad(|p| p.password = "short".into()));
        assert!(Plan::read("reboot").is_err());
        assert!(Plan::read(&(plan().line() + "\tmore")).is_err());
    }

    #[test]
    fn a_page_is_told_the_disks_then_how_far_it_is_and_what_was_refused() {
        let target = std::env::temp_dir().join(format!("ruin-installer-{}", std::process::id()));
        std::fs::create_dir_all(&target).unwrap();
        let asked = format!("reboot\n{}\n", plan().line());
        let mut told = Vec::new();
        serve(&mut asked.as_bytes(), &mut told, &target).unwrap();
        let told: Vec<_> = String::from_utf8(told)
            .unwrap()
            .lines()
            .filter_map(News::read)
            .collect();
        assert!(matches!(told[0], News::Disk(_)) && matches!(told[1], News::Disk(_)));
        assert!(matches!(told[2], News::Failed(_)));
        assert!(matches!(told[3], News::Step(0, _)));
        assert_eq!(told.last(), Some(&News::Done));
        let wrote = std::fs::read_to_string(target.join("installed.txt")).unwrap();
        assert!(wrote.contains("Zoë Mürré (zoe)") && !wrote.contains("hunter2"));
        std::fs::remove_dir_all(target).unwrap();
    }
}
