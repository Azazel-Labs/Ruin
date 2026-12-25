/// Left, top, right and bottom, in whole pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area(pub [i32; 4]);

impl Area {
    pub const EMPTY: Area = Area([0; 4]);

    /// What's in both.
    pub fn and(self, o: Area) -> Area {
        let ([a, b, c, d], [e, f, g, h]) = (self.0, o.0);
        Area([a.max(e), b.max(f), c.min(g), d.min(h)])
    }

    /// The smallest area with both in it.
    pub fn with(self, o: Area) -> Area {
        if self.is_empty() {
            return o;
        }
        if o.is_empty() {
            return self;
        }
        let ([a, b, c, d], [e, f, g, h]) = (self.0, o.0);
        Area([a.min(e), b.min(f), c.max(g), d.max(h)])
    }

    /// Whether all of the other is in it.
    pub fn holds(self, o: Area) -> bool {
        let ([a, b, c, d], [e, f, g, h]) = (self.0, o.0);
        a <= e && b <= f && c >= g && d >= h
    }

    pub fn is_empty(self) -> bool {
        self.0[0] >= self.0[2] || self.0[1] >= self.0[3]
    }

    pub fn down(self, by: i32) -> Area {
        let [a, b, c, d] = self.0;
        Area([a, b + by, c, d + by])
    }
}
