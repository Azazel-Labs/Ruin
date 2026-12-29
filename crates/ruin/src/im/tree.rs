//! Tree views: a hierarchy's rows in one flat list, with selection and the arrow keys.

use crate::components::{TreeMove, TreeRow, tree_key};
use crate::document::{FocusFrom, Key};

use crate::im::{Kind, Response, Selected, Ui, shown_part};

/// Whether a row of a tree can open: see [`Ui::tree_item`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeNode {
    /// It has rows of its own, and an arrow that opens and closes it.
    Branch,
    /// It has none, and no arrow.
    Leaf,
}

ruin_css::when!(TreeNode: Leaf else Branch);

impl Ui<'_> {
    /// A tree view: its [`Ui::tree_item`]s, one under another however deep. The arrow keys move through its rows
    /// and open and close them; Home and End go to the first and last.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # use ruin::im::{Selected, TreeNode};
    /// # let mut chosen = "World";
    /// # im.frame(&mut doc, |ui| {
    /// ui.tree_view("scene", |ui| {
    ///     let world = ui.default_open().tree_item("World", Selected::when(chosen == "World"), TreeNode::Branch, |ui| {
    ///         if ui.tree_item("Sun", Selected::when(chosen == "Sun"), TreeNode::Leaf, |_| {}).clicked() {
    ///             chosen = "Sun";
    ///         }
    ///     });
    ///     if world.clicked() {
    ///         chosen = "World";
    ///     }
    /// });
    /// # });
    /// ```
    #[track_caller]
    pub fn tree_view<R>(&mut self, id: &str, build: impl FnOnce(&mut Self) -> R) -> R {
        let s = self.widget(Kind::TreeView, Some(id));
        let depth = std::mem::take(&mut self.cx.tree_depth);
        let r = self.inside(s, build);
        self.cx.tree_depth = depth;
        // The keys that went to its rows this frame (the focus is on a row).
        for k in 0..self.cx.keys.len() {
            let key = self.cx.keys[k];
            let Some(item) = key
                .slot
                .filter(|&i| self.slot(i).parent == s && self.slot(i).kind == Kind::TreeItem)
            else {
                continue;
            };
            if !matches!(
                key.key,
                Key::Up | Key::Down | Key::Left | Key::Right | Key::Home | Key::End
            ) {
                continue;
            }
            let rows: Vec<TreeRow> = self.slot(s).children.iter().map(|&c| self.slot(c).row).collect();
            let Some(at) = self.slot(s).children.iter().position(|&c| c == item) else {
                continue;
            };
            let row = |i: usize| self.slot(s).children[i];
            match tree_key(&rows, at, key.key) {
                TreeMove::Focus(i) => {
                    let to = row(i);
                    let (id, node) = (self.slot(to).id, self.slot(to).node);
                    self.doc.focus(key.user, Some(node), FocusFrom::Keyboard);
                    self.cx.pending_select = Some(id);
                }
                TreeMove::Open(i) => self.stored(row(i)).open = true,
                TreeMove::Close(i) => self.stored(row(i)).open = false,
                TreeMove::Stay => {}
            }
        }
        r
    }

    /// A row of a [`Ui::tree_view`], shown selected when `selected` says so: [`Response::clicked`] when it's clicked,
    /// activated with a key, or the arrow keys move to it (the selection follows the focus); read
    /// [`Ui::modifiers`] for a Ctrl or Shift click. A click on its arrow opens and closes it, and `children` builds
    /// the rows under it while it's open (ids made from its own, so rows with the same label in two places are
    /// told apart). A [`TreeNode::Leaf`] has no arrow and no children. Give it an icon with [`Ui::icon`] first.
    #[track_caller]
    pub fn tree_item(
        &mut self,
        label: &str,
        selected: Selected,
        node: TreeNode,
        children: impl FnOnce(&mut Self),
    ) -> Response {
        let (selected, leaf) = (selected == Selected::Yes, node == TreeNode::Leaf);
        let first = std::mem::take(&mut self.cx.pending_open);
        let depth = self.cx.tree_depth;
        let s = self.widget(Kind::TreeItem, Some(label));
        self.set_label(s, shown_part(label));
        let slot = self.slot(s);
        let (id, node, input) = (slot.id, slot.node, slot.input);
        let st = self.cx.state.entry(id).or_insert(crate::im::Stored {
            open: first,
            ..crate::im::Stored::default()
        });
        let toggled = input.press.is_some() && !leaf;
        if toggled {
            st.open = !st.open;
        }
        let open = st.open && !leaf;
        let picked = self.cx.pending_select == Some(id);
        if picked {
            self.cx.pending_select = None;
        }
        // A click on the arrow (a press on it, let go) opens or closes it; the row's other clicks select.
        let clicked = (input.clicks > 0 && !input.released) || picked;
        self.doc.set_class(node, "open", open);
        self.doc.set_class(node, "leaf", leaf);
        self.doc.set_class(node, "on", selected);
        if self.slot(s).shown != f32::from(depth) {
            self.cx.slots[s as usize].shown = f32::from(depth);
            let mut buf = std::mem::take(&mut self.cx.scratch);
            buf.clear();
            _ = std::fmt::Write::write_fmt(&mut buf, format_args!("--d: {depth}"));
            self.cx.set_own_style(self.doc, s, &buf);
            self.cx.scratch = buf;
        }
        self.cx.slots[s as usize].row = TreeRow { depth, open, leaf };
        let r = self.response(s, clicked, toggled);
        if open {
            self.cx.tree_depth = depth + 1;
            self.scope(id, children);
            self.cx.tree_depth = depth;
        }
        r
    }
}
