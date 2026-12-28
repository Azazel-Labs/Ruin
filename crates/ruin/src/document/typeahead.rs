use crate::document::NodeId;

const TIMEOUT: f64 = 1.0;

/// Bounded, per-user label search shared by native selects and application menus.
/// Scope is the containing control. Labels must already be trimmed and Unicode-lowercased.
/// Matching is locale-independent; it does not strip accents or normalize Unicode.
#[derive(Debug, Default)]
pub struct TypeAhead {
    node: Option<NodeId>,
    pub(crate) prefix: String,
    time: f64,
    /// A prefix longer than every label cannot match. Bound storage by the current labels instead
    /// of retaining arbitrary pasted strings or growing forever while a host's clock is stopped.
    overflow: bool,
}

impl TypeAhead {
    /// Whether the last input belongs to this scope and is less than one second old.
    pub fn pending(&self, node: NodeId, time: f64) -> bool {
        self.node == Some(node) && (0.0..TIMEOUT).contains(&(time - self.time))
    }
}

impl TypeAhead {
    /// Printable input; whitespace only extends an existing prefix (Space may activate a button).
    pub fn accepts(&self, scope: NodeId, time: f64, text: &str) -> bool {
        !text.is_empty()
            && !text.chars().any(char::is_control)
            && (self.pending(scope, time) || !text.chars().all(char::is_whitespace))
    }

    /// Find a label, wrapping from `current`. Repeated single characters cycle; extending a prefix
    /// keeps a current match. Storage is bounded by the longest current label, including for pastes.
    pub fn find(
        &mut self,
        scope: NodeId,
        time: f64,
        text: &str,
        labels: &[String],
        current: Option<usize>,
    ) -> Option<usize> {
        if !self.accepts(scope, time, text) {
            return None;
        }
        let pending = self.pending(scope, time);
        if !pending {
            *self = Self::default();
        }
        self.node = Some(scope);
        self.time = time;
        let limit = labels.iter().map(String::len).max().unwrap_or(0);
        let mut chars = text.chars();
        let single = chars.next().filter(|_| chars.next().is_none());
        let cycle = !self.overflow && single.is_some_and(|c| self.prefix.chars().eq(c.to_lowercase()));
        if !cycle && !self.overflow {
            for c in text.chars().flat_map(char::to_lowercase) {
                if c.len_utf8() > limit.saturating_sub(self.prefix.len()) {
                    self.prefix.clear();
                    self.overflow = true;
                    break;
                }
                self.prefix.push(c);
            }
        }
        if self.overflow {
            return None;
        }
        let start = current
            .filter(|&at| at < labels.len())
            .map_or(0, |at| at + usize::from(!pending || cycle));
        (0..labels.len())
            .map(|offset| (start + offset) % labels.len())
            .find(|&at| labels[at].starts_with(&self.prefix))
    }
}
