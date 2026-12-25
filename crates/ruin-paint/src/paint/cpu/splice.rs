//! Drawing a list that took commands or lost some since the last: only where what came, went or changed shows is
//! drawn again, as when commands change in place.

use crate::paint::Splice;

use super::*;

impl Renderer {
    /// Draws `list`, the list drawn last with `edit` spliced in: what was cut is drawn over, and what was added or
    /// changed is drawn, there alone. As [`Renderer::render`] does with `changed`, it draws the whole list when its
    /// size, viewport origin or canvas color changed, and when filters or projections may show a change elsewhere.
    pub fn render_spliced(&mut self, list: &DisplayList, engine: &mut dyn GlyphSource, edit: &Splice) -> &Image {
        if self.bounds.len() != edit.len_before(list.cmds.len())
            || self.kinds.any(kinds::FILTERS)
            || self.kinds.any(kinds::PROJECTS)
        {
            return self.render(list, engine, None);
        }
        let cut = edit.cut().iter().flat_map(|range| &self.bounds[range.clone()]);
        self.gone = Some(cut.copied().flatten().collect());
        // What's kept of each command goes where the command went.
        edit.apply(&mut self.bounds, |_| None);
        edit.apply(&mut self.covers, |_| None);
        edit.apply(&mut self.placed, |_| scroll::Placed::default());
        self.holes.splice(edit);
        self.kinds.forget();
        self.grouped = false;
        let ranges: Vec<Range<usize>> = edit.added().iter().chain(edit.changed()).cloned().collect();
        self.render(list, engine, Some(&ranges))
    }
}
