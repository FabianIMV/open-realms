// ============================================================================
// R-41 FOSSIL HOLLOW: a canyon of bones, ferns and tar, and Pip, a little
// horned dinosaur that hatched in Rumbo's backpack.
//  - Y hatches Pip and hops on (it needs two rows of room). Pip runs faster,
//    wades through the tar, and takes a blow for you (then it hides in its egg
//    for a while). Y again hops off with a leap, even in mid-air.
//  - X on Pip: head down and charge. It smashes boulders and bowls critters
//    over.
//  - On foot X throws a pebble (▲ + X upwards): it rings the bone chimes (LOCK),
//    which open their rib gates for good. And only on foot do you fit in the
//    burrows, one row high.
//  - Old Bonehorn charges until its horns stick in the wall. Ram it with Pip
//    then: it falls to pieces, open to one stomp. In phase 2 it charges twice,
//    brings rocks down and takes two rams.
// Riding is never saved: you are on foot after travel, respawn and loading.
// ============================================================================

use crate::types::*;

use super::beyond::{DAZED, RECOVER};
use super::RealmEvent;

/// Rumbo on foot, and Rumbo on Pip
const ON_FOOT: (f32, f32) = (20.0, 28.0);
pub const ON_PIP: (f32, f32) = (28.0, 58.0);
pub const CHARGE_SPEED: f32 = 9.0;
const CHARGE_TIME: i32 = 24;
const CHARGE_COOL: i32 = 34;
/// The leap when you hop off
const LEAP_V: f32 = 11.4;
/// Frames Pip hides in its egg after a blow
pub const SPOOK_TIME: i32 = 180;
const PEBBLE_COOL: i32 = 16;

/// Old Bonehorn's pit
pub const G: i32 = 43;
pub const ARENA_L: i32 = 236;
pub const ARENA_R: i32 = 272;
pub const BONE_W: f32 = 88.0;
pub const BONE_H: f32 = 56.0;
const STALK: u8 = 0;
const PAW: u8 = 1;
const CHARGE: u8 = 2;
/// Its horns are stuck in the wall: ram it
pub const STUCK: u8 = 5;
const STALK_TIME: [i32; 2] = [100, 70];
const PAW_TIME: [i32; 2] = [46, 36];
const SPEED: [f32; 2] = [5.6, 6.6];
const STUCK_TIME: [i32; 2] = [140, 120];
const DAZE: [i32; 2] = [210, 160];
const RECOVER_TIME: [i32; 2] = [90, 70];

impl RealmWorld {
    /// How fast you can go on Pip
    pub(super) fn pip_speed(&self, run: bool) -> f32 {
        let p = &self.player;
        let t = self.tile_at((self.pcx() / TS).floor() as i32, ((p.y + p.h - 4.0) / TS).floor() as i32);
        if t == tile::REALM_SEA {
            2.8
        } else if run {
            6.4
        } else {
            4.4
        }
    }

    /// Changes the size of the player keeping `y` (the head) or the feet
    fn resize_rider(&mut self, (w, h): (f32, f32), keep_head: bool) {
        let cx = self.pcx();
        let p = &mut self.player;
        p.x = cx - w * 0.5;
        if !keep_head {
            p.y += p.h - h;
        }
        p.w = w;
        p.h = h;
    }

