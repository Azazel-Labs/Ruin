//! Drag and drop: one model for what's dragged on the page and what the system drags in from outside it (files
//! from a file manager, text or a link from another app).
//!
//! A drag carries [`DragData`]: items, each a file, text, a URL or a kind of the page's own, told apart as far as
//! the host knows them. While it's over the page, [`Document::drag`] says what it is, where it came from, where
//! the pointer is and what it would land on, so a page can show what dropping would do before anything is dropped.
//!
//! An element with a `dropzone` attribute is a drop target. Its value lists what it takes, as `<input accept>`
//! does: `files`, `text`, `url`, MIME types (`image/png`, `image/*`), file extensions (`.fbx`) and the page's own
//! kinds (`asset`), separated by commas or spaces; empty, it takes anything. It takes a drag when every item
//! matches something on its list. A drag lands on the innermost target under the pointer that takes it.
//!
//! An element with `draggable="true"` is dragged by a mouse or a pen: pressed, and moved a few pixels, it follows
//! the pointer (moved with [`Document::set_offset`], so nothing is laid out again) until it's let go, or Escape
//! takes it back. It carries one item of its `drag-type` (`element` when it has none) with its `drag-value`, or
//! its id; a host replaces that with [`Document::set_drag_data`] as the drag starts (a selection of several, say).
//! `drag-image="none"` keeps it in place. A target with `drop-action="move"` takes such an element in itself when
//! it's dropped there, placed among the target's draggable children where it was let go: a board of cards or a
//! list to reorder, with no code.
//!
//! CSS sees it all: `:-ruin-drag` is the element being dragged, `:-ruin-drop` every target that takes the drag going on,
//! and `:-ruin-drop(active)` the one it would land on now. The event log has [`EventKind::DragStart`] and
//! [`EventKind::DragEnd`] on what's dragged, [`EventKind::DragEnter`] and [`EventKind::DragLeave`] on targets, and
//! [`EventKind::Drop`] on the one it lands on; [`Document::dropped`] has what was dropped until the next update.
//!
//! A host hands the system's drags in as [`Input::DragEnter`], [`Input::DragOver`], [`Input::DragLeave`] and
//! [`Input::Drop`], and the [`Response`] says whether the page takes it, for the host to show the system's
//! cursor for a drop or for none.

use crate::dom::{Diagnostic, ElementState, NodeId, USERS};
use crate::{Change, SetError};

use crate::document::events::{Event, EventKind};
use crate::document::focus::{KeyOutcome, User};
use crate::document::input::{Input, Response};
use crate::document::{Document, Translate};

/// What a dragged item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DragKind {
    /// A file: its name and path, as far as the host knows them.
    File,
    /// Text.
    Text,
    /// A link.
    Url,
    /// Something of the page's own, of the kind its [`DragItem::mime`] names.
    Other,
}

impl DragKind {
    /// Its name: `file`, `text`, `url` or `other`.
    pub fn name(self) -> &'static str {
        match self {
            DragKind::File => "file",
            DragKind::Text => "text",
            DragKind::Url => "url",
            DragKind::Other => "other",
        }
    }
}

/// One thing a drag carries.
#[derive(Clone, Debug, PartialEq)]
pub struct DragItem {
    pub kind: DragKind,
    /// Its MIME type (`image/png`, `text/plain`), or for something of the page's own, its kind (an element's
    /// `drag-type`). Empty when the host doesn't know it.
    pub mime: String,
    /// A file's name. A browser tells it only at the drop: while a drag from outside hovers, it's empty.
    pub name: String,
    /// A file's path, where the host has one (a native window); empty in a browser.
    pub path: String,
    /// The text, the URL, or what an element dragged on the page carries (its `drag-value`).
    pub value: String,
}

impl DragItem {
    /// A file at `path`: its name is the path's last part, and its MIME type is guessed from its extension.
    pub fn file(path: impl Into<String>) -> DragItem {
        let path = path.into();
        let name = path.rsplit(['/', '\\']).next().unwrap_or_default().to_owned();
        DragItem {
            kind: DragKind::File,
            mime: mime_of(extension(&name)).to_owned(),
            name,
            path,
            value: String::new(),
        }
    }

