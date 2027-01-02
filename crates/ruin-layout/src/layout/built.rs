//! What a layout keeps between frames, and how a change is laid out again in place.

use super::*;
use crate::style::math::Names;
use custom::custom_box;
use ruin_css::sort::Sort as _;

impl Built {
    pub(crate) fn new(
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        // Whether flex is laid out the plain way, a classic scrollbar's width (0 for overlay ones), and the
        // custom layouts it lays out with.
        (plain_flex, scrollbar, layouts, opaque): (bool, f32, &custom::Layouts, &Option<Arc<dyn OpaqueRows>>),
        old: Option<Built>,
    ) -> Built {
        // A tree built before is cleared and filled again, its leaves' contents kept to fill.
        let (
            mut boxes,
            mut leaves,
            mut spare,
            mut info,
            dirty,
            replay,
            mut viewport_boxes,
            mut marked,
            splice_kids,
            splice_parents,
            splice_built,
        ) = match old {
            Some(b) => (
                b.boxes,
                b.leaves,
                b.spare,
                b.info,
                b.dirty,
                b.replay,
                b.viewport_boxes,
                b.marked,
                b.splice_kids,
                b.splice_parents,
                b.splice_built,
            ),
            None => Default::default(),
        };
        boxes.clear();
        viewport_boxes.clear();
        marked.clear();
        // But for the shared content of the leaves a splice let go of.
        for leaf in leaves.drain(..) {
            if !leaf.dead {
                keep_spare(&mut spare, leaf.content);
            }
        }
        info.clear();
        info.resize(tree.capacity(), NodeInfo::default());
        // At most a box per element and one for the document; text joins the box it's in. A first build expects at
        // most about a leaf per text (most elements hold one text or none): room made once rather than grown into,
        // and the text engine's for as many paragraphs. The boxes that don't hold a text mostly hold others, and
        // take a cache (a few more for those that hold both).
        let (boxes_at_most, texts) = (tree.elements() + 1, tree.len().saturating_sub(tree.elements() + 1));
        // But for the lines that hold inline boxes and no text, such as a button's under a paragraph.
        let lines = if leaves.capacity() == 0 {
            lines_of_boxes(tree, styles)
        } else {
            0
        };
        boxes.reserve(
            boxes_at_most + lines,
            boxes_at_most.saturating_sub(texts) + boxes_at_most / 32 + 8,
        );
        if leaves.capacity() == 0 {
            leaves.reserve(texts + lines);
            engine.reserve(texts);
        }
        // The document node is the initial containing block.
        let rtl = root_rtl(tree, styles);
        let doc = boxes.leaf(doc_style(viewport, rtl), Kind::Document);
        let frame = root_frame(tree, styles);
        let mut built = Built {
            boxes,
            doc,
            leaves,
            spare,
            info,
            viewport,
            root: styles.root,
            rtl,
            frame,
            vertical: frame.vertical(),
            multicol: false,
            plain_flex,
            scrollbar,
            replaced: None,
            layouts: layouts.clone(),
            opaque: opaque.clone(),
            undefined_layouts: Vec::new(),
            dirty,
            replay,
            moved: true,
            restyled: true,
            viewport_boxes,
            marked,
            splits: Vec::new(),
            inline: InlineBuilder::default(),
            alikes: Vec::new(),
            dead: 0,
            splice_kids,
            splice_parents,
            splice_built,
            empty: Arc::default(),
            #[cfg(test)]
            kept: 0,
            #[cfg(test)]
            enveloped: 0,
            #[cfg(test)]
            retexted: 0,
            #[cfg(test)]
            laned: 0,
        };
        let mut b = Builder {
            tree,
            styles,
            engine,
            viewport,
            breaks: [atoms.get("br"), atoms.get("wbr")],
            replaced: Replaced::new(atoms, built.scrollbar),
            math: Names::new(atoms),
            built: &mut built,
            kids: Vec::new(),
            scratch: InlineBuilder::default(),
            like: [None; LIKE],
            untrimmed: None,
            trim_looks: 0,
            anonymous: None,
            alikes: Vec::new(),
            first_line: None,
        };
        for child in tree.rendered(tree.root()) {
            if let Some(n) = b.element(child) {
                b.kids.push(n);
            }
        }
        let kids = std::mem::take(&mut b.kids);
        built.boxes.set_children(doc, &kids);
        built.frames(styles);
        built.boxes.collapse_tables();
        built
    }

    /// Puts each box in the frame of the box holding it, and lays its content out in its own writing mode's (see
    /// [`crate::layout::frame`]), once any element's is vertical. The document's box is in the root element's.
    pub(crate) fn frames(&mut self, styles: &Styles) {
        if !self.vertical {
            return;
        }
        self.boxes.set_frames(self.doc, self.frame, self.frame);
        let mut stack = vec![(self.doc, self.frame)];
        while let Some((n, f)) = stack.pop() {
            for i in 0..self.boxes.kids_of(n).len() {
                let k = self.boxes.kids_of(n)[i];
                let own = match self.boxes.kind(k) {
                    // Rows, columns and groups of them go as their table does.
                    _ if self.boxes.part(k).is_some_and(Part::goes_as_its_table) => f,
                    Kind::Element(e) | Kind::TextBox(e, _) => styles.get(e).map_or(f, |s| Frame::of(s.writing_mode)),
                    Kind::Text(_) | Kind::Document | Kind::Anon => f,
                };
                self.boxes.set_frames(k, f, own);
                stack.push((k, own));
            }
        }
    }

    /// Keeps the shape lines go around beside element `n`, if it floats and has one. Its lengths may be in viewport
    /// units.
    pub(crate) fn set_float_shape(&mut self, n: NodeId, style: &ComputedStyle, ctx: &LengthCtx) {
        let spec = ShapeSpec::of(style, ctx, &self.opaque);
        if spec.is_some() {
            self.uses_viewport(n);
        }
        self.boxes.set_float_shape(n.index(), spec);
    }

    /// Notes that element `n`'s `ruin::flow` style has a length in viewport units.
    pub(crate) fn uses_viewport(&mut self, n: NodeId) {
        if let Some(info) = self.info.get_mut(n.index())
            && !info.viewport
        {
            info.viewport = true;
            self.viewport_boxes.push(n);
        }
    }
}