    /// Y: hop on Pip, or off with a leap
    pub(super) fn pip_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.pip_on {
            let (x, y) = (self.pcx(), self.player.y + self.player.h);
            self.resize_rider(ON_FOOT, true);
            self.pip_on = false;
            self.pip_charge = 0;
            self.pip_cool = 30;
            self.pip_leaps += 1;
            let p = &mut self.player;
            p.vy = -LEAP_V;
            p.on_ground = false;
            p.climbing = false;
            p.slamming = false;
            p.jump_rising = false;
            self.fx(fxk::DUST, x, y - 10.0, fxc::CREAM, 8);
            events.extend([RealmEvent::Sfx("pip_leap"), RealmEvent::Haptic("light")]);
            return;
        }
        if self.pip_cool > 0 {
            if self.pip_cool > 30 {
                self.show_hint("Pip is still hiding in its egg: give it a moment", 120);
            }
            events.push(RealmEvent::Sfx("bump"));
            return;
        }
        if !self.player.on_ground {
            return;
        }
        let (w, h) = ON_PIP;
        let feet = self.player.y + self.player.h;
        let cx = self.pcx();
        let spot = [0.0, 5.0, -5.0, 10.0, -10.0].into_iter().find(|d| self.box_free(cx + d - w * 0.5, feet - h, w, h));
        let Some(d) = spot else {
            self.show_hint("Pip doesn't fit here: it needs more room overhead", 140);
            events.push(RealmEvent::Sfx("bump"));
            return;
        };
        self.player.x += d;
        self.resize_rider(ON_PIP, false);
        self.pip_on = true;
        self.pip_rides += 1;
        self.fx(fxk::DEBRIS, cx, feet - 12.0, fxc::CREAM, 10);
        events.extend([RealmEvent::Sfx("pip_call"), RealmEvent::Haptic("medium")]);
        if self.pip_rides <= 2 {
            self.show_hint("You're riding Pip! X charges and smashes boulders • Y hops off with a leap • tar doesn't bother it", 280);
        }
    }

    /// Back on foot without a leap
    fn pip_away(&mut self) {
        if self.pip_on {
            self.resize_rider(ON_FOOT, false);
            self.pip_on = false;
        }
        self.pip_charge = 0;
    }

    /// Pip takes the blow: it hides in its egg and you jump clear, unhurt
    pub(super) fn pip_spooked(&mut self, events: &mut Vec<RealmEvent>) {
        let (x, y) = (self.pcx(), self.player.y + self.player.h);
        self.resize_rider(ON_FOOT, true);
        self.pip_on = false;
        self.pip_charge = 0;
        self.pip_cool = SPOOK_TIME;
        self.player.vy = -8.0;
        self.player.on_ground = false;
        self.player.slamming = false;
        self.player.invuln = self.hurt_mercy();
        self.fx(fxk::DEBRIS, x, y - 14.0, fxc::CREAM, 12);
        self.text(x, y - 60.0, "PIP HID IN ITS EGG!", fxc::ORANGE);
        events.extend([RealmEvent::Sfx("pip_hide"), RealmEvent::Haptic("heavy")]);
    }

    /// X on Pip: charge
    pub(super) fn charge_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.pip_charge_cool > 0 {
            return;
        }
        self.pip_charge = CHARGE_TIME;
        self.pip_charge_cool = CHARGE_COOL;
        events.extend([RealmEvent::Sfx("pip_charge"), RealmEvent::Haptic("light")]);
    }

    /// X on foot: throw a pebble
    pub(super) fn pebble_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.pebble_cool > 0 {
            return;
        }
        self.pebble_cool = PEBBLE_COOL;
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        let (vx, vy) = if input.up { (0.0, -11.0) } else { (dir * 7.5, -2.6) };
        self.pebbles.push(Toss { x: self.pcx(), y: self.pcy() - 4.0, vx, vy, life: 90 });
        events.push(RealmEvent::Sfx("pebble"));
    }

    fn update_pebbles(&mut self, events: &mut Vec<RealmEvent>) {
        let mut i = 0;
        while i < self.pebbles.len() {
            let mut s = self.pebbles[i];
            s.life -= 1;
            s.vy += 0.24;
            s.x += s.vx;
            s.y += s.vy;
            let (c, r) = ((s.x / TS).floor() as i32, (s.y / TS).floor() as i32);
            let t = self.tile_at(c, r);
            let mut done = s.life <= 0;
            if t == tile::LOCK {
                self.chimes_rung += 1;
                self.open_lock(events, c, r, "BONE CHIME!", "bone_chime");
                done = true;
            } else if is_solid(t) || is_hazard_sea(t) {
                self.fx(fxk::DUST, s.x, s.y, fxc::STONE, 4);
                events.push(RealmEvent::Sfx("pebble_hit"));
                done = true;
            } else if let Some(k) = self.critter_at(s.x, s.y, 4.0) {
                self.damage_enemy(events, k, 1, s.vx.signum());
                done = true;
            } else if self.guardian.as_ref().is_some_and(|g| {
                g.active && !g.defeated && s.x > g.x && s.x < g.x + g.w && s.y > g.y && s.y < g.y + g.h
            }) {
                self.fx(fxk::SPARKLE, s.x, s.y, fxc::WHITE, 4);
                events.push(RealmEvent::Sfx("pebble_hit"));
                done = true;
            }
            if done {
                self.pebbles.swap_remove(i);
            } else {
                self.pebbles[i] = s;
                i += 1;
            }
        }
    }

    /// What Pip's horns run into while it charges
    fn update_charge(&mut self, events: &mut Vec<RealmEvent>) {
        if self.pip_charge <= 0 {
            return;
        }
        self.pip_charge -= 1;
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        let p = &self.player;
        let front = if dir > 0.0 { p.x + p.w + 8.0 } else { p.x - 8.0 };
        let (r0, r1) = (((p.y + 4.0) / TS).floor() as i32, ((p.y + p.h - 4.0) / TS).floor() as i32);
        let c = (front / TS).floor() as i32;
        let feet = p.y + p.h;
        if self.pip_charge % 3 == 0 {
            self.fx(fxk::DUST, front - dir * 40.0, feet - 4.0, fxc::BROWN, 2);
        }
        for r in r0..=r1 {
            if self.tile_at(c, r) == tile::BOULDER {
                self.clear_block(c, r, tile::BOULDER, fxc::STONE);
                self.boulders_smashed += 1;
                self.shake = self.shake.max(5.0);
                self.text(front, r as f32 * TS - 10.0, "SMASH!", fxc::ORANGE);
                events.extend([RealmEvent::Sfx("boulder_smash"), RealmEvent::Haptic("heavy")]);
                break;
            }
        }
        // Old Bonehorn, with its horns in the wall
        let ph = self.foe_phase();
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        let p = &self.player;
        let hit = g.kind == GuardianKind::Bonehorn
            && g.active
            && !g.defeated
            && g.state == STUCK
            && p.x + p.w + 10.0 > g.x
            && p.x - 10.0 < g.x + g.w
            && p.y + p.h > g.y
            && p.y < g.y + g.h;
        if !hit {
            return;
        }
        self.pip_charge = 0;
        self.player.vx = -dir * 5.0;
        self.player.vy = -4.0;
        if self.bone_rams > 1 {
            self.bone_rams -= 1;
            g.state = STALK;
            g.state_timer = 0;
            let (gx, gy) = (g.x + g.w * 0.5, g.y);
            self.shake = self.shake.max(6.0);
            self.text(gx, gy - 14.0, "CRACKED!", fxc::ORANGE);
            self.fx(fxk::DEBRIS, gx, gy + 20.0, fxc::CREAM, 12);
            events.extend([RealmEvent::Sfx("boulder_smash"), RealmEvent::Haptic("heavy")]);
            self.show_hint("Its ribs cracked! One more ram the next time it gets stuck", 180);
        } else {
            self.daze_foe(events, DAZE[ph], "FELL TO PIECES!", "bone_fall");
            self.bone_falls += 1;
            if self.bone_falls == 1 {
                self.show_hint("Old Bonehorn fell to pieces! Stomp it before it puts itself together", 220);
            }
        }
    }

    fn update_bonehorn(&mut self, events: &mut Vec<RealmEvent>) {
        let ph = self.foe_phase();
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::Bonehorn || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let floor = G as f32 * TS;
        let (lo, hi) = (ARENA_L as f32 * TS, (ARENA_R + 1) as f32 * TS - g.w);
        let px = self.pcx();
        let side = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
        let mut crash = false;
        if self.bone_rams == 0 {
            self.bone_rams = 1 + ph as i32;
        }
        let next = |g: &mut Guardian, s: u8| {
            g.state = s;
            g.state_timer = 0;
        };
        g.y = floor - g.h;
        match g.state {
            STALK => {
                g.stun = 0;
                self.bone_dir = side;
                self.bone_charges = 0;
                g.x = (g.x + side * 1.2).clamp(lo, hi);
                if g.state_timer >= STALK_TIME[ph] {
                    next(&mut g, PAW);
                    events.push(RealmEvent::Sfx("bone_rattle"));
                }
            }
            PAW => {
                self.bone_dir = side;
                if g.state_timer >= PAW_TIME[ph] {
                    self.bone_charges += 1;
                    next(&mut g, CHARGE);
                    events.push(RealmEvent::Sfx("boss_roar"));
                }
            }
            CHARGE => {
                g.x += self.bone_dir * SPEED[ph];
                if g.x <= lo || g.x >= hi {
                    g.x = g.x.clamp(lo, hi);
                    crash = true;
                    if ph == 1 && self.bone_charges < 2 {
                        // Phase 2: it turns round and comes back first
                        next(&mut g, PAW);
                        events.push(RealmEvent::Sfx("bone_rattle"));
                    } else {
                        next(&mut g, STUCK);
                    }
                }
            }
            STUCK => {
                if g.state_timer >= STUCK_TIME[ph] {
                    next(&mut g, STALK);
                }
            }
            DAZED => {
                g.stun = (g.stun - 1).max(0);
                if g.stun == 0 {
                    next(&mut g, RECOVER);
                    self.bone_rams = 1 + ph as i32;
                    events.push(RealmEvent::Sfx("bone_rattle"));
                }
            }
            RECOVER if g.state_timer < RECOVER_TIME[ph] => {}
            _ => next(&mut g, STALK),
        }
        let gx = g.x + g.w * 0.5;
        self.guardian = Some(g);
        if crash {
            self.shake = self.shake.max(7.0);
            self.fx(fxk::DUST, gx + self.bone_dir * 40.0, floor - 20.0, fxc::BROWN, 14);
            events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("medium")]);
            if ph == 1 {
                // One rock where you stand and one to each side: there is room
                // between two of them
                for k in [-1.0, 0.0, 1.0] {
                    let x = px + k * 4.0 * TS;
                    if x > lo && x < hi + BONE_W {
                        self.spawn_enemy_shot(ProjectileKind::Rock, x, floor - 10.0 * TS, 0.0, 0.0, fxc::STONE);
                    }
                }
            }
        }
    }

    pub(super) fn update_fossil(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Fossil {
            return;
        }
        self.pip_cool = (self.pip_cool - 1).max(0);
        self.pip_charge_cool = (self.pip_charge_cool - 1).max(0);
        self.pebble_cool = (self.pebble_cool - 1).max(0);
        // Pip waits outside the houses
        if self.pip_on && self.home_room_at(self.pcx(), self.pcy()) >= 0 {
            self.pip_away();
        }
        self.update_charge(events);
        self.update_pebbles(events);
        self.update_bonehorn(events);
    }

    pub(crate) fn fossil_reset(&mut self) {
        self.pip_away();
        self.pip_cool = 0;
        self.pip_charge_cool = 0;
        self.pebbles.clear();
        self.pebble_cool = 0;
        self.bone_charges = 0;
        self.bone_rams = 0;
    }

    /// Debug 37 (R-41): 0 throws a pebble, 1 hops on or off Pip, 2 charges,
    /// 3 Old Bonehorn falls to pieces
    pub fn debug_fossil(&mut self, arg: u32) -> i32 {
        if self.realm != RealmId::Fossil || arg > 3 {
            return 0;
        }
        let mut ev = Vec::new();
        self.pebble_cool = 0;
        self.pip_cool = 0;
        self.pip_charge_cool = 0;
        match arg {
            0 => self.pebble_tool(&mut ev, RealmInput::default()),
            1 => self.pip_tool(&mut ev),
            2 if self.pip_on => self.charge_tool(&mut ev),
            2 => return 0,
            _ => self.daze_foe(&mut ev, DAZE[0], "FELL TO PIECES!", "bone_fall"),
        }
        1
    }
}
