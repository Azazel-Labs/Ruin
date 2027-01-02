//! What `ruin --help` prints, and the part of it one command needs.

use ruin::dom::diag::suggest;

/// All of it: a usage line for each command, what each does, then the options. A command's own help is picked out of
/// this text by [`command`], so each option is described once: one line or more, the first starting with its name.
pub(crate) const USAGE: &str = "\
ruin: render, check and inspect Ruin pages

usage:
  ruin render <page.html | editor.rs | ...> [-o out.png|out.svg] [--size WxH|Wxauto] [--scale N] [--time S] [--gpu] [--overdraw] [--pseudo] [--paper COLORS]
               [--color-vision KIND] [--system-fonts] [--browser]
  ruin view   <page.html | im.rs | widgets.rs | both.rs | editor.rs | gallery.rs | table.rs | hud.rs | servers.rs | asset-tree.rs | grouped-files.rs | asset-library.rs | asset-tiles.rs | commands.rs> [--size WxH] [--system-fonts] [--on-screen-keyboard]
               [--keyboard-layout NAME] [--one-thread] [--event-driven] [--renderer auto|gpu|software] [--fps] [--gpu-passes] [--perf-overlay] [--no-vsync] [--inspector-in-page]
               [--color-vision KIND]
               [--cast | --cast-network CODE] [--remote | --remote-network] [--port N]
  ruin record <page.html | im.rs | ...> [-o clip.webp | -o frames/] [--size WxH] [--scale N] [--fps N] [--seconds S]
               [--script steps.txt] [--do \"move #play; click\"] [--quality N] [--no-cursor] [--gpu]
               [--encoder auto|ffmpeg|builtin] [--system-fonts] [--on-screen-keyboard] [--keyboard-layout NAME]
  ruin capture <page.html | hud.rs | ... | frame.ruincap> [-o frame.ruincap] [--frames N] [--frame N] [--size WxH]
               [--scale N] [--time S] [--top N] [--draw N] [--pixel X Y] [--png out.png] [--heat out.png] [--gpu-time]
               [--orbit DEG] [--orbit-frames N] [--orbit-cpu] [--orbit-change same|moved|recolored|added]
  ruin capture --from ADDRESS[:PORT] [--code CODE] [--page NAME] [-o frame.ruincap] [the rest as above]
  ruin inspect ADDRESS[:PORT] [--code CODE] [--page NAME] [--size WxH]
  ruin check  <page.html | main.rnx> [--json] [--access] [--deck] [--pseudo] [--words FILE|FOLDER] [--size WxH|Wxauto] [--paper COLORS]
               [--system-fonts] [--browser]
  ruin dump   <page.html> [--json] [--pseudo] [--size WxH|Wxauto] [--paper COLORS] [--system-fonts] [--browser]
  ruin cook   <page.html | folder> [-o DIR]
  ruin fmt    [files or folders] [--check] [--width N]
  ruin lsp
  ruin upgrade [folder] [--from VERSION] [--write]
  ruin messages <page.html | folder> [-o messages.pot] [--json]
  ruin playground [--port N] [--no-open] [--export DIR]
  ruin spec
  ruin --version
  (render, view, record, capture, check and dump also take --platform NAME, --color-scheme light|dark and
  --text-size N, all of those but view --pad KIND, and for a page in .rnx files --prop NAME=VALUE and --in page.html)

render   writes a PNG next to the page by default. Use -o out.svg for a scalable frame with outlined
         text and the page's transparency. A sample built from Rust runs a few frames first.
view     opens the page in a window, drawn on the GPU, and reloads it when its files change, or those of a page written
         in .rnx files, whose main one it's given (ui/main.rnx), which keeps its state as it does; im.rs,
         widgets.rs, both.rs, editor.rs, gallery.rs, table.rs, hud.rs, servers.rs, asset-tree.rs, grouped-files.rs,
         asset-library.rs, asset-tiles.rs and commands.rs run the samples built from Rust
record   plays the page over time, doing what a script says (glide the pointer to an element or a point,
         click, drag, type, press keys, scroll), and writes an animated WebP of it with the pointer drawn, or
         numbered PNGs when -o names a folder. A script is a step a line, or steps separated by `;` in --do:
           wait S | move AT [S] | click [AT [S]] | down | up | drag AT [S]
           type \"text\" [S a character] | key [Ctrl+|Shift+|Alt+|Meta+]Name | scroll DY [S] | leave
           resize W H [S] (the page narrows or widens at the clip's top left; --size is the clip)
         key Ctrl+Shift+W opens the widget inspector docked in the page, and steps aim into it first
         where AT is #id, X Y, or \"text\" an element shows (\"text\":2 for the second one drawn)
capture  runs the page (a sample with its app) for --frames updates (default 30), captures the next frame and
         prints what it cost and why: the update's stage times, its paint path and the named reason for any
         fallback, what was restyled and why, the GPU work estimated, the findings (what to change, costliest
         first), and the costliest draws. -o saves the capture to open later in place of a page. A saved
         recording lists its frames, and --frame N tells the same of the one it lists as frame N. --draw N
         describes draw N (and --png replays the frame up to it, outlined); --pixel X Y lists every draw that
         shaded that device pixel, bottom to top; --heat writes the overdraw heat map; --gpu-time times the
         frame on this machine's GPU against a fixed reference drawn with it, each render pass apart, and
         again without each kind of draw (effects, canvases and backdrops too) and each top finding's draws
         (within noise says so). A sample's
         canvases (an app's own drawing) are left empty. --orbit DEG then stops the app and turns every 3D
         view's camera DEG degrees round its target each frame for --orbit-frames frames (default 120), timing
         the update and the GPU renderer's prepare and draw (and with --orbit-cpu the CPU renderer's).
         --orbit-change keeps the cameras still and instead changes the first view's shapes each frame: records
         them again unchanged, moves or recolors one, or adds one
inspect  shows the pages an app on another device (or in another program here) draws: the app's last captured
         frame to point at, beside the inspector. The app has to listen for it: `ruin view --remote`, or a
         `ruin::remote::Device` of its own. Connects again when the app starts again. `ruin capture --from` prints
         a frame of such a page instead of showing it
check    reports every problem in the markup and styles, and in the code of .rnx files; exits 1 if any is an error.
         --access adds what a screen reader or a finger can't use: controls with no name, faint text, small targets; and what
         flashes more than three times a second in the page's first 5 seconds, which can bring on a seizure.
         --text-size 2 adds what goes wrong with the text twice as big: text that stays small, is cut off or
         covers other text. --deck lays the page out on a Steam Deck's screen (1280x800) and adds text
         under the 9 pixels high Valve asks for there. --pseudo adds what a translation would get wrong: text no
         translator is asked for, and text with no room to be longer
dump     prints the laid-out boxes and text with their positions
cook     parses each page now, for a game to open it without doing so: writes page.html.cooked beside it, or into -o's
         folder, where Document::open and Ruin's plugins find it. Ship it with the page and its style sheets, which
         are parsed as ever when they or Ruin changed since: cook again with each build of the game. Prints what's
         wrong with the pages, and exits 1 if any of it is an error
fmt      lays out .rnx files the one way: how far in each line is, the spaces in it, and where the tags that don't fit on
         one go on. It keeps the lines that code is on, and never changes what a file does. Without a name it's all of
         them in this folder (less what git ignores), and `-` reads one from the input and writes it to the output, as
         an editor does. A statement or a tag below the comment `fmt: skip` stays as it is
lsp      is for an editor to run, and answers it about .rnx files as they're written: what's wrong, what could come
         next, what a name is, where it's from and what else uses it. It speaks the Language Server Protocol over its
         input and output, which most editors do. VS Code has it from the extension in Ruin's plugins/vscode
upgrade  changes a project's files where a newer Ruin has another name for something: its pages, style sheets, the CSS
         and markup in its code, calls of the C API, and the version in Cargo.toml. Without --write it only shows
         what it would change, line by line. It changes nothing but the names, and lists what it can't be sure of,
         with what to do there. The folder is this one unless you name another, and in one that git keeps it
         leaves out what git ignores
messages  lists the text the pages ask a translator for (`t()` and `t_attr()`), with the page's own words
         for it and the lines it's on: a gettext template, which translation tools and Godot read, or --json. Says so
         when two places give one key different words
playground  serves a page on this machine to edit markup in and see Ruin draw it as you type
spec     prints the supported HTML and CSS subset as JSON

--size   viewport in CSS pixels; `auto` height grows the page to fit (default 800xauto)
--scale  device pixels per CSS pixel (default 1)
--time   seconds into the page's animations to draw (default 0)
--gpu    render and record with the GPU renderer instead (the same pixels, to within rounding)
--overdraw  render a heat map of how many times the GPU renderer shades each pixel instead (black none, deep
         red 1 to 2, red 4, orange 8 to 12, yellow 16 to 24, white 32 or more), and print what the frame asks of
         the GPU: render passes, draws, instances and fragments by kind, and the overdraw
--paper  the page on electronic paper, in the panel's colors: bw (black and white), grays (four of them), red,
         yellow, red-yellow (those with black and white) or six (Spectra 6). Other colors become patterns of
         dots, and `@media (update: slow)`, and `(monochrome)` without colors, match
--pseudo  the page in a made-up language, before there are translations: [Ñééŵ ğááméé] for New game, longer as
         translations are. What has no brackets isn't asked for from a translator, and what has lost one is cut off
--words   translation files (.po, .json, .ftl, .csv and others), or a folder of them, whose letters ruin check looks for in the
         page's fonts: one that none has is drawn as an empty box. Can be given more than once
--system-fonts  find font families among the fonts installed here, as a browser does, and draw characters
         the chosen font lacks from the platform's fallback fonts; without it every machine draws the
         page the same way, with the built-in Inter
--browser  (experimental) read a page written for browsers, or an http(s) address, as ruin::components::browser::Browser does:
         with what it links to, its scripts not run, and the page scrolling in the viewport
--platform  draw a page that links to `ruin:native` as another system would, to preview it: ios, android,
         windows, macos, linux or kde; without it the page has this system's look
--color-scheme  light or dark, for `prefers-color-scheme` and `light-dark()`; without it view follows this
         system for a page that links to `ruin:native`, and everything else is light
--text-size  the text size the user set in their system over the usual one, `env(preferred-text-scale)`: 2 for twice
         as big, from 0.25 to 8
--color-vision  the page's colors as someone who is color blind sees them: protanopia (no red cones),
         deuteranopia (no green ones, the most common), tritanopia (no blue ones) or achromatopsia (no color).
         The CPU draws view's window then
--pad    the gamepad played with, for the pictures of its buttons (`<img src=\"pad:south\">`): generic, xbox,
         playstation, switch or steam-deck; without it they're the keyboard's, and view follows the one in use
--on-screen-keyboard  type into text fields on Ruin's own on-screen keyboard, opened by Enter or a click
         on a field, instead of this machine's keyboard
--keyboard-layout  how that keyboard lays out its letters: qwerty, azerty, qwertz, spanish, nordic, danish,
         norwegian, dvorak, colemak, russian, greek, or a grid for a d-pad: abc (A to Z) or dpad (the
         letters that follow one another in English beside one another, for the fewest presses)
--one-thread  run the page and draw it on the window's thread, rather than each on a thread of its own
--event-driven  sleep when idle; wake for input, repaint, live reload and document animations
--renderer  native window backend: auto (the GPU, else the CPU, also when the only GPU is the CPU standing
         in for one), gpu (any GPU adapter, a CPU stand-in included), or software (no GPU initialization)
--fps    view shows frames a second and frame times in the window's title; record takes a number, its
         frames a second (default 30)
--gpu-passes  view prints the GPU's time for a frame twice a second, span by span (targets, passes, backdrops,
         canvases, named as a frame debugger such as RenderDoc shows them), where the GPU has timestamp queries
--perf-overlay  view shows the perf overlay from the start: the last frames' times with the rebuilt ones marked,
         the costliest elements and why the page was last built again, to freeze, step through and save.
         Ctrl+Shift+P shows and hides it either way
--no-vsync  present GPU frames uncapped (--vsync is the default); software follows the platform compositor
--inspector-in-page  Ctrl+Shift+W docks the inspector in the page's window rather than opening a window of its own
--seconds  how long record's clip runs (default: the script, and a moment after)
--script, --do  record's steps, from a file or the command line (both: the file's first)
--quality  record lossy at this quality, 1 to 100; without it every pixel is kept exactly. ffmpeg's lossy
         animated WebP can leave blocks of earlier frames where fine detail changes (blur, glow); for those,
         record to a folder and encode with libwebp itself (scripts/webp-anim.py)
