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
// ============================================================================

use crate::types::*;

use super::RealmEvent;

pub const G: i32 = 74;
pub const ARENA_L: i32 = 252;
pub const ARENA_R: i32 = 298;
pub const HORNET_W: f32 = 64.0;
pub const HORNET_H: f32 = 46.0;
pub const HORNET_DAZE: [i32; 2] = [220, 170];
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
                        && s.x > g.x - 6.0
                        && s.x < g.x + g.w + 6.0
                        && s.y > g.y - 6.0
                        && s.y < g.y + g.h + 6.0
                });
                if hit_boss {
                    self.daze_hornet(events);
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
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let fury = self.fury;
        let floor = G as f32 * TS;
        let hover_y = floor - 4.4 * TS;
        let (lo, hi) = (ARENA_L as f32 * TS + 8.0, ARENA_R as f32 * TS - g.w - 8.0);
        let px = self.pcx();
        let mut fire_stinger = false;

        match g.state {
            0 => {
                // Buzzing back and forth above the arena
                g.stun = 0;
                let dir = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
                self.hornet_dir = dir;
                let spd = if ph == 1 || fury { 2.4 } else { 1.6 };
                g.x = (g.x + dir * spd).clamp(lo, hi);
                g.y = hover_y + (self.frame as f32 * 0.08).sin() * 18.0;
                if g.state_timer >= if ph == 1 || fury { 85 } else { 115 } {
                    g.state = 1;
                    g.state_timer = 0;
                }
            }
            1 => {
                // Low swoop — easy target for a Honey Glob (X)!
                let target_y = floor - g.h - 24.0;
                g.y += (target_y - g.y) * 0.12;
                let spd = if ph == 1 || fury { 3.2 } else { 2.4 };
                g.x = (g.x + self.hornet_dir * spd).clamp(lo, hi);
                if g.state_timer == 35 || (fury && g.state_timer == 65) {
                    fire_stinger = true;
                }
                if g.state_timer >= 85 {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            3 => {
                // Honey-gummed on the floor, stompable
                g.y = (g.y + 4.5).min(floor - g.h);
                if g.stun > 0 {
                    g.stun -= 1;
                }
                if g.stun <= 0 {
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
        if fire_stinger {
            let ang = (self.pcy() - gy).atan2(px - gx);
            let id = self.next_id;
            self.next_id += 1;
            self.projectiles.push(Projectile {
                id,
                kind: ProjectileKind::Stinger,
                x: gx,
                y: gy,
                vx: ang.cos() * 4.2,
                vy: ang.sin() * 4.2,
                color: fxc::YELLOW,
                life: 110,
                max_life: 110,
                player_owned: false,
                radius: 6.0,
            });
            events.push(RealmEvent::Sfx("hornet_sting"));
        }
    }

    pub(super) fn apiary_reset(&mut self) {
        self.honey_shots.clear();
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