impl Built {
    /// The names of what's laid out some way of its own, looked up again only when `atoms` has more than it did: they're
    /// only ever added to.
    pub(crate) fn replaced(&mut self, atoms: &Atoms) -> Replaced {
        match self.replaced {
            Some((n, r)) if n == atoms.len() && r.scrollbar == self.scrollbar => r,
            _ => {
                let r = Replaced::new(atoms, self.scrollbar);
                self.replaced = Some((atoms.len(), r));
                r
            }
        }
    }

    /// Whether the boxes can keep their root font, direction and writing mode.
    fn same_root(&self, tree: &Tree, styles: &Styles) -> bool {
        self.root == styles.root && self.rtl == root_rtl(tree, styles) && self.frame == root_frame(tree, styles)
    }

    /// [`Layouter::splice`]'s work on the kept tree. False when it can't be done in place.
    pub(crate) fn splice(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        splice: Splice<'_>,
    ) -> bool {
        if self.viewport != viewport || !self.same_root(tree, styles) {
            return false;
        }
        if self.info.len() < tree.capacity() {
            self.info.resize(tree.capacity(), NodeInfo::default());
        }
        // What the removed nodes had goes: nothing reaches their boxes once their parents' children are made again.
        for &n in splice.removed {
            self.forget(n, engine);
        }
        let replaced = self.replaced(atoms);
        let fits = |b: &Built, n| b.fits(tree, styles, viewport, replaced, n);
        let Some(turned) = self.turned(tree, styles, engine, splice.turned, fits) else {
            return false;
        };
        if self.dead * 2 > self.boxes.len() {
            return false;
        }
        let mut parents = std::mem::take(&mut self.splice_parents);
        parents.clear();
        parents.extend(
            splice
                .parents
                .iter()
                .filter(|&&p| tree.get(p).is_some())
                // What's in an element with no box is in the one around it.
                .filter_map(|&p| match styles.unboxed(p) {
                    true => styles.box_parent(tree, p),
                    false => Some(p),
                })
                .map(|p| (tree.ancestors(p).count(), p)),
        );
        parents.order();
        parents.dedup();
        let mut kids = std::mem::take(&mut self.splice_kids);
        let built_kids = std::mem::take(&mut self.splice_built);
        let mut b = Builder {
            tree,
            styles,
            engine,
            viewport,
            breaks: [atoms.get("br"), atoms.get("wbr")],
            replaced,
            math: Names::new(atoms),
            scratch: std::mem::take(&mut self.inline),
            alikes: std::mem::take(&mut self.alikes),
            built: self,
            kids: built_kids,
            like: [None; LIKE],
            untrimmed: None,
            trim_looks: 0,
            anonymous: None,
            first_line: None,
        };
        let existing_boxes = b.built.boxes.len();
        b.built.boxes.take_anchor_clash();
        let mut ok = true;
        // Boxes whose content is left out now, or put back, are made again in the places they had.
        for (n, flow) in turned {
            // One in a line of text is in its content too, which only building it again changes.
            let parent = b.built.boxes.parent(flow);
            let boxed = |&p: &crate::flow::NodeId| matches!(b.built.boxes.kind(p), Kind::Element(_));
            let Some(parent) = parent.filter(boxed) else {
                ok = false;
                break;
            };
            let Some(made) = b.element(n) else {
                ok = false;
                break;
            };
            kids.clear();
            kids.extend(
                b.built
                    .boxes
                    .kids_of(parent)
                    .iter()
                    .map(|&k| if k == flow { made } else { k }),
            );
            b.built.boxes.set_children(parent, &kids);
        }
        'parents: for &(_, p) in &parents {
            // What isn't laid out has no children to make: an element not rendered, or a replaced element's (an
            // svg's drawing).
            let Some(style) = styles.get(p) else {
                // The document has no style of its own: what's directly in it is made again with the tree.
                if p == tree.root() {
                    ok = false;
                    break;
                }
                continue;
            };
            if style.display == Display::None {
                continue;
            }
            if replaced.is(tree, styles, p) || tree.ancestors(p).any(|a| replaced.is(tree, styles, a)) {
                continue;
            }
            let Some(flow) = b.built.info[p.index()].flow else {
                if styles.in_skipped(tree, p) {
                    continue;
                }
                ok = false;
                break;
            };
            if b.built.info[p.index()].skipped {
                continue;
            }
            // An earlier ancestor splice may have built this whole subtree, including generated
            // markers. Its queued descendant splice is already satisfied, even for a text box.
            if u64::from(flow) as usize >= existing_boxes {
                continue;
            }
            // What's in an inline element split around a block may be in the text around it.
            if b.built.boxes.split(flow) {
                ok = false;
                break;
            }
            // An inline element that was a box for the block in it is text again without one.
            if style.display.is_inline() && b.holds(p) != Among::Blocks {
                ok = false;
                break;
            }
            if !matches!(b.built.boxes.kind(flow), Kind::Element(e) if e == p) {
                ok = false;
                break;
            }
            // Only children that are boxes of their own: inline content would join or leave a leaf.
            let inline_runs = style.display.lays_out_text();
            let collapses = matches!(
                style.white_space.collapse,
                WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::Discard
            );
            kids.clear();
            for child in styles.laid_in(tree, p) {
                if let NodeKind::Text(t) = &tree.node(child).kind {
                    let t = &t.as_bytes()[tree.letter_len(child)..];
                    if !collapses || !t.iter().all(|c| matches!(c, b' ' | b'\t' | b'\n' | b'\r')) {
                        ok = false;
                        break 'parents;
                    }
                    continue;
                }
                let child_style = styles.get(child);
                if inline_runs && child_style.is_some_and(|s| b.replaced.joins_runs(tree, styles, child, s)) {
                    ok = false;
                    break 'parents;
                }
                if child_style.is_none_or(|s| s.display == Display::None) {
                    continue;
                }
                let kept = b.built.info[child.index()]
                    .flow
                    .filter(|&f| matches!(b.built.boxes.kind(f), Kind::Element(e) | Kind::TextBox(e, _) if e == child));
                if let Some(f) = kept.or_else(|| b.element(child)) {
                    kids.push(f);
                }
            }
            // One that needs an anonymous cell or table around its children is made again with the tree.
            if !b.built.boxes.proper_kids(flow, &kids) {
                ok = false;
                break 'parents;
            }
            // Its text went, or it would have ended above: so do the leaves that held it.
            for i in 0..b.built.boxes.kids_of(flow).len() {
                let kid = b.built.boxes.kids_of(flow)[i];
                if let Kind::Text(l) = b.built.boxes.kind(kid)
                    && b.built.leaves[l as usize].owner == p
                {
                    b.built.drop_leaf(l, true, b.engine);
                }
            }
            b.built.boxes.set_children(flow, &kids);
        }
        // A new box named as another is, whose order between them a splice can't keep.
        ok &= !b.built.boxes.take_anchor_clash();
        b.built.inline = std::mem::take(&mut b.scratch);
        b.alikes.clear();
        b.built.alikes = std::mem::take(&mut b.alikes);
        let mut built = std::mem::take(&mut b.kids);
        built.clear();
        self.splice_built = built;
        kids.clear();
        self.splice_kids = kids;
        self.splice_parents = parents;
        self.moved = true;
        self.restyled = true;
        // Left half done, boxes may hold each other: they're made again, not walked.
        if ok {
            self.frames(styles);
            self.boxes.collapse_tables();
        }
        ok
    }

    /// Whether inline element `n`, whose box is `t`, goes in a line now. One with nothing in it but floats and positioned
    /// boxes has a box only while it has no margin, border or padding of its own, which show in a line (see
    /// [`Builder::flush`]).
    fn lines_up(&self, tree: &Tree, styles: &Styles, replaced: Replaced, n: NodeId, t: crate::flow::NodeId) -> bool {
        let Some(style) = styles.get(n).filter(|s| s.display.is_inline()) else {
            return false;
        };
        let around = styles.box_parent(tree, n).and_then(|p| styles.get(p));
        if !joins_runs(style)
            || !matches!(self.boxes.kind(t), Kind::Element(_))
            || replaced.is(tree, styles, n)
            || !around.is_some_and(|p| p.display.lays_out_text())
        {
            return false;
        }
        let ctx = style.length_ctx(styles.root, (self.viewport.width, self.viewport.height));
        [1, 3]
            .into_iter()
            .any(|i| inline_side(n, style, i, &ctx, &styles.layout_samples) != OfWidth::ZERO)
    }

    /// Whether text is all that's in box `n` of an element's: it's the element's own leaf, or the only one in it.
    fn text_alone(&self, n: crate::flow::NodeId) -> bool {
        match self.boxes.kind(n) {
            Kind::TextBox(..) => true,
            Kind::Element(_) => {
                matches!(self.boxes.kids_of(n), &[k] if matches!(self.boxes.kind(k), Kind::Text(_)))
            }
            _ => false,
        }
    }

    /// Lets go of leaf `l`, whose text isn't on the page any more. `own_box`: it's a box of its own, not an element's.
    fn drop_leaf(&mut self, l: u32, own_box: bool, engine: &mut TextEngine) {
        let leaf = &mut self.leaves[l as usize];
        if leaf.dead {
            return;
        }
        leaf.dead = true;
        leaf.forget(engine);
        let content = std::mem::replace(&mut leaf.content, self.empty.clone());
        keep_spare(&mut self.spare, content);
        leaf.unwrapped = None;
        leaf.retired = [None, None];
        self.dead += usize::from(own_box);
    }

    /// Lets go of what node `n` had: its box, and the text leaf it was in, which nothing reaches any more.
    pub(crate) fn forget(&mut self, n: NodeId, engine: &mut TextEngine) {
        let Some(info) = self.info.get_mut(n.index()) else {
            return;
        };
        let info = std::mem::take(info);
        self.boxes.set_float_shape(n.index(), None);
        if info.viewport {
            self.viewport_boxes.retain(|&v| v != n);
        }
        let boxed = info.flow.map(|f| self.boxes.kind(f));
        if let Some(f) = info.flow {
            self.dead += 1;
            self.boxes.forget_anchor(f);
            self.boxes.retire(f);
            self.boxes.set_table(f, None);
        }
        // A text box's leaf is its box, counted once; an anonymous text leaf is a box of its own.
        let (leaf, own_box) = match boxed {
            Some(Kind::TextBox(_, l)) => (Some(l), false),
            _ => (info.leaf.map(LeafAt::get), true),
        };
        if let Some(l) = leaf {
            self.drop_leaf(l, own_box, engine);
        }
    }

    /// Whether this is still the same kind of box, in the same place among the boxes and text around it.
    fn fits(&self, tree: &Tree, styles: &Styles, viewport: Viewport, replaced: Replaced, n: NodeId) -> bool {
        let (Some(info), Some(style)) = (self.info.get(n.index()), styles.get(n)) else {
            return false;
        };
        let flex_text = !self.plain_flex && flex_place(style).is_some();
        if info.marker_position != style.marker
            || info
                .flow
                .filter(|&t| !self.boxes.part(t).is_some_and(Part::goes_as_its_table))
                .is_some_and(|t| self.boxes.frame(t) != Frame::of(style.writing_mode))
            || (!self.vertical && style.writing_mode.is_vertical())
            // In columns or not, its text is a leaf of its own or its child.
            || Frag::of(style, &style.length_ctx(styles.root, (viewport.width, viewport.height)))
                .columns
                .is_some()
                != self.boxes.frag_of(n).columns.is_some()
            || info.display != Some(style.display)
            || info.white_space != Some(style.white_space)
            || info.floated != lifted_out(style)
            || info.laid != Laid::of(style)
            || info.flex_text != flex_text
            || info.text_box_trim != style.text_box.trim
            || info.trim_chain
            || (info.clips != clips(style) && info.flow.is_some_and(|t| self.text_alone(t)))
            // It's in the text before its blocks and after them, too.
            || info.flow.is_some_and(|t| self.boxes.split(t) || self.lines_up(tree, styles, replaced, n, t))
            || info.flow.is_some_and(|t| {
                !self.boxes.anchor_names_are(t, style.anchor_names())
                    || !self.boxes.anchor_scope_is(t, style.anchor_scope())
            })
        {
            return false;
        }
        if let Some(t) = info.flow
            && (replaced.table_part(tree, styles, n) != self.boxes.part(t)
                // In a table it's in an anonymous cell, or out of flow in none. Beside text, a block breaks
                // the line it's in, and one out of flow doesn't.
                || (style.position.out_of_flow() != self.boxes.out_of_flow(t)
                    && (self.boxes.parent(t).is_some_and(|p| self.boxes.part(p).is_some())
                        || styles
                            .box_parent(tree, n)
                            .and_then(|p| styles.get(p))
                            .is_some_and(|p| p.display.lays_out_text()))))
        {
            return false;
        }
        true
    }

    /// Takes in `changed` in place. Returns false if it can't, and everything must be built again.
    pub(crate) fn update(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        changed: &[NodeId],
    ) -> bool {
        if self.info.len() != tree.capacity() || !self.same_root(tree, styles) {
            return false;
        }
        #[cfg(feature = "math")]
        let math = Names::new(atoms);
        self.moved = false;
        self.restyled = false;
        if self.viewport != viewport {
            if styles.viewport_dependent {
                return false;
            }
            self.boxes.set_style(self.doc, doc_style(viewport, self.rtl));
            self.viewport = viewport;
            self.moved = true;
            self.restyled = true;
            let replaced = self.replaced(atoms);
            let mut rel = Relative::default();
            for &n in &self.viewport_boxes {
                let (Some(style), Some(t)) = (styles.get(n), self.info.get(n.index()).and_then(|i| i.flow)) else {
                    return false;
                };
                if self.boxes.split(t) || self.lines_up(tree, styles, replaced, n, t) {
                    return false;
                }
                let ctx = style.length_ctx(styles.root, (viewport.width, viewport.height));
                rel.calcs.clear();
                let mut ts = replaced.style(tree, n, styles, style, &ctx, &mut rel);
                replaced.control_baseline(tree, n, style, engine, &mut ts);
                if self.info[n.index()].marker.is_some()
                    && !self.info[n.index()].skipped
                    && matches!(self.boxes.kind(t), Kind::Element(_))
                    && self.boxes.kids_of(t).iter().all(|&k| self.boxes.out_of_flow(k))
                {
                    markers::empty_strut(style, engine, &mut ts);
                }
                if self.boxes.strut_baseline(t).is_some() {
                    let above = markers::empty_strut(style, engine, &mut ts);
                    self.boxes.set_strut(t, above);
                }
                let tries = tries_of(style, &ts, &ctx, n, &mut rel);
                self.boxes
                    .set_calcs(n.index(), &ctx, &rel.calcs, style.position_anchor());
                self.boxes.set_tries(n.index(), tries);
                self.boxes.set_anchor_area(n.index(), Area::of(style));
                self.boxes.set_ruby(n.index(), RubyRole::of(style));
                let c = custom_box(&self.layouts, &mut self.undefined_layouts, n, style, &ctx);
                self.boxes.set_custom(n.index(), c);
                self.boxes.set_frag(n.index(), Frag::of(style, &ctx));
                self.boxes
                    .set_float_shape(n.index(), ShapeSpec::of(style, &ctx, &self.opaque));
                #[cfg(feature = "math")]
                if let Some(names) = &math {
                    let spec = MathSpec::of(names, tree, n, style, &ctx, engine);
                    if self.boxes.restyle_math(n.index(), spec) {
                        self.boxes.mark_dirty(t);
                    }
                }
                self.boxes.set_default_anchor(n, t, style);
                self.boxes
                    .restyle_table(tree, replaced.spans, n, t, style, &ctx, &mut ts);
                self.boxes.set_style(t, ts);
            }
        }
        let replaced = self.replaced(atoms);
        let mut dirty = std::mem::take(&mut self.dirty);
        dirty.clear();
        for &n in changed {
            let Some(info) = self.info.get(n.index()) else {
                return false;
            };
            match &tree.node(n).kind {
                NodeKind::Text(_) => match info.leaf.map(LeafAt::get) {
                    Some(l) => dirty.push(l),
                    None => return false,
                },
                NodeKind::Element(_) => {
                    let Some(style) = styles.get(n) else { return false };
                    if info.skipped != styles.skips.skips(n, style) || !self.fits(tree, styles, viewport, replaced, n) {
                        return false;
                    }
                    if let Some(l) = info.leaf.map(LeafAt::get) {
                        // An anonymous table in the text has the direction of the element it's in, which isn't kept.
                        if self.boxes.holds_anonymous(self.leaves[l as usize].node) {
                            return false;
                        }
                        dirty.push(l);
                    }
                    self.moved = true;
                    self.restyled = true;
                    let mut viewport_lengths = false;
                    if let Some(t) = info.flow {
                        let ctx = style.length_ctx(styles.root, (viewport.width, viewport.height));
                        let mut rel = Relative::default();
                        let mut ts = replaced.style(tree, n, styles, style, &ctx, &mut rel);
                        replaced.control_baseline(tree, n, style, engine, &mut ts);
                        if info.marker.is_some()
                            && !info.skipped
                            && matches!(self.boxes.kind(t), Kind::Element(_))
                            && self.boxes.kids_of(t).iter().all(|&k| self.boxes.out_of_flow(k))
                        {
                            markers::empty_strut(style, engine, &mut ts);
                        }
                        // An empty field's text box keeps its line (see `Builder::element`).
                        if replaced.is_field_text(tree, n)
                            && !info.skipped
                            && matches!(self.boxes.kind(t), Kind::Element(_))
                            && self.boxes.kids_of(t).iter().all(|&k| self.boxes.out_of_flow(k))
                        {
                            let above = markers::empty_strut(style, engine, &mut ts);
                            self.boxes.set_strut(t, above);
                        }
                        let tries = tries_of(style, &ts, &ctx, n, &mut rel);
                        self.boxes
                            .set_calcs(n.index(), &ctx, &rel.calcs, style.position_anchor());
                        self.boxes.set_tries(n.index(), tries);
                        self.boxes.set_anchor_area(n.index(), Area::of(style));
                        self.boxes.set_ruby(n.index(), RubyRole::of(style));
                        let c = custom_box(&self.layouts, &mut self.undefined_layouts, n, style, &ctx);
                        self.boxes.set_custom(n.index(), c);
                        self.boxes.set_frag(n.index(), Frag::of(style, &ctx));
                        let shape = ShapeSpec::of(style, &ctx, &self.opaque);
                        let shaped = shape.is_some();
                        self.boxes.set_float_shape(n.index(), shape);
                        #[cfg(feature = "math")]
                        if let Some(names) = &math {
                            let spec = MathSpec::of(names, tree, n, style, &ctx, engine);
                            if self.boxes.restyle_math(n.index(), spec) {
                                self.boxes.mark_dirty(t);
                            }
                        }
                        self.boxes.set_default_anchor(n, t, style);
                        self.boxes
                            .restyle_table(tree, replaced.spans, n, t, style, &ctx, &mut ts);
                        self.boxes.set_style(t, ts);
                        viewport_lengths = rel.viewport || shaped;
                        dirty.extend(info.leaves.clone().filter(|&l| {
                            let leaf = &self.leaves[l as usize];
                            leaf.owner == n && !leaf.dead
                        }));
                    }
                    if info.leaf.is_none() && info.flow.is_none() {
                        return false;
                    }
                    if viewport_lengths {
                        self.uses_viewport(n);
                    }
                }
                NodeKind::Document => return false,
            }
        }
        self.boxes.collapse_tables();
        dirty.sort_unstable();
        dirty.dedup();
        // Text of a leaf that was let go of is in none now: that's a new tree.
        if dirty.iter().any(|&l| self.leaves[l as usize].dead) {
            return false;
        }
        let mut b = Builder {
            tree,
            styles,
            engine,
            viewport,
            breaks: [atoms.get("br"), atoms.get("wbr")],
            replaced: self.replaced(atoms),
            math: Names::new(atoms),
            scratch: std::mem::take(&mut self.inline),
            alikes: std::mem::take(&mut self.alikes),
            built: self,
            kids: Vec::new(),
            like: [None; LIKE],
            untrimmed: None,
            trim_looks: 0,
            anonymous: None,
            first_line: None,
        };
        for &l in &dirty {
            let leaf = &b.built.leaves[l as usize];
            let (owner, run) = (leaf.owner, leaf.run());
            let content = match b.retexted(l as usize) {
                Some(c) => Some(c),
                None => b.leaf_content(owner, &run),
            };
            let leaf = &mut b.built.leaves[l as usize];
            // A leaf that's now only collapsible whitespace goes away: that's a new tree.
            let Some(content) = content else { return false };
            leaf.forget(b.engine);
            leaf.set(content, &mut b.built.spare);
            if leaf.place.is_some() {
                leaf.place = b.styles.get(owner).and_then(flex_place);
            }
        }
        b.built.inline = std::mem::take(&mut b.scratch);
        b.alikes.clear();
        b.built.alikes = std::mem::take(&mut b.alikes);
        // A leaf whose new content answers what it was asked as the old did moves nothing; the rest are measured
        // again, with the boxes holding them. Either way, what it's asked is kept from now on.
        for &l in &dirty {
            let node = self.leaves[l as usize].node;
            if !self.neutral(l as usize, engine) {
                self.boxes.mark_dirty(node);
                self.moved = true;
            }
            self.boxes.watch(node);
        }
        self.replay.grids.clear();
        self.dirty = dirty;
        true
    }

    /// Whether leaf `l`'s new content leaves every box where it was. It does when the leaf answers everything it
    /// was asked since it was last measured from scratch as it did, or with a min- or max-content width that
    /// still fits its grid column (see [`grid_column`]): every box was laid out from those answers. Then the
    /// leaf takes its new answers, and the boxes holding it keep what they measured.
    pub(crate) fn neutral(&mut self, l: usize, engine: &mut TextEngine) -> bool {
        if self.info[self.leaves[l].owner.index()].marker_position == Some(crate::style::lists::Position::Outside) {
            return false;
        }
        let Built {
            boxes, leaves, replay, ..
        } = self;
        let node = leaves[l].node;
        // Text around inline boxes places them, and text beside floats is set by where they are: it's laid out
        // again with them. So is text with a first line of its own style, which its size doesn't tell of.
        if !boxes.kids_of(node).is_empty() || leaves[l].bands().is_some() || leaves[l].first().is_some() {
            return false;
        }
        // Its line may sit on another baseline of a box in a line with a height of its own, which its size doesn't tell.
        if boxes.height_hides_lines(node) && boxes.in_line(node) {
            return false;
        }
        // Text within what its records answer, as they did for the text before, answers them alike: they're
        // left as they are, rather than asked again one by one.
        if let Some(e) = boxes.envelope(node) {
            let limit = (e.width < f32::INFINITY).then_some(e.width);
            let leaf = &mut leaves[l];
            let within = leaf.place.is_none()
                && leaf
                    .fitting(engine, limit)
                    .is_some_and(|p| p.height == e.height && e.column.is_none_or(|c| p.content_width <= c));
            if within {
                boxes.kept_answers(node);
                #[cfg(test)]
                {
                    self.kept += 1;
                    self.enveloped += 1;
                }
                return true;
            }
        }
        let Some(asked) = boxes.asked(node) else {
            return false;
        };
        let (kind, style) = (boxes.kind(node), boxes.style(node));
        replay.answers.clear();
        let mut column = None;
        // Records asking for a width the text picks itself are answered from its unwrapped paragraph: asked
        // first, new text of another width is found out before a record asking for a width wraps it there.
        let unwrapped = |input: &crate::flow::LayoutInput| {
            intrinsic_width(input)
                || input.known_dimensions.width.is_none()
                    && matches!(input.available_space.width, AvailableSpace::MaxContent)
        };
        for (input, old) in asked.filter(|(input, _)| unwrapped(input)) {
            let new = measure_box(leaves, engine, *input, kind, style, &[]);
            if new != old
                && !(intrinsic_width(input)
                    && column
                        .get_or_insert_with(|| grid_column(boxes, node, &mut replay.grids))
                        .is_some_and(|w| new.size.width <= w))
            {
                return false;
            }
        }
        let asked = boxes.asked(node).expect("it has records");
        // What the records ask, for the envelope: the narrowest width given, and whether any asks for a width
        // its column holds. A record that asks anything else answers with the text's own width.
        let (mut width, mut intrinsic, mut enclosed) = (f32::INFINITY, false, true);
        for (input, old) in asked {
            let new = measure_box(leaves, engine, *input, kind, style, &[]);
            let mut fits = || {
                let width = *column.get_or_insert_with(|| grid_column(boxes, node, &mut replay.grids));
                width.is_some_and(|w| new.size.width <= w)
            };
            if new != old && !(intrinsic_width(input) && fits()) {
                return false;
            }
            if intrinsic_width(input) {
                intrinsic = true;
            } else if let Some(w) = input.known_dimensions.width {
                width = width.min(w);
            } else {
                enclosed = false;
            }
            replay.answers.push(new);
        }
        // The envelope holds where the text stays on one line in a plain box, so that every answer is its
        // line's height, a width it was given, or (within its column) its own width.
        let plain = match kind {
            Kind::Text(_) => true,
            Kind::TextBox(..) => plain_style(style).is_some(),
            _ => false,
        };
        boxes.answered(node, &mut replay.answers);
        let column = match intrinsic {
            true => column.unwrap_or_else(|| grid_column(boxes, node, &mut replay.grids)),
            false => None,
        };
        let leaf = &mut leaves[l];
        let envelope = (enclosed && plain && leaf.place.is_none() && (!intrinsic || column.is_some()))
            .then(|| leaf.fitting(engine, (width < f32::INFINITY).then_some(width)))
            .flatten()
            .map(|p| boxes::Envelope {
                height: p.height,
                width,
                column,
            });
        boxes.set_envelope(node, envelope);
        #[cfg(test)]
        {
            self.kept += 1;
        }
        true
    }

    /// Lays the box tree out in its viewport.
    pub(crate) fn lay_out_boxes(&mut self, engine: &mut TextEngine) {
        let viewport = self.viewport;
        self.boxes.icb = crate::flow::Size {
            width: viewport.width,
            height: viewport.height,
        };
        let avail = crate::flow::Size {
            width: AvailableSpace::Definite(viewport.width),
            // A vertical page grows sideways, not down: its lines are as long as the viewport is tall.
            height: if viewport.auto_height && !self.frame.vertical() {
                AvailableSpace::MaxContent
            } else {
                AvailableSpace::Definite(viewport.height)
            },
        };
        let measure = Measurer {
            leaves: &mut self.leaves,
            engine,
            sized: SizedBoxes::default(),
            rebanded: false,
        };
        self.boxes.compute(self.doc, avail, measure);
        // In document order, as before, each once.
        let mut marked = std::mem::take(&mut self.marked);
        marked.retain(|&n| self.info.get(n as usize).is_some_and(|info| info.marker.is_some()));
        marked.sort_unstable();
        marked.dedup();
        for &n in &marked {
            let Some(leaf) = self.info[n as usize].marker.map(LeafAt::get) else {
                continue;
            };
            let node = self.leaves[leaf as usize].node;
            if !self.boxes.kids_of(node).is_empty() {
                self.boxes.compute_detached(
                    node,
                    AvailableSpace::MaxContent,
                    Measurer {
                        leaves: &mut self.leaves,
                        engine,
                        sized: SizedBoxes::default(),
                        rebanded: false,
                    },
                );
                // Intrinsic measurement supplies the image sizes. Place them in the complete
                // preserved marker width, so bidi alignment includes its separator space too.
                let width = markers::full_width(&markers::shape(&mut self.leaves[leaf as usize], engine));
                if self.boxes.layout(node).size.width != width {
                    self.boxes.compute_detached(
                        node,
                        AvailableSpace::Definite(width),
                        Measurer {
                            leaves: &mut self.leaves,
                            engine,
                            sized: SizedBoxes::default(),
                            rebanded: false,
                        },
                    );
                }
            }
        }
        self.marked = marked;
    }

    /// Computes the layout and reads it out.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn compute(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        mut out: LayoutResult,
        (flow, positioned, lifted): (&mut Vec<Item>, &mut Vec<Lift>, &mut Vec<Lift>),
        last: Option<&mut LayoutResult>,
        read: ReadOut<'_>,
    ) -> LayoutResult {
        profiling::scope!("ruin compute boxes");
        self.lay_out_boxes(engine);
        out.boxes.clear();
        // Room for as many as last time, or for a first readout, a box laid out per box but for the lines, which are a
        // text each.
        let (boxes, items) = match &last {
            Some(last) => (last.boxes.len(), last.items.len()),
            None => {
                let lines = self
                    .leaves
                    .iter()
                    .filter(|l| matches!(self.boxes.kind(l.node), Kind::Text(_)));
                let boxes = self.boxes.len() - lines.count();
                (boxes, boxes + self.leaves.len())
            }
        };
        out.boxes.reserve(boxes);
        // The texts are written over in place (see [`Walk::text`]), and what's left over dropped after.
        out.items.clear();
        // A text laid out per leaf, and an item per box and per text, likewise.
        out.texts.reserve(self.leaves.len().saturating_sub(out.texts.len()));
        let again = match (&read, &last) {
            (ReadOut::Again(steps), Some(last)) => {
                out.as_shaped(last);
                Some(*steps)
            }
            _ => {
                out.shape = out.pass;
                out.items.reserve(items);
                out.by_node.clear();
                out.by_node.resize(tree.capacity(), NO_BOX);
                for leaf in &mut self.leaves {
                    leaf.walked = Walked::NONE;
                }
                None
            }
        };
        let (last_boxes, last) = match last {
            Some(last) => (&last.boxes[..], &mut last.texts[..]),
            None => (&[][..], &mut [][..]),
        };
        let mut steps = match read {
            ReadOut::Noted(steps) => Some(steps),
            _ => None,
        };
        if let Some(steps) = &mut steps {
            steps.start(&self.boxes);
        }
        out.gaps.clear();
        out.continuations.clear();
        out.cut_short = None;
        (out.cells, out.lines_left_out) = (0, false);
        out.faded.clear();
        self.boxes.read_overs(&mut out.overs);
        #[cfg(feature = "math")]
        out.math.clear();
        out.tables.clear();
        flow.clear();
        positioned.clear();
        lifted.clear();
        let body = (!self.boxes.hoisted_of(self.doc).is_empty())
            .then(|| body_of(tree, atoms))
            .flatten();
        let mut walk = Walk {
            boxes: &self.boxes,
            info: &self.info,
            leaves: &mut self.leaves,
            engine: &mut *engine,
            styles,
            out: &mut out,
            flow,
            positioned,
            lifted,
            hoisted: [false; 2],
            bottom: 0.0,
            was: 0.0,
            depth: 0,
            clipped: false,
            carried: false,
            cols: None,
            claims: Claims::default(),
            body,
            grown: 0,
            texts: 0,
            last,
            from: again::FROM_PAGE,
            steps: steps.as_deref_mut(),
            plain: self.boxes.read_plainly(),
            tree: Some(tree),
            phased: None,
            climbs: false,
        };
        let top = match again {
            Some(steps) => {
                walk.again(steps, last_boxes);
                None
            }
            None => {
                walk.phased = walk.pulled(self.doc).then_some(self.doc);
                walk.climbs = walk.phased.is_some();
                Some(walk.collect(self.doc, (0.0, 0.0), Holds::All))
            }
        };
        let bottom = walk.bottom;
        let texts = walk.texts;
        out.texts.truncate(texts);
        if let Some(top) = top {
            out.top = top;
        }
        self.splits_fade(tree, styles, &mut out.faded);
        out.faded.order();
        if let Some(steps) = steps {
            steps.finish(&out);
        }
        // Every paragraph on the page was just laid out: the engine can forget the rest.
        engine.trim();
        let doc_height = self.boxes.filled_height(self.doc);
        out.size = (
            viewport.width,
            if viewport.auto_height && !self.frame.vertical() {
                doc_height.max(bottom).ceil()
            } else {
                viewport.height
            },
        );
        out
    }
}