--no-cursor  record without drawing the pointer
--encoder  what writes record's WebP: ffmpeg (its libwebp, a clip a fraction of the size), builtin (Ruin's
         own, no other program needed), or auto, ffmpeg when it's on the path (default)
--remote  view lets `ruin inspect` and `ruin capture --from` on this computer look into the page
--remote-network  view lets other computers do so too, with a code it prints. What's sent isn't encrypted: use it
         on a network you trust
--cast   view shows the page in browsers on this computer as well, as it runs: add the address it prints to OBS as a
         browser source, and `?delay=4` to it to show the page four seconds late
--cast-network  the same for other computers, whose address ends in this code: eight characters or more, that nobody
         guesses. What's sent isn't encrypted
--from   the device to capture a frame from: an address, and its port when that isn't 7878. For upgrade, the Ruin
         that the project is for, such as 0.220 (default: what its Cargo.toml or its engine plugin says)
--write  upgrade writes the changes to the files
--check  fmt changes nothing: it lists the files that it would change, and exits 1 if there are any
--width  how many characters fmt has on a line, where that can be (default 120)
--code   the code the device shows, when it shows one
--page   which of the device's pages, by its name (default: the first)
--prop   gives the component App of a page in .rnx files one of its props, such as --prop name=Ada: a number, true or
         false where it reads as one, and a text otherwise. Give it once for each
