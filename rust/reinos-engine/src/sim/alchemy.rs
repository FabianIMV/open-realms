// ============================================================================
// R-38 ALCHEMIST'S CELLAR: emerald-lit stone cellar, bubbling acid vats and
// fizzing elixirs.
//  - X tosses an arcing Transmute Flask:
//      * Splashing ACID_POOL crystallizes the connected acid surface into
//        solid walkable SALT_CRUST!
//      * Lights CAULDRON into CAULDRON_LIT and opens its linked RUNE_GATE.
//      * Splashes critters (1 damage).
//      * Tossed into the Grand Alembic while its lid is open, makes it foam
//        over and tip dizzy onto the flagstones to be stomped.
//  - Y sips a Fizz Boost: launches Rumbo upward with an effervescent emerald
//    burst (once per jump, refreshes whenever you touch ground).
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Floor row of the laboratory, the deepest cellar
pub const G: i32 = 78;
pub const ARENA_L: i32 = 240;
pub const ARENA_R: i32 = 286;
pub const ALEMBIC_C: i32 = 264;
pub const ALEMBIC_W: f32 = 64.0;
pub const ALEMBIC_H: f32 = 54.0;
pub const ALEMBIC_DAZE: [i32; 2] = [220, 170];
/// Frames of each step of the Alembic's fight, by phase: it strides, its lid
/// rattles, it opens (the only time a flask gets in) and, once stomped, gets up
pub const ALEMBIC_STRIDE: [i32; 2] = [90, 62];
pub const ALEMBIC_RATTLE: [i32; 2] = [36, 30];
pub const ALEMBIC_OPEN: [i32; 2] = [76, 70];
pub const ALEMBIC_RECOVER: [i32; 2] = [100, 80];
/// The leap of phase 2: its frames in the air
const ALEMBIC_LEAP: i32 = 46;

const STRIDE: u8 = 0;
const OPEN: u8 = 1;
const DAZED: u8 = 3;
/// Getting back up after a stomp: it hurts nobody and nothing hurts it
pub(super) const RECOVER: u8 = 4;
const RATTLE: u8 = 5;
const LEAP: u8 = 6;

pub const LINK_CAULDRON: u8 = 13;

pub const FLASK_COOL: i32 = 16;

impl RealmWorld {
    // ------------------------------------------------------------------
    // X: toss Transmute Flask; Y: Fizz Boost
    // ------------------------------------------------------------------

