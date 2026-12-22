// ============================================================================
// R-35 HONEYCOMB APIARY: warm amber wax hives, sticky honey globs and a gentle
// beeswax smoker.
//  - X fires a Honey Glob forward (or slightly up if holding Up):
//      * Coats smooth WAX_WALL into sticky HONEY_WALL (touch its side to cling
//        and press Jump to climb straight up!).
//      * Fills HIVE_VALVE into HIVE_FULL and opens its linked WAX_GATE for good.
//      * Gums up critters (1 damage) and the Royal Hornet's wings so it drops
//        drowsy onto the comb floor to be stomped.
//  - Y puffs the Smoker: calms nearby SWARM curtains into SWARM_CALM for 240
//    frames so you can walk right through without getting stung.
//  - The Royal Hornet hovers over you and, in turns, dives where you stood and
//    fires a fan of stingers. Honey sticks to its wings: two globs before it
//    dries bring it down for one stomp. In its second phase it takes three,
//    and its bees cover it: the honey sticks to them until you smoke them out.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// The floor of the Royal Comb, on the crown of the Great Hive, and its edges
pub const G: i32 = 38;
pub const ARENA_L: i32 = 132;
pub const ARENA_R: i32 = 176;
pub const HORNET_W: f32 = 64.0;
pub const HORNET_H: f32 = 46.0;
pub const HORNET_DAZE: [i32; 2] = [200, 160];
/// What the Hornet is doing (`Guardian::state`): 0 hovers after you, 1 rears
/// back before the dive, 2 dives, 3 lies gummed on the floor, 4 climbs back,
/// 5 raises its sting before the fan, 6 flies off after a stomp
pub const HORNET_DIVE: u8 = 2;
pub const HORNET_AWAY: u8 = 6;
/// Honey globs that bring it down, and the frames they take to dry, per phase
pub const HORNET_GLOBS: [i32; 2] = [2, 3];
const GUM_DRIES: i32 = 260;
/// Frames before its bees cover it again (phase 2)
const BEES_BACK: i32 = 540;
/// How near the smoke has to be to chase its bees away
const BEES_SMOKE: f32 = 6.5 * TS;
const HORNET_HOVER: [i32; 2] = [115, 90];
const HORNET_TELL: [i32; 2] = [46, 38];
pub const LINK_VALVE: u8 = 10;

pub const HONEY_COOL: i32 = 14;
pub const SMOKE_COOL: i32 = 20;
pub const SWARM_CALM_FRAMES: i32 = 240;

impl RealmWorld {
    // ------------------------------------------------------------------
    // X: shoot Honey Glob; Y: puff Smoker
    // ------------------------------------------------------------------