--in     the HTML page that a page in .rnx files goes in, for its style sheets and components
--port   the playground's port on 127.0.0.1 (default 8642), or the one view listens at for --remote (default
         7878) or --cast (default 7979); 0 picks a free one
--no-open  don't open the playground in a browser
--export   write the playground as a static site to DIR instead, drawing in the browser with ruin-web
";

const COMMANDS: &[&str] = &[
    "render",
    "view",
    "record",
    "capture",
    "inspect",
    "check",
    "dump",
    "cook",
    "fmt",
    "lsp",
    "upgrade",
    "messages",
    "playground",
    "spec",
];

/// The usage lines of `name`, or nothing for a command there isn't.
fn usage(name: &str) -> String {
    let mut out = String::new();
    let mut ours = false;
    for line in USAGE.lines() {
        if let Some(rest) = line.strip_prefix("  ruin ") {
            ours = rest.split(' ').next() == Some(name);
        } else if !line.starts_with("   ") {
            ours = false;
        }
        if ours {
            out += line;
            out.push('\n');
        }
    }
    out
}

/// The options every command that reads a page takes, which the usage lines leave to a note under them.
const LOOK: &[&str] = &["--platform", "--color-scheme", "--text-size", "--pad", "--prop", "--in"];

/// `ruin <name> --help`: how it's used, what it does and what its options do.
pub(crate) fn command(name: &str) -> Result<String, String> {
    check_command(name)?;
    let usage = usage(name);
    if usage.is_empty() {
        return Ok(USAGE.into());
    }
    let look: &[&str] = if matches!(
        name,
        "playground" | "spec" | "inspect" | "fmt" | "lsp" | "upgrade" | "messages"
    ) {
        &[]
    } else {
        LOOK
    };
    let takes = |option: &str| {
        look.contains(&option)
            || usage
                .split(|c: char| c.is_whitespace() || "[]|".contains(c))
                .any(|word| word == option)
    };
    let mut out = format!("usage:\n{usage}\n");
    // Each command and option is described from a line that starts with its name, down to the next such line.
    let mut ours = false;
    for line in USAGE.lines().skip_while(|l| !l.starts_with("render ")) {
        if !line.starts_with(' ') {
            ours = line.split("  ").next().is_some_and(|names| {
                names
                    .split([' ', ','])
                    .any(|n| n == name || (n.starts_with("--") && takes(n)))
            });
        }
        if ours {
            out += line;
            out.push('\n');
        }
    }
    Ok(out)
}

