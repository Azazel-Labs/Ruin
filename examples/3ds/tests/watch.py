"""Plays out/satchel.3dsx in the emulator Azahar and compares what it shows with Ruin's own pictures, for ../play.sh:

    python tests/watch.py tests/steps.txt out

`out` has the recording of the steps (steps.ctm) and the pictures (should/0.png, before the first step, and one after
each). The film stays there as film.mkv, and the pictures from it in shown/."""

import os
import pathlib
import signal
import subprocess
import sys
import time

from PIL import Image, ImageChops, ImageStat

import recording

# The console's screens show a picture this many times a second.
RATE = 268111856 / 4481136
# How far a color may be from Ruin's own, of 255: at most, and on average. The console mixes the top screen's
# two pages with rounding of its own.
MOST, MEAN = 12, 1.0

SETTINGS = {
    "Data%20Storage": {},
    "Layout": {"render_3d": 1, "factor_3d": 100} if os.environ.get("DEPTH") else {},
    "Miscellaneous": {"check_for_update_on_start": "false"},
    "Renderer": {"graphics_api": 1, "use_vsync": "false", "frame_limit": 0},
    "System": {"is_new_3ds": "false"},
    "UI": {"firstStart": "false", "confirmClose": "false"},
    # Every color as it was, and written as it goes: how the film grows says when the program has ended. With no sound to
    # put between them, the pictures would wait for ten seconds, and the last ones would never be written.
    "VideoDumping": {"output_format": "matroska",
                     "format_options": '"cluster_time_limit:200,flush_packets:1,max_interleave_delta:1"',
                     "video_encoder": "ffv1", "video_encoder_options": '"pixel_format:bgr0"',
                     "audio_encoder": "pcm_s16le"},
}


def play(out):
    """Films the program from its start to its end."""
    # In a folder of its own, so that it leaves alone what somebody has set in theirs.
    home = out / "azahar"
    (home / "config" / "azahar-emu").mkdir(parents=True, exist_ok=True)
    lines = []
    for section, settings in SETTINGS.items():
        lines.append(f"[{section}]")
        for name, value in settings.items():
            lines += [f"{name}={value}", f"{name}\\default=false"]
    (home / "config" / "azahar-emu" / "qt-config.ini").write_text("\n".join(lines) + "\n")
    film = out / "film.mkv"
    film.unlink(missing_ok=True)
    env = os.environ | {"XDG_CONFIG_HOME": str(home / "config"), "XDG_DATA_HOME": str(home / "data"),
                        "XDG_CACHE_HOME": str(home / "cache"), "APPIMAGE_EXTRACT_AND_RUN": "1"}
    command = ["xvfb-run", "-a", "-s", "-screen 0 1280x1024x24", os.environ.get("AZAHAR", "azahar"),
               "--movie-play", out / "steps.ctm", "--dump-video", film, out / "satchel.3dsx"]
    with open(out / "azahar.txt", "w") as log:
        emulator = subprocess.Popen(command, env=env, stdout=log, stderr=log, start_new_session=True)
    # The emulator stays open when the program has ended, so its film says when that was.
    size, still, start = 0, 0, time.monotonic()
    while still < 8 and time.monotonic() - start < 240 and emulator.poll() is None:
        time.sleep(1)
        now = film.stat().st_size if film.exists() else 0
        still = still + 1 if now == size and now else 0
        size = now
    print(f"Played in {time.monotonic() - start:.0f} seconds")
    if emulator.poll() is None:
        os.killpg(emulator.pid, signal.SIGTERM)
        emulator.wait(20)
    return film


def film_strip(steps, film, to):
    """The film at 30 pictures a second from a second before the first step, and where a finger is, for webp-anim.py."""
    to.mkdir(parents=True, exist_ok=True)
    begin = float(steps[0][0]) - 1
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", film, "-vf", f"select=gte(n\\,{round(begin * RATE)}),setpts=N/60/TB,fps=30",
                    to / "%04d.png"], check=True)
    fingers = []
    for words in steps:
        if words[1] == "touch":
            first = round((float(words[0]) - begin) * RATE / 2)
            # Longer than it's down, to be seen.
            fingers += [f"{i} {int(words[2]) + 40} {int(words[3]) + 240}\n" for i in range(first, first + 10)]
    (to / "fingers.txt").write_text("".join(fingers))


def main(steps, out):
    out = pathlib.Path(out).resolve()
    film = play(out)
    shown = out / "shown"
    shown.mkdir(exist_ok=True)
    # Just before the next step, when everything is at rest.
    steps = recording.read(steps)
    if os.environ.get("FILM"):
        film_strip(steps, film, pathlib.Path(os.environ["FILM"]))
    times = [float(words[0]) for words in steps]
    times.append(times[-1] + 1)
    wrong = 0
    for i, at in enumerate(times):
        frame = round((at - 0.1) * RATE)
        picture = shown / f"{i}.png"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", film, "-vf", f"select=eq(n\\,{frame})", "-frames:v", "1",
                        picture], check=True)
        if not picture.exists():
            sys.exit(f"The film ended before step {i}")
        seen, should = Image.open(picture).convert("RGB"), Image.open(out / "should" / f"{i}.png")
        if seen.size != should.size:
            sys.exit(f"The film is {seen.size[0]} by {seen.size[1]}, not {should.size[0]} by {should.size[1]}")
        apart = ImageStat.Stat(ImageChops.difference(seen, should))
        most, mean = max(high for _, high in apart.extrema), max(apart.mean)
        good = most <= MOST and mean <= MEAN
        wrong += not good
        print(f"{'✓' if good else '✗'} step {i}, {at - 0.1:.2f} s: colors {most} of 255 apart at most, {mean:.2f} on average")
    if wrong:
        sys.exit(f"{wrong} of {len(times)} pictures aren't what Ruin draws: see {shown} and {out / 'should'}")


if __name__ == "__main__":
    main(*sys.argv[1:])