    pub(super) fn honey_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.honey_cool > 0 {
            return;
        }
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        let (vx, vy) = if input.up {
            (dir * 3.5, -7.2)
        } else {
            (dir * 7.8, -1.6)
        };
        if self.honey_shots.len() >= 6 {
            self.honey_shots.remove(0);
        }
        self.honey_shots.push(HoneyGlob {
            x: self.pcx() + dir * 10.0,
            y: self.pcy() - 4.0,
            vx,
            vy,
            life: 65,
        });
        self.honey_cool = HONEY_COOL;
        self.apiary_shots += 1;
        events.push(RealmEvent::Sfx("honey_splat"));
        if self.apiary_shots <= 2 {
            self.show_hint(
                "Honey Glob (X): coats wax walls sticky to climb and fills hive dishes!",
                240,
            );
        }
    }

    pub(super) fn smoker_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.smoke_cool > 0 {
            return;
        }
        self.smoke_cool = SMOKE_COOL;
        self.smoke_timer = 26;
        self.apiary_puffs += 1;
        let (px, py) = (self.pcx(), self.pcy());
        self.fx(fxk::RING, px, py, fxc::CREAM, 16);
        self.fx(fxk::DUST, px, py, fxc::WHITE, 12);
        events.push(RealmEvent::Sfx("smoke_puff"));

        // Calm every SWARM cell within 4 tiles (and any connected swarm cells)
        let pc = (px / TS).floor() as i32;
        let pr = (py / TS).floor() as i32;
        let mut seeds = Vec::new();
        for dr in -4..=4 {
            for dc in -4..=4 {
                let (c, r) = (pc + dc, pr + dr);
                if self.tile_at(c, r) == tile::SWARM {
                    seeds.push((c, r));
                }
            }
        }
        let mut calmed = 0;
        while let Some((c, r)) = seeds.pop() {
            if self.tile_at(c, r) != tile::SWARM {
                continue;
            }
            self.set_tile(c, r, tile::SWARM_CALM);
            self.swarm_calm.push((c, r, SWARM_CALM_FRAMES));
            calmed += 1;
            for (dc, dr) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                if self.tile_at(c + dc, r + dr) == tile::SWARM {
                    seeds.push((c + dc, r + dr));
                }
            }
        }
        // The bees that cover the Royal Hornet
        let near = self.guardian.as_ref().is_some_and(|g| {
            g.kind == GuardianKind::RoyalHornet
                && g.active
                && (g.x + g.w * 0.5 - px).hypot(g.y + g.h * 0.5 - py) < BEES_SMOKE
        });
        if self.hornet_bees && near {
            self.hornet_bees = false;
            self.hornet_bees_t = BEES_BACK;
            self.text(px, py - 24.0, "ITS BEES FLEE! NOW THE HONEY!", fxc::GOLD);
            events.push(RealmEvent::Haptic("medium"));
        }
        if calmed > 0 {
            self.text(px, py - 24.0, "SWARM CALMED!", fxc::CREAM);
            events.push(RealmEvent::Haptic("light"));
        }
        if self.apiary_puffs <= 2 {
            self.show_hint("Smoker (Y): calms buzzing bee curtains so you can walk right through", 240);
        }
    }

    // ------------------------------------------------------------------
    // Sticky HONEY_WALL climbing hook (called from sim/mod.rs)
    // ------------------------------------------------------------------

    pub(super) fn apiary_cling(&mut self, input: RealmInput, jump_pressed: bool, events: &mut Vec<RealmEvent>) -> bool {
        if self.realm != RealmId::Apiary {
            self.honey_cling = false;
            return false;
        }
        let p = &self.player;
        if p.on_ground {
            self.honey_cling = false;
            return false;
        }
        let r0 = ((p.y + 4.0) / TS).floor() as i32;
        let r1 = ((p.y + p.h - 4.0) / TS).floor() as i32;
        let cl = ((p.x - 2.0) / TS).floor() as i32;
        let cr = ((p.x + p.w + 2.0) / TS).floor() as i32;
        let mut touching = false;
        for r in r0..=r1 {
            if self.tile_at(cl, r) == tile::HONEY_WALL || self.tile_at(cr, r) == tile::HONEY_WALL {
                touching = true;
                break;
            }
        }
        self.honey_cling = touching;
        if !touching {
            return false;
        }
        if jump_pressed {
            self.player.vy = -8.4;
            self.player.coyote = 0;
            self.player.jump_buffer = 0;
            self.fx(fxk::SPARKLE, self.pcx(), self.pcy(), fxc::GOLD, 6);
            events.push(RealmEvent::Sfx("honey_climb"));
            return true;
        }
        if input.up {
            self.player.vy = -2.8;
            return true;
        }
        if self.player.vy > 0.8 {
            self.player.vy = 0.8;
            return true;
        }
        false
    }

    // ------------------------------------------------------------------
    // Per-frame update
    // ------------------------------------------------------------------

    pub(super) fn update_apiary(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Apiary {
            return;
        }
        if self.honey_cool > 0 {
            self.honey_cool -= 1;
        }
        if self.smoke_cool > 0 {
            self.smoke_cool -= 1;
        }
        if self.smoke_timer > 0 {
            self.smoke_timer -= 1;
        }

        // Wake calmed swarm cells when their timer runs out
        let mut k = 0;
        while k < self.swarm_calm.len() {
            self.swarm_calm[k].2 -= 1;
            if self.swarm_calm[k].2 <= 0 {
                let (c, r, _) = self.swarm_calm.swap_remove(k);
                if self.tile_at(c, r) == tile::SWARM_CALM {
                    self.set_tile(c, r, tile::SWARM);
                }
            } else {
                k += 1;
            }
        }

        // Active SWARM stings Rumbo if touched
        if self.player.invuln == 0 && self.player.star_timer == 0 {
            let c = (self.pcx() / TS).floor() as i32;
            let r = (self.pcy() / TS).floor() as i32;
            if self.tile_at(c, r) == tile::SWARM {
                self.hurt_player(events, c as f32 * TS + 16.0);
                self.text(self.pcx(), self.player.y - 10.0, "OUCH! PUFF SMOKE (Y)!", fxc::YELLOW);
            }
        }

        // Update flying honey globs
        let mut i = 0;
        while i < self.honey_shots.len() {
            let mut s = self.honey_shots[i];
            s.x += s.vx;
            s.y += s.vy;
            s.vy += 0.14;
            s.life -= 1;
            let mut hit = s.life <= 0;

            if !hit {
                let c = (s.x / TS).floor() as i32;
                let r = (s.y / TS).floor() as i32;
                let t = self.tile_at(c, r);
                if t == tile::WAX_WALL {
                    // Coat this wax column (up to 4 tiles vertically) so wall-climbing feels generous
                    for dr in -2..=2 {
                        if self.tile_at(c, r + dr) == tile::WAX_WALL {
                            self.set_tile(c, r + dr, tile::HONEY_WALL);
                        }
                    }
                    self.fx(fxk::SPLASH, s.x, s.y, fxc::GOLD, 10);
                    events.push(RealmEvent::Sfx("honey_coat"));
                    hit = true;
                } else if t == tile::HIVE_VALVE {
                    self.fill_valve(events, c, r);
                    hit = true;
                } else if is_solid(t) {
                    self.fx(fxk::SPLASH, s.x, s.y, fxc::GOLD, 6);
                    hit = true;
                }
            }

            // Honey glob hits enemies
            if !hit {
                for ei in 0..self.enemies.len() {
                    let e = &self.enemies[ei];
                    if !e.alive || e.hurt_timer > 0 {
                        continue;
                    }
                    if s.x > e.x - 4.0 && s.x < e.x + e.w + 4.0 && s.y > e.y - 4.0 && s.y < e.y + e.h + 4.0 {
                        let dir = if s.vx >= 0.0 { 1.0 } else { -1.0 };
                        self.damage_enemy(events, ei, 1, dir);
                        self.fx(fxk::SPLASH, s.x, s.y, fxc::GOLD, 8);
                        hit = true;
                        break;
                    }
                }
            }

            // Honey glob gums the Royal Hornet's wings!
            if !hit {
                let hit_boss = self.guardian.as_ref().is_some_and(|g| {
                    g.kind == GuardianKind::RoyalHornet
                        && g.active
                        && !g.defeated
                        && g.state != 3
                        && g.state != HORNET_AWAY
                        && s.x > g.x - 6.0
                        && s.x < g.x + g.w + 6.0
                        && s.y > g.y - 6.0
                        && s.y < g.y + g.h + 6.0
                });
                if hit_boss {
                    self.gum_hornet(events, s.x, s.y);
                    hit = true;
                }
            }

            if hit {
                self.honey_shots.swap_remove(i);
            } else {
                self.honey_shots[i] = s;
                i += 1;
            }
        }

        self.update_hornet(events);
    }

    fn fill_valve(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        self.set_tile(c, r, tile::HIVE_FULL);
        self.apiary_valves += 1;
        self.fx(fxk::RING, x, y, fxc::GOLD, 18);
        self.text(x, y - 16.0, "VALVE FILLED!", fxc::GOLD);
        events.extend([RealmEvent::Sfx("valve_fill"), RealmEvent::Haptic("medium")]);
        for k in 0..self.links.len() {
            let l = self.links[k];
            if l.kind == LINK_VALVE && l.c == c && l.r == r {
                for rr in l.r0..=l.r1 {
                    for cc in l.c0..=l.c1 {
                        if self.tile_at(cc, rr) == tile::WAX_GATE {
                            self.set_tile(cc, rr, tile::AIR);
                            self.fx(fxk::DUST, cc as f32 * TS + 16.0, rr as f32 * TS + 16.0, fxc::YELLOW, 3);
                        }
                    }
                }
                events.push(RealmEvent::Sfx("gate_open"));
            }
        }
    }

    /// A glob on the Hornet: its bees catch it, or it sticks to the wings
    fn gum_hornet(&mut self, events: &mut Vec<RealmEvent>, x: f32, y: f32) {
        self.fx(fxk::SPLASH, x, y, fxc::GOLD, 10);
        if self.hornet_bees {
            self.text(x, y - 16.0, "ITS BEES CATCH IT! SMOKE THEM (Y)", fxc::YELLOW);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        let ph = self.guardian.as_ref().is_some_and(|g| g.phase == 2) as usize;
        self.hornet_gum += 1;
        self.hornet_gum_t = GUM_DRIES;
        events.push(RealmEvent::Sfx("honey_coat"));
        if self.hornet_gum >= HORNET_GLOBS[ph] {
            self.daze_hornet(events);
        } else {
            self.text(x, y - 16.0, "STICKY! ONE MORE BEFORE IT DRIES", fxc::GOLD);
        }
    }

    fn daze_hornet(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.state == 3 {
            return;
        }
        let ph = if g.phase == 2 { 1 } else { 0 };
        g.state = 3;
        g.state_timer = 0;
        g.stun = HORNET_DAZE[ph];
        g.vx = 0.0;
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        self.hornet_gum = 0;
        self.hornet_gum_t = 0;
        self.hornet_drops += 1;
        self.shake = self.shake.max(5.0);
        self.text(gx, gy - 14.0, "GUMMED UP!", fxc::GOLD);
        self.fx(fxk::SPLASH, gx, gy + 16.0, fxc::GOLD, 16);
        events.extend([RealmEvent::Sfx("hornet_drop"), RealmEvent::Haptic("heavy")]);
        if self.hornet_drops == 1 {
            self.show_hint("Wings gummed with honey! Stomp the Royal Hornet before it shakes free", 240);
        }
    }

    fn update_hornet(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::RoyalHornet || !g0.active || g0.defeated {
            self.hornet_bees = false;
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let floor = G as f32 * TS;
        // (too high for honey: it has to come down first)
        let hover_y = floor - 6.8 * TS;
        let low = floor - g.h - 6.0;
        let (lo, hi) = (ARENA_L as f32 * TS + 8.0, ARENA_R as f32 * TS - g.w - 8.0);
        let px = self.pcx();
        let toward = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
        let mut stingers = 0;

        // The honey dries, and the bees come back to it (phase 2)
        if self.hornet_gum_t > 0 {
            self.hornet_gum_t -= 1;
            if self.hornet_gum_t == 0 {
                self.hornet_gum = 0;
            }
        }
        if ph == 1 && !self.hornet_bees && g.state != 3 {
            self.hornet_bees_t -= 1;
            if self.hornet_bees_t <= 0 {
                self.hornet_bees = true;
                self.hornet_gum = 0;
                self.hornet_gum_t = 0;
                let (gx, gy) = (g.x + g.w * 0.5, g.y);
                self.fx(fxk::RING, gx, gy + 20.0, fxc::YELLOW, 14);
                self.text(gx, gy - 14.0, "ITS BEES COVER IT!", fxc::YELLOW);
                events.push(RealmEvent::Sfx("hornet_buzz"));
            }
        }

        match g.state {
            0 => {
                // Hovering after you, keeping its distance
                g.stun = 0;
                self.hornet_dir = toward;
                let want = (px - toward * 4.5 * TS - g.w * 0.5).clamp(lo, hi);
                let spd = [2.2, 2.8][ph];
                g.x += (want - g.x).clamp(-spd, spd);
                let y = hover_y + (self.frame as f32 * 0.08).sin() * 14.0;
                g.y += (y - g.y).clamp(-3.0, 3.0);
                if g.state_timer >= HORNET_HOVER[ph] {
                    g.state_timer = 0;
                    // Dive and stingers in turns
                    self.hornet_swoops += 1;
                    g.state = if self.hornet_swoops % 2 == 1 { 1 } else { 5 };
                    events.push(RealmEvent::Sfx("hornet_buzz"));
                }
            }
            1 => {
                // Rearing back: the dive goes to where you are when it starts
                g.y += (hover_y - 0.1 * TS - g.y) * 0.1;
                g.x = (g.x - self.hornet_dir * 0.8).clamp(lo, hi);
                if g.state_timer >= HORNET_TELL[ph] {
                    g.state = HORNET_DIVE;
                    g.state_timer = 0;
                    self.hornet_dir = toward;
                    let far = (px - (g.x + g.w * 0.5)).abs() + 5.0 * TS;
                    g.vx = toward * (far / 60.0).clamp(4.2, [6.0, 7.0][ph]);
                    events.push(RealmEvent::Sfx("hornet_sting"));
                }
            }
            HORNET_DIVE => {
                // Down, along the floor and up again: jump over it, or honey
                g.x += g.vx;
                let k = g.state_timer as f32 / 60.0;
                let y = if k < 0.4 {
                    hover_y + (low - hover_y) * (k / 0.4)
                } else {
                    low
                };
                g.y += (y - g.y).clamp(-10.0, 10.0);
                if g.state_timer >= 60 || g.x <= lo || g.x >= hi {
                    g.x = g.x.clamp(lo, hi);
                    g.vx = 0.0;
                    g.state = 4;
                    g.state_timer = 0;
                }
            }
            3 => {
                // Honey-gummed on the floor, stompable
                g.y = (g.y + 4.5).min(floor - g.h);
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    g.state = 4;
                    g.state_timer = 0;
                }
            }
            4 => {
                // Climbing back, slowly: the best moment for honey
                g.y -= 2.0;
                if g.y <= hover_y {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            5 => {
                // Sting up: it comes down a little, and a fan is coming
                self.hornet_dir = toward;
                g.y += (floor - 4.6 * TS - g.y) * 0.1;
                if g.state_timer >= HORNET_TELL[ph] {
                    g.state_timer = 0;
                    g.state = 0;
                    stingers = [3, 5][ph];
                }
            }
            HORNET_AWAY => {
                // After a stomp: off to the far side, out of reach
                g.stun = 0;
                if g.state_timer <= 1 {
                    self.hornet_dir = if g.x > (lo + hi) * 0.5 { -1.0 } else { 1.0 };
                }
                g.x = (g.x + self.hornet_dir * 4.0).clamp(lo, hi);
                g.y += (hover_y - g.y).clamp(-3.5, 3.5);
                if g.state_timer >= 150 {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            _ => {
                g.state = 0;
                g.state_timer = 0;
            }
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
        self.guardian = Some(g);
        if stingers > 0 {
            let aim = (self.pcy() - gy).atan2(px - gx);
            for k in 0..stingers {
                // (room for Rumbo between two of them)
                let ang = aim + (k as f32 - (stingers - 1) as f32 * 0.5) * 0.3;
                let id = self.next_id;
                self.next_id += 1;
                self.projectiles.push(Projectile {
                    id,
                    kind: ProjectileKind::Stinger,
                    x: gx,
                    y: gy,
                    vx: ang.cos() * 4.0,
                    vy: ang.sin() * 4.0,
                    color: fxc::YELLOW,
                    life: 130,
                    max_life: 130,
                    player_owned: false,
                    radius: 6.0,
                });
            }
            events.push(RealmEvent::Sfx("hornet_sting"));
        }
    }

    pub(super) fn apiary_reset(&mut self) {
        self.honey_shots.clear();
        self.hornet_gum = 0;
        self.hornet_gum_t = 0;
        self.hornet_bees = false;
        self.hornet_bees_t = 0;
        self.hornet_swoops = 0;
        self.honey_cool = 0;
        self.smoke_cool = 0;
        self.smoke_timer = 0;
        self.honey_cling = false;
        for (c, r, _) in std::mem::take(&mut self.swarm_calm) {
            if self.tile_at(c, r) == tile::SWARM_CALM {
                self.set_tile(c, r, tile::SWARM);
            }
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    pub(super) fn drone_bee_step(&mut self, idx: usize) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        e.x = e.home_x + (t * 0.03).sin() * 52.0;
        e.y = e.home_y + (t * 0.09).sin() * 10.0;
        e.dir = if (t * 0.03).cos() > 0.0 { 1.0 } else { -1.0 };
    }

    pub(super) fn wax_grub_step(&mut self, idx: usize) {
        self.walker_step(idx, 0.75);
    }

    pub(super) fn pollen_mite_step(&mut self, idx: usize, dx: f32) {
        {
            let e = &mut self.enemies[idx];
            if e.on_ground && e.tick % 50 == 20 {
                e.dir = if dx.abs() < 180.0 { dx.signum() } else { e.dir };
                e.vy = -5.8;
                e.on_ground = false;
            }
        }
        self.walker_step(idx, 1.8);
    }

    pub(super) fn wasp_guard_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        if e.state == 1 {
            e.x += e.vx;
            e.timer -= 1;
            if e.timer <= 0 {
                e.state = 0;
                e.timer = 70;
            }
        } else {
            e.x = e.home_x + (t * 0.025).sin() * 44.0;
            e.y = e.home_y + (t * 0.07).sin() * 8.0;
            e.dir = if (t * 0.025).cos() > 0.0 { 1.0 } else { -1.0 };
            if e.timer > 0 {
                e.timer -= 1;
            } else if dx.abs() < 160.0 && dy.abs() < 48.0 && e.hurt_timer == 0 {
                e.state = 1;
                e.timer = 34;
                e.dir = dx.signum();
                e.vx = dx.signum() * 3.8;
            }
        }
    }

    /// Debug 31 (R-35): 0 = puff smoker, 1 = fire honey glob forward, 2 = daze Royal Hornet
    pub fn debug_apiary(&mut self, arg: u32) -> i32 {
        if self.realm != RealmId::Apiary {
            return 0;
        }
        let mut ev = Vec::new();
        match arg {
            0 => {
                self.smoke_cool = 0;
                self.smoker_tool(&mut ev);
                1
            }
            1 => {
                self.honey_cool = 0;
                self.honey_tool(&mut ev, RealmInput::default());
                1
            }
            2 => {
                self.daze_hornet(&mut ev);
                1
            }
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    const APIARY_LEVEL: usize = 34;

    fn arena() -> RealmWorld {
        let mut w = build_realm_world(APIARY_LEVEL);
        w.enemies.clear();
        w.wonder_wait = i32::MAX;
        put(&mut w, ARENA_L as f32 + 6.0);
        w.guardian.as_mut().unwrap().active = true;
        w
    }

    fn put(w: &mut RealmWorld, c: f32) {
        w.player.x = c * TS;
        w.player.y = G as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.invuln = 0;
        w.step(RealmInput::default(), 760.0, 360.0);
    }

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.player.invuln = 99;
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn glob(w: &mut RealmWorld) {
        let g = w.guardian.as_ref().unwrap();
        let (x, y) = (g.x + 30.0, g.y + 20.0);
        w.honey_shots.push(HoneyGlob { x, y, vx: 0.0, vy: 0.0, life: 9 });
        idle(w, 1);
    }

    fn stomp(w: &mut RealmWorld) {
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(w, 5);
    }

    #[test]
    fn two_globs_before_they_dry_bring_the_hornet_down_for_one_stomp() {
        let mut w = arena();
        let hp = w.guardian.as_ref().unwrap().hp;
        glob(&mut w);
        assert_eq!((w.hornet_gum, w.guardian.as_ref().unwrap().state), (1, 0));
        // It dries
        idle(&mut w, GUM_DRIES as usize + 1);
        assert_eq!(w.hornet_gum, 0);
        glob(&mut w);
        glob(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().state, 3, "gummed up");
        idle(&mut w, 60);
        stomp(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp - 2);
        assert_eq!(w.guardian.as_ref().unwrap().state, HORNET_AWAY);
        // Out of reach for a while: neither honey nor stomps
        glob(&mut w);
        glob(&mut w);
        assert_eq!(w.hornet_gum, 0);
        idle(&mut w, 30);
        stomp(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp - 2);
    }

    #[test]
    fn in_its_second_phase_the_bees_catch_the_honey_until_you_smoke_them() {
        let mut w = arena();
        w.guardian.as_mut().unwrap().phase = 2;
        idle(&mut w, 2);
        assert!(w.hornet_bees, "its bees cover it");
        for _ in 0..4 {
            glob(&mut w);
        }
        assert_eq!((w.hornet_gum, w.guardian.as_ref().unwrap().state), (0, 0));
        // Too far away the smoke does nothing
        put(&mut w, ARENA_R as f32 - 1.0);
        w.guardian.as_mut().unwrap().x = (ARENA_L + 2) as f32 * TS;
        w.debug_apiary(0);
        assert!(w.hornet_bees);
        let x = w.guardian.as_ref().unwrap().x / TS;
        put(&mut w, x + 2.0);
        w.debug_apiary(0);
        assert!(!w.hornet_bees, "smoked out");
        glob(&mut w);
        glob(&mut w);
        assert_ne!(w.guardian.as_ref().unwrap().state, 3, "it takes three now");
        glob(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().state, 3);
        // And they come back later
        idle(&mut w, HORNET_DAZE[1] as usize + BEES_BACK as usize + 5);
        assert!(w.hornet_bees);
    }

    /// Plays the fight with real buttons (X, Y, jump and walk), seeing what the
    /// Hornet does `late` frames after it does it
    fn fight(w: &mut RealmWorld, late: usize) -> (f32, i32, i32) {
        let (mut hits, mut hp, mut air, mut stomps) = (0, w.player.hp, 0, 0);
        let mut last = w.guardian.as_ref().unwrap().hp;
        let mut seen = std::collections::VecDeque::new();
        for f in 0..60 * 240 {
            let g = w.guardian.as_ref().unwrap().clone();
            if g.defeated {
                return (f as f32 / 60.0, hits, stomps);
            }
            seen.push_back(g);
            if seen.len() > late + 1 {
                seen.pop_front();
            }
            let g = seen[0].clone();
            let (px, gx) = (w.pcx(), g.x + g.w * 0.5);
            let d = gx - px;
            let mut i = RealmInput::default();
            let go = |i: &mut RealmInput, x: f32| {
                i.right = x > px + 5.0;
                i.left = x < px - 5.0;
            };
            let face = |i: &mut RealmInput, w: &RealmWorld| {
                if (w.player.facing > 0.0) != (d > 0.0) {
                    i.right = d > 0.0;
                    i.left = d < 0.0;
                }
            };
            let mid = (ARENA_L + ARENA_R) as f32 * 0.5 * TS;
            match g.state {
                3 => {
                    go(&mut i, gx);
                    i.jump = w.player.on_ground && d.abs() < 100.0 && g.y > (G as f32 - 2.5) * TS;
                }
                HORNET_DIVE => {
                    // Over it
                    let coming = d * g.vx < 0.0;
                    i.jump = w.player.on_ground && coming && d.abs() < 30.0 + 22.0 * g.vx.abs() && g.y > (G as f32 - 4.0) * TS;
                }
                HORNET_AWAY => go(&mut i, mid),
                _ => {
                    let sting = w.projectiles.iter().find(|p| {
                        !p.player_owned && (p.x - px).abs() < 60.0 && (p.x - px) * p.vx < 0.0 && p.y > w.player.y - 50.0
                    });
                    if w.hornet_bees {
                        go(&mut i, gx);
                        i.spin = d.hypot(g.y + 23.0 - w.pcy()) < BEES_SMOKE - 20.0;
                    } else if g.state == 4 && g.y > (G as f32 - 2.6) * TS {
                        face(&mut i, w);
                        i.fire = true;
                    } else if (56.0..110.0).contains(&d.abs()) {
                        face(&mut i, w);
                        i.up = true;
                        i.fire = !i.left && !i.right;
                    } else {
                        go(&mut i, if d.abs() > 80.0 { gx - d.signum() * 80.0 } else { px - d.signum() * 60.0 });
                    }
                    if let Some(p) = sting {
                        i.jump = w.player.on_ground && p.y > w.player.y + 2.0;
                    }
                }
            }
            // (X and Y answer to a press, not to holding them)
            if w.prev_fire {
                i.fire = false;
            }
            if w.prev_spin {
                i.spin = false;
            }
            i.jump |= air > 0 && air < 14;
            air = if w.player.on_ground && !i.jump { 0 } else { air + 1 };
            w.step(i, 760.0, 360.0);
            if w.player.hp < hp {
                hits += 1;
            }
            if w.player.hp <= 1 {
                w.player.hp = w.player.max_hp;
            }
            hp = w.player.hp;
            let ghp = w.guardian.as_ref().unwrap().hp;
            stomps += (ghp < last) as i32;
            last = ghp;
        }
        (999.0, hits, stomps)
    }

    #[test]
    fn the_hornet_falls_to_real_buttons() {
        for (fury, late) in [(false, 0), (false, 8), (false, 15), (true, 0), (true, 8), (true, 15)] {
            let mut w = arena();
            if fury {
                w.start_fury(&mut Vec::new());
            }
            let (secs, hits, stomps) = fight(&mut w, late);
            println!("Royal Hornet (fury {fury}, {late} late): {secs:.1} s, {hits} hits taken, {stomps} stomps");
            assert!((30.0..110.0).contains(&secs), "{secs} s");
        }
    }
}