/// The message for a `problem` with how `command` was used: the problem, then that command's usage alone.
pub(crate) fn mistake(command: &str, problem: &str) -> String {
    let usage = usage(command);
    if usage.is_empty() {
        return format!("{problem}\n`ruin --help` lists the commands and their options");
    }
    format!("{problem}\n\nusage:\n{usage}\n`ruin {command} --help` says what each option does")
}

/// Whether there's a command `name`.
pub(crate) fn check_command(name: &str) -> Result<(), String> {
    if COMMANDS.contains(&name) || matches!(name, "help" | "--help" | "-h" | "version" | "--version" | "-V") {
        return Ok(());
    }
    Err(unknown_command(name))
}

pub(crate) fn unknown_command(name: &str) -> String {
    let fix = match suggest(name, COMMANDS.iter().copied()) {
        Some(command) => format!("did you mean `ruin {command}`?"),
        None if name.ends_with(".html") || name.ends_with(".rnx") => format!("`ruin view {name}` opens a page"),
        None => format!("the commands are {}", COMMANDS.join(", ")),
    };
    format!("unknown command `{name}`: {fix}\n`ruin --help` says what each command does")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_args;

    fn parse(line: &str) -> Result<crate::Args, String> {
        parse_args(line.split_whitespace().map(str::to_owned))
    }

    /// Windows gives the main thread 1 MB of stack, and `ruin view` opens the window and the GPU's driver from there: in an
    /// unoptimized build what the command holds till then leaves them most of it. More than this and the test ends with
    /// an overflowed stack.
    #[test]
    fn the_command_leaves_the_stack_to_the_window() {
        let ran = std::thread::Builder::new()
            .name("a quarter of a main thread".into())
            .stack_size(256 << 10)
            .spawn(|| {
                assert!(crate::run(parse("--version").unwrap()).is_ok());
                // It has all of its stack from the start, and stops for want of a page.
                assert!(crate::run(parse("view").unwrap()).is_err());
            });
        ran.unwrap().join().unwrap();
    }

    /// `ruin <command> --help` is asked for, not a mistake, and describes that command and its options alone.
    #[test]
    fn each_command_has_its_own_help() {
        for &name in COMMANDS {
            let Ok(args) = parse(&format!("{name} --help")) else {
                panic!("{name} --help is refused")
            };
            assert_eq!(args.command, "help");
            assert_eq!(args.page.as_deref(), Some(std::path::Path::new(name)));
            let help = command(name).unwrap();
            assert!(
                help.lines().any(|l| l.starts_with(&format!("{name} "))),
                "{name}: {help}"
            );
            assert!(help.lines().count() < USAGE.lines().count() / 2, "{name}: {help}");
        }
        let check = command("check").unwrap();
        for option in ["--size", "--system-fonts", "--browser", "--platform"] {
            assert!(check.lines().any(|l| l.starts_with(option)), "{option}: {check}");
        }
        assert!(!check.contains("--port") && !check.contains("--orbit"), "{check}");
    }

    /// A mistake says what's wrong first, then that command's usage alone.
    #[test]
    fn a_mistake_is_short() {
        for (line, says) in [
            ("check --sizes 3", "unknown option `--sizes`"),
            ("check a.html b.html", "unexpected argument `b.html`"),
            ("chek a.html", "unknown command `chek`: did you mean `ruin check`?"),
            (
                "menu.html",
                "unknown command `menu.html`: `ruin view menu.html` opens a page",
            ),
        ] {
            let Err(e) = parse(line) else { panic!("{line} is taken") };
            assert!(e.starts_with(says), "{line}: {e}");
            assert!(e.lines().count() < 10, "{line}: {e}");
        }
        assert!(mistake("check", "x").contains("ruin check  <page.html | main.rnx>"));
    }
}
