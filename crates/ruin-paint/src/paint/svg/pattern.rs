//! SVG pattern fills. The shape clips a grid of viewports, each drawing the pattern's children. Shapes in plain colors
//! are joined into one path each ([`joined`]), so no line shows where two tiles meet.
//! Keep the tiles as vectors so they follow the shape at any zoom on all renderers.

mod joined;
mod rings;

use super::*;
use joined::{Source, Tiles};

/// A local SVG paint server. A pattern reuses the space kept for a gradient in the parsed element.
#[derive(Clone, Debug)]
pub(super) enum Server {
    Gradient(GradientDef),
    Pattern(Pattern),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Pattern {
    tile: Rect,
    bbox_units: bool,
    content_bbox: bool,
    transform: Transform,
}

impl Pattern {
    pub(super) fn parse<'a>(get: &impl Fn(&str) -> Option<&'a str>, basis: [f32; 2]) -> Self {
        let bbox_units = get("patternunits").map(str::trim) != Some("userSpaceOnUse");
        let at = |name, axis: usize| {
            let basis = if bbox_units { 1.0 } else { basis[axis] };
            get(name).and_then(|v| length(v, basis)).unwrap_or(0.0)
        };
        Self {
            tile: Rect::new(at("x", 0), at("y", 1), at("width", 0), at("height", 1)),
            bbox_units,
            content_bbox: get("patterncontentunits").map(str::trim) == Some("objectBoundingBox"),
            transform: get("patterntransform")
                .and_then(vector::parse_transform)
                .unwrap_or(IDENTITY),
        }
    }

    /// A tile in pattern coordinates. The transform of the grid maps these to the painted object's user space.
    /// The transform inside one tile maps the children's user units (or their viewBox) to tile coordinates.
    fn grid(self, bbox: [f32; 4], basis: [f32; 2], view: ViewFit) -> Option<Grid> {
        let b = rect_of(bbox);
        let r = self.tile;
        if r.w <= 0.0 || r.h <= 0.0 || b.w <= 0.0 || b.h <= 0.0 {
            return None;
        }
        let (map, sx, sy) = if self.bbox_units {
            let units = [b.w, 0.0, 0.0, b.h, b.x, b.y];
            (vector::concat(&units, &self.transform), b.w, b.h)
        } else {
            (self.transform, 1.0, 1.0)
        };
        let inverse = vector::invert(&map)?;
        if !inverse.iter().all(|v| v.is_finite()) {
            return None;
        }
        let [x0, y0, x1, y1] = vector::bounds(&inverse, bbox);
        let columns = cells(x0, x1, r.x, r.w)?;
        let rows = cells(y0, y1, r.y, r.h)?;
        let (content, basis) = if let (Some(v), fit) = view {
            let target = Rect::new(0.0, 0.0, r.w * sx, r.h * sy);
            let to_tile = [1.0 / sx, 0.0, 0.0, 1.0 / sy, 0.0, 0.0];
            let through = vector::concat(&to_tile, &viewport_transform(target, Some(v), fit));
            (through, [v[2], v[3]])
        } else if self.content_bbox {
            ([b.w / sx, 0.0, 0.0, b.h / sy, 0.0, 0.0], [1.0; 2])
        } else {
            ([1.0 / sx, 0.0, 0.0, 1.0 / sy, 0.0, 0.0], basis)
        };
        content.iter().all(|v| v.is_finite()).then_some(Grid {
            map,
            inverse,
            content,
            basis,
            columns,
            rows,
        })
    }
}

/// The tiles meeting [min, max), including negative indices when a translated tile starts inside the shape.
fn cells(min: f32, max: f32, start: f32, size: f32) -> Option<std::ops::Range<i32>> {
    let first = ((min - start) / size).floor();
    let end = ((max - start) / size).ceil();
    (first >= i32::MIN as f32 && end <= i32::MAX as f32 && first < end).then_some(first as i32..end as i32)
}

struct Grid {
    map: Transform,
    inverse: Transform,
    content: Transform,
    basis: [f32; 2],
    columns: std::ops::Range<i32>,
    rows: std::ops::Range<i32>,
}