/// The `body` in the page's `html`, which is where its overflow is the viewport's.
fn body_of(tree: &Tree, atoms: &Atoms) -> Option<NodeId> {
    let child = |of: NodeId, name: &str| {
        let name = atoms.get(name)?;
        tree.children(of)
            .find(|&n| tree.element(n).is_some_and(|e| e.tag == name))
    };
    child(child(tree.root(), "html")?, "body")
}

/// How [`Built::compute`] reads the layout out.
pub(crate) enum ReadOut<'a> {
    /// Whole.
    Whole,
    /// Whole, noting what the next can be read again by.
    Noted(&'a mut Steps),
    /// By what the last one noted, as only the room there is changed since.
    Again(&'a Steps),
}

/// Lays out the leaves' text for [`Boxes::compute`].
struct Measurer<'a> {
    leaves: &'a mut [Leaf],
    engine: &'a mut TextEngine,
    sized: SizedBoxes,
    /// See [`boxes::Measure::rebanded`].
    rebanded: bool,
}

impl Measurer<'_> {
    /// Leaf `kind`'s text, and the engine to lay it out with.
    fn of(&mut self, kind: Kind) -> Option<(&mut Leaf, &mut TextEngine)> {
        match kind {
            Kind::Text(l) | Kind::TextBox(_, l) => Some((self.leaves.get_mut(l as usize)?, &mut *self.engine)),
            _ => None,
        }
    }

    /// [`Measurer::of`], with the inline boxes in the text `boxes` big.
    fn sized(&mut self, kind: Kind, boxes: &[crate::text::InlineBox]) -> Option<(&mut Leaf, &mut TextEngine)> {
        let (Kind::Text(l) | Kind::TextBox(_, l)) = kind else {
            return None;
        };
        let leaf = self.leaves.get_mut(l as usize)?;
        leaf.set_boxes(boxes, &mut self.sized);
        Some((leaf, &mut *self.engine))
    }
}

