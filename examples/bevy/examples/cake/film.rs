//! Films the game for the README: `RUIN_FILM=folder` presses the arrow keys itself, and saves each frame the window
//! would show as a numbered PNG, the page and all. The window stays hidden and takes no focus. Time goes by 1/30 s a
//! frame however long a frame takes, so a busy computer films the same.
//!
//! `RUIN_FILM_SECONDS` is its length (15 unless said), `RUIN_FILM_AFTER` how long to wait first for the shaders to
//! compile (60), and `RUIN_FILM_SEED` which cakes there are.

use std::path::PathBuf;
use std::time::Duration;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::time::{Real, TimeUpdateStrategy};
use bevy::window::WindowResolution;

use crate::{BOARD_SIZE_I, BOARD_SIZE_J, Game, GameState, Playing};

const FPS: f32 = 30.0;

#[derive(Resource)]
struct Film {
    folder: PathBuf,
    frames: u32,
    after: f32,
    asked: u32,
    saved: u32,
}

fn var(name: &str) -> Option<f32> {
    std::env::var(name).ok()?.parse().ok()
}

pub fn window() -> Window {
    let shown = std::env::var_os("RUIN_FILM").is_none();
    Window {
        title: "Alien Cake Addict".into(),
        resolution: match shown {
            true => WindowResolution::default(),
            false => WindowResolution::new(1280, 720).with_scale_factor_override(1.0),
        },
        visible: shown,
        focused: shown,
        skip_taskbar: !shown,
        ..default()
    }
}

pub fn seed() -> Option<u64> {
    std::env::var_os("RUIN_FILM")?;
    Some(var("RUIN_FILM_SEED").unwrap_or(1.0) as u64)
}

pub fn plugin(app: &mut App) {
    let Some(folder) = std::env::var_os("RUIN_FILM") else {
        return;
    };
    std::fs::create_dir_all(&folder).expect("the film's folder");
    app.insert_resource(Film {
        folder: folder.into(),
        frames: (var("RUIN_FILM_SECONDS").unwrap_or(15.0) * FPS) as u32,
        after: var("RUIN_FILM_AFTER").unwrap_or(60.0),
        asked: 0,
        saved: 0,
    })
    .add_systems(Startup, |mut time: ResMut<Time<Virtual>>| time.pause())
    .add_systems(Update, play.before(Playing).run_if(in_state(GameState::Playing)))
    .add_systems(Last, shoot);
}

/// Goes for the cake, a side at a time, as a player would, and back to the middle to wait for the next.
fn play(game: Res<Game>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    keys.release_all();
    let player = &game.player;
    let (i, j) = match game.bonus.entity {
        Some(_) => (game.bonus.i, game.bonus.j),
        None => (BOARD_SIZE_I / 2, BOARD_SIZE_J / 2),
    };
    if player.j != j {
        keys.press(if player.j < j {
            KeyCode::ArrowRight
        } else {
            KeyCode::ArrowLeft
        });
    } else if player.i != i {
        keys.press(if player.i < i {
            KeyCode::ArrowUp
        } else {
            KeyCode::ArrowDown
        });
    }
}

fn shoot(
    mut commands: Commands,
    mut film: ResMut<Film>,
    real: Res<Time<Real>>,
    mut time: ResMut<Time<Virtual>>,
    mut step: ResMut<TimeUpdateStrategy>,
) {
    if time.is_paused() {
        if real.elapsed_secs() > film.after {
            *step = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / FPS));
            time.unpause();
        }
        return;
    }
    if film.asked == film.frames {
        return;
    }
    let path = film.folder.join(format!("{:04}.png", film.asked));
    film.asked += 1;
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(path))
        .observe(
            |_: On<ScreenshotCaptured>, mut film: ResMut<Film>, mut exit: MessageWriter<AppExit>| {
                film.saved += 1;
                if film.saved == film.frames {
                    exit.write(AppExit::Success);
                }
            },
        );
}
