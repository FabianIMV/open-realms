// ============================================================================
// R-36 CORAL CALDERA: turquoise reef, porous brittle coral and hydrothermal
// geysers.
//  - X fires a Thermal Jet burst: propels Rumbo forward (or upward while
//    holding Up), shatters BRITTLE_CORAL in your path, spins TURBINE ->
//    TURBINE_ON (opening linked REEF_GATE for good), and knocks critters.
//  - Y toggles Caldera Pressure ON/OFF: every GEYSER_VENT erupts a rising
//    GEYSER_PLUME column that lifts Rumbo high and flips the Steam Nautilus
//    upside-down when it floats over an active vent!
// ============================================================================

use crate::types::*;

use super::RealmEvent;

pub const G: i32 = 74;
pub const ARENA_L: i32 = 252;
pub const ARENA_R: i32 = 298;
pub const NAUT_W: f32 = 66.0;
pub const NAUT_H: f32 = 48.0;
pub const NAUT_DAZE: [i32; 2] = [220, 170];
pub const LINK_TURBINE: u8 = 11;

pub const JET_COOL: i32 = 20;
pub const PRESSURE_COOL: i32 = 22;

impl RealmWorld {
    // ------------------------------------------------------------------
    // X: Thermal Jet burst; Y: toggle Caldera Pressure
    // ------------------------------------------------------------------

