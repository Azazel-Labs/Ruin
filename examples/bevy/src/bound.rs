//! Pages whose values and handlers are a component of the game's.

use std::marker::PhantomData;

use bevy::ecs::component::Mutable;
use bevy::ecs::entity::EntityHashMap;
use bevy::prelude::*;
use ruin::bind::{Game, PageOf};

use crate::page::RuinPage;
use crate::{RuinSystems, event, page};

/// Makes a component of yours what the page beside it shows and calls, by name.
///
/// ```no_run
/// # use bevy::prelude::*;
/// # use bevy_ruin::{RuinPage, RuinPageOf, RuinPlugin};
/// use bevy_ruin::bind::{Bind, calls};
///
/// #[derive(Component, Bind)]
/// struct Shop {
///     gold: i32, // {{gold}}
/// }
///
/// #[calls]
/// impl Shop {
///     fn buy(&mut self, price: i32) { // data-on-activated="buy(5)"
///         self.gold -= price;
///     }
/// }
///
/// fn main() {
///     App::new()
///         .add_plugins((DefaultPlugins, RuinPlugin::default(), RuinPageOf::<Shop>::new()))
///         .add_systems(Startup, |mut commands: Commands, assets: Res<AssetServer>| {
///             commands.spawn(Camera3d::default());
///             commands.spawn((RuinPage::load(assets.load("shop.html")), Shop { gold: 25 }));
///         })
///         .run();
/// }
/// ```
///
/// There's nothing else to do: change the component from any system, and the page follows in the same frame. What the
/// player types and presses is in it before `Update`, and it counts as changed then. What the page names that the component
/// doesn't have is an error in the log, with its line. See [`PageOf`] for what a name can be.
pub struct RuinPageOf<T>(PhantomData<fn() -> T>);

impl<T> RuinPageOf<T> {
    pub const fn new() -> RuinPageOf<T> {
        RuinPageOf(PhantomData)
    }
}

impl<T> Default for RuinPageOf<T> {
    fn default() -> RuinPageOf<T> {
        RuinPageOf::new()
    }
}

impl<T: Component<Mutability = Mutable> + Game> Plugin for RuinPageOf<T> {
    fn build(&self, app: &mut App) {
        app.insert_non_send(Pages::<T>(EntityHashMap::default()))
            .add_systems(
                PreUpdate,
                take_events::<T>.after(event::send_events).in_set(RuinSystems::Input),
            )
            .add_systems(
                PostUpdate,
                // What the game's own code raised in `Update` first.
                (take_events::<T>, show::<T>)
                    .chain()
                    .after(event::send_events)
                    .before(page::update_pages)
                    .in_set(RuinSystems::Update),
            );
    }
}

/// Each page that shows a `T`, and which of the documents made so far it was bound as. It stays on its thread.
struct Pages<T: Game>(EntityHashMap<(u64, PageOf<T>)>);

fn take_events<T: Component<Mutability = Mutable> + Game>(
    mut pages: Query<(Entity, &mut RuinPage, &mut T)>,
    mut bound: NonSendMut<Pages<T>>,
) {
    for (entity, mut page, mut game) in &mut pages {
        let (Some(live), Some((of, bound))) = (page.live_mut(), bound.0.get_mut(&entity)) else {
            continue;
        };
        if *of == live.drawn.generation && bound.take_events(&live.doc, game.bypass_change_detection()) {
            game.set_changed();
        }
    }
}

fn show<T: Component<Mutability = Mutable> + Game>(
    mut pages: Query<(Entity, &mut RuinPage, Ref<T>)>,
    mut bound: NonSendMut<Pages<T>>,
) {
    bound.0.retain(|entity, _| pages.contains(*entity));
    for (entity, mut page, game) in &mut pages {
        let Some(live) = page.live_mut() else { continue };
        let old = bound.0.get(&entity).is_some_and(|(of, _)| *of == live.drawn.generation);
        if !old {
            let new = PageOf::new(&mut live.doc, &*game);
            bound.0.insert(entity, (live.drawn.generation, new));
        } else if !game.is_changed() {
            continue;
        }
        let Some((_, bound)) = bound.0.get_mut(&entity) else {
            continue;
        };
        bound.flush(&mut live.doc, &*game);
        for problem in bound.take_problems() {
            error!("{problem}");
        }
    }
}
