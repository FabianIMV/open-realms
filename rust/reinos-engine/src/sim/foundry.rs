// ============================================================================
// R-33 GEARWORK FOUNDRY: a clanking ironworks where every gear in sight
// turns at once.
//  - Each rotor is a brass hub with one iron arm. X turns every rotor a
//    quarter turn counterclockwise, Y clockwise. Arms are solid: bridges
//    over the molten pits, steps up the Gear Tower, gates across the floor.
//  - An arm can't swing through you: stand in its way (or on its hub) and
//    that rotor jams while the others turn. That is how you set two rotors
//    against each other.
//  - A swinging arm bowls critters over.
//  - The Brass Colossus stomps across its forge floor. Stomps clang off its
//    armour; swing the great arm over the forge down onto its head and it
//    sits dazed, open to stomps.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Frames between two turns of the gears
pub const ROTOR_COOL: i32 = 14;
/// The forge floor and the arena of the Brass Colossus
pub const G: i32 = 74;
pub const ARENA_L: i32 = 258;
pub const ARENA_R: i32 = 300;
/// The Brass Colossus: its size, how long it sits dazed after a bonk
pub const COLOSSUS_W: f32 = 72.0;
pub const COLOSSUS_H: f32 = 80.0;
pub const COLOSSUS_DAZE: [i32; 2] = [220, 170];

/// The step of an arm pointing `dir` (0 north, 1 east, 2 south, 3 west)
pub fn arm_step(dir: u8) -> (i32, i32) {
    match dir % 4 {
        0 => (0, -1),
        1 => (1, 0),
        2 => (0, 1),
        _ => (-1, 0),
    }
}

impl Rotor {
    /// The cells of its arm pointing `dir`
    pub fn cells(&self, dir: u8) -> impl Iterator<Item = (i32, i32)> + '_ {
        let (dc, dr) = arm_step(dir);
        (1..=self.len).map(move |k| (self.c + dc * k, self.r + dr * k))
    }
}

fn covers(x: f32, y: f32, w: f32, h: f32, c: i32, r: i32) -> bool {
    let (cx0, cy0) = (c as f32 * TS, r as f32 * TS);
    x + w > cx0 + 1.0 && x < cx0 + TS - 1.0 && y + h > cy0 + 1.0 && y < cy0 + TS - 1.0
}

impl RealmWorld {
    // ------------------------------------------------------------------
    // X and Y: turn every gear
    // ------------------------------------------------------------------

    pub(super) fn gear_tool(&mut self, events: &mut Vec<RealmEvent>, sign: i32) {
        if self.rotor_cool > 0 {
            return;
        }
        self.rotor_cool = ROTOR_COOL;
        self.rotor_turns += 1;
        let (turned, jammed) = self.turn_rotors(events, sign);
        let (x, y) = (self.pcx(), self.player.y - 12.0);
        if turned > 0 {
            events.push(RealmEvent::Sfx("gear_turn"));
            self.shake = self.shake.max(1.5);
        }
        if jammed > 0 {
            events.push(RealmEvent::Sfx("gear_jam"));
            if turned == 0 {
                self.text(x, y, "JAMMED!", fxc::ORANGE);
            }
        }
        if self.rotor_turns <= 2 {
            self.show_hint(
                "X turns every gear left, Y every gear right • an arm can't swing through you: stand in its way to hold that gear",
                260,
            );
        }
    }

