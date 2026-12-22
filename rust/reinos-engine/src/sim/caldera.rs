// ============================================================================
// R-36 CORAL CALDERA: turquoise reef, porous brittle coral and hydrothermal
// geysers.
//  - X fires a Thermal Jet burst: propels Rumbo forward (or upward while
//    holding Up), shatters BRITTLE_CORAL in your path, spins TURBINE ->
//    TURBINE_ON (opening linked REEF_GATE for good), and knocks critters.
//  - Y toggles Caldera Pressure ON/OFF: every GEYSER_VENT erupts a rising
//    GEYSER_PLUME column that lifts Rumbo high.
//  - The Steam Nautilus: only a fresh eruption right under it flips it over,
//    and the steam has to build up again (geysers calm) before the next one.
//    It rolls along the floor and spits foam in turns; in its second phase it
//    rolls back too, and clogs two of the three vents with coral (X clears it).
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// The floor of the crater, where the Nautilus lives, and its three vents
pub const G: i32 = 108;
pub const ARENA_L: i32 = 146;
pub const ARENA_R: i32 = 192;
pub const NAUT_VENTS: [i32; 3] = [156, 169, 182];
pub const NAUT_W: f32 = 66.0;
pub const NAUT_H: f32 = 48.0;
pub const NAUT_DAZE: [i32; 2] = [200, 160];
/// What the Nautilus is doing (`Guardian::state`): 0 glides round you, 1 pulls
/// into its shell, 2 rolls, 3 lies flipped over, 4 climbs back, 5 drifts off
/// after a stomp, 6 swells up before the foam, 7 spits coral into the vents
pub const NAUT_ROLL: u8 = 2;
pub const NAUT_AWAY: u8 = 5;
pub const NAUT_CLOG: u8 = 7;
/// Frames the geysers have to be calm before an eruption can flip it, and how
/// long after the eruption it still does
pub const STEAM_FULL: i32 = 90;
const ERUPTION: i32 = 14;
const NAUT_GLIDE: [i32; 2] = [190, 150];
const NAUT_TELL: [i32; 2] = [48, 40];
pub const LINK_TURBINE: u8 = 11;

pub const JET_COOL: i32 = 20;
pub const PRESSURE_COOL: i32 = 22;

impl RealmWorld {
    // ------------------------------------------------------------------
    // X: Thermal Jet burst; Y: toggle Caldera Pressure
    // ------------------------------------------------------------------