    /// A file known by its name and MIME type, without a path (a browser's, at the drop), or by its MIME type
    /// alone (while a browser hovers it, `name` empty).
    pub fn named_file(name: impl Into<String>, mime: impl Into<String>) -> DragItem {
        let name = name.into();
        let mut mime = mime.into();
        if mime.is_empty() {
            mime = mime_of(extension(&name)).to_owned();
        }
        DragItem {
            kind: DragKind::File,
            mime,
            name,
            path: String::new(),
            value: String::new(),
        }
    }

    /// Text.
    pub fn text(text: impl Into<String>) -> DragItem {
        DragItem {
            kind: DragKind::Text,
            mime: "text/plain".into(),
            name: String::new(),
            path: String::new(),
            value: text.into(),
        }
    }

    /// A link.
    pub fn url(url: impl Into<String>) -> DragItem {
        DragItem {
            kind: DragKind::Url,
            mime: "text/uri-list".into(),
            name: String::new(),
            path: String::new(),
            value: url.into(),
        }
    }

    /// Something of the page's own, of kind `kind`, carrying `value`.
    pub fn custom(kind: impl Into<String>, value: impl Into<String>) -> DragItem {
        DragItem {
            kind: DragKind::Other,
            mime: kind.into(),
            name: String::new(),
            path: String::new(),
            value: value.into(),
        }
    }

    /// A file's extension, without the dot, as written (`png`); empty when it has none or its name isn't known.
    pub fn extension(&self) -> &str {
        extension(if self.name.is_empty() { &self.path } else { &self.name })
    }
}

/// What a drag carries: see [`DragItem`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DragData {
    pub items: Vec<DragItem>,
}

impl DragData {
    pub fn new(items: Vec<DragItem>) -> DragData {
        DragData { items }
    }

    /// Its files.
    pub fn files(&self) -> impl Iterator<Item = &DragItem> {
        self.items.iter().filter(|i| i.kind == DragKind::File)
    }

    /// Whether it carries anything of `kind`.
    pub fn has(&self, kind: DragKind) -> bool {
        self.items.iter().any(|i| i.kind == kind)
    }

    /// Whether a `dropzone`'s list (see the module's documentation) takes it: every item matches something on
    /// it. An empty list takes anything; nothing is taken from an empty drag. While a browser hovers files whose
    /// names it doesn't tell yet, a file matches every extension.
    pub fn accepted_by(&self, accept: &str) -> bool {
        let mut list = accept
            .split([',', ' ', '\t', '\n'])
            .filter(|t| !t.is_empty())
            .peekable();
        if self.items.is_empty() {
            return false;
        }
        if list.peek().is_none() {
            return true;
        }
        let list: Vec<&str> = list.collect();
        self.items.iter().all(|item| list.iter().any(|t| item_matches(item, t)))
    }
}

/// Whether `item` matches entry `token` of a `dropzone`'s list.
fn item_matches(item: &DragItem, token: &str) -> bool {
    let is = |word: &str| token.eq_ignore_ascii_case(word);
    if is("*") {
        return true;
    }
    if is("files") || is("file") {
        return item.kind == DragKind::File;
    }
    if is("text") {
        return item.kind == DragKind::Text;
    }
    if is("url") || is("urls") {
        return item.kind == DragKind::Url;
    }
    if let Some(ext) = token.strip_prefix('.') {
        if item.kind != DragKind::File {
            return false;
        }
        let have = item.extension();
        // A browser hovering a file tells only its MIME type.
        return (item.name.is_empty() && item.path.is_empty()) || have.eq_ignore_ascii_case(ext);
    }
    if let Some((major, minor)) = token.split_once('/') {
        if item.kind == DragKind::Other {
            return false;
        }
        let Some((m, n)) = item.mime.split_once('/') else {
            // A file whose type the host doesn't know may be one.
            return item.kind == DragKind::File && item.mime.is_empty();
        };
        return m.eq_ignore_ascii_case(major) && (minor == "*" || n.eq_ignore_ascii_case(minor));
    }
    item.kind == DragKind::Other && item.mime.eq_ignore_ascii_case(token)
}

/// `name`'s extension, without the dot: empty when it has none.
fn extension(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.contains(['/', '\\']) => ext,
        _ => "",
    }
}

