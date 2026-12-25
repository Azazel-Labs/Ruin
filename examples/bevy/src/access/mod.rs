//! Pages for screen readers, through Bevy's own support for them: an entity with an [`AccessibilityNode`] for each thing on
//! the page, under the page's own entity. Bevy hands those to the platform's reader, with the game's others, and says
//! what the reader asks for in [`ActionRequest`]s.
//!
//! Nothing is made until a reader asks for the window's nodes. Bevy gives readers its primary window alone, so a page in
//! another isn't read.

mod node;
mod text;

use accesskit as ak;
use bevy::a11y::{AccessibilityNode, AccessibilityRequested, ActionRequest};
use bevy::ecs::entity::EntityHashMap;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use ruin::{AccessAction, AccessRevision, AccessText, AccessTree, NodeId, User};

use crate::page::{Place, RuinPage};

/// On each of a page's entities for screen readers: which node of which page it is.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuinAccessNode {
    pub page: Entity,
    pub node: NodeId,
}

/// A page's entities.
pub(crate) struct Read {
    tree: AccessTree,
    revision: AccessRevision,
    place: Place,
    entities: HashMap<NodeId, Entity>,
    /// Those of its text fields' text.
    runs: HashMap<NodeId, Vec<Entity>>,
}

impl Read {
    fn root(&self) -> Entity {
        self.entities[&self.tree.root().node]
    }
}

/// Brings the entities up to date with the pages, after their update.
pub(crate) fn sync_access(
    mut pages: Query<(Entity, &mut RuinPage)>,
    mut read: Local<EntityHashMap<Read>>,
    requested: Option<Res<AccessibilityRequested>>,
    primary: Query<Entity, With<PrimaryWindow>>,
    mut focus: Option<ResMut<InputFocus>>,
    mut commands: Commands,
) {
    if !requested.is_some_and(|r| r.get()) {
        return;
    }
    let primary = primary.iter().next();
    let mut gone = std::mem::take(&mut *read);
    for (page, mut ruin) in &mut pages {
        let Some(live) = ruin.live_mut() else { continue };
        let Some(place) = live.place.filter(|p| p.window.is_some() && p.window == primary) else {
            continue;
        };
        let revision = live.doc.access_revision();
        let before = gone.remove(&page);
        let before = match before {
            Some(b) if b.revision == revision && b.place == place => {
                read.insert(page, b);
                continue;
            }
            // Another document's nodes have the same ids, and are none of the same things.
            Some(b) if !b.revision.same_document(revision) => {
                commands.entity(b.root()).try_despawn();
                None
            }
            b => b,
        };
        let tree = live.doc.access_tree(User::FIRST);
        let now = follow(page, before, tree, revision, place, &mut commands);
        if let Some(focus) = &mut focus {
            follow_focus(&now, focus);
        }
        read.insert(page, now);
    }
    // Pages that aren't shown any more. One that's despawned took its entities with it.
    for old in gone.values() {
        commands.entity(old.root()).try_despawn();
    }
}

/// Writes what differs from `before` into `page`'s entities.
fn follow(
    page: Entity,
    before: Option<Read>,
    tree: AccessTree,
    revision: AccessRevision,
    place: Place,
    commands: &mut Commands,
) -> Read {
    let (was, mut entities, mut runs) = match before {
        Some(b) => (Some((b.tree, b.place)), b.entities, b.runs),
        None => (None, HashMap::default(), HashMap::default()),
    };
    let (changed, removed) = match &was {
        Some((was, _)) => {
            let changes = tree.changes(was);
            (changes.changed, changes.removed)
        }
        None => (tree.iter().map(|n| n.node).collect(), Vec::new()),
    };
    for n in tree.iter() {
        entities
            .entry(n.node)
            .or_insert_with(|| commands.spawn(RuinAccessNode { page, node: n.node }).id());
    }
    let root = tree.root().node;
    if was.is_none() {
        commands.entity(page).add_child(entities[&root]);
    }
    let zoom = f64::from(place.scale);
    let at = place.rect.min.as_dvec2();
    let transform = ak::Affine::new([zoom, 0.0, 0.0, zoom, at.x, at.y]);
    let moved = was.as_ref().is_some_and(|(_, at)| *at != place);
    for n in changed
        .iter()
        .chain((moved && !changed.contains(&root)).then_some(&root))
        .filter_map(|&n| tree.get(n))
    {
        let id = |n| entities.get(&n).map(|e| ak::NodeId(e.to_bits()));
        let mut k = node::node(&tree, n, transform, id);
        if let Some(text) = &n.text {
            let own = runs.entry(n.node).or_default();
            let field = (page, n.node, entities[&n.node]);
            follow_text(field, text, &mut k, own, commands);
        }
        let mut entity = commands.entity(entities[&n.node]);
        entity.insert(AccessibilityNode(k));
        let had = was.as_ref().and_then(|(was, _)| was.get(n.node)).map(|n| &n.children);
        if had.map_or(!n.children.is_empty(), |had| *had != n.children) {
            let children: Vec<Entity> = n.children.iter().map(|c| entities[c]).collect();
            entity.replace_children(&children);
        }
    }
    // After those that stay have moved out of them.
    for node in removed {
        // A field's runs go with it, as they're in it.
        runs.remove(&node);
        if let Some(entity) = entities.remove(&node) {
            commands.entity(entity).try_despawn();
        }
    }
    Read {
        tree,
        revision,
        place,
        entities,
        runs,
    }
}