    pub(super) fn jet_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.jet_cool > 0 {
            return;
        }
        let dir = if self.player.facing < 0.0 { -1.0 } else { 1.0 };
        if input.up {
            self.player.vy = -8.6;
            self.player.on_ground = false;
        } else {
            self.player.vx = dir * 8.4;
            if !self.player.on_ground {
                self.player.vy = self.player.vy.min(-1.2);
            }
        }
        self.jet_cool = JET_COOL;
        self.jet_timer = 14;
        self.caldera_jets += 1;
        let (px, py) = (self.pcx(), self.pcy());
        self.fx(fxk::RING, px, py, fxc::CYAN, 14);
        self.fx(fxk::SPLASH, px, py, fxc::SKY, 10);
        events.extend([RealmEvent::Sfx("thermal_jet"), RealmEvent::Haptic("light")]);
        if self.caldera_jets <= 2 {
            self.show_hint(
                "Thermal Jet (X): dashes forward (or ▲+X up), shatters pink coral and spins turbines!",
                240,
            );
        }
        // Immediate check in front of Rumbo so close coral/turbines react crisp
        self.jet_check_hits(events);
    }

    pub(super) fn pressure_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.pressure_cool > 0 {
            return;
        }
        self.pressure = !self.pressure;
        self.pressure_cool = PRESSURE_COOL;
        self.caldera_valves += 1;
        self.set_geysers_now();
        let (px, py) = (self.pcx(), self.pcy());
        self.fx(
            fxk::RING,
            px,
            py,
            if self.pressure { fxc::CYAN } else { fxc::BLUE },
            16,
        );
        self.text(
            px,
            py - 22.0,
            if self.pressure { "GEYSERS ON!" } else { "GEYSERS CALM" },
            fxc::CYAN,
        );
        events.extend([
            RealmEvent::Sfx(if self.pressure { "geyser_on" } else { "geyser_off" }),
            RealmEvent::Haptic("medium"),
        ]);
        if self.caldera_valves <= 2 {
            self.show_hint("Pressure Valve (Y): erupts every hydrothermal vent so you can ride the plumes!", 240);
        }
    }

    /// Rebuilds every GEYSER_PLUME column above GEYSER_VENT according to `self.pressure`
    pub fn set_geysers_now(&mut self) {
        let vents = self.geyser_vents.clone();
        for (vc, vr, vh) in vents {
            for k in 1..=vh {
                let r = vr - k;
                let t = self.tile_at(vc, r);
                if self.pressure {
                    if t == tile::AIR {
                        self.set_tile(vc, r, tile::GEYSER_PLUME);
                    } else if is_solid(t) {
                        break;
                    }
                } else if t == tile::GEYSER_PLUME {
                    self.set_tile(vc, r, tile::AIR);
                }
            }
        }
    }

    /// Rising thermal plume lift (called from sim/mod.rs)
    pub(super) fn caldera_float(&mut self) -> bool {
        if self.realm != RealmId::Caldera || !self.pressure {
            return false;
        }
        let c = (self.pcx() / TS).floor() as i32;
        let r = (self.pcy() / TS).floor() as i32;
        let rf = ((self.player.y + self.player.h - 2.0) / TS).floor() as i32;
        if self.tile_at(c, r) == tile::GEYSER_PLUME || self.tile_at(c, rf) == tile::GEYSER_PLUME {
            self.player.vy = (self.player.vy - 0.72).max(-6.4);
            self.player.on_ground = false;
            return true;
        }
        false
    }

    fn jet_check_hits(&mut self, events: &mut Vec<RealmEvent>) {
        let dir = if self.player.facing < 0.0 { -1 } else { 1 };
        let pc = (self.pcx() / TS).floor() as i32;
        let pr = (self.pcy() / TS).floor() as i32;
        for dr in -1..=1 {
            for dc in 0..=2 {
                let c = pc + dir * dc;
                let r = pr + dr;
                let t = self.tile_at(c, r);
                if t == tile::BRITTLE_CORAL {
                    // Shatter the connected coral column
                    let mut rr = r;
                    while self.tile_at(c, rr - 1) == tile::BRITTLE_CORAL {
                        rr -= 1;
                    }
                    while self.tile_at(c, rr) == tile::BRITTLE_CORAL {
                        self.set_tile(c, rr, tile::AIR);
                        self.fx(fxk::DEBRIS, c as f32 * TS + 16.0, rr as f32 * TS + 16.0, fxc::PINK, 5);
                        self.corals_broken += 1;
                        rr += 1;
                    }
                    self.shake = self.shake.max(3.0);
                    events.push(RealmEvent::Sfx("coral_break"));
                } else if t == tile::TURBINE {
                    self.spin_turbine(events, c, r);
                }
            }
        }
        // Also bonk enemies within reach during jet burst
        let (px, py) = (self.pcx(), self.pcy());
        for ei in 0..self.enemies.len() {
            let e = &self.enemies[ei];
            if !e.alive || e.hurt_timer > 0 {
                continue;
            }
            if (e.x + e.w * 0.5 - px).abs() < 36.0 && (e.y + e.h * 0.5 - py).abs() < 28.0 {
                let kd = if e.x + e.w * 0.5 >= px { 1.0 } else { -1.0 };
                self.damage_enemy(events, ei, 1, kd);
            }
        }
    }

    fn spin_turbine(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        self.set_tile(c, r, tile::TURBINE_ON);
        self.fx(fxk::RING, x, y, fxc::CYAN, 18);
        self.text(x, y - 16.0, "TURBINE SPINNING!", fxc::CYAN);
        events.extend([RealmEvent::Sfx("turbine_spin"), RealmEvent::Haptic("medium")]);
        for k in 0..self.links.len() {
            let l = self.links[k];
            if l.kind == LINK_TURBINE && l.c == c && l.r == r {
                for rr in l.r0..=l.r1 {
                    for cc in l.c0..=l.c1 {
                        if self.tile_at(cc, rr) == tile::REEF_GATE {
                            self.set_tile(cc, rr, tile::AIR);
                            self.fx(fxk::SPLASH, cc as f32 * TS + 16.0, rr as f32 * TS + 16.0, fxc::CYAN, 4);
                        }
                    }
                }
                events.push(RealmEvent::Sfx("gate_open"));
            }
        }
    }

    // ------------------------------------------------------------------
    // Per-frame update
    // ------------------------------------------------------------------

    pub(super) fn update_caldera(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Caldera {
            return;
        }
        if self.jet_cool > 0 {
            self.jet_cool -= 1;
        }
        if self.pressure_cool > 0 {
            self.pressure_cool -= 1;
        }
        if self.jet_timer > 0 {
            self.jet_timer -= 1;
            self.jet_check_hits(events);
        }
        self.update_nautilus(events);
    }

    fn flip_nautilus(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.state == 3 {
            return;
        }
        let ph = if g.phase == 2 { 1 } else { 0 };
        g.state = 3;
        g.state_timer = 0;
        g.stun = NAUT_DAZE[ph];
        g.vx = 0.0;
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        self.nautilus_flips += 1;
        self.shake = self.shake.max(6.0);
        self.text(gx, gy - 14.0, "SHELL FLIPPED!", fxc::CYAN);
        self.fx(fxk::SPLASH, gx, gy + 16.0, fxc::CYAN, 16);
        events.extend([RealmEvent::Sfx("nautilus_flip"), RealmEvent::Haptic("heavy")]);
        if self.nautilus_flips == 1 {
            self.show_hint("Flipped by the geyser! Stomp the Steam Nautilus's soft belly", 240);
        }
    }

    fn update_nautilus(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::SteamNautilus || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let floor = G as f32 * TS;
        let hover_y = floor - 4.2 * TS;
        let (lo, hi) = (ARENA_L as f32 * TS + 8.0, ARENA_R as f32 * TS - g.w - 8.0);
        let px = self.pcx();
        let mut shoot = false;
        let mut over_plume = false;

        match g.state {
            0 => {
                g.stun = 0;
                let dir = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
                self.nautilus_dir = dir;
                let spd = if ph == 1 || self.fury { 2.1 } else { 1.4 };
                g.x = (g.x + dir * spd).clamp(lo, hi);
                g.y = hover_y + (self.frame as f32 * 0.06).sin() * 16.0;
                if g.state_timer % if ph == 1 || self.fury { 65 } else { 95 } == 45 {
                    shoot = true;
                }
                if self.pressure {
                    let gc = ((g.x + g.w * 0.5) / TS).floor() as i32;
                    let gr = ((g.y + g.h * 0.5) / TS).floor() as i32;
                    if self.tile_at(gc, gr) == tile::GEYSER_PLUME
                        || self.tile_at(gc, gr + 1) == tile::GEYSER_PLUME
                    {
                        over_plume = true;
                    }
                }
            }
            3 => {
                // Flipped upside-down on the reef floor, open to stomps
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
        if over_plume {
            self.flip_nautilus(events);
        } else if shoot {
            let ang = (self.pcy() - gy).atan2(px - gx);
            let id = self.next_id;
            self.next_id += 1;
            self.projectiles.push(Projectile {
                id,
                kind: ProjectileKind::Foam,
                x: gx,
                y: gy,
                vx: ang.cos() * 3.6,
                vy: ang.sin() * 3.6,
                color: fxc::CYAN,
                life: 120,
                max_life: 120,
                player_owned: false,
                radius: 7.0,
            });
            events.push(RealmEvent::Sfx("nautilus_steam"));
        }
    }

    pub(super) fn caldera_reset(&mut self) {
        self.jet_cool = 0;
        self.jet_timer = 0;
        self.pressure_cool = 0;
        self.pressure = false;
        self.set_geysers_now();
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    pub(super) fn puffer_orb_step(&mut self, idx: usize) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        e.x = e.home_x + (t * 0.02).sin() * 36.0;
        e.y = e.home_y + (t * 0.06).sin() * 12.0;
        e.dir = if (t * 0.02).cos() > 0.0 { 1.0 } else { -1.0 };
        e.state = if (e.tick / 90) % 2 == 1 { 1 } else { 0 };
    }

    pub(super) fn reef_shrimp_step(&mut self, idx: usize, dx: f32) {
        {
            let e = &mut self.enemies[idx];
            if e.on_ground && e.tick % 55 == 25 {
                e.dir = if dx.abs() < 160.0 { dx.signum() } else { e.dir };
                e.vy = -5.4;
                e.on_ground = false;
            }
        }
        self.walker_step(idx, 1.9);
    }

    pub(super) fn vent_crab_step(&mut self, idx: usize) {
        self.walker_step(idx, 1.0);
    }

    pub(super) fn anemone_jelly_step(&mut self, idx: usize) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        e.x = e.home_x + (t * 0.018).sin() * 24.0;
        e.y = e.home_y + (t * 0.055).sin() * 28.0;
        e.dir = if (t * 0.018).cos() > 0.0 { 1.0 } else { -1.0 };
    }

    /// Debug 32 (R-36): 0 = pressure off, 1 = pressure on, 2 = fire Thermal Jet, 3 = flip Nautilus
    pub fn debug_caldera(&mut self, arg: u32) -> i32 {
        if self.realm != RealmId::Caldera {
            return 0;
        }
        let mut ev = Vec::new();
        match arg {
            0 => {
                self.pressure = false;
                self.pressure_cool = 0;
                self.set_geysers_now();
                1
            }
            1 => {
                self.pressure = true;
                self.pressure_cool = 0;
                self.set_geysers_now();
                1
            }
            2 => {
                self.jet_cool = 0;
                self.jet_tool(&mut ev, RealmInput::default());
                1
            }
            3 => {
                self.flip_nautilus(&mut ev);
                1
            }
            _ => 0,
        }
    }
}