    /// Turns every rotor a quarter turn (`sign` -1 counterclockwise, 1
    /// clockwise). Returns how many turned and how many jammed
    pub fn turn_rotors(&mut self, events: &mut Vec<RealmEvent>, sign: i32) -> (i32, i32) {
        let mut turned = 0;
        let mut jammed = 0;
        for k in 0..self.rotors.len() {
            let rot = self.rotors[k];
            let to = ((rot.dir as i32 + 4 + sign) % 4) as u8;
            // Lift the old arm, then see if the new one fits
            for (c, r) in rot.cells(rot.dir) {
                if self.tile_at(c, r) == tile::ARM {
                    self.set_tile(c, r, tile::AIR);
                }
            }
            let mut blocked = false;
            let mut bonk = false;
            for (c, r) in rot.cells(to) {
                if self.tile_at(c, r) != tile::AIR {
                    blocked = true;
                    break;
                }
                let p = &self.player;
                if covers(p.x, p.y, p.w, p.h, c, r) {
                    blocked = true;
                    break;
                }
                if let Some(g) = self.guardian.as_ref() {
                    if g.active && !g.defeated && covers(g.x, g.y, g.w, g.h, c, r) {
                        blocked = true;
                        bonk = true;
                        break;
                    }
                }
            }
            if blocked {
                for (c, r) in rot.cells(rot.dir) {
                    if self.tile_at(c, r) == tile::AIR {
                        self.set_tile(c, r, tile::ARM);
                    }
                }
                jammed += 1;
                self.rotor_jams += 1;
                let (hx, hy) = (rot.c as f32 * TS + TS * 0.5, rot.r as f32 * TS + TS * 0.5);
                self.fx(fxk::SPARKLE, hx, hy, fxc::ORANGE, 6);
                if bonk {
                    self.bonk_colossus(events);
                }
                continue;
            }
            // Critters in the sweep are bowled over
            for i in 0..self.enemies.len() {
                let e = &self.enemies[i];
                if !e.alive || e.arena && !self.brawls.iter().any(|b| b.running) {
                    continue;
                }
                let (ex, ey, ew, eh) = (e.x, e.y, e.w, e.h);
                if rot.cells(to).any(|(c, r)| covers(ex, ey, ew, eh, c, r)) {
                    let dir = if ex + ew * 0.5 > rot.c as f32 * TS { 1.0 } else { -1.0 };
                    self.damage_enemy(events, i, 9, dir);
                }
            }
            for (c, r) in rot.cells(to) {
                self.set_tile(c, r, tile::ARM);
            }
            self.rotors[k].dir = to;
            turned += 1;
            let (tc, tr) = rot.cells(to).last().unwrap_or((rot.c, rot.r));
            self.fx(fxk::DUST, tc as f32 * TS + TS * 0.5, tr as f32 * TS + TS * 0.5, fxc::CREAM, 4);
        }
        (turned, jammed)
    }