/// The MIME type of files with extension `ext`, for the common ones; empty for the rest.
fn mime_of(ext: &str) -> &'static str {
    const TYPES: &[(&str, &str)] = &[
        ("png", "image/png"),
        ("jpg", "image/jpeg"),
        ("jpeg", "image/jpeg"),
        ("gif", "image/gif"),
        ("webp", "image/webp"),
        ("svg", "image/svg+xml"),
        ("bmp", "image/bmp"),
        ("ico", "image/vnd.microsoft.icon"),
        ("ktx2", "image/ktx2"),
        ("txt", "text/plain"),
        ("md", "text/markdown"),
        ("html", "text/html"),
        ("htm", "text/html"),
        ("css", "text/css"),
        ("csv", "text/csv"),
        ("json", "application/json"),
        ("xml", "application/xml"),
        ("pdf", "application/pdf"),
        ("zip", "application/zip"),
        ("wav", "audio/wav"),
        ("mp3", "audio/mpeg"),
        ("ogg", "audio/ogg"),
        ("flac", "audio/flac"),
        ("mp4", "video/mp4"),
        ("webm", "video/webm"),
        ("gltf", "model/gltf+json"),
        ("glb", "model/gltf-binary"),
        ("obj", "model/obj"),
        ("stl", "model/stl"),
        ("usdz", "model/vnd.usdz+zip"),
        ("ttf", "font/ttf"),
        ("otf", "font/otf"),
        ("woff2", "font/woff2"),
    ];
    TYPES
        .iter()
        .find(|(e, _)| e.eq_ignore_ascii_case(ext))
        .map_or("", |(_, m)| m)
}

/// Where a drag came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragSource {
    /// From outside the page: the system's drag, which the host hands in.
    External,
    /// This element on the page.
    Element(NodeId),
}

/// A drag going on: see [`Document::drag`].
#[derive(Clone, Debug, PartialEq)]
pub struct Drag {
    pub source: DragSource,
    pub data: DragData,
    /// Where the pointer is on the page.
    pub at: (f32, f32),
    /// The drop target it would land on now: the innermost under the pointer that takes it.
    pub target: Option<NodeId>,
}

/// A user's drag, with what the document keeps for it.
#[derive(Debug)]
pub(crate) struct DragState {
    drag: Drag,
    /// The targets that take it, for `:-ruin-drop`.
    targets: Vec<NodeId>,
    /// An element dragged on the page: where it was taken (the press) and the offset it had then, which it gets
    /// back; whether it follows the pointer.
    grab: (f32, f32),
    offset: Option<Translate>,
    follows: bool,
}

/// Every user's drag, what was last dropped, and the elements whose drag states are on.
#[derive(Debug, Default)]
pub(crate) struct Drags {
    users: [Option<DragState>; USERS as usize],
    dropped: [Option<(NodeId, DragData)>; USERS as usize],
    marked: Vec<(NodeId, ElementState)>,
}

impl Drags {
    /// Whether anyone is dragging.
    pub(crate) fn any(&self) -> bool {
        self.users.iter().any(Option::is_some)
    }
}

impl Document {
    /// The drag `user` has going on, from outside the page or on it: what it carries, where it came from, where
    /// the pointer is and what it would land on. `None` when they aren't dragging.
    pub fn drag(&self, user: User) -> Option<&Drag> {
        self.drags.users[user.index()].as_ref().map(|s| &s.drag)
    }

    /// What `user` dropped since the last update, and the target it landed on, as the event log's
    /// [`EventKind::Drop`] says; kept until the next update.
    pub fn dropped(&self, user: User) -> Option<(NodeId, &DragData)> {
        self.drags.dropped[user.index()].as_ref().map(|(n, d)| (*n, d))
    }

    /// Replaces what `user`'s drag carries (an element's, as it starts: a whole selection rather than the one
    /// pressed), and finds again what takes it. Fails when they aren't dragging.
    pub fn set_drag_data(&mut self, user: User, data: DragData) -> Change {
        let Some(s) = self.drags.users[user.index()].as_mut() else {
            return Change::Failed(SetError::Gone);
        };
        let change = Change::set(&mut s.drag.data, data);
        self.find_targets(user);
        let at = self.drags.users[user.index()]
            .as_ref()
            .map_or((0.0, 0.0), |s| s.drag.at);
        self.move_drag(user, at);
        change
    }

