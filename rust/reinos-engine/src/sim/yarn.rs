// ============================================================================
// R-39 YARNWICK: a village where everything is knitted.
//  - X knits a bridge: up to five stitches straight ahead from firm ground (not
//    from another bridge). Only KNIT_MAX stitches hold at once, the oldest ones
//    unravel first.
//  - ▲ + X throws a scarf up to a PEG overhead, and you climb it like a vine.
//    One scarf at a time.
//  - Y throws a thread and pulls (▲ + Y upwards): it unravels a whole
//    loose-knit wall, turns a thread knob (LOCK) that opens its gate for good
//    and tugs critters.
//  - King Tangle, a giant ball of wool, rolls from wall to wall. When its loose
//    end comes out, pull it with Y: it falls apart, open to one stomp. In
//    phase 2 it hits only one wall, leaps, and takes two pulls.
// Bridges and scarves are never saved and unravel on travel and respawn.
// ============================================================================

use crate::types::*;

use super::beyond::{DAZED, RECOVER};
use super::RealmEvent;

pub const KNIT_LEN: i32 = 5;
pub const KNIT_MAX: usize = 15;
/// How far up a scarf finds its peg, in tiles over your feet
pub const SCARF_REACH: i32 = 11;
/// How far the thread of Y reaches
pub const THREAD_REACH: f32 = 4.8 * TS;
const YARN_COOL: i32 = 12;
const THREAD_TIME: i32 = 14;

/// King Tangle's green
pub const G: i32 = 53;
pub const ARENA_L: i32 = 238;
pub const ARENA_R: i32 = 274;
pub const TANGLE_W: f32 = 64.0;
/// Shivers before it rolls
const READY: u8 = 0;
/// Its loose end is out: the moment to pull
pub const LOOSE_END: u8 = 1;
const LEAP: u8 = 2;
/// After the first pull of phase 2: it rolls off, harmless
pub const AWAY: u8 = 5;
/// From wall to wall
const ROLL: u8 = 6;
/// Frames of each moment, by phase
const READY_TIME: [i32; 2] = [36, 28];
const LOOSE_TIME: [i32; 2] = [110, 100];
const ROLL_SPEED: [f32; 2] = [4.3, 5.1];
const DAZE: [i32; 2] = [210, 160];
const RECOVER_TIME: [i32; 2] = [90, 70];
const LEAP_TIME: i32 = 48;