/// Makes `runs`, the entities of `field`'s text, what `text` is now, in `k`, the field's own node, too.
fn follow_text(
    (page, field, entity): (Entity, NodeId, Entity),
    text: &AccessText,
    k: &mut ak::Node,
    runs: &mut Vec<Entity>,
    commands: &mut Commands,
) {
    let now = text::runs(page, field, text);
    for old in runs.drain(now.len().min(runs.len())..) {
        commands.entity(old).try_despawn();
    }
    while runs.len() < now.len() {
        runs.push(commands.spawn(ChildOf(entity)).id());
    }
    let ids: Vec<_> = runs.iter().map(|e| ak::NodeId(e.to_bits())).collect();
    for (i, &run) in runs.iter().enumerate() {
        let node = AccessibilityNode(text::node(text, &now, i, &ids));
        commands.entity(run).insert((now[i], node));
    }
    if let Some(to) = text::selection(text, &now, &ids) {
        k.set_text_selection(to);
    }
}

/// Bevy's focus is the reader's: it follows the page's, which has the keys, and lets go when the page has.
fn follow_focus(read: &Read, focus: &mut ResMut<InputFocus>) {
    let ours = focus.get().filter(|f| read.entities.values().any(|e| e == f));
    match read.tree.focus().and_then(|n| read.entities.get(&n)) {
        Some(&entity) if ours != Some(entity) => focus.set(entity, FocusCause::Navigated),
        None if ours.is_some() => focus.clear(),
        _ => {}
    }
}

/// Does what the reader asked for, as the user's own input.
pub(crate) fn act(
    mut requests: MessageReader<ActionRequest>,
    nodes: Query<&RuinAccessNode>,
    runs: Query<&text::Run>,
    mut pages: Query<&mut RuinPage>,
) {
    for request in requests.read() {
        let Some(&RuinAccessNode { page, node }) =
            Entity::try_from_bits(request.target_node.0).and_then(|e| nodes.get(e).ok())
        else {
            continue;
        };
        let number;
        let action = match (request.action, &request.data) {
            (ak::Action::Focus, _) => AccessAction::Focus,
            (ak::Action::Click, _) => AccessAction::Click,
            (ak::Action::SetValue, Some(ak::ActionData::Value(v))) => AccessAction::SetValue(v),
            (ak::Action::SetValue, Some(ak::ActionData::NumericValue(v))) => {
                number = v.to_string();
                AccessAction::SetValue(&number)
            }
            (ak::Action::Increment, _) => AccessAction::Increment,
            (ak::Action::Decrement, _) => AccessAction::Decrement,
            (ak::Action::ScrollIntoView, _) => AccessAction::ScrollIntoView,
            (ak::Action::Expand, _) => AccessAction::Expand,
            (ak::Action::Collapse, _) => AccessAction::Collapse,
            (ak::Action::SetTextSelection, Some(ak::ActionData::SetTextSelection(to))) => {
                match text::place(page, node, to, &runs) {
                    Some(to) => AccessAction::Select(to),
                    None => continue,
                }
            }
            _ => continue,
        };
        if let Ok(mut page) = pages.get_mut(page)
            && let Some(doc) = page.doc_mut()
        {
            doc.access_action(User::FIRST, node, action);
        }
    }
}

#[cfg(test)]
mod tests;