    /// Ends `user`'s drag without dropping it: an element dragged on the page goes back where it was.
    pub fn cancel_drag(&mut self, user: User) {
        self.end_drag(user, None);
    }

    /// The system's drag, from the host: see [`Input::DragEnter`] and the rest.
    pub(crate) fn drag_input(&mut self, user: User, input: Input<'_>) -> Response {
        match input {
            Input::DragEnter { data, x, y } => {
                self.end_drag(user, None);
                self.drags.users[user.index()] = Some(DragState {
                    drag: Drag {
                        source: DragSource::External,
                        data: data.clone(),
                        at: (x, y),
                        target: None,
                    },
                    targets: Vec::new(),
                    grab: (x, y),
                    offset: None,
                    follows: false,
                });
                self.find_targets(user);
                self.move_drag(user, (x, y))
            }
            Input::DragOver { x, y } => self.move_drag(user, (x, y)),
            Input::DragLeave => {
                self.end_drag(user, None);
                Response::IGNORED
            }
            Input::Drop { data, x, y } => {
                if self.drags.users[user.index()].is_none() {
                    // A drop with no enter before it (a host that only hears of drops).
                    let Some(data) = data else { return Response::IGNORED };
                    self.drag_input(user, Input::DragEnter { data, x, y });
                } else if let Some(data) = data {
                    let s = self.drags.users[user.index()].as_mut().expect("checked");
                    s.drag.data = data.clone();
                    self.find_targets(user);
                }
                self.move_drag(user, (x, y));
                self.drop_drag(user)
            }
            _ => Response::IGNORED,
        }
    }

    /// The `draggable` element a press on `node` lifts: the nearest with a `draggable` attribute, when it says
    /// `true`, and not a text field (whose presses select).
    pub(crate) fn draggable_at(&self, node: NodeId) -> Option<NodeId> {
        let atom = self.atoms.get("draggable")?;
        let mut n = Some(node);
        while let Some(k) = n {
            if let Some(a) = self.tree.element(k).and_then(|e| e.attr(atom)) {
                return (a.value.eq_ignore_ascii_case("true") && !self.is_text_field(k)).then_some(k);
            }
            n = self.tree.node(k).parent();
        }
        None
    }

    /// Starts `user` dragging `node`, pressed at `grab` and now at `at`.
    pub(crate) fn start_element_drag(&mut self, user: User, node: NodeId, grab: (f32, f32), at: (f32, f32)) {
        self.end_drag(user, None);
        let kind = self
            .attr(node, "drag-type")
            .filter(|k| !k.is_empty())
            .unwrap_or("element");
        let value = self
            .attr(node, "drag-value")
            .or_else(|| self.attr(node, "id"))
            .unwrap_or_default();
        let data = DragData::new(vec![DragItem::custom(kind, value)]);
        let follows = !self
            .attr(node, "drag-image")
            .is_some_and(|v| v.eq_ignore_ascii_case("none"));
        self.drags.users[user.index()] = Some(DragState {
            drag: Drag {
                source: DragSource::Element(node),
                data,
                at: grab,
                target: None,
            },
            targets: Vec::new(),
            grab,
            offset: self.offset(node),
            follows,
        });
        self.log(user, node, EventKind::DragStart);
        self.find_targets(user);
        self.move_drag(user, at);
    }

    /// Moves `user`'s drag to `at`: what it would land on, and the element dragged, follow.
    pub(crate) fn move_drag(&mut self, user: User, at: (f32, f32)) -> Response {
        let u = user.index();
        let Some(s) = self.drags.users[u].as_ref() else {
            return Response::IGNORED;
        };
        let source = match s.drag.source {
            DragSource::Element(n) => Some(n),
            DragSource::External => None,
        };
        if let Some(n) = source.filter(|_| s.follows) {
            let o = s.offset.unwrap_or_default();
            let moved = Translate {
                x: o.x + at.0 - s.grab.0,
                y: o.y + at.1 - s.grab.1,
                ..o
            };
            self.set_offset(n, Some(moved));
        }
        let target = self.target_at(user, at, source);
        let s = self.drags.users[u].as_mut().expect("checked");
        s.drag.at = at;
        let was = std::mem::replace(&mut s.drag.target, target);
        if was != target {
            if let Some(n) = was {
                self.log(user, n, EventKind::DragLeave);
            }
            if let Some(n) = target {
                self.log(user, n, EventKind::DragEnter);
            }
            self.mark_drags();
        }
        Response::over(target.is_some())
    }

