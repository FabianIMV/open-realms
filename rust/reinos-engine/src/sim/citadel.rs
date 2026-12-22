// ============================================================================
// R-37 PRISM CITADEL: twilight stained-glass cathedral spires.
//  - X shifts the Chromatic Lens across 3 colors: Ruby (1) -> Emerald (2) ->
//    Sapphire (3). Only stained glass of the active lens color is solid; the
//    other two fade into translucent outlines you walk right through. A glass
//    block never solidifies on top of Rumbo — it waits in `lens_pending`.
//  - Y fires a Prism Ray of the active lens color:
//      * Lights PRISM_LOCK into PRISM_LIT and opens its linked CRYSTAL_GATE.
//      * Cracks the Prism Gargoyle's shield when your lens matches its heart
//        (one layer, two in phase 2) and drops it dazed onto the nave floor.
//        The wrong color bounces back as a shard.
//      * Damages critters (1 hit).
// ============================================================================

use crate::types::*;

use super::RealmEvent;

pub const G: i32 = 74;
/// Floor row of the Rose Nave, where the Prism Gargoyle lives
pub const NAVE: i32 = 58;
pub const ARENA_L: i32 = 198;
pub const ARENA_R: i32 = 236;
/// Column where the Prism Gargoyle wakes up
pub const GARG_C: i32 = 216;
pub const GARG_W: f32 = 64.0;
pub const GARG_H: f32 = 52.0;
pub const GARG_DAZE: [i32; 2] = [220, 170];
/// Frames between two attacks, and between two changes of its heart's color
const GARG_GLIDE: [i32; 2] = [105, 80];
const GARG_CYCLE: [i32; 2] = [260, 210];
/// Its shield flickers this long before the color changes
const GARG_FLICKER: i32 = 45;
/// Telegraph of the shard fan and of the dive (it stops and glows)
const GARG_WINDUP: [i32; 2] = [38, 32];
/// After a daze it flies up out of reach while its shield reforms, and drops a
/// shard on you every so often
const GARG_REFORM: [i32; 2] = [230, 250];
const GARG_RAIN: [i32; 2] = [50, 38];
// Guardian states (3 = dazed, as in every guardian)
const GLIDE: u8 = 0;
const FAN_WINDUP: u8 = 1;
const DIVE_WINDUP: u8 = 2;
const DAZED: u8 = 3;
pub(super) const REFORM: u8 = 4;
const DIVE: u8 = 5;
pub const LINK_PRISM: u8 = 12;

pub const LENS_COOL: i32 = 12;
pub const PRISM_COOL: i32 = 16;

fn lens_color_fx(lens: u8) -> u8 {
    match lens {
        1 => fxc::RED,
        2 => fxc::GREEN,
        _ => fxc::CYAN,
    }
}

fn lens_name(lens: u8) -> &'static str {
    match lens {
        1 => "RUBY LENS!",
        2 => "EMERALD LENS!",
        _ => "SAPPHIRE LENS!",
    }
}

impl RealmWorld {
    // ------------------------------------------------------------------
    // X: shift Chromatic Lens; Y: fire Prism Ray
    // ------------------------------------------------------------------

