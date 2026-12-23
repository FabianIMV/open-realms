// ============================================================================
// R-40 POSTMARK STATION: a sorting office as tall as a tower.
//  - X throws a stamp straight ahead (▲ + X upwards). It flies through planks
//    and mail slots and sticks to the first parcel or critter it hits.
//  - Y trades places with whatever wears your stamp, however far it is. The
//    stamp stays on, so Y again trades you back.
//  - A parcel resting on a scale (LOCK) opens its gate for good: stand on the
//    scale and trade places. You can also stand on parcels, and one that falls
//    on a critter flattens it.
//  - The Grand Franker hovers over you and presses down. Trade places with a
//    stamped parcel before it lands: the press jams, open to one stomp.
// Parcels and the stamp are never saved: they are back home on travel and
// respawn, and one left behind goes home on its own after a while.
// ============================================================================

use crate::types::*;

use super::beyond::{DAZED, RECOVER};
use super::RealmEvent;

pub const PARCEL: f32 = 28.0;
const STAMP_COOL: i32 = 14;
const STAMP_SPEED: f32 = 10.0;
/// Frames a stamp flies: 17 tiles
const STAMP_LIFE: i32 = 54;
pub const SWAP_COOL: i32 = 20;
/// Frames until a lost parcel is back on its shelf
const PARCEL_BACK: i32 = 90;
/// Frames a parcel stays away from home before the station brings it back
/// (with its stamp on), so nobody runs out of parcels
pub const PARCEL_AWAY: i32 = 900;

/// The roof of the station
pub const G: i32 = 20;
pub const ARENA_L: i32 = 128;
pub const ARENA_R: i32 = 162;
pub const FRANKER_W: f32 = 72.0;
pub const FRANKER_H: f32 = 60.0;
// (low enough to be seen under the life bar, out of reach of a jump)
const HOVER_UP: f32 = 5.5 * TS;
const HOVER: u8 = 0;
/// It has you in its sights: this is where it will come down
const AIM: u8 = 1;
const PRESS: u8 = 2;
pub const RISE: u8 = 5;
const HOVER_TIME: [i32; 2] = [96, 76];
const AIM_TIME: [i32; 2] = [44, 36];
const DAZE: [i32; 2] = [200, 160];
const RECOVER_TIME: [i32; 2] = [90, 70];