    pub(super) fn jet_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.jet_cool > 0 || self.jet_air {
            return;
        }
        // (one per jump: the ground and the geysers give it back)
        self.jet_air = true;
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
        let fight = self.guardian.as_ref().is_some_and(|g| g.active && !g.defeated);
        if self.pressure {
            if self.steam >= STEAM_FULL {
                self.erupt_t = ERUPTION;
            } else if fight {
                self.text(self.pcx(), self.pcy() - 40.0, "WEAK STEAM! LET IT BUILD UP", fxc::BLUE);
            }
            self.steam = 0;
        }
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
            let mut blocked = false;
            for k in 1..=vh {
                let r = vr - k;
                let t = self.tile_at(vc, r);
                blocked |= is_solid(t);
                if self.pressure && !blocked {
                    if t == tile::AIR {
                        self.set_tile(vc, r, tile::GEYSER_PLUME);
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
            self.jet_air = false;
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
                    if self.pressure {
                        // The geyser it held back goes on up
                        self.set_geysers_now();
                    }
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
        if self.player.on_ground || self.player.swimming {
            self.jet_air = false;
        }
        self.erupt_t = (self.erupt_t - 1).max(0);
        if !self.pressure && self.steam < STEAM_FULL {
            self.steam += 1;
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
        if g.state == 3 || g.state == NAUT_AWAY {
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

    /// Takes the Nautilus's coral out of the arena vents
    fn unclog_vents(&mut self) {
        for c in std::mem::take(&mut self.nautilus_plugs) {
            if self.tile_at(c, G - 1) == tile::BRITTLE_CORAL {
                self.set_tile(c, G - 1, tile::AIR);
            }
        }
    }

    /// Phase 2: coral in two of the three vents (never on top of you)
    fn clog_vents(&mut self, events: &mut Vec<RealmEvent>) {
        self.unclog_vents();
        let free = self.nautilus_flips as usize % NAUT_VENTS.len();
        for (k, &c) in NAUT_VENTS.iter().enumerate() {
            let (x, y) = (c as f32 * TS, (G - 1) as f32 * TS);
            let p = &self.player;
            let under = p.x < x + TS + 2.0 && p.x + p.w > x - 2.0 && p.y + p.h > y && p.y < y + TS;
            if k == free || under || !matches!(self.tile_at(c, G - 1), tile::AIR | tile::GEYSER_PLUME) {
                continue;
            }
            self.set_tile(c, G - 1, tile::BRITTLE_CORAL);
            self.nautilus_plugs.push(c);
            self.fx(fxk::DEBRIS, x + 16.0, y + 16.0, fxc::PINK, 10);
        }
        self.set_geysers_now();
        self.shake = self.shake.max(3.0);
        events.push(RealmEvent::Sfx("coral_break"));
        if !self.nautilus_plugs.is_empty() {
            self.text(self.pcx(), self.pcy() - 30.0, "VENTS CLOGGED! JET THE CORAL (X)", fxc::PINK);
        }
    }

    fn update_nautilus(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::SteamNautilus || !g0.active || g0.defeated {
            if !self.nautilus_plugs.is_empty() {
                self.unclog_vents();
                self.set_geysers_now();
            }
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let floor = G as f32 * TS;
        let hover_y = floor - 4.2 * TS;
        let (lo, hi) = (ARENA_L as f32 * TS + 8.0, ARENA_R as f32 * TS - g.w - 8.0);
        let px = self.pcx();
        let toward = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
        let mut foam = 0;
        let mut clog = false;

        match g.state {
            0 => {
                // Gliding to and fro over you: that's how you lead it to a vent
                g.stun = 0;
                self.nautilus_dir = toward;
                let want = (px + (self.frame as f32 * 0.022).sin() * 5.0 * TS - g.w * 0.5).clamp(lo, hi);
                // (far away it hurries back, and starts nothing until it's near)
                let far = (want - g.x).abs() > 9.0 * TS;
                let spd = if far { 4.6 } else { [2.0, 2.5][ph] };
                if far {
                    g.state_timer = 0;
                }
                g.x += (want - g.x).clamp(-spd, spd);
                let y = hover_y + (self.frame as f32 * 0.06).sin() * 14.0;
                g.y += (y - g.y).clamp(-2.6, 2.6);
                if g.state_timer >= NAUT_GLIDE[ph] {
                    g.state_timer = 0;
                    self.nautilus_turn += 1;
                    self.nautilus_rolls = ph as i32 + 1;
                    g.state = if self.nautilus_turn % 2 == 1 { 1 } else { 6 };
                    events.push(RealmEvent::Sfx("nautilus_steam"));
                }
            }
            1 => {
                // Into its shell, spinning down to the floor: it is about to roll
                self.nautilus_dir = toward;
                g.y = (g.y + 4.0).min(floor - g.h);
                if g.state_timer >= NAUT_TELL[ph] {
                    g.state = NAUT_ROLL;
                    g.state_timer = 0;
                    g.vx = toward * [5.2, 6.0][ph];
                    self.nautilus_rolls -= 1;
                    events.push(RealmEvent::Sfx("thermal_jet"));
                }
            }
            NAUT_ROLL => {
                g.y = floor - g.h;
                g.x += g.vx;
                self.nautilus_dir = g.vx.signum();
                if g.x <= lo || g.x >= hi {
                    g.x = g.x.clamp(lo, hi);
                    self.shake = self.shake.max(4.0);
                    events.push(RealmEvent::Sfx("coral_break"));
                    g.state_timer = 0;
                    if self.nautilus_rolls > 0 {
                        // Phase 2: it winds up at the wall and rolls back
                        g.state = 1;
                        g.state_timer = NAUT_TELL[1] - 30;
                    } else {
                        g.state = 4;
                    }
                    g.vx = 0.0;
                }
            }
            3 => {
                // Flipped upside-down on the reef floor, open to stomps
                g.y = (g.y + 4.5).min(floor - g.h);
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    g.state = 4;
                    g.state_timer = 0;
                }
            }
            4 => {
                g.y -= 1.8;
                if g.y <= hover_y {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            NAUT_AWAY => {
                // After a stomp: off to the far side, out of reach
                g.stun = 0;
                if g.state_timer <= 1 {
                    self.nautilus_dir = if g.x > (lo + hi) * 0.5 { -1.0 } else { 1.0 };
                }
                g.x = (g.x + self.nautilus_dir * 3.6).clamp(lo, hi);
                g.y += (hover_y - g.y).clamp(-3.0, 3.0);
                if g.state_timer >= 130 {
                    g.state = if ph == 1 { NAUT_CLOG } else { 0 };
                    g.state_timer = 0;
                }
            }
            6 => {
                // Swelling up: foam is coming
                self.nautilus_dir = toward;
                if g.state_timer >= NAUT_TELL[ph] {
                    g.state = 0;
                    g.state_timer = 0;
                    foam = [3, 4][ph];
                }
            }
            NAUT_CLOG => {
                if g.state_timer >= 50 {
                    g.state = 0;
                    g.state_timer = 0;
                    clog = true;
                }
            }
            _ => {
                g.state = 0;
                g.state_timer = 0;
            }
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
        self.guardian = Some(g);
        // Only the eruption itself turns it over: it rides the old steam
        if self.erupt_t > 0
            && NAUT_VENTS.iter().any(|&c| {
                (c as f32 * TS + 16.0 - gx).abs() < 28.0 && self.tile_at(c, G - 1) == tile::GEYSER_PLUME
            })
        {
            self.flip_nautilus(events);
            return;
        }
        if clog {
            self.clog_vents(events);
        }
        if foam > 0 {
            let aim = (self.pcy() - gy).atan2(px - gx);
            for k in 0..foam {
                let ang = aim + (k as f32 - (foam - 1) as f32 * 0.5) * 0.36;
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
                    life: 130,
                    max_life: 130,
                    player_owned: false,
                    radius: 7.0,
                });
            }
            events.push(RealmEvent::Sfx("nautilus_steam"));
        }
    }

    pub(super) fn caldera_reset(&mut self) {
        self.jet_cool = 0;
        self.jet_timer = 0;
        self.jet_air = false;
        self.pressure_cool = 0;
        self.pressure = false;
        self.steam = STEAM_FULL;
        self.erupt_t = 0;
        self.nautilus_turn = 0;
        self.nautilus_rolls = 0;
        self.unclog_vents();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    const CALDERA_LEVEL: usize = 35;

    fn arena() -> RealmWorld {
        let mut w = build_realm_world(CALDERA_LEVEL);
        w.enemies.clear();
        w.wonder_wait = i32::MAX;
        put(&mut w, ARENA_L as f32 + 5.0, G);
        w.guardian.as_mut().unwrap().active = true;
        w
    }

    fn put(w: &mut RealmWorld, c: f32, r: i32) {
        w.player.x = c * TS;
        w.player.y = r as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.invuln = 0;
        step(w, 0, 2);
    }

    fn step(w: &mut RealmWorld, bits: u32, n: usize) {
        for _ in 0..n {
            w.player.invuln = 99;
            w.step(RealmInput::from_bits(bits), 760.0, 360.0);
        }
    }

    const X: u32 = 64;
    const Y: u32 = 128;
    const UP: u32 = 4;
    const A: u32 = 16;

    /// The Nautilus hovering over a vent, ready to be flipped
    fn over(w: &mut RealmWorld, c: i32) {
        let g = w.guardian.as_mut().unwrap();
        g.x = c as f32 * TS + 16.0 - g.w * 0.5;
        g.y = (G as f32 - 4.2) * TS;
        g.state = 0;
        g.state_timer = 0;
        g.stun = 0;
    }

    #[test]
    fn the_jet_works_once_per_jump_and_the_geysers_give_it_back() {
        let mut w = build_realm_world(CALDERA_LEVEL);
        w.enemies.clear();
        put(&mut w, 30.0, 40);
        step(&mut w, A, 18);
        step(&mut w, UP | X, 1);
        assert_eq!(w.caldera_jets, 1);
        step(&mut w, 0, JET_COOL as usize + 1);
        assert!(!w.player.on_ground);
        step(&mut w, UP | X, 1);
        assert_eq!(w.caldera_jets, 1, "only one per jump");
        step(&mut w, 0, 90);
        step(&mut w, UP | X, 1);
        assert_eq!(w.caldera_jets, 2, "the ground gives it back");
        // In the village geyser
        put(&mut w, 36.2, 40);
        step(&mut w, Y, 1);
        step(&mut w, 0, JET_COOL as usize + 2);
        step(&mut w, UP | X, 1);
        step(&mut w, 0, JET_COOL as usize + 1);
        assert!(!w.player.on_ground);
        assert_eq!(w.caldera_jets, 3);
    }

    #[test]
    fn a_coral_lid_stops_a_geyser_until_you_jet_it() {
        let mut w = build_realm_world(CALDERA_LEVEL);
        w.enemies.clear();
        w.debug_caldera(1);
        assert_eq!(w.tile_at(231, 85), tile::GEYSER_PLUME);
        assert_eq!(w.tile_at(231, 80), tile::AIR);
        put(&mut w, 231.2, 90);
        step(&mut w, 0, 40);
        step(&mut w, UP | X, 1);
        assert_eq!(w.tile_at(231, 84), tile::GEYSER_PLUME, "the lid is gone");
        assert_eq!(w.tile_at(231, 80), tile::GEYSER_PLUME, "and the geyser goes on");
    }

    #[test]
    fn only_a_fresh_eruption_flips_the_nautilus() {
        let mut w = arena();
        // Old steam does nothing
        step(&mut w, Y, 1);
        step(&mut w, 0, ERUPTION as usize + 10);
        over(&mut w, NAUT_VENTS[1]);
        step(&mut w, 0, 3);
        assert_eq!(w.guardian.as_ref().unwrap().state, 0);
        // Off and on again at once: weak steam
        step(&mut w, Y, 1);
        step(&mut w, 0, PRESSURE_COOL as usize + 1);
        over(&mut w, NAUT_VENTS[1]);
        step(&mut w, Y, 1);
        step(&mut w, 0, 2);
        assert!(w.pressure);
        assert_eq!(w.guardian.as_ref().unwrap().state, 0);
        // Built up: it flips, and takes one stomp
        step(&mut w, 0, PRESSURE_COOL as usize);
        step(&mut w, Y, 1);
        step(&mut w, 0, STEAM_FULL as usize);
        over(&mut w, NAUT_VENTS[1]);
        step(&mut w, Y, 1);
        step(&mut w, 0, 2);
        assert_eq!(w.guardian.as_ref().unwrap().state, 3, "flipped");
        let hp = w.guardian.as_ref().unwrap().hp;
        w.debug_caldera(0);
        step(&mut w, 0, 50);
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - 10.0;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        step(&mut w, 0, 5);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp - 2);
        assert_eq!(w.guardian.as_ref().unwrap().state, NAUT_AWAY);
        // Out of reach for a while, even of a good eruption
        w.steam = STEAM_FULL;
        w.guardian.as_mut().unwrap().x = NAUT_VENTS[1] as f32 * TS + 16.0 - g.w * 0.5;
        step(&mut w, Y, 1);
        step(&mut w, 0, 3);
        assert_eq!(w.guardian.as_ref().unwrap().state, NAUT_AWAY);
    }

    #[test]
    fn the_clogged_vents_open_with_the_jet_and_are_never_saved() {
        let mut w = arena();
        {
            let g = w.guardian.as_mut().unwrap();
            g.phase = 2;
            g.state = NAUT_CLOG;
            g.state_timer = 0;
        }
        step(&mut w, 0, 55);
        assert_eq!(w.nautilus_plugs.len(), 2);
        let c = w.nautilus_plugs[0];
        w.debug_caldera(1);
        assert_eq!(w.tile_at(c, G - 2), tile::AIR, "no geyser under the coral");
        // Not in the save
        let mut w2 = build_realm_world(CALDERA_LEVEL);
        assert!(w2.apply_save(&w.to_save_string()));
        for v in NAUT_VENTS {
            assert_ne!(w2.tile_at(v, G - 1), tile::BRITTLE_CORAL);
        }
        // X clears it
        w.debug_caldera(0);
        put(&mut w, c as f32 - 1.6, G);
        w.player.facing = 1.0;
        step(&mut w, X, 1);
        assert_ne!(w.tile_at(c, G - 1), tile::BRITTLE_CORAL);
        // And the rest goes with the fight
        w.guardian.as_mut().unwrap().defeated = true;
        step(&mut w, 0, 2);
        assert!(NAUT_VENTS.iter().all(|&v| w.tile_at(v, G - 1) != tile::BRITTLE_CORAL));
    }

    /// Plays the fight with real buttons, seeing what the Nautilus does `late`
    /// frames after it does it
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
            // The nearest vent that isn't clogged, and a place next to it
            let open = |c: i32| w.tile_at(c, G - 1) != tile::BRITTLE_CORAL;
            let vx = NAUT_VENTS
                .iter()
                .filter(|&&c| open(c))
                .map(|&c| c as f32 * TS + 16.0)
                .min_by(|a, b| (a - px).abs().total_cmp(&(b - px).abs()))
                .unwrap_or(px);
            let post = vx + if px < vx { -70.0 } else { 70.0 };
            match g.state {
                3 => {
                    go(&mut i, gx);
                    i.spin = w.pressure;
                    i.jump = w.player.on_ground && d.abs() < 90.0 && g.y > (G as f32 - 2.5) * TS;
                }
                NAUT_ROLL => {
                    let coming = d * g.vx < 0.0;
                    i.jump = w.player.on_ground && coming && d.abs() < 34.0 + 17.0 * g.vx.abs();
                }
                _ => {
                    go(&mut i, post);
                    if w.pressure {
                        i.spin = true;
                    } else {
                        i.spin = g.state != NAUT_AWAY
                            && g.state != 1
                            && w.steam >= STEAM_FULL
                            && NAUT_VENTS.iter().any(|&c| open(c) && (c as f32 * TS + 16.0 - gx).abs() < 14.0)
                            && (px - vx).abs() > 40.0;
                    }
                    let foam = w.projectiles.iter().any(|p| {
                        !p.player_owned && (p.x - px).abs() < 56.0 && (p.x - px) * p.vx < 0.0 && p.y > w.player.y - 8.0
                    });
                    i.jump = foam && w.player.on_ground;
                }
            }
            // Coral in the way: the jet
            let dir = if i.right { 1 } else { -1 };
            i.fire = (i.left || i.right)
                && (1..=2).any(|k| !open((px / TS) as i32 + dir * k))
                && !w.prev_fire;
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
    fn the_nautilus_falls_to_real_buttons() {
        for (fury, late) in [(false, 0), (false, 8), (false, 15), (true, 0), (true, 8), (true, 15)] {
            let mut w = arena();
            if fury {
                w.start_fury(&mut Vec::new());
            }
            let (secs, hits, stomps) = fight(&mut w, late);
            println!("Steam Nautilus (fury {fury}, {late} late): {secs:.1} s, {hits} hits taken, {stomps} stomps");
            assert!((30.0..150.0).contains(&secs), "{secs} s");
        }
    }
}