    pub(super) fn lens_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.lens_cool > 0 {
            return;
        }
        self.lens = match self.lens {
            1 => 2,
            2 => 3,
            _ => 1,
        };
        self.lens_cool = LENS_COOL;
        self.lens_shifts += 1;
        self.apply_lens(true);
        let (px, py) = (self.pcx(), self.pcy());
        self.fx(fxk::RING, px, py, lens_color_fx(self.lens), 16);
        self.text(px, py - 22.0, lens_name(self.lens), lens_color_fx(self.lens));
        events.extend([RealmEvent::Sfx("lens_shift"), RealmEvent::Haptic("light")]);
        if self.lens_shifts <= 2 {
            self.show_hint(
                "Chromatic Lens (X): only glass of the active color is solid — the others let you pass!",
                240,
            );
        }
    }

    pub(super) fn prism_ray_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.prism_cool > 0 {
            return;
        }
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        let (vx, vy) = if input.up { (0.0, -9.5) } else { (dir * 9.5, 0.0) };
        if self.prism_rays.len() >= 6 {
            self.prism_rays.remove(0);
        }
        self.prism_rays.push(PrismRay {
            x: self.pcx() + dir * 8.0,
            y: self.pcy() - 4.0,
            vx,
            vy,
            color: self.lens,
            life: 48,
        });
        self.prism_cool = PRISM_COOL;
        self.prism_shots += 1;
        events.push(RealmEvent::Sfx("prism_ray"));
        if self.prism_shots <= 2 {
            self.show_hint("Prism Ray (Y): lights crystal pedestals and shatters matching Gargoyle shields!", 240);
        }
    }

    /// Updates all Ruby/Emerald/Sapphire stained glass tiles to match `self.lens`.
    /// When `safe` is true, cells currently overlapping Rumbo wait in `lens_pending`.
    pub fn apply_lens(&mut self, safe: bool) {
        self.lens_pending.clear();
        let px0 = self.player.x;
        let py0 = self.player.y;
        let px1 = px0 + self.player.w;
        let py1 = py0 + self.player.h;
        let cols = self.cols;
        let play_rows = self.play_rows();
        let active = self.lens;
        for r in 0..play_rows {
            for c in 0..cols {
                let t = self.tiles[r * cols + c];
                let want = match t {
                    tile::RUBY_ON | tile::RUBY_OFF => {
                        if active == 1 {
                            tile::RUBY_ON
                        } else {
                            tile::RUBY_OFF
                        }
                    }
                    tile::EMERALD_ON | tile::EMERALD_OFF => {
                        if active == 2 {
                            tile::EMERALD_ON
                        } else {
                            tile::EMERALD_OFF
                        }
                    }
                    tile::SAPPHIRE_ON | tile::SAPPHIRE_OFF => {
                        if active == 3 {
                            tile::SAPPHIRE_ON
                        } else {
                            tile::SAPPHIRE_OFF
                        }
                    }
                    _ => continue,
                };
                if want == t {
                    continue;
                }
                if safe && is_solid(want) {
                    let tx0 = c as f32 * TS;
                    let ty0 = r as f32 * TS;
                    if px1 > tx0 && px0 < tx0 + TS && py1 > ty0 && py0 < ty0 + TS {
                        self.lens_pending.push((c as i32, r as i32, want));
                        continue;
                    }
                }
                self.set_tile(c as i32, r as i32, want);
            }
        }
    }

    // ------------------------------------------------------------------
    // Per-frame update
    // ------------------------------------------------------------------

    pub(super) fn update_citadel(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Citadel {
            return;
        }
        if self.lens_cool > 0 {
            self.lens_cool -= 1;
        }
        if self.prism_cool > 0 {
            self.prism_cool -= 1;
        }

        // Solidify any pending glass cells once Rumbo steps out of them
        let mut k = 0;
        while k < self.lens_pending.len() {
            let (c, r, want) = self.lens_pending[k];
            let tx0 = c as f32 * TS;
            let ty0 = r as f32 * TS;
            let overlaps = self.player.x + self.player.w > tx0
                && self.player.x < tx0 + TS
                && self.player.y + self.player.h > ty0
                && self.player.y < ty0 + TS;
            if !overlaps {
                self.lens_pending.swap_remove(k);
                self.set_tile(c, r, want);
            } else {
                k += 1;
            }
        }

        // Update flying Prism Rays
        let mut i = 0;
        while i < self.prism_rays.len() {
            let mut ray = self.prism_rays[i];
            ray.x += ray.vx;
            ray.y += ray.vy;
            ray.life -= 1;
            let mut hit = ray.life <= 0;

            if !hit {
                let c = (ray.x / TS).floor() as i32;
                let r = (ray.y / TS).floor() as i32;
                let t = self.tile_at(c, r);
                if t == tile::PRISM_LOCK {
                    self.light_prism(events, c, r);
                    hit = true;
                } else if is_solid(t) {
                    self.fx(fxk::SPARKLE, ray.x, ray.y, lens_color_fx(ray.color), 6);
                    hit = true;
                }
            }

            if !hit {
                for ei in 0..self.enemies.len() {
                    let e = &self.enemies[ei];
                    if !e.alive || e.hurt_timer > 0 {
                        continue;
                    }
                    if ray.x > e.x - 4.0 && ray.x < e.x + e.w + 4.0 && ray.y > e.y - 4.0 && ray.y < e.y + e.h + 4.0 {
                        let dir = if ray.vx >= 0.0 { 1.0 } else { -1.0 };
                        self.damage_enemy(events, ei, 1, dir);
                        self.fx(fxk::SPARKLE, ray.x, ray.y, lens_color_fx(ray.color), 8);
                        hit = true;
                        break;
                    }
                }
            }

            // A ray of its own color cracks the Prism Gargoyle's shield
            if !hit {
                let boss_hit = self.guardian.as_ref().is_some_and(|g| {
                    g.kind == GuardianKind::PrismGargoyle
                        && g.active
                        && !g.defeated
                        && g.state != DAZED
                        && ray.x > g.x - 6.0
                        && ray.x < g.x + g.w + 6.0
                        && ray.y > g.y - 6.0
                        && ray.y < g.y + g.h + 6.0
                });
                if boss_hit {
                    self.ray_hits_gargoyle(events, ray);
                    hit = true;
                }
            }

            if hit {
                self.prism_rays.swap_remove(i);
            } else {
                self.prism_rays[i] = ray;
                i += 1;
            }
        }

        self.update_gargoyle(events);
    }

    fn light_prism(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        self.set_tile(c, r, tile::PRISM_LIT);
        self.prisms_lit += 1;
        self.fx(fxk::RING, x, y, lens_color_fx(self.lens), 18);
        self.text(x, y - 16.0, "PRISM LIT!", fxc::MAGENTA);
        events.extend([RealmEvent::Sfx("prism_chime"), RealmEvent::Haptic("medium")]);
        for k in 0..self.links.len() {
            let l = self.links[k];
            if l.kind == LINK_PRISM && l.c == c && l.r == r {
                for rr in l.r0..=l.r1 {
                    for cc in l.c0..=l.c1 {
                        if self.tile_at(cc, rr) == tile::CRYSTAL_GATE {
                            self.set_tile(cc, rr, tile::AIR);
                            self.fx(fxk::SPARKLE, cc as f32 * TS + 16.0, rr as f32 * TS + 16.0, fxc::MAGENTA, 4);
                        }
                    }
                }
                events.push(RealmEvent::Sfx("gate_open"));
            }
        }
    }

    /// The heart is about to change color (the client makes the shield flicker)
    pub fn gargoyle_flickers(&self) -> bool {
        let ph = self.gargoyle_phase();
        self.guardian.as_ref().is_some_and(|g| g.state != DAZED && g.state != REFORM)
            && self.gargoyle_clock >= GARG_CYCLE[ph] - GARG_FLICKER
    }

    fn gargoyle_phase(&self) -> usize {
        (self.fury || self.guardian.as_ref().is_some_and(|g| g.phase == 2)) as usize
    }

    fn turn_heart(&mut self) {
        self.gargoyle_color = (self.gargoyle_color % 3) + 1;
        self.gargoyle_clock = 0;
    }

    fn ray_hits_gargoyle(&mut self, events: &mut Vec<RealmEvent>, ray: PrismRay) {
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        let (state, gx, gy) = (g.state, g.x + g.w * 0.5, g.y + g.h * 0.5);
        if state == REFORM {
            self.text(gx, gy - 40.0, "ITS SHIELD IS REFORMING!", fxc::WHITE);
            events.push(RealmEvent::Sfx("goal_locked"));
        } else if ray.color != self.gargoyle_color {
            // The wrong color bounces back as a slow shard
            self.text(ray.x, ray.y - 12.0, "MATCH ITS COLOR (X)!", fxc::WHITE);
            events.push(RealmEvent::Sfx("goal_locked"));
            let ang = (self.pcy() - gy).atan2(self.pcx() - gx);
            self.gargoyle_shard(gx, gy, ang, 2.8, lens_color_fx(ray.color));
        } else if self.gargoyle_layers > 1 {
            // Phase 2: under the first layer there is another, of the next color
            // and it answers with a dive
            self.gargoyle_layers -= 1;
            self.turn_heart();
            if let Some(g) = self.guardian.as_mut() {
                g.state = DIVE_WINDUP;
                g.state_timer = 0;
            }
            self.text(gx, gy - 40.0, "ONE LAYER DOWN!", lens_color_fx(self.gargoyle_color));
            self.fx(fxk::RING, gx, gy, lens_color_fx(ray.color), 22);
            events.extend([RealmEvent::Sfx("prism_chime"), RealmEvent::Haptic("medium")]);
            self.show_hint("Its shield has two layers now: match the new color too!", 200);
        } else {
            self.daze_gargoyle(events);
        }
    }

    fn gargoyle_shard(&mut self, x: f32, y: f32, ang: f32, speed: f32, color: u8) {
        self.spawn_enemy_shot(ProjectileKind::Shard, x, y, ang.cos() * speed, ang.sin() * speed, color);
    }

    fn daze_gargoyle(&mut self, events: &mut Vec<RealmEvent>) {
        let ph = self.gargoyle_phase();
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.state == DAZED {
            return;
        }
        g.state = DAZED;
        g.state_timer = 0;
        g.stun = GARG_DAZE[ph];
        g.vx = 0.0;
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        // Its shards break too, so the way to the stomp is clear
        self.projectiles.retain(|p| p.player_owned || p.kind != ProjectileKind::Shard);
        self.gargoyle_drops += 1;
        self.shake = self.shake.max(6.0);
        self.text(gx, gy - 14.0, "SHIELD SHATTERED!", lens_color_fx(self.gargoyle_color));
        self.fx(fxk::SPARKLE, gx, gy + 16.0, lens_color_fx(self.gargoyle_color), 18);
        events.extend([RealmEvent::Sfx("gargoyle_shatter"), RealmEvent::Haptic("heavy")]);
        if self.gargoyle_drops == 1 {
            self.show_hint("Crystal shield shattered! Stomp the Prism Gargoyle while it's dazed", 240);
        }
    }

    /// Glides at your side and keeps its distance; every few seconds it stops,
    /// glows and attacks: a fan of three shards or, in phase 2, also a dive to
    /// the floor. A stomp wakes it up: it flies high and rains shards on you while
    /// its shield reforms.
    fn update_gargoyle(&mut self, events: &mut Vec<RealmEvent>) {
        let ph = self.gargoyle_phase();
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::PrismGargoyle || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let layers = if ph == 1 { 2 } else { 1 };
        if g.hp == g.max_hp && g.state == GLIDE && g.state_timer <= 1 && self.gargoyle_turn == 0 {
            self.gargoyle_layers = layers;
            self.gargoyle_clock = 0;
        }
        let floor = NAVE as f32 * TS;
        let hover_y = floor - 4.0 * TS + (self.frame as f32 * 0.06).sin() * 12.0;
        let (lo, hi) = (ARENA_L as f32 * TS + 8.0, ARENA_R as f32 * TS - g.w - 8.0);
        let px = self.pcx();
        let side = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
        if g.state != DAZED && g.state != REFORM {
            self.gargoyle_clock += 1;
            if self.gargoyle_clock >= GARG_CYCLE[ph] {
                self.turn_heart();
            }
        }
        let (mut fan, mut drop) = (false, false);
        match g.state {
            GLIDE => {
                g.stun = 0;
                self.gargoyle_dir = side;
                // It hangs about four tiles away, on the side it already is
                let want = (px - side * 130.0 - g.w * 0.5).clamp(lo, hi);
                let spd = if ph == 1 { 2.2 } else { 1.6 };
                g.x = (g.x + (want - g.x).clamp(-spd, spd)).clamp(lo, hi);
                g.y += (hover_y - g.y).clamp(-3.0, 3.0);
                if g.state_timer >= GARG_GLIDE[ph] {
                    let dive = ph == 1 && self.gargoyle_turn % 2 == 0;
                    self.gargoyle_turn += 1;
                    g.state = if dive { DIVE_WINDUP } else { FAN_WINDUP };
                    g.state_timer = 0;
                    self.fx(fxk::RING, g.x + g.w * 0.5, g.y + g.h * 0.5, fxc::WHITE, 20);
                    events.push(RealmEvent::Sfx("prism_chime"));
                }
            }
            FAN_WINDUP => {
                self.gargoyle_dir = side;
                if g.state_timer >= GARG_WINDUP[ph] {
                    fan = true;
                    g.state = GLIDE;
                    g.state_timer = 0;
                }
            }
            DIVE_WINDUP => {
                // Backs up, then it is committed: the dive won't turn
                self.gargoyle_dir = side;
                g.y -= 0.9;
                g.x = (g.x - side * 0.8).clamp(lo, hi);
                if g.state_timer >= GARG_WINDUP[ph] {
                    self.gargoyle_aim = side;
                    g.state = DIVE;
                    g.state_timer = 0;
                    events.push(RealmEvent::Sfx("boss_roar"));
                }
            }
            DIVE => {
                let dir = self.gargoyle_aim;
                g.x = (g.x + dir * 5.6).clamp(lo, hi);
                g.y = (g.y + 5.6).min(floor - g.h);
                if g.state_timer >= 52 || g.x <= lo || g.x >= hi {
                    g.state = GLIDE;
                    g.state_timer = 0;
                }
            }
            DAZED => {
                g.y = (g.y + 4.5).min(floor - g.h);
                g.stun = (g.stun - 1).max(0);
                if g.stun == 0 {
                    g.state = REFORM;
                    g.state_timer = 0;
                    self.gargoyle_layers = layers;
                    self.turn_heart();
                    self.fx(fxk::RING, g.x + g.w * 0.5, g.y + g.h * 0.5, fxc::WHITE, 24);
                }
            }
            REFORM => {
                // Down again for the last second, with the shield nearly whole
                let left = GARG_REFORM[ph] - g.state_timer;
                let high = if left > 60 { hover_y - 4.0 * TS } else { hover_y };
                g.y += (high - g.y).clamp(-4.0, 4.0);
                self.gargoyle_dir = side;
                if g.state_timer > 40 && left > 60 {
                    let want = (px - g.w * 0.5).clamp(lo, hi);
                    g.x += (want - g.x).clamp(-2.4, 2.4);
                    drop = g.state_timer % GARG_RAIN[ph] == 0;
                }
                if g.state_timer >= GARG_REFORM[ph] {
                    g.state = GLIDE;
                    g.state_timer = 0;
                }
            }
            _ => {
                g.state = GLIDE;
                g.state_timer = 0;
            }
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
        self.guardian = Some(g);
        if drop {
            self.gargoyle_shard(gx, gy, std::f32::consts::FRAC_PI_2, 4.0, lens_color_fx(self.gargoyle_color));
            events.push(RealmEvent::Sfx("prism_ray"));
        }
        if fan {
            let ang = (self.pcy() - gy).atan2(px - gx);
            for k in [-1.0, 0.0, 1.0] {
                self.gargoyle_shard(gx, gy, ang + k * 0.42, 3.6, lens_color_fx(self.gargoyle_color));
            }
            events.push(RealmEvent::Sfx("prism_ray"));
        }
    }

    pub(super) fn citadel_reset(&mut self) {
        self.prism_rays.clear();
        self.lens_pending.clear();
        self.lens_cool = 0;
        self.prism_cool = 0;
        self.lens = 1;
        self.gargoyle_color = 1;
        self.gargoyle_clock = 0;
        self.gargoyle_turn = 0;
        self.gargoyle_layers = 1;
        self.apply_lens(false);
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    pub(super) fn glass_moth_step(&mut self, idx: usize) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        e.x = e.home_x + (t * 0.03).sin() * 48.0;
        e.y = e.home_y + (t * 0.06).sin() * 18.0;
        e.dir = if (t * 0.03).cos() > 0.0 { 1.0 } else { -1.0 };
    }

    pub(super) fn gargoyle_imp_step(&mut self, idx: usize, dx: f32) {
        {
            let e = &mut self.enemies[idx];
            if e.on_ground && e.tick % 65 == 20 {
                e.dir = if dx.abs() < 180.0 { dx.signum() } else { e.dir };
                e.vy = -6.0;
                e.on_ground = false;
            }
        }
        self.walker_step(idx, 1.5);
    }

    pub(super) fn bell_wisp_step(&mut self, idx: usize) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        e.x = e.home_x + (t * 0.025).cos() * 34.0;
        e.y = e.home_y + (t * 0.05).sin() * 14.0;
        e.dir = if (t * 0.025).sin() < 0.0 { 1.0 } else { -1.0 };
    }

    pub(super) fn shard_knight_step(&mut self, idx: usize) {
        self.walker_step(idx, 1.1);
    }

    /// Debug 33 (R-37): 1..=3 = set lens (Ruby/Emerald/Sapphire), 4 = fire Prism Ray, 5 = daze Gargoyle
    pub fn debug_citadel(&mut self, arg: u32) -> i32 {
        if self.realm != RealmId::Citadel {
            return 0;
        }
        let mut ev = Vec::new();
        match arg {
            1..=3 => {
                self.lens = arg as u8;
                self.lens_cool = 0;
                self.apply_lens(false);
                1
            }
            4 => {
                self.prism_cool = 0;
                self.prism_ray_tool(&mut ev, RealmInput::default());
                1
            }
            5 => {
                self.daze_gargoyle(&mut ev);
                1
            }
            _ => 0,
        }
    }
}