impl RealmWorld {
    /// X: knit ahead, or with ▲ throw the scarf up
    pub(super) fn knit_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.yarn_cool > 0 {
            return;
        }
        self.yarn_cool = YARN_COOL;
        if input.up {
            self.throw_scarf(events);
            return;
        }
        let p = &self.player;
        let foot = ((p.y + p.h + 2.0) / TS).floor() as i32;
        let (l, r) = (((p.x + 2.0) / TS).floor() as i32, ((p.x + p.w - 2.0) / TS).floor() as i32);
        let firm = p.on_ground
            && (l..=r).any(|c| {
                let t = self.tile_at(c, foot);
                t != tile::KNIT && (is_solid(t) || is_one_way(t, self.is_night))
            });
        if !firm {
            if self.player.on_ground {
                self.show_hint("You can't knit from a bridge: start from firm ground", 160);
            }
            events.push(RealmEvent::Sfx("bump"));
            return;
        }
        let dir = if self.player.facing < 0.0 { -1 } else { 1 };
        let here = (self.pcx() / TS).floor() as i32;
        let open = |w: &Self, c: i32| matches!(w.tile_at(c, foot), tile::AIR | tile::REALM_SEA);
        let Some(c0) = (0..3).map(|k| here + dir * k).find(|&c| open(self, c)) else {
            events.push(RealmEvent::Sfx("bump"));
            return;
        };
        let mut n = 0;
        while n < KNIT_LEN && open(self, c0 + dir * n) {
            let c = c0 + dir * n;
            if c <= 1 || c >= self.cols as i32 - 2 {
                break;
            }
            let under = self.tile_at(c, foot);
            self.set_tile(c, foot, tile::KNIT);
            self.knit.push((c, foot, under));
            self.fx(fxk::DUST, c as f32 * TS + 16.0, foot as f32 * TS + 6.0, fxc::PINK, 2);
            n += 1;
        }
        while self.knit.len() > KNIT_MAX {
            self.unravel_oldest();
        }
        self.stitches += n;
        events.extend([RealmEvent::Sfx("knit"), RealmEvent::Haptic("light")]);
        if self.stitches <= 10 {
            self.show_hint("Knitted! X makes a bridge of five stitches • ▲ + X throws a scarf to a peg • Y pulls threads", 260);
        }
    }

    fn unravel_oldest(&mut self) {
        let (c, r, under) = self.knit.remove(0);
        if self.tile_at(c, r) == tile::KNIT {
            self.set_tile(c, r, under);
            self.fx(fxk::DUST, c as f32 * TS + 16.0, r as f32 * TS + 6.0, fxc::CREAM, 2);
        }
    }

    fn drop_scarf(&mut self) {
        for (c, r) in std::mem::take(&mut self.scarf) {
            if self.tile_at(c, r) == tile::SCARF {
                self.set_tile(c, r, tile::AIR);
            }
        }
    }

    fn throw_scarf(&mut self, events: &mut Vec<RealmEvent>) {
        let here = (self.pcx() / TS).floor() as i32;
        let body = ((self.player.y + self.player.h - 2.0) / TS).floor() as i32;
        let dir = if self.player.facing < 0.0 { -1 } else { 1 };
        let peg = [here, here + dir, here - dir].into_iter().find_map(|c| {
            for r in (body - SCARF_REACH..body).rev() {
                match self.tile_at(c, r) {
                    tile::PEG => return Some((c, r)),
                    tile::AIR | tile::SCARF => {}
                    _ => return None,
                }
            }
            None
        });
        let Some((c, top)) = peg else {
            self.show_hint("No peg overhead: ▲ + X needs a wooden peg to hang the scarf from", 160);
            events.push(RealmEvent::Sfx("bump"));
            return;
        };
        self.drop_scarf();
        for r in top + 1..=body {
            if self.tile_at(c, r) == tile::AIR {
                self.set_tile(c, r, tile::SCARF);
                self.scarf.push((c, r));
            }
        }
        self.scarves += 1;
        self.fx(fxk::DUST, c as f32 * TS + 16.0, top as f32 * TS + 20.0, fxc::PINK, 6);
        events.extend([RealmEvent::Sfx("scarf"), RealmEvent::Haptic("light")]);
        if self.scarves <= 2 {
            self.show_hint("The scarf holds! Climb it with ▲ and jump off with A", 220);
        }
    }

    /// Y: throw a thread (▲ + Y upwards) and pull on the first thing it catches
    pub(super) fn pull_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.thread_timer > 0 {
            return;
        }
        let (x0, y0) = (self.pcx(), self.pcy());
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        let (ux, uy) = if input.up { (0.0, -1.0) } else { (dir, 0.0) };
        self.thread_timer = THREAD_TIME;
        events.push(RealmEvent::Sfx("thread"));
        let mut d = 0.0;
        let (mut x, mut y) = (x0, y0);
        while d < THREAD_REACH {
            d += 6.0;
            (x, y) = (x0 + ux * d, y0 + uy * d);
            let (c, r) = ((x / TS).floor() as i32, (y / TS).floor() as i32);
            if self.thread_on_tangle(events, x, y) {
                break;
            }
            if let Some(i) = self.critter_at(x, y, 4.0) {
                self.damage_enemy(events, i, 1, -dir);
                break;
            }
            let t = self.tile_at(c, r);
            if t == tile::LOOSE {
                self.clear_block(c, r, tile::LOOSE, fxc::PINK);
                self.unravels += 1;
                self.text(x, y - 16.0, "UNRAVELED!", fxc::PINK);
                events.extend([RealmEvent::Sfx("unravel"), RealmEvent::Haptic("medium")]);
                break;
            }
            if t == tile::LOCK {
                self.knobs_pulled += 1;
                self.open_lock(events, c, r, "THREAD KNOB!", "knob");
                break;
            }
            if is_solid(t) {
                break;
            }
        }
        self.thread = [x0, y0, x, y];
    }

    fn thread_on_tangle(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32) -> bool {
        let ph = self.foe_phase();
        let Some(g) = self.guardian.as_mut() else {
            return false;
        };
        if g.kind != GuardianKind::KingTangle
            || !g.active
            || g.defeated
            || x < g.x - 4.0
            || x > g.x + g.w + 4.0
            || y < g.y - 8.0
            || y > g.y + g.h
        {
            return false;
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        if g.state != LOOSE_END {
            if g.stun <= 0 {
                self.text(gx, gy - 14.0, "NO LOOSE END YET!", fxc::WHITE);
                events.push(RealmEvent::Sfx("bump"));
            }
        } else if self.tangle_pulls > 1 {
            self.tangle_pulls -= 1;
            g.state = AWAY;
            g.state_timer = 0;
            self.text(gx, gy - 14.0, "HALF UNRAVELED!", fxc::PINK);
            self.fx(fxk::DEBRIS, gx, gy + 20.0, fxc::RED, 14);
            events.extend([RealmEvent::Sfx("unravel"), RealmEvent::Haptic("medium")]);
            self.show_hint("One more pull! Wait for its loose end to come out again", 180);
        } else {
            self.daze_foe(events, DAZE[ph], "ALL UNRAVELED!", "unravel");
            self.tangle_falls += 1;
            if self.tangle_falls == 1 {
                self.show_hint("It fell apart! Stomp King Tangle before it winds itself up again", 220);
            }
        }
        true
    }

    /// Knocks the guardian over: open to one stomp for `stun` frames
    pub(super) fn daze_foe(&mut self, events: &mut Vec<RealmEvent>, stun: i32, text: &'static str, sfx: &'static str) {
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.state == DAZED {
            return;
        }
        g.state = DAZED;
        g.state_timer = 0;
        g.stun = stun;
        g.vx = 0.0;
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        // Its shots vanish, so the way to the stomp is clear
        self.projectiles.retain(|p| p.player_owned);
        self.shake = self.shake.max(6.0);
        self.text(gx, gy - 14.0, text, fxc::YELLOW);
        self.fx(fxk::DEBRIS, gx, gy + 20.0, fxc::CREAM, 18);
        events.extend([RealmEvent::Sfx(sfx), RealmEvent::Haptic("heavy")]);
    }

    fn update_tangle(&mut self, events: &mut Vec<RealmEvent>) {
        let ph = self.foe_phase();
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::KingTangle || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let floor = G as f32 * TS;
        let (lo, hi) = (ARENA_L as f32 * TS, (ARENA_R + 1) as f32 * TS - g.w);
        let px = self.pcx();
        let side = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
        let (mut bump, mut wave) = (false, false);
        if self.tangle_pulls == 0 {
            self.tangle_pulls = 1 + ph as i32;
        }
        if g.state != LEAP {
            g.y = floor - g.h;
        }
        let next = |g: &mut Guardian, s: u8| {
            g.state = s;
            g.state_timer = 0;
        };
        match g.state {
            READY => {
                self.tangle_dir = side;
                if g.state_timer >= READY_TIME[ph] {
                    self.tangle_bumps = 0;
                    next(&mut g, ROLL);
                    events.push(RealmEvent::Sfx("yarn_roll"));
                }
            }
            ROLL => {
                g.stun = 0;
                g.x += self.tangle_dir * ROLL_SPEED[ph];
                if g.x <= lo || g.x >= hi {
                    g.x = g.x.clamp(lo, hi);
                    self.tangle_dir = -self.tangle_dir;
                    self.tangle_bumps += 1;
                    bump = true;
                    if self.tangle_bumps >= 2 - ph as i32 {
                        next(&mut g, if ph == 1 { LEAP } else { LOOSE_END });
                        // Committed: it lands where you are now
                        let want = (px - g.w * 0.5).clamp(lo, hi) - g.x;
                        g.vx = want.clamp(-420.0, 420.0) / LEAP_TIME as f32;
                    }
                }
            }
            LEAP => {
                let t = g.state_timer as f32 / LEAP_TIME as f32;
                g.x = (g.x + g.vx).clamp(lo, hi);
                g.y = floor - g.h - 140.0 * 4.0 * t * (1.0 - t).max(0.0);
                if g.state_timer >= LEAP_TIME {
                    g.y = floor - g.h;
                    g.vx = 0.0;
                    next(&mut g, LOOSE_END);
                    wave = true;
                }
            }
            LOOSE_END => {
                self.tangle_dir = side;
                if g.state_timer >= LOOSE_TIME[ph] {
                    next(&mut g, READY);
                }
            }
            AWAY => {
                g.x = (g.x - side * 3.4).clamp(lo, hi);
                if g.state_timer >= 50 {
                    next(&mut g, READY);
                }
            }
            DAZED => {
                g.stun = (g.stun - 1).max(0);
                if g.stun == 0 {
                    next(&mut g, RECOVER);
                    self.tangle_pulls = 1 + ph as i32;
                    events.push(RealmEvent::Sfx("yarn_roll"));
                }
            }
            RECOVER if g.state_timer < RECOVER_TIME[ph] => {
                // Winds itself up while it rolls away from you
                if g.state_timer > 24 {
                    g.x = (g.x - side * 1.6).clamp(lo, hi);
                }
            }
            _ => next(&mut g, READY),
        }
        let gx = g.x + g.w * 0.5;
        let rolling = g.state == ROLL && g.state_timer % 8 == 0;
        self.guardian = Some(g);
        if rolling {
            self.fx(fxk::DUST, gx, floor - 4.0, fxc::PINK, 2);
        }
        if bump {
            self.shake = self.shake.max(5.0);
            self.fx(fxk::DUST, gx, floor - 10.0, fxc::CREAM, 10);
            events.extend([RealmEvent::Sfx("stomp"), RealmEvent::Haptic("medium")]);
        }
        if wave {
            self.foe_waves(events, gx, floor, fxc::PINK);
        }
    }

    /// Two shots along the floor, one each way
    pub(super) fn foe_waves(&mut self, events: &mut Vec<RealmEvent>, gx: f32, floor: f32, color: u8) {
        for dir in [-1.0, 1.0] {
            self.spawn_enemy_shot(ProjectileKind::BossOrb, gx + dir * 34.0, floor - 10.0, dir * 4.6, 0.0, color);
        }
        self.shake = self.shake.max(6.0);
        self.fx(fxk::RING, gx, floor - 4.0, color, 24);
        events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("medium")]);
    }

    pub(super) fn update_yarn(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Yarn {
            return;
        }
        self.yarn_cool = (self.yarn_cool - 1).max(0);
        self.thread_timer = (self.thread_timer - 1).max(0);
        self.update_tangle(events);
    }

    /// On travel and respawn everything you knitted unravels
    pub(super) fn yarn_reset(&mut self) {
        while !self.knit.is_empty() {
            self.unravel_oldest();
        }
        self.drop_scarf();
        self.yarn_cool = 0;
        self.thread_timer = 0;
        self.tangle_pulls = 0;
        self.tangle_bumps = 0;
    }

    /// Debug 35 (R-39): 0 knits, 1 throws the scarf, 2 pulls ahead, 3 King Tangle falls apart
    pub fn debug_yarn(&mut self, arg: u32) -> i32 {
        if self.realm != RealmId::Yarn || arg > 3 {
            return 0;
        }
        let mut ev = Vec::new();
        self.yarn_cool = 0;
        self.thread_timer = 0;
        match arg {
            0 => self.knit_tool(&mut ev, RealmInput::default()),
            1 => self.knit_tool(&mut ev, RealmInput { up: true, ..Default::default() }),
            2 => self.pull_tool(&mut ev, RealmInput::default()),
            _ => self.daze_foe(&mut ev, DAZE[0], "ALL UNRAVELED!", "unravel"),
        }
        1
    }
}