    /// Drops `user`'s drag where it is: on its target, if one takes it.
    pub(crate) fn drop_drag(&mut self, user: User) -> Response {
        let target = self.drags.users[user.index()].as_ref().and_then(|s| s.drag.target);
        self.end_drag(user, target);
        match target {
            Some(n) => Response::taken(KeyOutcome::Dropped(n)),
            None => Response::IGNORED,
        }
    }

    /// Ends `user`'s drag, dropped on `target` or not.
    fn end_drag(&mut self, user: User, target: Option<NodeId>) {
        let u = user.index();
        let Some(s) = self.drags.users[u].take() else { return };
        if let Some(n) = s.drag.target.filter(|_| target.is_none()) {
            self.log(user, n, EventKind::DragLeave);
        }
        if let Some(n) = target {
            let (x, y) = s.drag.at;
            self.log(user, n, EventKind::Drop { x, y });
        }
        if let DragSource::Element(n) = s.drag.source {
            if s.follows {
                self.set_offset(n, s.offset);
            }
            self.log(
                user,
                n,
                EventKind::DragEnd {
                    dropped: target.is_some(),
                },
            );
        }
        if let (Some(t), DragSource::Element(n)) = (target, s.drag.source)
            && self
                .attr(t, "drop-action")
                .is_some_and(|a| a.trim().eq_ignore_ascii_case("move"))
        {
            let before = self.drop_place(t, n, s.drag.at);
            // The target was found under the pointer with what's dragged left out, so it isn't inside it.
            let moved = self.move_node(n, t, before);
            debug_assert!(moved.is_ok(), "{moved:?}");
        }
        if let Some(n) = target {
            self.drags.dropped[u] = Some((n, s.drag.data));
        }
        self.mark_drags();
    }

    /// Reports each `drop-action` in `root`'s subtree that isn't one Ruin knows, as the page is read. Nothing
    /// to look for on a page that never names it.
    pub(crate) fn check_drop_actions(&mut self, root: NodeId) {
        let Some(name) = self.atoms.get("drop-action") else {
            return;
        };
        let bad: Vec<Diagnostic> = self
            .tree
            .descendants(root)
            .filter_map(|n| self.tree.element(n)?.attr(name))
            .filter(|a| !a.value.trim().eq_ignore_ascii_case("move"))
            .map(|a| {
                Diagnostic::error(
                    "unknown-drop-action",
                    self.page,
                    a.value_span,
                    format!("`drop-action=\"{}\"` isn't an action Ruin knows", a.value.as_str()),
                )
                .with_help("`move` moves what's dropped into the target; leave it out to only report the drop")
            })
            .collect();
        self.parse_diagnostics.extend(bad);
    }

    /// Where `dragged`, dropped at `at` on a `drop-action="move"` target, goes in it: before the first of the
    /// target's draggable children that comes after the drop point in reading order, else just after the last of
    /// them, else after everything. Draggable children side by side are a row, read across; else a column, read
    /// down from each one's middle.
    fn drop_place(&self, target: NodeId, dragged: NodeId, at: (f32, f32)) -> Option<NodeId> {
        let items: Vec<(NodeId, crate::layout::Rect)> = self
            .tree
            .children(target)
            .filter(|&c| c != dragged && self.attr(c, "draggable") == Some("true"))
            .filter_map(|c| Some((c, self.drawn_rect(c)?)))
            .collect();
        let row = items.windows(2).any(|w| w[1].1.y < w[0].1.bottom() - 0.5);
        let (x, y) = at;
        let after = |r: &crate::layout::Rect| {
            if row {
                y < r.y || (y < r.bottom() && x < r.x + r.w / 2.0)
            } else {
                y < r.y + r.h / 2.0
            }
        };
        match items.iter().find(|(_, r)| after(r)) {
            Some(&(c, _)) => Some(c),
            None => items.last().and_then(|&(c, _)| self.tree.node(c).next_sibling()),
        }
    }