impl RealmWorld {
    /// X: throw a stamp
    pub(super) fn stamp_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.stamp_cool > 0 {
            return;
        }
        self.stamp_cool = STAMP_COOL;
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        let (vx, vy) = if input.up { (0.0, -STAMP_SPEED) } else { (dir * STAMP_SPEED, 0.0) };
        self.stamp_shots.push(Toss { x: self.pcx(), y: self.pcy(), vx, vy, life: STAMP_LIFE });
        self.stamps_thrown += 1;
        events.push(RealmEvent::Sfx("stamp_throw"));
        if self.stamps_thrown <= 2 {
            self.show_hint("Stamp a parcel or a critter with X (▲ + X upwards), then press Y to trade places with it!", 260);
        }
    }

    fn update_stamps(&mut self, events: &mut Vec<RealmEvent>) {
        let mut i = 0;
        while i < self.stamp_shots.len() {
            let mut s = self.stamp_shots[i];
            s.life -= 1;
            let mut done = s.life <= 0;
            for _ in 0..2 {
                if done {
                    break;
                }
                s.x += s.vx * 0.5;
                s.y += s.vy * 0.5;
                let t = self.tile_at((s.x / TS).floor() as i32, (s.y / TS).floor() as i32);
                if is_solid(t) && t != tile::SLOT {
                    self.fx(fxk::DUST, s.x, s.y, fxc::RED, 4);
                    events.push(RealmEvent::Sfx("stamp_miss"));
                    done = true;
                } else if let Some(k) = self.parcels.iter().position(|p| {
                    p.lost == 0 && (s.x - p.x).abs() < PARCEL * 0.5 + 5.0 && s.y > p.y - PARCEL - 5.0 && s.y < p.y + 5.0
                }) {
                    self.put_stamp(events, Stamped::Parcel(k), s.x, s.y);
                    done = true;
                } else if let Some(k) = self.critter_at(s.x, s.y, 4.0) {
                    self.put_stamp(events, Stamped::Critter(k), s.x, s.y);
                    done = true;
                } else if self.guardian.as_ref().is_some_and(|g| {
                    g.active && !g.defeated && s.x > g.x && s.x < g.x + g.w && s.y > g.y && s.y < g.y + g.h
                }) {
                    self.text(s.x, s.y - 20.0, "TOO HEAVY TO MAIL!", fxc::WHITE);
                    events.push(RealmEvent::Sfx("stamp_miss"));
                    done = true;
                }
            }
            if done {
                self.stamp_shots.swap_remove(i);
            } else {
                self.stamp_shots[i] = s;
                i += 1;
            }
        }
    }

    fn put_stamp(&mut self, events: &mut Vec<RealmEvent>, on: Stamped, x: f32, y: f32) {
        self.stamped = on;
        self.fx(fxk::RING, x, y, fxc::RED, 12);
        self.text(x, y - 22.0, "STAMPED!", fxc::RED);
        events.extend([RealmEvent::Sfx("stamped"), RealmEvent::Haptic("light")]);
    }

    /// Y: trade places with what wears the stamp
    pub(super) fn swap_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.swap_cool > 0 {
            return;
        }
        // Where it is: center and feet
        let to = match self.stamped {
            Stamped::Parcel(i) => self.parcels.get(i).filter(|p| p.lost == 0).map(|p| (p.x, p.y)),
            Stamped::Critter(i) => {
                self.enemies.get(i).filter(|e| e.alive).map(|e| (e.x + e.w * 0.5, e.y + e.h))
            }
            Stamped::Nothing => None,
        };
        let Some((tx, ty)) = to else {
            self.stamped = Stamped::Nothing;
            self.show_hint("Nothing wears your stamp: throw one at a parcel with X first", 160);
            events.push(RealmEvent::Sfx("bump"));
            return;
        };
        let (px, feet) = (self.pcx(), self.player.y + self.player.h);
        let w = self.player.w;
        let h = self.player.h;
        // Rumbo always fits where a parcel was; a flyer may be against a wall
        let Some(x) = [0.0, 6.0, -6.0].into_iter().map(|d| tx + d - w * 0.5).find(|&x| self.box_free(x, ty - h, w, h)) else {
            events.push(RealmEvent::Sfx("bump"));
            return;
        };
        match self.stamped {
            Stamped::Parcel(i) => {
                // In a one-tile gap it sits right in the middle
                let half = PARCEL * 0.5;
                let center = (px / TS).floor() * TS + TS * 0.5;
                let fits = self.box_free(px - half, feet - PARCEL, PARCEL, PARCEL);
                let p = &mut self.parcels[i];
                p.x = if fits { px } else { center };
                p.y = feet;
                p.vy = 0.0;
            }
            Stamped::Critter(i) => {
                let e = &mut self.enemies[i];
                let (nx, ny) = (px - e.w * 0.5, feet - e.h);
                // It lives here from now on (flyers move around their home)
                e.home_x += nx - e.x;
                e.home_y += ny - e.y;
                e.x = nx;
                e.y = ny;
                e.vy = 0.0;
            }
            Stamped::Nothing => {}
        }
        let p = &mut self.player;
        p.x = x;
        p.y = ty - h;
        p.vx = 0.0;
        p.vy = 0.0;
        p.slamming = false;
        p.climbing = false;
        p.on_ground = false;
        p.invuln = p.invuln.max(16);
        self.riding_parcel = None;
        self.swap_cool = SWAP_COOL;
        self.swaps += 1;
        self.fx(fxk::SPARKLE, px, feet - 14.0, fxc::RED, 10);
        self.fx(fxk::SPARKLE, tx, ty - 14.0, fxc::CREAM, 10);
        events.extend([RealmEvent::Sfx("swap"), RealmEvent::Haptic("medium")]);
        if self.swaps == 1 {
            self.show_hint("Delivered! The stamp stays on: press Y again to trade back", 220);
        }
    }

    fn update_parcels(&mut self, events: &mut Vec<RealmEvent>) {
        for i in 0..self.parcels.len() {
            let mut p = self.parcels[i];
            if p.lost > 0 {
                p.lost -= 1;
                if p.lost == 0 {
                    (p.x, p.y, p.vy, p.away) = (p.home_x, p.home_y, 0.0, 0);
                    self.fx(fxk::SPARKLE, p.x, p.y - 14.0, fxc::CREAM, 8);
                }
                self.parcels[i] = p;
                continue;
            }
            let away = (p.x - p.home_x).abs() > 2.0 || (p.y - p.home_y).abs() > 2.0;
            p.away = if away { p.away + 1 } else { 0 };
            if p.away > PARCEL_AWAY && self.riding_parcel != Some(i) {
                self.fx(fxk::SPARKLE, p.x, p.y - 14.0, fxc::CREAM, 8);
                (p.x, p.y, p.vy, p.away) = (p.home_x, p.home_y, 0.0, 0);
                self.parcels[i] = p;
                continue;
            }
            let fall = p.vy;
            p.vy = (p.vy + 0.5).min(11.0);
            let ny = p.y + p.vy;
            let r = (ny / TS).floor() as i32;
            let top = r as f32 * TS;
            let mut land = None;
            for c in [((p.x - 11.0) / TS).floor() as i32, ((p.x + 11.0) / TS).floor() as i32] {
                let t = self.tile_at(c, r);
                if is_solid(t) || (is_one_way(t, self.is_night) && p.y <= top + 1.0) {
                    land = Some(top);
                }
            }
            let mid = self.tile_at((p.x / TS).floor() as i32, ((ny - 8.0) / TS).floor() as i32);
            if let Some(top) = land {
                if fall > 4.0 {
                    self.fx(fxk::DUST, p.x, top, fxc::CREAM, 5);
                    events.push(RealmEvent::Sfx("parcel_land"));
                }
                p.y = top;
                p.vy = 0.0;
                let (c, r) = ((p.x / TS).floor() as i32, r);
                if self.tile_at(c, r) == tile::LOCK {
                    self.scales_tipped += 1;
                    self.open_lock(events, c, r, "WEIGHED!", "scale");
                }
            } else {
                p.y = ny;
                if fall > 4.0 {
                    if let Some(k) = self.critter_at(p.x, p.y, 8.0) {
                        self.damage_enemy(events, k, 2, 1.0);
                    }
                }
            }
            if is_hazard_sea(mid) || p.y > self.rows as f32 * TS {
                self.fx(fxk::SPLASH, p.x, p.y, fxc::PURPLE, 8);
                self.lose_parcel(i);
                events.push(RealmEvent::Sfx("splash"));
                continue;
            }
            self.parcels[i] = p;
        }
        match self.stamped {
            Stamped::Critter(k) if !self.enemies.get(k).is_some_and(|e| e.alive) => self.stamped = Stamped::Nothing,
            _ => {}
        }
    }

    /// Off it goes: it will be back on its shelf in a while, without the stamp
    fn lose_parcel(&mut self, i: usize) {
        self.parcels[i].lost = PARCEL_BACK;
        self.parcels[i].vy = 0.0;
        if self.stamped == Stamped::Parcel(i) {
            self.stamped = Stamped::Nothing;
        }
    }

    /// You stand on a parcel (called at the end of the physics)
    pub(super) fn parcel_land(&mut self, prev_bottom: f32, input: RealmInput) {
        self.riding_parcel = None;
        let p = &self.player;
        if p.vy < 0.0 || p.swimming || p.climbing || p.death_timer > 0 || input.down {
            return;
        }
        let feet = p.y + p.h;
        let found = self.parcels.iter().position(|b| {
            let top = b.y - PARCEL;
            b.lost == 0
                && p.x + p.w > b.x - PARCEL * 0.5 + 2.0
                && p.x < b.x + PARCEL * 0.5 - 2.0
                && prev_bottom <= top + 6.0
                && feet >= top - 0.5
                && !(p.on_ground && top > feet + 0.5)
        });
        let Some(i) = found else {
            return;
        };
        let top = self.parcels[i].y - PARCEL;
        let (x, w, h) = (self.player.x, self.player.w, self.player.h);
        if !self.box_free(x, top - h, w, h) {
            return;
        }
        let slam = self.player.slamming;
        let p = &mut self.player;
        p.y = top - h;
        p.vy = 0.0;
        p.on_ground = true;
        p.slamming = false;
        self.riding_parcel = Some(i);
        if slam {
            self.shake = self.shake.max(3.0);
        }
    }

    fn update_franker(&mut self, events: &mut Vec<RealmEvent>) {
        let ph = self.foe_phase();
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::GrandFranker || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let floor = G as f32 * TS;
        let up = floor - g.h - HOVER_UP;
        let (lo, hi) = (ARENA_L as f32 * TS, (ARENA_R + 1) as f32 * TS - g.w);
        let px = self.pcx();
        let want = (px - g.w * 0.5).clamp(lo, hi);
        let next = |g: &mut Guardian, s: u8| {
            g.state = s;
            g.state_timer = 0;
        };
        let (mut land, mut letter, mut jam) = (false, false, false);
        match g.state {
            HOVER => {
                g.stun = 0;
                g.y += (up - g.y).clamp(-4.0, 4.0);
                let speed = [3.0, 3.8][ph];
                g.x += (want - g.x).clamp(-speed, speed);
                letter = ph == 1 && g.state_timer == 34;
                if g.state_timer >= HOVER_TIME[ph] && (g.y - up).abs() < 2.0 {
                    next(&mut g, AIM);
                    events.push(RealmEvent::Sfx("press_warn"));
                }
            }
            AIM => {
                if g.state_timer >= AIM_TIME[ph] {
                    next(&mut g, PRESS);
                    g.vy = 3.0;
                }
            }
            PRESS => {
                if g.vy > 0.0 {
                    // (about 20 frames down: time to trade places when it moves)
                    g.vy += 0.5;
                    g.y += g.vy;
                    let (x0, x1, foot) = (g.x + 4.0, g.x + g.w - 4.0, g.y + g.h);
                    for i in 0..self.parcels.len() {
                        let b = self.parcels[i];
                        if b.lost > 0 || b.x + 14.0 < x0 || b.x - 14.0 > x1 || foot < b.y - PARCEL || g.y > b.y {
                            continue;
                        }
                        if self.stamped == Stamped::Parcel(i) {
                            jam = true;
                        } else {
                            self.text(b.x, b.y - 40.0, "NO STAMP!", fxc::WHITE);
                            self.fx(fxk::DEBRIS, b.x, b.y - 10.0, fxc::BROWN, 10);
                        }
                        self.lose_parcel(i);
                    }
                    if foot >= floor {
                        g.vy = 0.0;
                        g.state_timer = 0;
                        land = !jam;
                    }
                    g.y = g.y.min(floor - g.h);
                } else if g.state_timer >= 34 {
                    next(&mut g, RISE);
                }
            }
            RISE => {
                g.y = (g.y - 4.5).max(up);
                if g.y <= up {
                    // Phase 2: it presses twice in a row
                    self.franker_presses += 1;
                    let again = ph == 1 && self.franker_presses % 2 == 1;
                    next(&mut g, HOVER);
                    if again {
                        g.state_timer = HOVER_TIME[ph] - 40;
                    }
                }
            }
            DAZED => {
                g.y = (g.y + 8.0).min(floor - g.h);
                g.stun = (g.stun - 1).max(0);
                if g.stun == 0 {
                    next(&mut g, RECOVER);
                }
            }
            RECOVER if g.state_timer < RECOVER_TIME[ph] => {
                g.y = (g.y - 3.0).max(up);
            }
            _ => next(&mut g, HOVER),
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h);
        self.guardian = Some(g);
        if jam {
            self.franker_jams += 1;
            self.daze_foe(events, DAZE[ph], "PRESS JAMMED!", "press_jam");
            if self.franker_jams == 1 {
                self.show_hint("Jammed! Stomp the Grand Franker while its press is stuck", 220);
            }
        } else if land {
            if ph == 1 {
                self.foe_waves(events, gx, floor, fxc::PURPLE);
            } else {
                self.shake = self.shake.max(6.0);
                self.fx(fxk::DUST, gx, floor - 4.0, fxc::CREAM, 14);
                events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("medium")]);
            }
        }
        if letter {
            self.spawn_enemy_shot(ProjectileKind::PaperDart, gx, gy, 0.0, 2.4, fxc::WHITE);
            events.push(RealmEvent::Sfx("boss_shot"));
        }
    }

    pub(super) fn update_post(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Post {
            return;
        }
        self.stamp_cool = (self.stamp_cool - 1).max(0);
        self.swap_cool = (self.swap_cool - 1).max(0);
        self.update_stamps(events);
        self.update_parcels(events);
        self.update_franker(events);
    }

    /// On travel and respawn the parcels are back on their shelves
    pub(crate) fn post_reset(&mut self) {
        for p in &mut self.parcels {
            (p.x, p.y, p.vy, p.lost, p.away) = (p.home_x, p.home_y, 0.0, 0, 0);
        }
        self.stamp_shots.clear();
        self.stamped = Stamped::Nothing;
        self.riding_parcel = None;
        self.stamp_cool = 0;
        self.swap_cool = 0;
        self.franker_presses = 0;
    }

    /// Debug 36 (R-40): 0 throws a stamp, 1 stamps the nearest parcel,
    /// 2 trades places, 3 the Grand Franker jams
    pub fn debug_post(&mut self, arg: u32) -> i32 {
        if self.realm != RealmId::Post || arg > 3 {
            return 0;
        }
        let mut ev = Vec::new();
        self.stamp_cool = 0;
        self.swap_cool = 0;
        match arg {
            0 => self.stamp_tool(&mut ev, RealmInput::default()),
            1 => {
                let (x, y) = (self.pcx(), self.pcy());
                let d = |p: &Parcel| (p.x - x).hypot(p.y - y);
                let Some(i) = (0..self.parcels.len()).min_by(|&a, &b| d(&self.parcels[a]).total_cmp(&d(&self.parcels[b]))) else {
                    return 0;
                };
                self.stamped = Stamped::Parcel(i);
            }
            2 => self.swap_tool(&mut ev),
            _ => self.daze_foe(&mut ev, DAZE[0], "PRESS JAMMED!", "press_jam"),
        }
        1
    }
}
