//! The page over the game: what it shows, and its one button.

use bevy::prelude::*;
use bevy_ruin::{PageInput, RuinEvent, RuinPage, RuinReady};

use crate::{BOARD_SIZE_I, BonusSpawnTimer, Cake, Game, GameState, Playing};

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands, assets: Res<AssetServer>| {
        // The keyboard is the game's.
        let page = RuinPage::load(assets.load("cake.html")).with_input(PageInput::POINTER);
        commands.spawn(page).observe(ready);
    })
    .add_systems(
        Update,
        (scores, scanner, tag, keys)
            .after(Playing)
            .run_if(in_state(GameState::Playing)),
    )
    .add_systems(OnEnter(GameState::GameOver), game_over)
    .add_systems(OnEnter(GameState::Playing), new_game)
    .add_systems(Update, again.run_if(in_state(GameState::GameOver)));
}

fn ready(_: On<RuinReady>, state: Res<State<GameState>>, mut next: ResMut<NextState<GameState>>) {
    if *state.get() == GameState::Loading {
        next.set(GameState::Playing);
    }
}

/// The score, its gauge, the cakes, and a number that pops up where each one was.
fn scores(
    mut page: Single<&mut RuinPage>,
    game: Res<Game>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut cakes: MessageReader<Cake>,
    mut streak: Local<u32>,
    mut pops: Local<usize>,
) {
    for cake in cakes.read() {
        let (at, text, kind, bump) = match *cake {
            Cake::Eaten(at) => (at, "+2", "yum", "up"),
            Cake::Stale(at) => (at, "Stale! \u{2212}3", "stale", "down"),
        };
        *streak = if bump == "up" { *streak + 1 } else { 0 };
        page.set_text("score", &game.score.to_string());
        // Taking the class off and putting the other pop's on starts each animation anew.
        page.set_attr("score", "class", Some(&format!("big {bump}")));
        page.set_text("eaten", &game.cake_eaten.to_string());
        page.set_text("streak", &streak.to_string());
        page.set_class("score-card", "low", game.score < 0);
        page.set_attr("rush", "style", Some(&format!("width: {}%", rush(game.score))));
        page.set_text("mood", mood(game.score));

        let (pop, last) = (format!("pop-{}", *pops % 2), format!("pop-{}", (*pops + 1) % 2));
        *pops += 1;
        page.set_attr(&last, "class", Some("pop"));
        let (camera, eye) = *camera;
        if let Ok(on_screen) = camera.world_to_viewport(eye, at + Vec3::Y) {
            page.set_text(&pop, text);
            page.set_attr(&pop, "style", Some(&place(on_screen)));
            page.set_attr(&pop, "class", Some(&format!("pop {kind}")));
        }
    }
}

/// The gauge: empty at a crash, a third full at none, full at 10.
fn rush(score: i32) -> i32 {
    ((score + 5) * 100 / 15).clamp(0, 100)
}

fn mood(score: i32) -> &'static str {
    match score {
        ..=-1 => "Shaky",
        0..=1 => "Peckish",
        2..=5 => "Buzzing",
        _ => "Unstoppable",
    }
}

fn place(at: Vec2) -> String {
    format!("transform: translate({:.1}px, {:.1}px)", at.x, at.y)
}

/// The board from above, a dot to a cell, turned as the camera sees it.
fn scanner(mut page: Single<&mut RuinPage>, game: Res<Game>) {
    const CELL: f32 = 13.5;
    let dot = |i: usize, j: usize| place(Vec2::new(j as f32, (BOARD_SIZE_I - 1 - i) as f32) * CELL);
    page.set_attr("map-alien", "style", Some(&dot(game.player.i, game.player.j)));
    page.set_class("map-cake", "on", game.bonus.entity.is_some());
    page.set_attr("map-cake", "style", Some(&dot(game.bonus.i, game.bonus.j)));
}

/// How long the cake is good for, over the cake itself.
fn tag(
    mut page: Single<&mut RuinPage>,
    game: Res<Game>,
    timer: Res<BonusSpawnTimer>,
    camera: Single<(&Camera, &GlobalTransform)>,
) {
    let (camera, eye) = *camera;
    let at = game.bonus.entity.is_some().then(|| game.bonus_at() + Vec3::Y * 1.2);
    let on_screen = at.and_then(|at| camera.world_to_viewport(eye, at).ok());
    page.set_class("tag", "on", on_screen.is_some());
    let Some(on_screen) = on_screen else { return };
    page.set_attr("tag", "style", Some(&place(on_screen)));
    page.set_class("tag", "stale", timer.0.remaining_secs() < 1.5);
    page.set_text("left", &format!("{:.1}", timer.0.remaining_secs()));
    let fresh = timer.0.fraction_remaining() * 100.0;
    page.set_attr("fresh", "style", Some(&format!("width: {fresh:.1}%")));
}

fn keys(mut page: Single<&mut RuinPage>, keys: Res<ButtonInput<KeyCode>>) {
    for (id, key) in [
        ("key-up", KeyCode::ArrowUp),
        ("key-down", KeyCode::ArrowDown),
        ("key-left", KeyCode::ArrowLeft),
        ("key-right", KeyCode::ArrowRight),
    ] {
        page.set_class(id, "on", keys.pressed(key));
    }
}

fn game_over(mut page: Single<&mut RuinPage>, game: Res<Game>) {
    page.set_text("score", &game.score.to_string());
    page.set_text("total", &game.cake_eaten.to_string());
    page.set_class("tag", "on", false);
    page.set_class("over", "on", true);
}

fn new_game(mut page: Single<&mut RuinPage>) {
    page.set_class("over", "on", false);
    page.set_text("score", "0");
    page.set_text("eaten", "0");
    page.set_text("streak", "0");
    page.set_text("mood", mood(0));
    page.set_class("score-card", "low", false);
    page.set_attr("rush", "style", None);
}

fn again(mut events: MessageReader<RuinEvent>, mut next: ResMut<NextState<GameState>>) {
    if events.read().any(|e| e.activated() == Some("again")) {
        next.set(GameState::Playing);
    }
}