    /// Finds the targets that take `user`'s drag, for `:-ruin-drop`: one walk of the page as the drag starts, or its
    /// data changes.
    fn find_targets(&mut self, user: User) {
        let Some(s) = self.drags.users[user.index()].as_ref() else {
            return;
        };
        let Some(zone) = self.atoms.get("dropzone") else {
            self.drags.users[user.index()]
                .as_mut()
                .expect("checked")
                .targets
                .clear();
            self.mark_drags();
            return;
        };
        let source = match s.drag.source {
            DragSource::Element(n) => Some(n),
            DragSource::External => None,
        };
        let targets: Vec<NodeId> = self
            .tree
            .descendants(self.tree.root())
            .filter(|&n| {
                let Some(accept) = self.tree.element(n).and_then(|e| e.attr(zone)) else {
                    return false;
                };
                !source.is_some_and(|src| self.tree.is_inside(n, src)) && s.drag.data.accepted_by(&accept.value)
            })
            .collect();
        self.drags.users[user.index()].as_mut().expect("checked").targets = targets;
        self.mark_drags();
    }

    /// The target `user`'s drag would land on at `at`: the innermost element with a `dropzone` that takes it,
    /// under the pointer, outside what's dragged.
    fn target_at(&self, user: User, at: (f32, f32), source: Option<NodeId>) -> Option<NodeId> {
        let s = self.drags.users[user.index()].as_ref()?;
        let mut n = self.hit_test_without(at.0, at.1, source);
        while let Some(k) = n {
            if s.targets.contains(&k) {
                return Some(k);
            }
            n = self.tree.node(k).parent();
        }
        None
    }

    /// Puts the drag states (`:-ruin-drag`, `:-ruin-drop`, `:-ruin-drop(active)`) on the elements every drag going on gives
    /// them, and takes them off the rest.
    fn mark_drags(&mut self) {
        let mut want: Vec<(NodeId, ElementState)> = Vec::new();
        for s in self.drags.users.iter().flatten() {
            if let DragSource::Element(n) = s.drag.source {
                want.push((n, ElementState::DRAGGING));
            }
            want.extend(s.targets.iter().map(|&n| (n, ElementState::DROP)));
            want.extend(s.drag.target.map(|n| (n, ElementState::DROP_ACTIVE)));
        }
        let had = std::mem::take(&mut self.drags.marked);
        for &(n, state) in &had {
            if !want.contains(&(n, state)) {
                self.set_state(n, state, false);
            }
        }
        for &(n, state) in &want {
            if !had.contains(&(n, state)) {
                self.set_state(n, state, true);
            }
        }
        self.drags.marked = want;
    }

    /// Forgets drags whose element or target was removed.
    pub(crate) fn forget_drags(&mut self) {
        if !self.drags.any() && self.drags.marked.is_empty() && self.drags.dropped.iter().all(Option::is_none) {
            return;
        }
        for u in 0..USERS as usize {
            let Some(s) = self.drags.users[u].as_mut() else {
                continue;
            };
            let tree = &self.tree;
            s.targets.retain(|&n| tree.get(n).is_some());
            if s.drag.target.is_some_and(|n| tree.get(n).is_none()) {
                s.drag.target = None;
            }
            if let DragSource::Element(n) = s.drag.source
                && tree.get(n).is_none()
            {
                self.drags.users[u] = None;
            }
        }
        for d in &mut self.drags.dropped {
            if d.as_ref().is_some_and(|(n, _)| self.tree.get(*n).is_none()) {
                *d = None;
            }
        }
        let tree = &self.tree;
        self.drags.marked.retain(|(n, _)| tree.get(*n).is_some());
        self.mark_drags();
    }

    /// A new frame: what was dropped in the last is no longer.
    pub(crate) fn next_frame_drops(&mut self) {
        self.drags.dropped = Default::default();
    }

    /// Adds an event to the log, when it's on.
    fn log(&mut self, user: User, node: NodeId, kind: EventKind) {
        if self.events.enabled() {
            self.emit_event(Event::new(user, node, kind));
        }
    }
}

#[cfg(test)]
mod tests;