    /// Lays every arm where its rotor points (on load and from a debug
    /// command), wiping all others
    pub fn set_arms_now(&mut self) {
        for k in 0..self.rotors.len() {
            let rot = self.rotors[k];
            for d in 0..4u8 {
                for (c, r) in rot.cells(d) {
                    if self.tile_at(c, r) == tile::ARM {
                        self.set_tile(c, r, tile::AIR);
                    }
                }
            }
        }
        for k in 0..self.rotors.len() {
            let rot = self.rotors[k];
            for (c, r) in rot.cells(rot.dir) {
                if self.tile_at(c, r) == tile::AIR {
                    self.set_tile(c, r, tile::ARM);
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Spark mite: a skittering spark that darts at you and hops
    pub(super) fn spark_mite_step(&mut self, idx: usize, dx: f32, dy: f32) {
        {
            let e = &mut self.enemies[idx];
            if e.hurt_timer == 0 && dx.abs() < 200.0 && dy.abs() < 60.0 && e.tick % 20 == 0 {
                e.dir = dx.signum();
            }
            if e.on_ground && e.tick % 70 == 35 {
                e.vy = -6.0;
                e.on_ground = false;
            }
        }
        self.walker_step(idx, 2.3);
    }

    /// Cog crab: a slow brass crab that walks sideways and turns at edges
    pub(super) fn cog_crab_step(&mut self, idx: usize) {
        self.walker_step(idx, 0.9);
    }

    /// Steam imp: a puff of steam with a grin that bobs about its vent and
    /// drifts toward you
    pub(super) fn steam_imp_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        let near = dx.abs() < 220.0 && dy.abs() < 160.0;
        let (tx, ty) = if near && e.hurt_timer == 0 {
            (e.x + dx.clamp(-60.0, 60.0), e.y + dy.clamp(-40.0, 40.0))
        } else {
            (e.home_x + (t * 0.03).sin() * 30.0, e.home_y + (t * 0.05).cos() * 14.0)
        };
        e.x += ((tx - e.x) * 0.02).clamp(-1.2, 1.2);
        e.y += ((ty - e.y) * 0.03).clamp(-1.0, 1.0);
        e.dir = if tx > e.x { 1.0 } else { -1.0 };
    }

    /// Rivet bat: hangs from the girders and swoops when you pass below
    pub(super) fn rivet_bat_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        match e.state {
            1 => {
                e.x += e.vx;
                e.y += e.vy;
                e.vy -= 0.12;
                e.timer -= 1;
                if e.timer <= 0 {
                    e.state = 2;
                }
            }
            2 => {
                e.x += (e.home_x - e.x) * 0.04;
                e.y += (e.home_y - e.y) * 0.04;
                if (e.x - e.home_x).abs() < 2.0 && (e.y - e.home_y).abs() < 2.0 {
                    e.state = 0;
                    e.timer = 60;
                }
            }
            _ => {
                e.y = e.home_y + (e.tick as f32 * 0.08).sin() * 3.0;
                if e.timer > 0 {
                    e.timer -= 1;
                } else if dx.abs() < 120.0 && dy > 20.0 && dy < 220.0 && e.hurt_timer == 0 {
                    e.state = 1;
                    e.timer = 50;
                    e.dir = dx.signum();
                    e.vx = dx.signum() * 2.6;
                    e.vy = 4.5;
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // The Brass Colossus
    // ------------------------------------------------------------------

    fn bonk_colossus(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.kind != GuardianKind::BrassColossus || g.state == 3 {
            return;
        }
        let ph = if g.phase == 2 { 1 } else { 0 };
        g.state = 3;
        g.state_timer = 0;
        g.stun = COLOSSUS_DAZE[ph];
        g.vx = 0.0;
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        self.colossus_bonks += 1;
        self.shake = self.shake.max(6.0);
        self.text(gx, gy - 14.0, "BONK!", fxc::YELLOW);
        self.fx(fxk::SPARKLE, gx, gy, fxc::YELLOW, 16);
        events.extend([RealmEvent::Sfx("colossus_bonk"), RealmEvent::Haptic("heavy")]);
        if self.colossus_bonks == 1 {
            self.show_hint("Dazed! Stomp its head before it shakes it off", 240);
        }
    }

    fn update_colossus(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::BrassColossus || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let floor = G as f32 * TS;
        let (lo, hi) = (ARENA_L as f32 * TS + 4.0, ARENA_R as f32 * TS - g.w - 4.0);
        let px = self.pcx();
        let mut sfx: Vec<&'static str> = Vec::new();
        let mut bolts = false;
        g.y = floor - g.h;
        match g.state {
            0 => {
                // Stomping back and forth across the forge floor
                g.stun = 0;
                let speed = if ph == 1 { 1.5 } else { 1.0 };
                if g.vx == 0.0 {
                    g.vx = if px < g.x + g.w * 0.5 { -speed } else { speed };
                }
                g.vx = g.vx.signum() * speed;
                g.x += g.vx;
                if g.x <= lo || g.x >= hi {
                    g.x = g.x.clamp(lo, hi);
                    g.vx = -g.vx;
                }
                self.colossus_dir = g.vx.signum();
                if g.state_timer % 40 == 0 {
                    sfx.push("colossus_step");
                }
                if g.state_timer >= if ph == 1 { 150 } else { 210 } {
                    g.state = 1;
                    g.state_timer = 0;
                    sfx.push("colossus_vent");
                }
            }
            1 => {
                // Venting steam: it stops and throws rivets out of its chimney
                if g.state_timer == 30 {
                    bolts = true;
                }
                if g.state_timer >= 60 {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            3 => {
                // Dazed by a gear arm: it can be stomped
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    g.state = 0;
                    g.state_timer = 0;
                    sfx.push("colossus_wake");
                }
            }
            _ => {
                g.state = 0;
                g.state_timer = 0;
            }
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        self.guardian = Some(g);
        if bolts {
            let n = if ph == 1 { 4 } else { 3 };
            for k in 0..n {
                let vx = (k as f32 - (n - 1) as f32 * 0.5) * 1.6;
                self.spawn_enemy_shot(ProjectileKind::Gear, gx, gy + 6.0, vx, -6.5, paint::NONE);
            }
        }
        for s in sfx {
            events.push(RealmEvent::Sfx(s));
        }
    }

    /// The Colossus isn't dazed: stomps clang off it
    pub fn colossus_needs_bonk(&self) -> bool {
        self.guardian
            .as_ref()
            .is_some_and(|g| g.kind == GuardianKind::BrassColossus && g.stun <= 0)
    }

    // ------------------------------------------------------------------
    // Every frame
    // ------------------------------------------------------------------

    pub(super) fn foundry_reset(&mut self) {
        if self.realm != RealmId::Foundry {
            return;
        }
        self.rotor_cool = 0;
    }

    pub(super) fn update_foundry(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Foundry {
            return;
        }
        if self.rotor_cool > 0 {
            self.rotor_cool -= 1;
        }
        self.update_colossus(events);
    }

    /// pe_debug 29: turns every gear at once (`arg` 0 left, 1 right), with
    /// no cooldown; 2 + n points every rotor to direction n (0 north .. 3
    /// west) without any checks
    pub fn debug_gears(&mut self, arg: u32) -> bool {
        if self.realm != RealmId::Foundry || arg > 5 {
            return false;
        }
        if arg >= 2 {
            for r in self.rotors.iter_mut() {
                r.dir = (arg - 2) as u8;
            }
            self.set_arms_now();
        } else {
            let mut ev = Vec::new();
            self.turn_rotors(&mut ev, if arg == 0 { -1 } else { 1 });
        }
        self.rotor_cool = 0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const FOUNDRY_LEVEL: usize = 32;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn hold(w: &mut RealmWorld, input: RealmInput, n: usize) {
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(input, 760.0, 360.0);
        }
    }

    fn put(w: &mut RealmWorld, c: f32, foot: i32) {
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = foot as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.on_ground = true;
        w.camera_x = w.player.x - 380.0;
        w.camera_y = w.player.y - 180.0;
        idle(w, 3);
    }

    fn foundry() -> RealmWorld {
        let mut w = build_realm_world(FOUNDRY_LEVEL);
        assert_eq!(w.realm, RealmId::Foundry);
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
        idle(&mut w, 5);
        w
    }

    fn turn(w: &mut RealmWorld, sign: i32) {
        w.rotor_cool = 0;
        let b = if sign < 0 {
            RealmInput { fire: true, ..Default::default() }
        } else {
            RealmInput { spin: true, ..Default::default() }
        };
        w.player.invuln = 600;
        w.step(b, 760.0, 360.0);
        idle(w, 2);
    }

    fn rotor_at(w: &RealmWorld, c: i32, r: i32) -> usize {
        w.rotors.iter().position(|o| o.c == c && o.r == r).unwrap()
    }

    #[test]
    fn every_arm_starts_where_its_rotor_points() {
        let w = foundry();
        assert!(w.rotors.len() >= 10);
        for rot in &w.rotors {
            assert_eq!(w.tile_at(rot.c, rot.r), tile::HUB);
            for (c, r) in rot.cells(rot.dir) {
                assert_eq!(w.tile_at(c, r), tile::ARM, "arm of ({},{}) at ({c},{r})", rot.c, rot.r);
            }
        }
    }

    #[test]
    fn the_gate_swings_open_and_the_floor_jams_an_arm() {
        let mut w = foundry();
        let gate = rotor_at(&w, 56, 70);
        assert_eq!(w.tile_at(56, 72), tile::ARM, "the gate is shut");
        put(&mut w, 30.5, G);
        turn(&mut w, 1);
        assert_eq!(w.rotor_turns, 1);
        assert_eq!(w.rotors[gate].dir, 3, "it swung west");
        assert_eq!(w.tile_at(56, 72), tile::AIR);
        assert_eq!(w.tile_at(55, 70), tile::ARM);
        // The Molten Gap's arms can't point south: the floor jams them
        let r1 = rotor_at(&w, 65, 73);
        let jams = w.rotor_jams;
        turn(&mut w, 1);
        assert_eq!(w.rotors[r1].dir, 1, "east, and south is the floor");
        assert!(w.rotor_jams > jams);
    }

    #[test]
    fn hold_the_west_hub_and_the_molten_gap_bridges() {
        let mut w = foundry();
        let (r1, r2) = (rotor_at(&w, 65, 73), rotor_at(&w, 78, 73));
        put(&mut w, 60.5, G);
        // Y: both arms point east; only half a bridge
        turn(&mut w, 1);
        assert_eq!((w.rotors[r1].dir, w.rotors[r2].dir), (1, 1));
        // Stand on the west hub and turn left twice: the west arm jams, the
        // east one swings round to the west
        put(&mut w, 65.5, 73);
        turn(&mut w, -1);
        turn(&mut w, -1);
        assert_eq!((w.rotors[r1].dir, w.rotors[r2].dir), (1, 3), "held east, swung west");
        for c in 66..=77 {
            assert_eq!(w.tile_at(c, 73), tile::ARM, "the bridge at {c}");
        }
        // And across it
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 150);
        assert!(w.pcx() > 79.0 * TS, "across, at {}", w.pcx() / TS);
        assert_eq!(w.player.hp, w.player.max_hp);
    }

    #[test]
    fn a_sweeping_arm_bowls_a_critter_over() {
        let mut w = build_realm_world(FOUNDRY_LEVEL);
        idle(&mut w, 5);
        let gate = rotor_at(&w, 56, 70);
        // A crab right where the gate swings west
        let k = w.enemies.iter().position(|e| e.kind == EnemyKind::CogCrab).unwrap();
        {
            let e = &mut w.enemies[k];
            e.x = 54.5 * TS - e.w * 0.5;
            e.y = 71.0 * TS - e.h;
            e.home_x = e.x;
            e.home_y = e.y;
            e.hurt_timer = 0;
        }
        put(&mut w, 30.5, G);
        let mut ev = Vec::new();
        w.turn_rotors(&mut ev, 1);
        assert_eq!(w.rotors[gate].dir, 3);
        assert!(!w.enemies[k].alive, "bowled over");
    }

    #[test]
    fn the_great_arm_bonks_the_colossus_and_then_it_takes_stomps() {
        let mut w = foundry();
        let great = rotor_at(&w, (ARENA_L + ARENA_R) / 2, 64);
        put(&mut w, 262.5, G);
        {
            let g = w.guardian.as_mut().unwrap();
            g.active = true;
        }
        idle(&mut w, 10);
        let hp = w.guardian.as_ref().unwrap().hp;
        // Lit up and armoured: a stomp clangs off
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(&mut w, 10);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
        // Wait for it under the hub and swing the arm down (east -> south)
        put(&mut w, 262.5, G);
        let mut bonked = false;
        for _ in 0..900 {
            idle(&mut w, 1);
            let g = w.guardian.as_ref().unwrap();
            let hub_x = ((ARENA_L + ARENA_R) / 2) as f32 * TS + TS * 0.5;
            if w.rotors[great].dir == 1 && (g.x + g.w * 0.5 - hub_x).abs() < 10.0 {
                turn(&mut w, 1);
                bonked = w.guardian.as_ref().unwrap().state == 3;
                break;
            }
        }
        assert!(bonked, "bonked");
        assert_eq!(w.colossus_bonks, 1);
        assert_eq!(w.rotors[great].dir, 1, "the arm jammed on its head");
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(&mut w, 10);
        assert!(w.guardian.as_ref().unwrap().hp < hp, "a stomp lands");
    }

    #[test]
    fn the_gears_are_saved_and_laid_again_on_load() {
        let mut w = foundry();
        put(&mut w, 30.5, G);
        turn(&mut w, 1);
        turn(&mut w, 1);
        let dirs: Vec<u8> = w.rotors.iter().map(|r| r.dir).collect();
        let save = w.to_save_string();
        assert!(save.contains("fundicion"));
        let mut w2 = foundry();
        assert!(w2.apply_save(&save));
        let dirs2: Vec<u8> = w2.rotors.iter().map(|r| r.dir).collect();
        assert_eq!(dirs, dirs2);
        assert_eq!(w2.rotor_turns, 2);
        let mut laid = std::collections::HashSet::new();
        for rot in &w2.rotors {
            for (c, r) in rot.cells(rot.dir) {
                assert!(w2.tile_at(c, r) == tile::ARM || is_solid(w2.tile_at(c, r)), "arm laid at ({c},{r})");
                laid.insert((c, r));
            }
        }
        for r in 0..w2.rows as i32 {
            for c in 0..w2.cols as i32 {
                if w2.tile_at(c, r) == tile::ARM {
                    assert!(laid.contains(&(c, r)), "no stale arm at ({c},{r})");
                }
            }
        }
    }

    #[test]
    fn the_twin_gaps_the_stair_press_and_rivet_row_can_be_solved() {
        // Twin Gaps: Y twice (the floor jams the east arm), then hold the
        // west hub and X twice
        let mut w = foundry();
        let (r3, r4, r5) = (rotor_at(&w, 149, 73), rotor_at(&w, 162, 73), rotor_at(&w, 174, 73));
        put(&mut w, 140.5, G);
        turn(&mut w, 1);
        turn(&mut w, 1);
        assert_eq!((w.rotors[r3].dir, w.rotors[r4].dir), (1, 1));
        put(&mut w, 149.5, 73);
        turn(&mut w, -1);
        turn(&mut w, -1);
        assert_eq!((w.rotors[r3].dir, w.rotors[r4].dir), (1, 3));
        for c in 150..=161 {
            assert_eq!(w.tile_at(c, 73), tile::ARM, "twin bridge at {c}");
        }
        // The long arm: one Y from where it stands
        put(&mut w, 168.5, G);
        let d5 = w.rotors[r5].dir;
        assert_eq!(d5, 0, "the long arm points up");
        turn(&mut w, 1);
        assert_eq!(w.rotors[r5].dir, 1);
        for c in 175..=186 {
            assert_eq!(w.tile_at(c, 73), tile::ARM, "long bridge at {c}");
        }
        // Stair Press: one Y from the start makes the staircase
        let mut w = foundry();
        put(&mut w, 100.5, G);
        turn(&mut w, 1);
        assert_eq!(w.tile_at(116, 71), tile::ARM);
        assert_eq!(w.tile_at(118, 68), tile::ARM);
        assert_eq!(w.tile_at(116, 65), tile::ARM);
        // Rivet Row: Y three times (the floor holds the first arm east)
        let mut w = foundry();
        let (a, b) = (rotor_at(&w, 215, 71), rotor_at(&w, 221, 68));
        put(&mut w, 205.5, G);
        for _ in 0..3 {
            turn(&mut w, 1);
        }
        assert_eq!((w.rotors[a].dir, w.rotors[b].dir), (1, 3));
    }

    #[test]
    fn debug_gears_points_and_turns() {
        let mut w = foundry();
        assert!(w.debug_gears(3));
        assert!(w.rotors.iter().all(|r| r.dir == 1));
        assert!(w.debug_gears(0));
        assert!(!w.debug_gears(9));
    }
}