    pub(super) fn flask_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.flask_cool > 0 {
            return;
        }
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        if self.flasks.len() >= 5 {
            self.flasks.remove(0);
        }
        self.flasks.push(AlchemyFlask {
            x: self.pcx() + dir * 10.0,
            y: self.pcy() - 8.0,
            vx: dir * 6.0,
            vy: -4.4,
            life: 80,
        });
        self.flask_cool = FLASK_COOL;
        self.flasks_thrown += 1;
        events.push(RealmEvent::Sfx("flask_toss"));
        if self.flasks_thrown <= 2 {
            self.show_hint(
                "Transmute Flask (X): turns green acid pools into solid Salt Crust and lights bronze cauldrons!",
                240,
            );
        }
    }

    pub(super) fn fizz_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.fizz_used {
            return;
        }
        self.fizz_used = true;
        self.fizz_timer = 18;
        self.fizz_boosts += 1;
        self.player.vy = -9.6;
        self.player.on_ground = false;
        let (px, py) = (self.pcx(), self.player.y + self.player.h);
        self.fx(fxk::RING, px, py, fxc::MINT, 14);
        self.fx(fxk::SPARKLE, px, py, fxc::GREEN, 10);
        events.extend([RealmEvent::Sfx("fizz_boost"), RealmEvent::Haptic("light")]);
        if self.fizz_boosts <= 2 {
            self.show_hint("Fizz Boost (Y): lifts you high in mid-air and refreshes whenever you land!", 240);
        }
    }

    // ------------------------------------------------------------------
    // Per-frame update
    // ------------------------------------------------------------------

    pub(super) fn update_alchemy(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Alchemy {
            return;
        }
        if self.flask_cool > 0 {
            self.flask_cool -= 1;
        }
        if self.fizz_timer > 0 {
            self.fizz_timer -= 1;
        }
        if self.player.on_ground {
            self.fizz_used = false;
        }

        // Update arcing flasks
        let mut i = 0;
        while i < self.flasks.len() {
            let mut f = self.flasks[i];
            f.x += f.vx;
            f.y += f.vy;
            f.vy += 0.24;
            f.life -= 1;
            let mut hit = f.life <= 0;

            if !hit {
                let c = (f.x / TS).floor() as i32;
                let r = (f.y / TS).floor() as i32;
                let t = self.tile_at(c, r);
                if t == tile::ACID_POOL {
                    self.cure_acid_surface(events, c, r);
                    hit = true;
                } else if t == tile::CAULDRON {
                    self.light_cauldron(events, c, r);
                    hit = true;
                } else if is_solid(t) {
                    // Check if acid sits immediately below or beside the splash
                    if self.tile_at(c, r - 1) == tile::ACID_POOL {
                        self.cure_acid_surface(events, c, r - 1);
                    } else if self.tile_at(c, r + 1) == tile::ACID_POOL {
                        self.cure_acid_surface(events, c, r + 1);
                    }
                    self.fx(fxk::SPLASH, f.x, f.y, fxc::MINT, 8);
                    events.push(RealmEvent::Sfx("flask_splash"));
                    hit = true;
                }
            }

            if !hit {
                for ei in 0..self.enemies.len() {
                    let e = &self.enemies[ei];
                    if !e.alive || e.hurt_timer > 0 {
                        continue;
                    }
                    if f.x > e.x - 4.0 && f.x < e.x + e.w + 4.0 && f.y > e.y - 4.0 && f.y < e.y + e.h + 4.0 {
                        let dir = if f.vx >= 0.0 { 1.0 } else { -1.0 };
                        self.damage_enemy(events, ei, 1, dir);
                        self.fx(fxk::SPLASH, f.x, f.y, fxc::MINT, 10);
                        events.push(RealmEvent::Sfx("flask_splash"));
                        hit = true;
                        break;
                    }
                }
            }

            // Into the Grand Alembic: only while its lid is open
            if !hit {
                let hit_boss = self.guardian.as_ref().is_some_and(|g| {
                    g.kind == GuardianKind::GrandAlembic
                        && g.active
                        && !g.defeated
                        && g.state != DAZED
                        && f.x > g.x - 6.0
                        && f.x < g.x + g.w + 6.0
                        // (an open mouth also swallows what falls from just above)
                        && f.y > g.y - if g.state == OPEN { 44.0 } else { 6.0 }
                        && f.y < g.y + g.h + 6.0
                });
                if hit_boss {
                    self.flask_hits_alembic(events, f.x, f.y);
                    hit = true;
                }
            }

            if hit {
                self.flasks.swap_remove(i);
            } else {
                self.flasks[i] = f;
                i += 1;
            }
        }

        self.update_alembic(events);
    }

    /// Crystallizes the connected top row of an ACID_POOL vat into solid SALT_CRUST
    fn cure_acid_surface(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        // Find top acid row in column c
        let mut top = r;
        while self.tile_at(c, top - 1) == tile::ACID_POOL {
            top -= 1;
        }
        let mut c0 = c;
        while self.tile_at(c0 - 1, top) == tile::ACID_POOL {
            c0 -= 1;
        }
        let mut c1 = c;
        while self.tile_at(c1 + 1, top) == tile::ACID_POOL {
            c1 += 1;
        }
        let mut cured = 0;
        for cc in c0..=c1 {
            if self.tile_at(cc, top) == tile::ACID_POOL {
                self.set_tile(cc, top, tile::SALT_CRUST);
                self.fx(fxk::SPARKLE, cc as f32 * TS + 16.0, top as f32 * TS + 8.0, fxc::GOLD, 3);
                cured += 1;
            }
        }
        if cured > 0 {
            self.acid_cured += 1;
            let mx = (c0 + c1) as f32 * 0.5 * TS + 16.0;
            self.text(mx, top as f32 * TS - 12.0, "SALT CRUST!", fxc::GOLD);
            events.extend([RealmEvent::Sfx("acid_cure"), RealmEvent::Haptic("medium")]);
        }
    }

    fn light_cauldron(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        self.set_tile(c, r, tile::CAULDRON_LIT);
        self.cauldrons_lit += 1;
        self.fx(fxk::RING, x, y, fxc::GOLD, 18);
        self.text(x, y - 16.0, "CAULDRON LIT!", fxc::GOLD);
        events.extend([RealmEvent::Sfx("cauldron_lit"), RealmEvent::Haptic("medium")]);
        for k in 0..self.links.len() {
            let l = self.links[k];
            if l.kind == LINK_CAULDRON && l.c == c && l.r == r {
                for rr in l.r0..=l.r1 {
                    for cc in l.c0..=l.c1 {
                        if self.tile_at(cc, rr) == tile::RUNE_GATE {
                            self.set_tile(cc, rr, tile::AIR);
                            self.fx(fxk::SPARKLE, cc as f32 * TS + 16.0, rr as f32 * TS + 16.0, fxc::MINT, 4);
                        }
                    }
                }
                events.push(RealmEvent::Sfx("gate_open"));
            }
        }
    }

    fn alembic_phase(&self) -> usize {
        (self.fury || self.guardian.as_ref().is_some_and(|g| g.phase == 2)) as usize
    }

    fn flask_hits_alembic(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32) {
        self.fx(fxk::SPLASH, x, y, fxc::MINT, 8);
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        if g.state != OPEN {
            self.text(gx, gy - 14.0, "THE LID IS SHUT!", fxc::WHITE);
            events.push(RealmEvent::Sfx("goal_locked"));
        } else if self.alembic_room > 1 {
            // Phase 2: it takes two. The first one makes it slam its lid
            self.alembic_room -= 1;
            g.state = STRIDE;
            g.state_timer = 0;
            self.text(gx, gy - 14.0, "HALF FULL!", fxc::MINT);
            self.fx(fxk::RING, gx, gy + 10.0, fxc::MINT, 20);
            events.extend([RealmEvent::Sfx("flask_splash"), RealmEvent::Haptic("medium")]);
            self.show_hint("It holds two flasks now: toss another one when its lid opens again!", 200);
        } else {
            self.daze_alembic(events);
        }
    }

    fn daze_alembic(&mut self, events: &mut Vec<RealmEvent>) {
        let ph = self.alembic_phase();
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.state == DAZED {
            return;
        }
        g.state = DAZED;
        g.state_timer = 0;
        g.stun = ALEMBIC_DAZE[ph];
        g.vx = 0.0;
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        // Its bubbles pop, so the way to the stomp is clear
        self.projectiles.retain(|p| p.player_owned || p.kind != ProjectileKind::BossOrb);
        self.alembic_drops += 1;
        self.shake = self.shake.max(6.0);
        self.text(gx, gy - 14.0, "FOAMING OVER!", fxc::MINT);
        self.fx(fxk::SPLASH, gx, gy + 10.0, fxc::MINT, 18);
        events.extend([RealmEvent::Sfx("alembic_foam"), RealmEvent::Haptic("heavy")]);
        if self.alembic_drops == 1 {
            self.show_hint("Foaming over! Stomp the Grand Alembic while it lies tipped on its side", 240);
        }
    }

    /// Strides after you with its lid shut; the lid rattles, then opens and lobs
    /// bubbles at you: that is when a flask gets in. In phase 2 it takes two
    /// flasks, and the rattle ends in a leap to where you stood, with a wave
    /// along the floor both ways, before the lid opens.
    fn update_alembic(&mut self, events: &mut Vec<RealmEvent>) {
        let ph = self.alembic_phase();
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::GrandAlembic || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let room = if ph == 1 { 2 } else { 1 };
        if self.alembic_room == 0 {
            self.alembic_room = room;
        }
        let floor = G as f32 * TS;
        let (lo, hi) = (ARENA_L as f32 * TS + 8.0, ARENA_R as f32 * TS - g.w - 8.0);
        let px = self.pcx();
        let side = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
        let (mut bubble, mut wave) = (false, false);
        if g.state != LEAP {
            g.y = floor - g.h;
        }
        match g.state {
            STRIDE => {
                g.stun = 0;
                self.alembic_dir = side;
                let spd = if ph == 1 { 1.9 } else { 1.3 };
                g.x = (g.x + side * spd).clamp(lo, hi);
                if g.state_timer >= ALEMBIC_STRIDE[ph] {
                    g.state = RATTLE;
                    g.state_timer = 0;
                    events.push(RealmEvent::Sfx("flask_splash"));
                }
            }
            RATTLE => {
                self.alembic_dir = side;
                if g.state_timer >= ALEMBIC_RATTLE[ph] {
                    g.state = if ph == 1 { LEAP } else { OPEN };
                    g.state_timer = 0;
                    // Committed: it lands where you are now
                    let want = (px - g.w * 0.5).clamp(lo, hi) - g.x;
                    g.vx = want.clamp(-240.0, 240.0) / ALEMBIC_LEAP as f32;
                    if ph == 1 {
                        events.push(RealmEvent::Sfx("boss_roar"));
                    }
                }
            }
            LEAP => {
                let t = g.state_timer as f32 / ALEMBIC_LEAP as f32;
                g.x = (g.x + g.vx).clamp(lo, hi);
                g.y = floor - g.h - 130.0 * 4.0 * t * (1.0 - t).max(0.0);
                if g.state_timer >= ALEMBIC_LEAP {
                    g.y = floor - g.h;
                    g.vx = 0.0;
                    g.state = OPEN;
                    g.state_timer = 0;
                    wave = true;
                }
            }
            OPEN => {
                self.alembic_dir = side;
                // (after a leap there is only one: the wave comes first)
                bubble = g.state_timer == 34 || (ph == 0 && g.state_timer == 8);
                if g.state_timer >= ALEMBIC_OPEN[ph] {
                    g.state = STRIDE;
                    g.state_timer = 0;
                }
            }
            DAZED => {
                g.stun = (g.stun - 1).max(0);
                if g.stun == 0 {
                    g.state = RECOVER;
                    g.state_timer = 0;
                    self.alembic_room = room;
                }
            }
            RECOVER if g.state_timer < ALEMBIC_RECOVER[ph] => {
                // Shuffles away from you while it gets up
                self.alembic_dir = side;
                if g.state_timer > 30 {
                    g.x = (g.x - side * 1.2).clamp(lo, hi);
                }
            }
            _ => {
                g.state = STRIDE;
                g.state_timer = 0;
            }
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y + 12.0);
        self.guardian = Some(g);
        if bubble {
            let ang = (self.pcy() - gy).atan2(px - gx);
            self.spawn_enemy_shot(ProjectileKind::BossOrb, gx, gy, ang.cos() * 3.0, ang.sin() * 3.0, fxc::PURPLE);
            if let Some(p) = self.projectiles.last_mut() {
                p.life = 100;
            }
            events.push(RealmEvent::Sfx("flask_splash"));
        }
        if wave {
            for dir in [-1.0, 1.0] {
                self.spawn_enemy_shot(ProjectileKind::BossOrb, gx + dir * 30.0, floor - 10.0, dir * 3.8, 0.0, fxc::PURPLE);
            }
            self.shake = self.shake.max(6.0);
            self.fx(fxk::RING, gx, floor - 4.0, fxc::MINT, 24);
            events.extend([RealmEvent::Sfx("stomp"), RealmEvent::Haptic("medium")]);
        }
    }

    pub(super) fn alchemy_reset(&mut self) {
        self.flasks.clear();
        self.flask_cool = 0;
        self.fizz_used = false;
        self.fizz_timer = 0;
        self.alembic_room = 0;
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    pub(super) fn flask_slime_step(&mut self, idx: usize) {
        {
            let e = &mut self.enemies[idx];
            if e.on_ground && e.tick % 50 == 10 {
                e.vy = -5.8;
                e.on_ground = false;
            }
        }
        self.walker_step(idx, 1.4);
    }

    pub(super) fn homunculus_step(&mut self, idx: usize, dx: f32) {
        {
            let e = &mut self.enemies[idx];
            if e.hurt_timer == 0 && dx.abs() < 180.0 && e.tick % 40 == 0 {
                e.dir = dx.signum();
            }
        }
        self.walker_step(idx, 1.7);
    }

    pub(super) fn fume_bat_step(&mut self, idx: usize) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        e.x = e.home_x + (t * 0.028).sin() * 50.0;
        e.y = e.home_y + (t * 0.07).sin() * 14.0;
        e.dir = if (t * 0.028).cos() > 0.0 { 1.0 } else { -1.0 };
    }

    pub(super) fn mortar_golem_step(&mut self, idx: usize) {
        self.walker_step(idx, 0.85);
    }

    /// Debug 34 (R-38): 0 = toss flask, 1 = fizz boost, 2 = daze Grand Alembic
    pub fn debug_alchemy(&mut self, arg: u32) -> i32 {
        if self.realm != RealmId::Alchemy {
            return 0;
        }
        let mut ev = Vec::new();
        match arg {
            0 => {
                self.flask_cool = 0;
                self.flask_tool(&mut ev);
                1
            }
            1 => {
                self.fizz_used = false;
                self.fizz_tool(&mut ev);
                1
            }
            2 => {
                self.daze_alembic(&mut ev);
                1
            }
            _ => 0,
        }
    }
}
