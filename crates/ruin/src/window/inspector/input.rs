use crate::reflector::{InspectorOverlay, InspectorRoute};

use super::*;

impl Page {
    /// Gives the inspector first look at the window's input, through the routing every host shares
    /// ([`ruin::reflector::InspectorInput`]): Ctrl+Shift+W and Escape, the panel's pointer and keys, and Pick.
    /// True when the inspector took it.
    pub(crate) fn inspector_input(&mut self, input: &Input) -> bool {
        let (mut cursor, mut last) = (self.cursor, self.last_cursor);
        let at = self.scale;
        let taken = self.through(input, at, (&mut cursor, &mut last), Self::route_inspector);
        if taken == Some(true) {
            (self.cursor, self.last_cursor) = (cursor, last);
        }
        match (taken, input) {
            (Some(taken), _) => taken,
            // A capture dropped with the inspector open opens in it.
            (None, Input::DroppedFile(path))
                if self.inspector.is_some() && path.extension().is_some_and(|e| e == "ruincap") =>
            {
                self.open_capture_file(path);
                true
            }
            (None, Input::Gesture { .. } | Input::HoveredFile(_) | Input::DroppedFile(_)) => {
                self.inspector.is_some() && self.inspector_input.captures_pointer()
            }
            (None, Input::Blur) => {
                self.route_inspector(PageInput::Blur);
                false
            }
            (None, _) => false,
        }
    }

    /// Takes the input of the inspector's own window: all of it goes to the panel, Ctrl+Shift+W and Escape
    /// acting as they do over the page.
    pub(crate) fn inspector_window_input(&mut self, input: Input) {
        self.redraw = true;
        let Some(own) = self.inspector.as_mut().and_then(|i| i.own.as_mut()) else {
            return;
        };
        match input {
            Input::Resized { size, scale, .. } => {
                own.size = size;
                own.scale = scale;
                return;
            }
            Input::Modifiers(m) => {
                self.modifiers = m;
                return;
            }
            Input::Blur => {
                self.route_panel(PageInput::Blur);
                return;
            }
            _ => {}
        }
        let (mut cursor, mut last, at) = (own.cursor, own.last_cursor, own.scale);
        self.through(&input, at, (&mut cursor, &mut last), Self::route_panel);
        if let Some(own) = self.inspector.as_mut().and_then(|i| i.own.as_mut()) {
            (own.cursor, own.last_cursor) = (cursor, last);
        }
        self.sync_window();
    }

    /// Routes one input of the page's user through the inspector, opening or closing it when that's what it
    /// asked. True when the inspector took it.
    fn route_inspector(&mut self, input: PageInput<'_>) -> bool {
        // The window scrolls the page itself: the overlay sits over the part of it showing.
        self.inspector_input.set_page_offset(0.0, self.scroll);
        let overlay = self.inspector.as_mut().map(|i| InspectorOverlay {
            document: &mut i.doc,
            panel: &mut i.panel,
        });
        match self.inspector_input.route(&mut self.doc, overlay, input) {
            InspectorRoute::Page => false,
            InspectorRoute::Consumed => true,
            InspectorRoute::Toggle => {
                self.toggle_inspector();
                true
            }
        }
    }

    /// Routes one input of the inspector's own window to the panel.
    fn route_panel(&mut self, input: PageInput<'_>) -> bool {
        let overlay = self.inspector.as_mut().map(|i| InspectorOverlay {
            document: &mut i.doc,
            panel: &mut i.panel,
        });
        if self.inspector_input.route_panel(&mut self.doc, overlay, input) == InspectorRoute::Toggle {
            self.toggle_inspector();
        }
        true
    }

    /// Opens the inspector where it last was (at first, in a window of its own unless the options say
    /// otherwise), or closes it.
    pub(super) fn toggle_inspector(&mut self) {
        self.doc.input(User::FIRST, PageInput::Blur);
        self.composing = false;
        self.inspector = match self.inspector.take() {
            Some(inspector) => {
                self.inspector_place = inspector.panel.place();
                None
            }
            None => Some(Inspector::new(&mut self.doc, self.inspector_place)),
        };
        self.sync_window();
    }
}