impl Builder<'_> {
    /// Draw a pattern when this is one. A valid but empty pattern still replaces the fallback paint.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn svg_pattern(
        &mut self,
        root: NodeId,
        paint: &SvgFill,
        path: &Arc<Path>,
        rule: FillRule,
        bbox: Option<[f32; 4]>,
        t: Transform,
        alpha: f32,
        basis: [f32; 2],
        depth: u32,
    ) -> bool {
        let SvgFill::Url { id, .. } = paint else { return false };
        let Some(tag) = self.atoms.get("pattern") else {
            return false;
        };
        let Some(node) = self
            .svg_by_id(root, id)
            .filter(|&n| self.tree.element(n).is_some_and(|e| e.tag == tag))
        else {
            return false;
        };
        // A circular paint server reference is invalid. Use the URL's fallback, if any, just for that fill.
        if self.svg_patterns.contains(&Some(node)) {
            return false;
        }
        if depth >= MAX_USES || alpha <= 0.0 || self.svg_used.elements >= MOST_USED {
            return true;
        }
        let Some(p) = self.svg_parsed(node, basis) else {
            return true;
        };
        let Some(Server::Pattern(pattern)) = p.server else {
            return true;
        };
        let Some((grid, bbox)) = bbox.and_then(|b| Some((pattern.grid(b, basis, (p.view_box, p.fit))?, b))) else {
            return true;
        };
        // Bound even the work of discovering what a tile draws. Empty definitions need no clips.
        let tiles = grid.columns.len().saturating_mul(grid.rows.len());
        let available = (MOST_USED - self.svg_used.elements) as usize;
        if tiles == 0 || tiles > available {
            return true;
        }
        let children = self
            .tree
            .children(node)
            .filter(|&n| self.tree.element(n).is_some())
            .take(available / tiles)
            .count();
        if children == 0 || children >= available / tiles {
            return true;
        }
        let first = self.cmds.len();
        let used = self.svg_used.elements;
        self.svg_patterns[depth as usize] = Some(node);
        self.cmds.push(Cmd::PushClipPath(ClipPath {
            parts: Arc::from([ClipPart::new(path.clone(), rule)]),
            transform: t,
        }));
        if alpha < 1.0 {
            self.cmds.push(Cmd::PushOpacity { opacity: alpha });
        }
        // As with a marker, hit the owning shape, never the definition.
        let hit = self.svg_hit.take();
        let tile = pattern.tile;
        let clip: Arc<[ClipPart]> = Arc::from([ClipPart::exact(
            ExactShape::Rounded(RRect::new(Rect::new(0.0, 0.0, tile.w, tile.h), [0.0; 4])),
            FillRule::NonZero,
        )]);
        let map = vector::concat(&t, &grid.map);
        let mut complete = false;
        'tiles: for row in grid.rows.clone() {
            let y = tile.y + row as f32 * tile.h;
            for column in grid.columns.clone() {
                if self.svg_used.elements >= MOST_USED {
                    complete = false;
                    break 'tiles;
                }
                self.svg_used.elements += 1;
                let x = tile.x + column as f32 * tile.w;
                let transform = vector::concat(&map, &[1.0, 0.0, 0.0, 1.0, x, y]);
                let inner = vector::concat(&transform, &grid.content);
                if !inner.iter().chain(&transform).all(|v| v.is_finite()) {
                    complete = false;
                    break 'tiles;
                }
                let start = self.cmds.len();
                self.cmds.push(Cmd::PushClipPath(ClipPath {
                    parts: Arc::clone(&clip),
                    transform,
                }));
                self.svg_children(root, node, inner, 1.0, grid.basis, None, depth + 1);
                self.cmds.push(Cmd::PopClip);
                if !complete {
                    // Every copy expands the same subtree. Include nested uses, patterns and clips before
                    // committing to the rest of the grid. A blank tile leaves no commands at all.
                    let commands = self.cmds.len() - start;
                    let each = (self.svg_used.elements - used) as usize;
                    if commands > 2 && each <= available / tiles {
                        let source = Source {
                            tile,
                            map,
                            drawn: transform,
                            at: [column, row],
                        };
                        let all = Tiles::new(&grid.columns, &grid.rows, tile, &grid.inverse, bbox);
                        let drawn = start + 1..self.cmds.len() - 1;
                        if let Some(joined) = joined::join(&self.cmds[drawn], &source, &all, &mut self.svg_used.edges) {
                            self.cmds.truncate(start);
                            self.cmds.extend(joined);
                            self.svg_used.elements = used + (each * tiles) as u32;
                            complete = true;
                            break 'tiles;
                        }
                    }
                    let cost = commands.max(each);
                    if commands == 2 || cost > available / tiles {
                        break 'tiles;
                    }
                    complete = true;
                }
            }
        }
        self.svg_hit = hit;
        self.svg_patterns[depth as usize] = None;
        if !complete || self.svg_used.elements > MOST_USED {
            self.cmds.truncate(first);
            return true;
        }
        if alpha < 1.0 {
            self.cmds.push(Cmd::PopOpacity);
        }
        self.cmds.push(Cmd::PopClip);
        true
    }
}
