//! Working out what only an element knows in keyframes: calls of `@function`s, `if()`, `inherit()`, `attr()`,
//! `random()`, `random-item()`, `sibling-index()` and `sibling-count()`. Keyframes are a rule's, not an element's, so
//! each element that plays some with one of these in them gets its own as it starts to, and when it's styled again.

use std::borrow::Cow;

use super::RuleIndex;
use super::calls::{Around, Element, Failure, Resolver};
use super::functions::Against;
use crate::dom::{Atoms, Diagnostic, NodeId, Tree};
use crate::style::animation::{Keyframes, pending_easing};
use crate::style::calc::{random, tree};
use crate::style::computed::ComputedStyle;
use crate::style::function;
use crate::style::props::Decl;
use crate::style::sheet::StyleSheet;
use crate::style::values::Root;

/// Whether `d` has something only an element knows in it.
fn asks(d: &Decl) -> bool {
    function::pending(d)
        || matches!(d, Decl::Pending { value, .. } | Decl::Custom(_, value) if random::uses(value) || tree::uses(value))
}

/// The element that plays keyframes, and what its values are worked out with.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct Player<'a> {
    pub tree: &'a Tree,
    pub atoms: &'a Atoms,
    pub node: NodeId,
    pub style: &'a ComputedStyle,
    pub parent: &'a ComputedStyle,
    pub root: Root,
    pub viewport: (f32, f32),
}

impl Keyframes {
    /// Whether they're different for each element that plays them ([`RuleIndex::played`]).
    #[doc(hidden)]
    pub fn asks_element(&self) -> bool {
        self.frames.iter().any(|f| f.declarations.iter().any(|d| asks(&d.decl)))
    }
}

impl RuleIndex {
    /// `keyframes` as `player` plays them: what only an element knows put in place, and a declaration that comes to
    /// nothing left out. Borrowed when there's nothing to put in place, as for most.
    #[doc(hidden)]
    pub fn played<'k>(&self, keyframes: &'k Keyframes, player: Player<'_>) -> Cow<'k, Keyframes> {
        if !keyframes.asks_element() {
            return Cow::Borrowed(keyframes);
        }
        let Player {
            tree,
            atoms,
            node,
            style,
            parent,
            root,
            viewport,
        } = player;
        let environment = self.environment();
        let around = Around {
            parent,
            registry: &self.properties,
            functions: &self.functions,
            containers: &self.containers,
            environment: &environment,
            against: Against::of(style, &environment),
            root,
            viewport,
        };
        // A generated box's are of the element it's in.
        let (mut element, mut kind) = (node, 0);
        while let Some(owner) = tree.node(element).parent()
            && let Some(which) = tree.generated(owner).iter().position(|&g| g == Some(element))
        {
            kind = kind * 4 + which as u32 + 1;
            element = owner;
        }
        let mut memo = tree::Memo::default();
        let mut siblings = tree::Siblings::new(tree, atoms, element, &mut memo);
        siblings.pseudo(kind);
        // An animated custom property's keyframes, and an easing, read the element's own values.
        let own = style.custom_base.as_ref().unwrap_or(&style.custom);
        let mut keyframes = keyframes.clone();
        let mut place = |d: &mut Decl| -> Option<()> {
            let easing = pending_easing(d);
            let (name, value, custom) = match d {
                Decl::Pending { name, value } => (*name, value, if easing { own } else { &style.custom }),
                Decl::Custom(name, value) => (&**name, value, own),
                _ => return Some(()),
            };
            siblings.start(name);
            let element = Element {
                custom,
                around,
                declares: None,
                against: Some(around.against),
            };
            let text = Resolver::new(element, &mut siblings).work_out(name, value)?;
            // A custom property that isn't registered keeps its `random()`s for what reads it, as in a rule.
            let typed = !name.starts_with("--") || self.properties.get(name).is_some();
            let known = typed.then(|| siblings.replace(&text)).flatten();
            *value = known.unwrap_or(text).into();
            Some(())
        };
        for frame in &mut keyframes.frames {
            let mut kept = frame.declarations.to_vec();
            kept.retain_mut(|d| !asks(&d.decl) || place(&mut d.decl).is_some());
            frame.declarations = kept.into();
        }
        Cow::Owned(keyframes)
    }

    /// The keyframes in `sheets` that call a function that isn't defined: nothing else would say so.
    #[doc(hidden)]
    pub fn keyframe_problems(&self, sheets: &[StyleSheet]) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        for sheet in sheets {
            for d in sheet
                .keyframes
                .iter()
                .flat_map(|k| &k.frames)
                .flat_map(|f| f.declarations.iter())
            {
                let (name, value) = match &d.decl {
                    Decl::Pending { name, value } => (*name, value),
                    Decl::Custom(name, value) => (&**name, value),
                    _ => continue,
                };
                for f in function::called(value) {
                    if !self.functions.names().any(|n| *n == *f) {
                        found.push(Failure::NoFunction(f).diagnostic(name, &self.functions, sheet.source, d.span));
                    }
                }
            }
        }
        found
    }
}
