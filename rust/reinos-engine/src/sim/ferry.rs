// ============================================================================
// Moving platforms of the first five realms (3.50). One idea, and a different
// rule in each realm:
//  - R-1 Leaf lifts:     warm air carries them up and down inside the tree.
//  - R-2 Paper boats:    they sail back and forth over the ink.
//  - R-3 Pole trolleys:  they answer to YOUR pole: red calls them to the right
//                        end of their rail, blue to the left one (Y).
//  - R-4 Cloud gondolas: they drift between the islands.
//  - R-5 Clock hands:    they turn around a dial, and stop when time does (X).
//
// You can jump up through them, stand on them and drop with ▼. Nothing is
// saved: they are all somewhere along their path when the realm loads.
// ============================================================================

use crate::types::*;

/// How fast a pole trolley rolls
const TROLLEY_SPEED: f32 = 3.0;

impl Ferry {
    /// Where it is (left edge, top) at the current moment of its path
    fn place(&self) -> (f32, f32) {
        match self.path {
            FerryPath::Line { x0, y0, x1, y1, .. } => {
                let k = 0.5 - 0.5 * (self.t * std::f32::consts::TAU).cos();
                (x0 + (x1 - x0) * k, y0 + (y1 - y0) * k)
            }
            FerryPath::Pole { x0, y0, x1, y1 } => (x0 + (x1 - x0) * self.t, y0 + (y1 - y0) * self.t),
            FerryPath::Dial { cx, cy, r, .. } => {
                let a = self.t * std::f32::consts::TAU;
                (cx + a.cos() * r - self.w * 0.5, cy + a.sin() * r)
            }
        }
    }

    /// The box its path fits in (left, top, right, bottom)
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        match self.path {
            FerryPath::Line { x0, y0, x1, y1, .. } | FerryPath::Pole { x0, y0, x1, y1 } => {
                (x0.min(x1), y0.min(y1), x0.max(x1) + self.w, y0.max(y1))
            }
            FerryPath::Dial { cx, cy, r, .. } => (cx - r - self.w * 0.5, cy - r, cx + r + self.w * 0.5, cy + r),
        }
    }

    pub fn settle(&mut self) {
        let (x, y) = self.place();
        self.x = x;
        self.y = y;
    }
}

impl RealmWorld {
    /// Called from the physics: you land on (or keep standing on) a ferry
    pub(super) fn ferry_land(&mut self, prev_bottom: f32, input: RealmInput) {
        self.riding_ferry = None;
        let p = &self.player;
        if p.vy < 0.0 || p.swimming || p.climbing || p.hooked || p.death_timer > 0 || input.down {
            return;
        }
        let feet = p.y + p.h;
        let mut found = None;
        for (i, f) in self.ferries.iter().enumerate() {
            if p.x + p.w <= f.x + 2.0 || p.x >= f.x + f.w - 2.0 {
                continue;
            }
            if prev_bottom > f.y + 8.0 || feet < f.y - 0.5 || (p.on_ground && f.y > feet + 0.5) {
                continue;
            }
            found = Some((i, f.y));
            break;
        }
        let Some((i, top)) = found else {
            return;
        };
        let (x, w, h) = (self.player.x, self.player.w, self.player.h);
        if !self.box_free(x, top - h, w, h) {
            return;
        }
        let p = &mut self.player;
        p.y = top - h;
        p.vy = 0.0;
        p.on_ground = true;
        self.riding_ferry = Some(i);
    }

    /// Every ferry moves along its path and carries whoever stands on it
    pub(super) fn update_ferries(&mut self, events: &mut Vec<RealmEvent>) {
        if self.ferries.is_empty() || self.frozen() {
            return;
        }
        if !self.ferry_hinted && self.frame % 10 == 0 {
            let (px, py) = (self.pcx(), self.pcy());
            let near = self.ferries.iter().any(|f| (f.x + f.w * 0.5 - px).abs() < 200.0 && (f.y - py).abs() < 130.0)
                // (a trolley may be waiting at the far end of its rail)
                || self.ferries.iter().any(|f| match f.path {
                    FerryPath::Pole { x0, y0, x1, y1 } => {
                        (x0 - px).hypot(y0 - py) < 170.0 || (x1 - px).hypot(y1 - py) < 170.0
                    }
                    _ => false,
                });
            if near && self.player.on_ground {
                self.ferry_hinted = true;
                self.show_hint(
                    match self.realm {
                        RealmId::Roots => "Warm air lifts these leaves: hop on and ride",
                        RealmId::Ink => "Paper boats! They sail from islet to islet",
                        RealmId::Magnet => "Pole trolley: it rolls to YOUR color. Y calls it, and Y makes it go",
                        RealmId::Storm => "Cloud gondola: hop on and it takes you to the next island",
                        _ => "You can ride the hands and lifts, and X stops them with time",
                    },
                    220,
                );
            }
        }
        for i in 0..self.ferries.len() {
            let mut f = self.ferries[i];
            match f.path {
                FerryPath::Line { period, .. } | FerryPath::Dial { period, .. } => {
                    f.t = (f.t + 1.0 / period).rem_euclid(1.0);
                }
                FerryPath::Pole { x0, y0, x1, y1 } => {
                    let step = TROLLEY_SPEED / (x1 - x0).hypot(y1 - y0).max(1.0);
                    let goal = if self.player.polarity == 1 { 1.0 } else { 0.0 };
                    let before = f.t;
                    f.t += (goal - f.t).clamp(-step, step);
                    if f.t == goal && before != goal && self.riding_ferry == Some(i) {
                        events.push(RealmEvent::Sfx("bump"));
                    }
                }
            }
            let (ox, oy) = (f.x, f.y);
            f.settle();
            self.ferries[i] = f;
            if self.riding_ferry == Some(i) && self.player.on_ground && self.player.vy >= 0.0 {
                let (dx, dy) = (f.x - ox, f.y - oy);
                let (px, py, pw, ph) = (self.player.x, self.player.y, self.player.w, self.player.h);
                if self.box_free(px + dx, py, pw, ph) {
                    self.player.x += dx;
                }
                if self.box_free(self.player.x, py + dy, pw, ph) {
                    self.player.y += dy;
                } else {
                    // Something in the way: you step off instead of being squashed
                    self.riding_ferry = None;
                }
            }
        }
    }
}