impl boxes::Measure for Measurer<'_> {
    fn leaf(
        &mut self,
        inputs: crate::flow::LayoutInput,
        kind: Kind,
        style: &crate::flow::Style,
        bands: &[crate::text::Band],
    ) -> (crate::flow::LayoutOutput, f32) {
        // The floats it's beside now, before its baselines are read: those of the last layout may have moved its lines.
        let performed = inputs.run_mode == crate::flow::RunMode::PerformLayout;
        if performed && let Some((leaf, _)) = self.of(kind) {
            let other = leaf.set_bands(bands);
            self.rebanded |= other;
        }
        let output = measure_box(self.leaves, self.engine, inputs, kind, style, bands);
        let from = match inputs.run_mode {
            // Beside floats, it lays out by where it is, not by its width alone.
            _ if !bands.is_empty() => f32::INFINITY,
            crate::flow::RunMode::PerformLayout => stretch_from(self.leaves, self.engine, &inputs, kind, style),
            _ => f32::INFINITY,
        };
        (output, from)
    }

    fn text(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        known: crate::flow::Size<Option<f32>>,
        avail: crate::flow::Size<AvailableSpace>,
        width_only: bool,
        bands: &[crate::text::Band],
    ) -> crate::flow::Size<f32> {
        let Some((leaf, engine)) = self.sized(kind, boxes) else {
            return crate::flow::Size::ZERO;
        };
        leaf.measure(engine, known, avail, width_only, bands)
    }

    fn box_alone(&mut self, kind: Kind) -> Option<f32> {
        let (leaf, _) = self.of(kind)?;
        let run = match &leaf.content.runs[..] {
            [run] if run.range.len() == leaf.content.text.len() => run,
            _ => return None,
        };
        let alone = run.inline_box.is_some()
            && leaf.fit().is_none()
            && leaf.first().is_none()
            && leaf.moves().is_none()
            && leaf.place.is_none();
        alone.then_some(run.edges[0] + run.edges[1])
    }

    fn unbroken(&mut self, kind: Kind) -> Option<f32> {
        let (leaf, engine) = self.of(kind)?;
        leaf.unbroken(engine)
    }

    fn inline_stretch_from(
        &mut self,
        kind: Kind,
        inputs: &crate::flow::LayoutInput,
        style: &crate::flow::Style,
    ) -> f32 {
        // Lines aligned anywhere but the left move their boxes with the width, and so may `position: relative`.
        match self.of(kind) {
            Some((leaf, _))
                if leaf.bands().is_none() && leaf.moves().is_none() && leaf.align == crate::text::TextAlign::Left =>
            {
                stretch_from(self.leaves, self.engine, inputs, kind, style)
            }
            _ => f32::INFINITY,
        }
    }

    fn places(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        out: &mut Vec<crate::flow::Point<f32>>,
    ) {
        out.clear();
        if let Some((leaf, engine)) = self.sized(kind, boxes) {
            let other = leaf.set_bands(bands);
            leaf.places(engine, width, out);
            self.rebanded |= other;
        }
    }

    fn ruby_leading(&mut self, kind: Kind, height: f32, baseline: f32) -> (f32, f32) {
        let Some((leaf, engine)) = self.of(kind) else {
            return (0.0, 0.0);
        };
        let [run] = &leaf.content.runs[..] else {
            return (0.0, 0.0);
        };
        let (ascent, descent, normal) = engine.metrics(run.font);
        // A taller box may have padding, an explicit height or more than one line.
        if (height - run.line_height.unwrap_or(normal * run.size)).abs() > 0.01 {
            return (0.0, 0.0);
        }
        (
            (baseline - ascent * run.size).max(0.0),
            (height - baseline - descent * run.size).max(0.0),
        )
    }

    fn line_height(&mut self, kind: Kind) -> f32 {
        let Some((leaf, engine)) = self.of(kind) else {
            return 0.0;
        };
        leaf.content.runs.first().map_or(0.0, |run| {
            run.line_height.unwrap_or_else(|| engine.metrics(run.font).2 * run.size)
        })
    }

    fn floats(&mut self, kind: Kind) -> Option<Arc<[u32]>> {
        self.of(kind)?.0.floats().cloned()
    }

    fn line_at(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        at: usize,
    ) -> Option<LineAt> {
        let (leaf, engine) = self.sized(kind, boxes)?;
        Some(leaf.line_at(engine, width, bands, at))
    }

    fn held_by(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        i: usize,
    ) -> Option<crate::flow::Rect<f32>> {
        let (leaf, engine) = self.sized(kind, boxes)?;
        let holds = leaf.held()?.by(i)?;
        leaf.held_area(engine, width, bands, &holds)
    }

    fn moved_by(&mut self, kind: Kind, width: f32, i: usize) -> crate::flow::Point<f32> {
        self.of(kind)
            .map_or(crate::flow::Point::ZERO, |(leaf, _)| leaf.float_moved(width, i))
    }

    fn cuts(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        i: usize,
        float: bool,
    ) -> bool {
        let Some((leaf, engine)) = self.sized(kind, boxes) else {
            return false;
        };
        leaf.cuts(engine, width, bands, i, float)
    }

    fn clear_bands(&mut self, kind: Kind) {
        if let Some((leaf, _)) = self.of(kind) {
            let other = leaf.set_bands(&[]);
            self.rebanded |= other;
        }
    }

    fn clamp(&mut self, kind: Kind, lines: Option<u16>, cut: bool) {
        if let Some((leaf, _)) = self.of(kind) {
            self.rebanded |= leaf.clamp(lines, cut);
        }
    }

    fn bottoms(&mut self, kind: Kind, width: f32, bands: &[crate::text::Band], out: &mut Vec<f32>) {
        out.clear();
        if let Some((leaf, engine)) = self.of(kind) {
            let params = leaf.params(Some(width + 1e-3), crate::text::TextAlign::Left);
            let p = leaf.laid(engine, &params, bands);
            out.extend(p.lines.iter().map(|l| l.top + l.height));
        }
    }

    fn rebanded(&mut self) -> bool {
        std::mem::take(&mut self.rebanded)
    }

    fn baselines(&mut self, kind: Kind, width: f32, bands: Option<&[crate::text::Band]>) -> Option<(f32, f32)> {
        let (leaf, engine) = self.of(kind)?;
        // With no floats beside it now or as it's painted, its lines are the ones it keeps.
        if let Some(bands) = bands
            && !(bands.is_empty() && leaf.bands().is_none())
        {
            // Measurement queries must not replace the exclusion bands retained for painting.
            let params = leaf.params(Some(width + 1e-3), leaf.align);
            let p = leaf.laid(engine, &params, bands);
            return Some((p.lines.first()?.baseline, p.lines.last()?.baseline));
        }
        leaf.baselines(engine, width)
    }

    fn lowered(&mut self, kind: Kind, room: crate::flow::Size<f32>) -> f32 {
        let Some((leaf, engine)) = self.of(kind) else {
            return 0.0;
        };
        leaf.lowered(engine, room)
    }

    fn lines(&mut self, kind: Kind, width: f32, out: &mut Vec<(f32, f32)>) {
        out.clear();
        if let Some((leaf, engine)) = self.of(kind) {
            leaf.lines(engine, width, out);
        }
    }

    fn box_align(&mut self, kind: Kind, i: usize) -> (f32, f32) {
        let Some((leaf, _)) = self.of(kind) else {
            return (0.0, 0.0);
        };
        let c = &leaf.content;
        let run = c.runs.iter().filter(|r| r.inline_box.is_some()).nth(i);
        run.and_then(|r| c.run_styles.get(r.style as usize))
            .map_or((0.0, 0.0), |s| (s.shares[0], s.shares[1]))
    }

    #[cfg(feature = "math")]
    fn math_token(&mut self, kind: Kind, to: Option<boxes::Stretched>) -> Option<boxes::Token> {
        let (leaf, engine) = self.of(kind)?;
        Some(leaf.math_token(engine, to))
    }

    #[cfg(feature = "math")]
    fn math_text(&mut self, kind: Kind) -> [Option<char>; 3] {
        let mut text = self.of(kind).map(|(leaf, _)| leaf.content.text.chars());
        std::array::from_fn(|_| text.as_mut()?.next())
    }

    #[cfg(feature = "math")]
    fn math_radical(&mut self, font: FontId, size: f32, target: f32) -> crate::text::MathShape {
        self.engine.math_sign(font, '\u{221a}', size, target)
    }
}

/// About how many lines hold inline boxes, for [`Built::new`] to make room for: one for each element that lays its
/// children out as blocks and lines and has an inline box among them.
fn lines_of_boxes(tree: &Tree, styles: &Styles) -> usize {
    if !styles.any(|s| s.display.is_inline_box()) {
        return 0;
    }
    let (mut lines, mut last) = (0, None);
    for n in tree.descendants(tree.root()) {
        if !styles.get(n).is_some_and(|s| s.display.is_inline_box()) {
            continue;
        }
        let holder = tree.get(n).and_then(|_| styles.box_parent(tree, n));
        let flows = |s: &ComputedStyle| {
            use crate::style::computed::Display::{Flex, Grid, GridLanes};
            !matches!(s.display.inner(), Flex | Grid | GridLanes)
        };
        if holder != last && holder.and_then(|h| styles.get(h)).is_some_and(flows) {
            lines += 1;
        }
        last = holder;
    }
    lines
}
