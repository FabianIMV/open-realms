// ============================================================================
// What the realms of BEYOND THE MAP (R-39, R-40 and R-41, 3.53) share: their
// locks, the way their critters move and the harmless moments of their
// guardians. Each realm has its own file: `yarn.rs`, `post.rs`, `fossil.rs`.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Kind of the `Link`s between a LOCK and its LOCK_GATE
pub const LINK_LOCK: u8 = 14;

/// States the three guardians have in common (`Guardian::state`)
pub const DAZED: u8 = 3;
/// Getting back up after a stomp: it hurts nobody and nothing hurts it
pub const RECOVER: u8 = 4;

/// Moments when touching one of the three guardians doesn't hurt
pub(super) fn guardian_harmless(g: &Guardian) -> bool {
    let calm = g.stun > 0 || g.state == RECOVER;
    match g.kind {
        GuardianKind::KingTangle => calm || g.state == super::yarn::AWAY,
        GuardianKind::GrandFranker => calm || g.state == super::post::RISE,
        GuardianKind::Bonehorn => calm || g.state == super::fossil::STUCK,
        _ => false,
    }
}

impl RealmWorld {
    /// Phase index of the guardian: 1 in phase 2 and in its fury
    pub(super) fn foe_phase(&self) -> usize {
        (self.fury || self.guardian.as_ref().is_some_and(|g| g.phase == 2)) as usize
    }

    /// The realm's tool worked on the lock at (c, r): its gate opens for good
    pub(super) fn open_lock(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32, text: &'static str, sfx: &'static str) {
        if self.tile_at(c, r) != tile::LOCK {
            return;
        }
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        self.set_tile(c, r, tile::LOCK_LIT);
        self.fx(fxk::RING, x, y, fxc::GOLD, 18);
        self.text(x, y - 16.0, text, fxc::GOLD);
        events.extend([RealmEvent::Sfx(sfx), RealmEvent::Haptic("medium")]);
        for k in 0..self.links.len() {
            let l = self.links[k];
            if l.kind != LINK_LOCK || l.c != c || l.r != r {
                continue;
            }
            for rr in l.r0..=l.r1 {
                for cc in l.c0..=l.c1 {
                    if self.tile_at(cc, rr) == tile::LOCK_GATE {
                        self.set_tile(cc, rr, tile::AIR);
                        self.fx(fxk::DUST, cc as f32 * TS + 16.0, rr as f32 * TS + 16.0, fxc::CREAM, 4);
                    }
                }
            }
            events.push(RealmEvent::Sfx("gate_open"));
        }
    }

    /// Turns the whole block of `t` tiles around (c, r) into air and returns
    /// its cells
    pub(super) fn clear_block(&mut self, c: i32, r: i32, t: u8, color: u8) -> usize {
        let mut stack = vec![(c, r)];
        let mut n = 0;
        while let Some((c, r)) = stack.pop() {
            if self.tile_at(c, r) != t || n >= 300 {
                continue;
            }
            self.set_tile(c, r, tile::AIR);
            if self.tile_at(c, r) == t {
                continue; // a protected cell
            }
            n += 1;
            if n <= 16 {
                self.fx(fxk::DEBRIS, c as f32 * TS + 16.0, r as f32 * TS + 16.0, color, 3);
            }
            stack.extend([(c + 1, r), (c - 1, r), (c, r + 1), (c, r - 1)]);
        }
        n
    }

    /// The first critter alive with (x, y) on it
    pub(super) fn critter_at(&self, x: f32, y: f32, pad: f32) -> Option<usize> {
        self.enemies.iter().position(|e| {
            e.alive
                && e.hurt_timer == 0
                && x > e.x - pad
                && x < e.x + e.w + pad
                && y > e.y - pad
                && y < e.y + e.h + pad
        })
    }

    /// Waits crouched and hops, towards you if you are near
    pub(super) fn bouncer_step(&mut self, idx: usize, dx: f32, dy: f32, every: i32, vy: f32, speed: f32) {
        {
            let e = &mut self.enemies[idx];
            if e.on_ground && e.hurt_timer == 0 {
                e.timer += 1;
                if e.timer >= every {
                    if dx.abs() < 260.0 && dy.abs() < 140.0 {
                        e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                    }
                    e.timer = 0;
                    e.vy = vy;
                    e.on_ground = false;
                }
            }
            e.state = !e.on_ground as u8;
        }
        let air = !self.enemies[idx].on_ground;
        self.walker_step(idx, if air { speed } else { 0.0 });
    }

    /// Runs at you and leaps when it is close
    pub(super) fn raptorling_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let near = dx.abs() < 220.0 && dy.abs() < 90.0;
        {
            let e = &mut self.enemies[idx];
            if near && e.hurt_timer == 0 && e.on_ground && e.tick % 30 == 0 {
                e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
            }
            if near && e.on_ground && dx.abs() < 96.0 && e.tick % 60 < 2 {
                e.vy = -6.4;
                e.on_ground = false;
            }
            e.state = near as u8;
        }
        self.walker_step(idx, if near { 2.3 } else { 1.2 });
    }
}
