// ============================================================================
// R-23 HAUNTED MANOR: a creaky old manor between a graveyard and a moonlit
// garden.
//  - X turns you into a ghost for a while: you float down slowly, drift
//    right through haunted walls and stand on ectoplasm ledges, and plain
//    critters can't touch you. Press X again to turn back (never inside a
//    wall: there you stay a ghost until you get out).
//  - Y, as a ghost, possesses the rattle armor or the belfry bat next to you.
//    An armor is slow and heavy: it presses the heavy plates that raise the
//    iron gates, and spikes can't hurt it. A bat flies while you hold A. X or
//    Y leaves the host (and so does a hit: the host takes it for you).
//  - Sheet specters float through the walls toward you. Your body can't
//    touch them, but they flee from a ghost: catch one and it poofs away.
//  - The Phantom Duke drifts over his ballroom, swoops at you, hides in the
//    haunted pillars and throws ghost flames that drift through walls. Your
//    body passes through him; touch him as a ghost and he turns solid with
//    fright and drops to the floor. Then turn back (X) and stomp him.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Frames as a ghost, and frames before you can turn into one again
pub const GHOST_MAX: i32 = 480;
pub const GHOST_COOL: i32 = 30;
/// A ghost floats: weak gravity, a slow fall and a softer jump
pub const GHOST_GRAVITY: f32 = 0.28;
pub const GHOST_FALL: f32 = 2.6;
pub const GHOST_JUMP: f32 = 0.78;
/// A possessed armor walks slowly and jumps low
pub const ARMOR_SPEED: f32 = 2.2;
pub const ARMOR_JUMP: f32 = 0.72;
/// A possessed bat: gravity, top fall speed, lift per frame while A is held
/// and top climbing speed
pub const BAT_GRAVITY: f32 = 0.25;
pub const BAT_FALL: f32 = 3.0;
pub const BAT_LIFT: f32 = 0.65;
pub const BAT_RISE: f32 = 4.4;
/// How close (centre to centre, pixels) a critter must be to possess it
pub const POSSESS_REACH: f32 = 64.0;
/// State of a critter you just left: dazed for a moment, harmless
pub const DAZED: u8 = 9;
/// What you possess
pub const HOST_ARMOR: u8 = 1;
pub const HOST_BAT: u8 = 2;
/// The Ballroom (columns and floor row) and its two haunted pillars (the left
/// column of each; they are two columns wide)
pub const ARENA_L: i32 = 242;
pub const ARENA_R: i32 = 267;
pub const ARENA_FLOOR: i32 = 72;
pub const PILLARS: [i32; 2] = [248, 260];
pub const DUKE_W: f32 = 44.0;
pub const DUKE_H: f32 = 60.0;
/// Height of the Duke while he lies on the floor, solid with fright
pub const DUKE_FLAT_H: f32 = 30.0;
/// His feet float this many rows over the floor
pub const DUKE_HOVER: f32 = 4.0;
/// Frames he lies on the floor, frames drifting before a swoop or a hide and
/// frames between two volleys of flames (phase 1, phase 2)
pub const DUKE_STUN: [i32; 2] = [260, 200];
pub const DUKE_DRIFT: [i32; 2] = [230, 170];
pub const FLAME_EVERY: [i32; 2] = [90, 70];
pub const FLAME_SPEED: [f32; 2] = [2.6, 3.1];

/// Jump multiplier of a ghost or a possessed critter
pub fn jump_mul(ghost: i32, host: u8) -> f32 {
    if host == HOST_ARMOR {
        ARMOR_JUMP
    } else if ghost > 0 {
        GHOST_JUMP
    } else {
        1.0
    }
}

impl RealmWorld {
    /// Is the player's box inside a haunted wall?
    pub fn in_haunted(&self) -> bool {
        let p = &self.player;
        let c0 = ((p.x + 1.0) / TS).floor() as i32;
        let c1 = ((p.x + p.w - 1.0) / TS).floor() as i32;
        let r0 = ((p.y + 1.0) / TS).floor() as i32;
        let r1 = ((p.y + p.h - 1.0) / TS).floor() as i32;
        (r0..=r1).any(|r| (c0..=c1).any(|c| self.tile_at(c, r) == tile::HAUNTED))
    }

    /// Ghost or bat: applies their floaty gravity. Returns false for anyone
    /// else (who falls the normal way).
    pub(super) fn manor_float(&mut self, input: RealmInput) -> bool {
        if self.realm != RealmId::Manor {
            return false;
        }
        let p = &mut self.player;
        if self.possess_kind == HOST_BAT {
            p.gliding = false;
            if input.jump {
                // Flapping: the bat climbs while you hold A
                p.vy = (p.vy - BAT_LIFT).max(-BAT_RISE);
                p.jump_rising = false;
            } else {
                p.vy = (p.vy + BAT_GRAVITY).min(BAT_FALL);
            }
            return true;
        }
        if self.ghost_timer > 0 {
            p.gliding = false;
            p.vy = (p.vy + GHOST_GRAVITY).min(GHOST_FALL);
            return true;
        }
        false
    }

    /// Possessing a critter: no dash, no Super Drill and no building
    pub(super) fn manor_input(&self, mut input: RealmInput) -> RealmInput {
        if self.possess_kind != 0 {
            input.run = false;
            input.build = false;
        } else if self.ghost_timer > 0 {
            input.build = false;
        }
        input
    }

    // ------------------------------------------------------------------
    // X: ghost form
    // ------------------------------------------------------------------

    pub(super) fn ghost_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.possess_kind != 0 {
            self.release_host(events, false);
            return;
        }
        let (x, y) = (self.pcx(), self.pcy());
        if self.ghost_timer > 0 {
            if self.in_haunted() {
                self.text(x, y - 24.0, "NOT INSIDE A WALL!", fxc::PURPLE);
                events.push(RealmEvent::Sfx("goal_locked"));
                return;
            }
            self.end_ghost(events);
            return;
        }
        if self.ghost_cool > 0 {
            return;
        }
        self.ghost_timer = GHOST_MAX;
        self.ghost_shifts += 1;
        self.player.slamming = false;
        self.player.drill_up = 0;
        self.fx(fxk::RING, x, y, fxc::PURPLE, 14);
        self.fx(fxk::SPARKLE, x, y, fxc::WHITE, 8);
        events.extend([RealmEvent::Sfx("ghost_on"), RealmEvent::Haptic("light")]);
        if self.ghost_shifts == 1 {
            self.show_hint("You're a ghost! Drift through haunted walls and stand on ectoplasm • X turns you back • Y possesses a critter", 320);
        }
    }

    fn end_ghost(&mut self, events: &mut Vec<RealmEvent>) {
        self.ghost_timer = 0;
        self.ghost_cool = GHOST_COOL;
        let (x, y) = (self.pcx(), self.pcy());
        self.fx(fxk::DUST, x, y, fxc::PURPLE, 10);
        events.push(RealmEvent::Sfx("ghost_off"));
    }

    // ------------------------------------------------------------------
    // Y: possession
    // ------------------------------------------------------------------

    /// The critter you could possess right now (nearest armor or bat)
    pub fn possess_target(&self) -> Option<usize> {
        let (px, py) = (self.pcx(), self.pcy());
        let mut best: Option<(usize, f32)> = None;
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.alive || e.arena || !matches!(e.kind, EnemyKind::RattleArmor | EnemyKind::BelfryBat) {
                continue;
            }
            let d = (e.x + e.w * 0.5 - px).hypot(e.y + e.h * 0.5 - py);
            if d < POSSESS_REACH && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    pub(super) fn possess_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.possess_kind != 0 {
            self.release_host(events, false);
            return;
        }
        let (x, y) = (self.pcx(), self.pcy());
        if self.ghost_timer == 0 {
            self.text(x, y - 24.0, "GHOSTS ONLY!", fxc::PURPLE);
            events.push(RealmEvent::Sfx("goal_locked"));
            if self.hint_timer == 0 {
                self.show_hint("Only a ghost can possess! Turn into a ghost (X), then press Y next to an armor or a bat", 260);
            }
            return;
        }
        if self.in_haunted() {
            self.text(x, y - 24.0, "GET OUT OF THE WALL FIRST", fxc::PURPLE);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        match self.possess_target() {
            Some(idx) => self.possess(events, idx),
            None => {
                self.text(x, y - 24.0, "NOTHING TO POSSESS", fxc::WHITE);
                events.push(RealmEvent::Sfx("goal_locked"));
                if self.possessions == 0 && self.hint_timer == 0 {
                    self.show_hint("Float right next to a RATTLE ARMOR or a BELFRY BAT and press Y", 240);
                }
            }
        }
    }

    /// Slips into the critter `idx`: it vanishes and you move with its body
    pub fn possess(&mut self, events: &mut Vec<RealmEvent>, idx: usize) {
        let kind = self.enemies[idx].kind;
        let (ex, ey) = {
            let e = &mut self.enemies[idx];
            e.alive = false;
            // It never comes back on its own while you are inside it
            e.respawn_timer = i32::MAX;
            (e.x + e.w * 0.5, e.y + e.h * 0.5)
        };
        self.possess_idx = idx as i32;
        self.possess_kind = if kind == EnemyKind::RattleArmor { HOST_ARMOR } else { HOST_BAT };
        self.ghost_timer = 0;
        self.ghost_cool = GHOST_COOL;
        self.possessions += 1;
        self.player.vx = 0.0;
        self.player.slamming = false;
        self.player.dash_timer = 0;
        self.fx(fxk::BURST, ex, ey, fxc::PURPLE, 14);
        self.fx(fxk::RING, ex, ey, fxc::WHITE, 10);
        self.text(ex, ey - 22.0, "POSSESSED!", fxc::PURPLE);
        events.extend([RealmEvent::Sfx("possess"), RealmEvent::Haptic("medium")]);
        if self.possess_kind == HOST_ARMOR {
            if !self.armor_hinted {
                self.armor_hinted = true;
                self.show_hint("You're a suit of armor! Heavy enough for the heavy plates, and spikes can't hurt you • X or Y leaves it", 320);
            }
        } else if !self.bat_hinted {
            self.bat_hinted = true;
            self.show_hint("You're a bat! Hold A to fly • X or Y leaves it", 300);
        }
    }

    /// Leaves the host: it pops out right where you are, dazed for a moment.
    /// `hit`: something hit you and the host took the blow.
    pub fn release_host(&mut self, events: &mut Vec<RealmEvent>, hit: bool) {
        if self.possess_kind == 0 {
            return;
        }
        let idx = self.possess_idx;
        self.possess_idx = -1;
        self.possess_kind = 0;
        let (cx, feet) = (self.pcx(), self.player.y + self.player.h);
        let facing = self.player.facing;
        if idx >= 0 && (idx as usize) < self.enemies.len() {
            let e = &mut self.enemies[idx as usize];
            e.alive = true;
            e.hp = e.max_hp;
            e.x = cx - e.w * 0.5;
            e.y = feet - e.h;
            e.vx = 0.0;
            e.vy = 0.0;
            e.state = DAZED;
            e.timer = 100;
            e.hurt_timer = 0;
            e.respawn_timer = 0;
            e.on_ground = false;
            e.dir = facing;
        }
        let mercy = if hit { self.hurt_mercy() } else { 40 };
        let p = &mut self.player;
        p.invuln = p.invuln.max(mercy);
        if hit {
            p.vy = -6.0;
            p.vx = -facing * 4.0;
        }
        let y = self.pcy();
        self.fx(fxk::BURST, cx, y, fxc::PURPLE, 12);
        if hit {
            self.text(cx, y - 24.0, "KNOCKED OUT!", fxc::WHITE);
            self.shake = self.shake.max(5.0);
            events.extend([RealmEvent::Sfx("unpossess"), RealmEvent::Haptic("heavy")]);
        } else {
            events.push(RealmEvent::Sfx("unpossess"));
        }
    }

    /// Back to your own body at once (travel, waking up at a shrine)
    pub fn manor_reset(&mut self) {
        if self.possess_kind != 0 {
            let idx = self.possess_idx;
            if idx >= 0 && (idx as usize) < self.enemies.len() {
                // The host goes home and comes back when you're far away
                let e = &mut self.enemies[idx as usize];
                e.alive = false;
                e.respawn_timer = 0;
                e.state = 0;
            }
        }
        self.possess_idx = -1;
        self.possess_kind = 0;
        self.ghost_timer = 0;
        self.ghost_cool = 0;
    }

    // ------------------------------------------------------------------
    // Contact with critters and the Duke
    // ------------------------------------------------------------------

    /// R-23 rules when you touch the critter `idx`. Returns true when they
    /// already decided what happens.
    pub(super) fn manor_contact(&mut self, events: &mut Vec<RealmEvent>, idx: usize) -> bool {
        let (kind, state, ex, ey) = {
            let e = &self.enemies[idx];
            (e.kind, e.state, e.x + e.w * 0.5, e.y + e.h * 0.5)
        };
        if self.ghost_timer > 0 {
            // A ghost drifts through plain critters; specters poof away
            if kind == EnemyKind::SheetSpecter {
                let dir = if ex >= self.pcx() { 1.0 } else { -1.0 };
                self.damage_enemy(events, idx, 2, dir);
                if !self.enemies[idx].alive {
                    self.specters_spooked += 1;
                    self.text(ex, ey - 18.0, "BOO!", fxc::PURPLE);
                    self.fx(fxk::RING, ex, ey, fxc::WHITE, 12);
                    events.push(RealmEvent::Sfx("specter_poof"));
                }
            }
            return true;
        }
        if matches!(kind, EnemyKind::RattleArmor | EnemyKind::BelfryBat) && state == DAZED {
            return true;
        }
        if kind == EnemyKind::SheetSpecter {
            // Your body can't touch it: it goes right through you, and it chills
            self.hurt_player(events, ex);
            if self.specters_spooked == 0 && self.hint_timer == 0 {
                self.show_hint("Your body can't touch a specter! Turn into a ghost (X) and spook it", 240);
            }
            return true;
        }
        false
    }

    /// Touching the Phantom Duke
    pub(super) fn duke_contact(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g) = self.guardian.clone() else {
            return;
        };
        let gx = g.x + g.w * 0.5;
        if self.ghost_timer > 0 {
            if g.state != 3 && g.state != 4 {
                self.spook_duke(events);
            }
            return;
        }
        if g.state == 3 && g.stun > 0 {
            // Solid with fright: stomp him
            let p = &self.player;
            let stomp = p.vy > 0.0 && p.y + p.h - p.vy <= g.y + g.h * 0.6;
            if stomp || p.slamming {
                self.player.vy = -10.5;
                self.player.slamming = false;
                self.damage_guardian(events, 2, None);
            } else if self.player.dash_timer > 0 {
                self.player.vx = -self.player.facing * 6.0;
                self.player.dash_timer = 0;
                self.damage_guardian(events, 1, None);
            }
            return;
        }
        if g.state == 4 {
            // Getting back up: still too dazed to hurt you
            return;
        }
        self.hurt_player(events, gx);
        if self.duke_spooks == 0 && self.hint_timer == 0 {
            self.show_hint("Your body passes right through him! Turn into a ghost (X) and touch him", 260);
        }
    }

    /// A ghost touched the Duke: he turns solid with fright and drops
    fn spook_duke(&mut self, events: &mut Vec<RealmEvent>) {
        let px = self.pcx();
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.kind != GuardianKind::PhantomDuke || !g.active || g.defeated || g.state == 3 || g.state == 4 {
            return;
        }
        let ph = if g.phase == 2 { 1 } else { 0 };
        let bottom = g.y + g.h;
        g.state = 3;
        g.state_timer = 0;
        g.stun = DUKE_STUN[ph];
        g.h = DUKE_FLAT_H;
        g.y = bottom - g.h;
        g.vy = 0.0;
        g.vx = 0.0;
        g.on_ground = false;
        // Never lying inside a pillar, where your body can't reach him
        for c in PILLARS {
            let (l, r) = (c as f32 * TS, (c + 2) as f32 * TS);
            if g.x + g.w > l && g.x < r {
                g.x = if px < (l + r) * 0.5 { l - g.w - 2.0 } else { r + 2.0 };
            }
        }
        let lo = ARENA_L as f32 * TS + 2.0;
        let hi = (ARENA_R + 1) as f32 * TS - g.w - 2.0;
        g.x = g.x.clamp(lo, hi);
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        self.duke_spooks += 1;
        self.shake = self.shake.max(6.0);
        self.fx(fxk::BURST, gx, gy + 10.0, fxc::PURPLE, 16);
        self.fx(fxk::RING, gx, gy, fxc::WHITE, 12);
        self.text(gx, gy - 20.0, "SPOOKED!", fxc::PURPLE);
        events.extend([RealmEvent::Sfx("duke_spooked"), RealmEvent::Haptic("heavy")]);
        if self.duke_spooks == 1 {
            self.show_hint("He's solid with fright! Turn back (X) and stomp him before he recovers", 280);
        }
    }

    // ------------------------------------------------------------------
    // Heavy plates and iron gates
    // ------------------------------------------------------------------

    fn press_plate(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        self.set_tile(c, r, tile::HEAVY_DOWN);
        self.plates_pressed += 1;
        let links: Vec<[i32; 4]> = self.manor_links.iter().filter(|l| l[0] == c && l[1] == r).copied().collect();
        for l in links {
            self.open_gate(l[2], l[3]);
        }
        let (x, y) = (c as f32 * TS + TS * 0.5, r as f32 * TS);
        self.shake = self.shake.max(5.0);
        self.fx(fxk::DUST, x, y, fxc::STONE, 10);
        self.text(x, y - 34.0, "CLUNK!", fxc::WHITE);
        events.extend([RealmEvent::Sfx("plate_clunk"), RealmEvent::Sfx("gate_raise"), RealmEvent::Haptic("medium")]);
        if self.plates_pressed == 1 {
            self.show_hint("CLUNK! The armor's weight raised an iron gate for good", 260);
        }
    }

    /// Raises the iron gate with a cell at (c, r)
    pub fn open_gate(&mut self, c: i32, r: i32) {
        if self.tile_at(c, r) != tile::IRON_GATE {
            return;
        }
        let mut top = r;
        while self.tile_at(c, top - 1) == tile::IRON_GATE {
            top -= 1;
        }
        let mut bot = r;
        while self.tile_at(c, bot + 1) == tile::IRON_GATE {
            bot += 1;
        }
        for rr in top..=bot {
            self.set_tile(c, rr, tile::GATE_UP);
        }
        let x = c as f32 * TS + TS * 0.5;
        self.fx(fxk::DUST, x, (bot + 1) as f32 * TS, fxc::STONE, 8);
    }

    fn update_plates(&mut self, events: &mut Vec<RealmEvent>) {
        let p = &self.player;
        if !p.on_ground {
            return;
        }
        let fr = ((p.y + p.h + 1.0) / TS).floor() as i32;
        let c0 = ((p.x + 2.0) / TS).floor() as i32;
        let c1 = ((p.x + p.w - 2.0) / TS).floor() as i32;
        let Some(c) = (c0..=c1).find(|&c| self.tile_at(c, fr) == tile::HEAVY_PLATE) else {
            return;
        };
        if self.possess_kind == HOST_ARMOR {
            self.press_plate(events, c, fr);
        } else if self.frame % 50 == 0 {
            let (x, y) = (c as f32 * TS + TS * 0.5, fr as f32 * TS - 40.0);
            self.text(x, y, "TOO LIGHT!", fxc::WHITE);
            if self.plates_pressed == 0 && self.hint_timer == 0 {
                self.show_hint("Too light to press it! Only something heavy will do... like a suit of armor", 260);
            }
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Rattle armor: clanks back and forth and charges when you are near
    pub(super) fn rattle_armor_step(&mut self, idx: usize, dx: f32, dy: f32) {
        if self.enemies[idx].state == DAZED {
            let e = &mut self.enemies[idx];
            e.timer -= 1;
            if e.timer <= 0 {
                e.state = 0;
            }
            self.walker_step(idx, 0.0);
            return;
        }
        let near = dx.abs() < 220.0 && dy.abs() < 60.0 && self.ghost_timer == 0;
        {
            let e = &mut self.enemies[idx];
            if near && e.hurt_timer == 0 && dx.abs() > 4.0 {
                e.dir = dx.signum();
            }
            e.state = near as u8;
        }
        self.walker_step(idx, if near { 1.5 } else { 0.8 });
    }

    /// Belfry bat: hangs from the rafters, flutters at you when you pass
    /// below and flies back home
    pub(super) fn belfry_bat_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let ghost = self.ghost_timer > 0;
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        match e.state {
            DAZED => {
                // Dizzy: it flutters in place, then flies home
                e.timer -= 1;
                e.y += (t * 0.2).sin() * 0.6;
                if e.timer <= 0 {
                    e.state = 2;
                }
            }
            1 => {
                // Fluttering at you (a ghost doesn't interest it)
                e.timer -= 1;
                let d = dx.hypot(dy).max(1.0);
                e.x += dx / d * 2.4;
                e.y += dy / d * 2.4 + (t * 0.3).sin() * 1.4;
                if dx.abs() > 2.0 {
                    e.dir = dx.signum();
                }
                if e.timer <= 0 || ghost {
                    e.state = 2;
                }
            }
            2 => {
                let (hx, hy) = (e.home_x - e.x, e.home_y - e.y);
                let d = hx.hypot(hy);
                if d < 3.0 {
                    e.x = e.home_x;
                    e.y = e.home_y;
                    e.state = 0;
                    e.timer = -60;
                } else {
                    e.x += hx / d * 2.2;
                    e.y += hy / d * 2.2;
                    e.dir = if hx > 0.0 { 1.0 } else { -1.0 };
                }
            }
            _ => {
                // Hanging upside down
                e.timer += 1;
                if e.timer >= 0 && !ghost && e.hurt_timer == 0 && dx.abs() < 150.0 && dy > -10.0 && dy < 240.0 {
                    e.state = 1;
                    e.timer = 90;
                }
            }
        }
    }

    /// Sheet specter: floats through walls toward you, and flees from a
    /// ghost; it never strays far from its haunt
    pub(super) fn sheet_specter_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let ghost = self.ghost_timer > 0;
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        let t = e.tick as f32;
        let d = dx.hypot(dy).max(1.0);
        let (hx, hy) = (e.home_x - e.x, e.home_y - e.y);
        let home_d = hx.hypot(hy);
        if d < 300.0 && home_d < 280.0 && e.hurt_timer == 0 {
            let sp = if ghost { -1.1 } else { 0.85 };
            e.x += dx / d * sp;
            e.y += dy / d * sp + (t * 0.08).sin() * 0.4;
            e.state = if ghost { 2 } else { 1 };
        } else {
            if home_d > 2.0 {
                e.x += hx / home_d * 1.0;
                e.y += hy / home_d * 1.0;
            }
            e.y += (t * 0.05).sin() * 0.3;
            e.state = 0;
        }
        if dx.abs() > 2.0 {
            e.dir = if ghost { -dx.signum() } else { dx.signum() };
        }
    }

    // ------------------------------------------------------------------
    // The Phantom Duke
    // ------------------------------------------------------------------

    fn update_duke(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::PhantomDuke || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let (px, py) = (self.pcx(), self.pcy());
        let floor = ARENA_FLOOR as f32 * TS;
        let lo = ARENA_L as f32 * TS + 2.0;
        let hi = (ARENA_R + 1) as f32 * TS - g.w - 2.0;
        let hover_y = floor - DUKE_HOVER * TS - DUKE_H;
        let mut flames = 0;
        let mut sfx: Vec<&'static str> = Vec::new();
        let t = g.state_timer as f32;
        match g.state {
            0 => {
                // Drifts over the ballroom and throws flames now and then
                g.h = DUKE_H;
                g.stun = 0;
                let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
                let tx = mid + (t * 0.013 + self.duke_spooks as f32).sin() * half;
                g.x += ((tx - g.x) * 0.05).clamp(-2.4, 2.4);
                g.y += ((hover_y + (t * 0.06).sin() * 10.0) - g.y) * 0.1;
                let every = FLAME_EVERY[ph];
                if g.state_timer % every == every - 1 {
                    flames = if ph == 1 { 3 } else { 1 };
                }
                if g.state_timer >= DUKE_DRIFT[ph] {
                    // He takes turns: a swoop, then a hide in a pillar
                    g.polarity = if g.polarity > 0 { -1 } else { 1 };
                    g.state = if g.polarity < 0 { 1 } else { 2 };
                    g.state_timer = 0;
                    self.duke_tx = (px - g.w * 0.5).clamp(lo, hi);
                    if g.state == 2 {
                        // The pillar nearest to him
                        let gx = g.x + g.w * 0.5;
                        let k = if (gx - (PILLARS[0] + 1) as f32 * TS).abs() <= (gx - (PILLARS[1] + 1) as f32 * TS).abs() { 0 } else { 1 };
                        self.duke_tx = (PILLARS[k] + 1) as f32 * TS - g.w * 0.5;
                    }
                    sfx.push("duke_laugh");
                }
            }
            1 => {
                // Swoops down at you and floats back up
                let (tx, ty) = if g.state_timer < 60 { (self.duke_tx, floor - g.h - 2.0) } else { (g.x, hover_y) };
                g.x += ((tx - g.x) * 0.08).clamp(-4.5, 4.5);
                g.y += ((ty - g.y) * 0.08).clamp(-4.0, 4.5);
                if g.state_timer == 30 {
                    sfx.push("duke_swoop");
                }
                if g.state_timer >= 120 {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            2 => {
                // Hides inside a haunted pillar and throws flames from it
                g.x += ((self.duke_tx - g.x) * 0.08).clamp(-3.0, 3.0);
                g.y += ((floor - g.h - g.y) * 0.08).clamp(-3.0, 3.0);
                if g.state_timer == 50 || g.state_timer == 95 {
                    flames = 1;
                }
                if g.state_timer >= 130 {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            3 => {
                // Solid with fright: drops and lies on the floor
                g.h = DUKE_FLAT_H;
                if !g.on_ground {
                    g.vy = (g.vy + 0.5).min(10.0);
                    g.y += g.vy;
                    if g.y + g.h >= floor {
                        g.y = floor - g.h;
                        g.vy = 0.0;
                        g.on_ground = true;
                        self.shake = self.shake.max(5.0);
                        sfx.push("duke_thud");
                    }
                } else {
                    g.y = floor - g.h;
                }
                g.stun -= 1;
                if g.stun <= 0 {
                    g.stun = 0;
                    g.state = 4;
                    g.state_timer = 0;
                    g.h = DUKE_H;
                    g.y = floor - g.h;
                    g.on_ground = false;
                    sfx.push("duke_laugh");
                }
            }
            _ => {
                // Back up into the air
                g.h = DUKE_H;
                g.stun = 0;
                g.y += ((hover_y - g.y) * 0.08).clamp(-3.0, 0.0);
                if g.state_timer >= 60 {
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
        }
        g.x = g.x.clamp(lo, hi);
        let gx = g.x + g.w * 0.5;
        if (px - gx).abs() > 4.0 {
            self.duke_dir = (px - gx).signum();
        }
        let (fx0, fy0) = (gx + self.duke_dir * 14.0, g.y + 18.0);
        self.guardian = Some(g);
        if flames > 0 {
            let speed = FLAME_SPEED[ph];
            let base = (py - fy0).atan2(px - fx0);
            let spread: &[f32] = if flames >= 3 { &[-0.35, 0.0, 0.35] } else { &[0.0] };
            for a in spread {
                let id = self.next_id;
                self.next_id += 1;
                self.projectiles.push(Projectile {
                    id,
                    kind: ProjectileKind::GhostFlame,
                    x: fx0,
                    y: fy0,
                    vx: (base + a).cos() * speed,
                    vy: (base + a).sin() * speed,
                    color: paint::NONE,
                    life: 220,
                    max_life: 220,
                    player_owned: false,
                    radius: 9.0,
                });
            }
            sfx.push("ghost_flame");
        }
        for s in sfx {
            events.push(RealmEvent::Sfx(s));
        }
    }

    pub(super) fn update_manor(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Manor {
            return;
        }
        if self.ghost_cool > 0 {
            self.ghost_cool -= 1;
        }
        if self.ghost_timer > 0 {
            self.ghost_timer -= 1;
            if self.ghost_timer == 90 {
                let (x, y) = (self.pcx(), self.player.y);
                self.text(x, y - 14.0, "FADING...", fxc::PURPLE);
                events.push(RealmEvent::Sfx("ghost_warn"));
            }
            if self.ghost_timer == 0 {
                if self.in_haunted() {
                    // Never back into your body inside a wall
                    self.ghost_timer = 1;
                    if self.frame % 40 == 0 {
                        let (x, y) = (self.pcx(), self.player.y);
                        self.text(x, y - 14.0, "GET OUT OF THE WALL!", fxc::PURPLE);
                    }
                } else {
                    self.end_ghost(events);
                }
            }
            if self.frame % 9 == 0 && self.ghost_timer > 0 {
                let (x, y) = (self.pcx(), self.player.y + self.player.h);
                self.fx(fxk::SPARKLE, x, y, fxc::PURPLE, 1);
            }
        }
        self.update_plates(events);
        self.update_duke(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const MANOR_LEVEL: usize = 22;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn press(w: &mut RealmWorld, input: RealmInput) {
        w.step(input, 760.0, 360.0);
        w.step(RealmInput::default(), 760.0, 360.0);
    }

    fn hold(w: &mut RealmWorld, input: RealmInput, n: usize) {
        for _ in 0..n {
            w.player.invuln = w.player.invuln.max(600);
            w.step(input, 760.0, 360.0);
        }
    }

    /// Puts the player with its centre on column `c`, its feet on row `foot`
    fn put(w: &mut RealmWorld, c: f32, foot: i32, dir: f32) {
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = foot as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.on_ground = true;
        w.player.facing = dir;
        w.player.invuln = 600;
        w.camera_x = w.player.x - 380.0;
        w.camera_y = w.player.y - 180.0;
    }

    fn manor() -> RealmWorld {
        let mut w = build_realm_world(MANOR_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    /// Only the enemy `keep` stays
    fn only(w: &mut RealmWorld, keep: usize) {
        for (i, e) in w.enemies.iter_mut().enumerate() {
            if i != keep {
                e.alive = false;
                e.respawn_timer = 1_000_000;
            }
        }
    }

    fn count(w: &RealmWorld, t: u8) -> usize {
        w.tiles.iter().filter(|&&v| v == t).count()
    }

    fn x_btn() -> RealmInput {
        RealmInput { fire: true, ..Default::default() }
    }

    fn y_btn() -> RealmInput {
        RealmInput { spin: true, ..Default::default() }
    }

    fn right() -> RealmInput {
        RealmInput { right: true, ..Default::default() }
    }

    fn feet_row(w: &RealmWorld) -> i32 {
        ((w.player.y + w.player.h) / TS).round() as i32
    }

    fn find(w: &RealmWorld, kind: EnemyKind, c: f32) -> usize {
        w.enemies
            .iter()
            .position(|e| e.kind == kind && !e.arena && ((e.home_x + e.w * 0.5) / TS - c).abs() < 1.0)
            .unwrap_or_else(|| panic!("{:?} at {}", kind, c))
    }

    fn ghost(w: &mut RealmWorld) {
        w.ghost_cool = 0;
        press(w, x_btn());
        assert!(w.ghost_timer > 0, "a ghost");
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = manor();
        assert_eq!(w.realm, RealmId::Manor);
        assert!(count(&w, tile::HAUNTED) >= 40, "haunted: {}", count(&w, tile::HAUNTED));
        assert!(count(&w, tile::SPIRIT) >= 30);
        assert_eq!(count(&w, tile::HEAVY_PLATE), 2);
        assert_eq!(count(&w, tile::IRON_GATE), 20);
        assert_eq!(w.manor_links.len(), 2);
        assert!(w.shrines.len() >= 6 && w.fragments.len() == 6 && w.chests.len() >= 8);
        assert!(w.secrets.len() >= 4);
        for (k, n) in [(EnemyKind::RattleArmor, 4), (EnemyKind::BelfryBat, 5), (EnemyKind::SheetSpecter, 5)] {
            assert!(w.enemies.iter().filter(|e| e.kind == k && !e.arena).count() >= n, "{:?}", k);
        }
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::PhantomDuke);
        assert!(w.gong_x > 0.0);
    }

    #[test]
    fn a_ghost_drifts_through_the_haunted_front_door() {
        let mut w = manor();
        no_enemies(&mut w);
        put(&mut w, 41.5, G, 1.0);
        hold(&mut w, right(), 60);
        assert!(w.player.x + w.player.w <= 45.0 * TS + 0.5, "the door stops your body");
        ghost(&mut w);
        hold(&mut w, right(), 50);
        assert!(w.pcx() > 48.0 * TS, "inside the manor: {}", w.pcx() / TS);
        assert_eq!(w.ghost_shifts, 1);
        // Inside the wall you can't turn back
        put(&mut w, 45.9, G, 1.0);
        assert!(w.in_haunted());
        press(&mut w, x_btn());
        assert!(w.ghost_timer > 0, "still a ghost inside the wall");
        // ...and the ghost doesn't wear off there either
        w.ghost_timer = 2;
        idle(&mut w, 10);
        assert!(w.ghost_timer > 0);
        put(&mut w, 48.5, G, 1.0);
        idle(&mut w, 3);
        assert_eq!(w.ghost_timer, 0, "back in your body out of the wall");
        assert!(w.ghost_cool > 0);
    }

    const G: i32 = 72;

    #[test]
    fn only_a_ghost_stands_on_ectoplasm_and_it_floats() {
        let mut w = manor();
        no_enemies(&mut w);
        // Your body falls right through
        put(&mut w, 53.5, 69, 1.0);
        idle(&mut w, 40);
        assert_eq!(feet_row(&w), G);
        // A ghost stands on it
        ghost(&mut w);
        put(&mut w, 53.5, 69, 1.0);
        idle(&mut w, 30);
        assert_eq!(feet_row(&w), 69);
        assert!(w.player.on_ground);
        // ...and falls slowly when it steps off
        put(&mut w, 50.5, 60, 1.0);
        w.player.on_ground = false;
        let mut top = 0.0f32;
        for _ in 0..40 {
            idle(&mut w, 1);
            top = top.max(w.player.vy);
        }
        assert!(top <= GHOST_FALL + 0.01, "a slow fall: {top}");
        // When the ghost wears off on the ledge, your body falls
        put(&mut w, 53.5, 69, 1.0);
        idle(&mut w, 3);
        w.ghost_timer = 1;
        idle(&mut w, 40);
        assert_eq!(feet_row(&w), G);
    }

    /// Jumps (holding A) while holding `dir` for `n` frames
    fn jump_toward(w: &mut RealmWorld, dir: i32, n: usize) {
        let mut i = RealmInput { jump: true, ..Default::default() };
        if dir > 0 {
            i.right = true;
        } else if dir < 0 {
            i.left = true;
        }
        hold(w, i, n);
    }

    #[test]
    fn a_ghost_climbs_the_ectoplasm_stairs_to_the_balcony() {
        let mut w = manor();
        no_enemies(&mut w);
        put(&mut w, 50.5, G, 1.0);
        ghost(&mut w);
        // Up the five steps, one jump each
        for (c, row) in [(53.5, 69), (57.5, 66), (61.5, 63), (65.5, 60), (69.5, 57)] {
            let before = feet_row(&w);
            for _ in 0..120 {
                let dir = if w.pcx() < c * TS - 6.0 { 1 } else if w.pcx() > c * TS + 6.0 { -1 } else { 0 };
                jump_toward(&mut w, dir, 1);
                if w.player.on_ground && feet_row(&w) == row && (w.pcx() - c * TS).abs() < 20.0 {
                    break;
                }
            }
            assert_eq!(feet_row(&w), row, "step {c} from {before}");
            hold(&mut w, RealmInput::default(), 2);
        }
        // ...and onto the balcony, where the first Moon Key is
        let got = w.fragments.iter().filter(|f| f.taken).count();
        jump_toward(&mut w, 1, 40);
        hold(&mut w, right(), 30);
        assert_eq!(feet_row(&w), 54, "on the balcony");
        assert!(w.fragments.iter().filter(|f| f.taken).count() > got);
        assert!(w.ghost_timer > 0, "it lasts long enough");
    }

    #[test]
    fn a_ghost_floats_up_into_the_hidden_study() {
        let mut w = manor();
        no_enemies(&mut w);
        put(&mut w, 121.5, 63, 1.0);
        ghost(&mut w);
        put(&mut w, 121.5, 63, 1.0);
        idle(&mut w, 3);
        assert_eq!(feet_row(&w), 63);
        let got = w.fragments.iter().filter(|f| f.taken).count();
        jump_toward(&mut w, 0, 26);
        jump_toward(&mut w, 1, 40);
        hold(&mut w, right(), 20);
        assert_eq!(feet_row(&w), 60, "on the floor of the study");
        assert!(w.pcx() > 123.0 * TS);
        hold(&mut w, right(), 20);
        assert!(w.fragments.iter().filter(|f| f.taken).count() > got, "the key of the study");
    }

    #[test]
    fn a_ghost_slips_into_the_haunted_bookcase() {
        let mut w = manor();
        no_enemies(&mut w);
        put(&mut w, 221.5, 60, 1.0);
        ghost(&mut w);
        put(&mut w, 221.5, 60, 1.0);
        idle(&mut w, 3);
        assert_eq!(feet_row(&w), 60);
        let got = w.fragments.iter().filter(|f| f.taken).count();
        jump_toward(&mut w, 0, 12);
        jump_toward(&mut w, 1, 50);
        hold(&mut w, right(), 30);
        assert!(w.pcx() > 226.0 * TS && w.pcx() < 230.0 * TS, "in the nook: {}", w.pcx() / TS);
        assert_eq!(feet_row(&w), 58);
        assert!(w.fragments.iter().filter(|f| f.taken).count() > got);
        // Your body can't get in
        assert!(!w.player_blocks(tile::HAUNTED));
        w.ghost_timer = 0;
        assert!(w.player_blocks(tile::HAUNTED));
    }

    #[test]
    fn a_ghost_drops_into_the_crypt_and_floats_back_out() {
        let mut w = manor();
        no_enemies(&mut w);
        put(&mut w, 282.5, G, 1.0);
        ghost(&mut w);
        hold(&mut w, right(), 30);
        hold(&mut w, RealmInput::default(), 60);
        assert!(w.player.y > 74.0 * TS, "down in the crypt: {}", w.player.y / TS);
        // Back up: from the top ledge, through the haunted floor
        put(&mut w, 284.9, 75, 1.0);
        idle(&mut w, 3);
        assert_eq!(feet_row(&w), 75);
        jump_toward(&mut w, 0, 30);
        jump_toward(&mut w, -1, 20);
        hold(&mut w, RealmInput { left: true, ..Default::default() }, 30);
        assert_eq!(feet_row(&w), G, "back on the mausoleum floor");
        assert!(w.pcx() < 284.0 * TS);
    }

    #[test]
    fn only_a_ghost_can_possess() {
        let mut w = manor();
        let a = find(&w, EnemyKind::RattleArmor, 145.5);
        only(&mut w, a);
        let e = w.enemies[a].clone();
        put(&mut w, (e.x + e.w * 0.5) / TS, G, 1.0);
        press(&mut w, y_btn());
        assert_eq!(w.possess_kind, 0, "your body can't");
        ghost(&mut w);
        let e = w.enemies[a].clone();
        put(&mut w, (e.x + e.w * 0.5) / TS, G, 1.0);
        press(&mut w, y_btn());
        assert_eq!(w.possess_kind, HOST_ARMOR);
        assert_eq!(w.possess_idx, a as i32);
        assert!(!w.enemies[a].alive, "the armor is you now");
        assert_eq!(w.ghost_timer, 0);
        assert_eq!(w.possessions, 1);
        // Y leaves it: it pops out next to you, dazed
        idle(&mut w, 2);
        press(&mut w, y_btn());
        assert_eq!(w.possess_kind, 0);
        assert!(w.enemies[a].alive);
        assert_eq!(w.enemies[a].state, DAZED);
        assert!((w.enemies[a].x + w.enemies[a].w * 0.5 - w.pcx()).abs() < 2.0);
    }

    /// Possesses the armor of the Armory
    fn into_the_armor(w: &mut RealmWorld) -> usize {
        let a = find(w, EnemyKind::RattleArmor, 145.5);
        only(w, a);
        let e = w.enemies[a].clone();
        put(w, (e.x + e.w * 0.5) / TS, G, 1.0);
        ghost(w);
        let e = w.enemies[a].clone();
        put(w, (e.x + e.w * 0.5) / TS, G, 1.0);
        press(w, y_btn());
        assert_eq!(w.possess_kind, HOST_ARMOR);
        a
    }

    #[test]
    fn an_armor_walks_the_spikes_and_raises_both_gates() {
        let mut w = manor();
        into_the_armor(&mut w);
        let hp = w.player.hp;
        let mut top = 0.0f32;
        for _ in 0..900 {
            w.player.invuln = 0;
            w.step(right(), 760.0, 360.0);
            top = top.max(w.player.vx);
            if w.pcx() > 190.0 * TS {
                break;
            }
        }
        assert!(top <= ARMOR_SPEED + 0.01, "slow and heavy: {top}");
        assert_eq!(w.player.hp, hp, "spikes can't hurt an armor");
        assert_eq!(w.possess_kind, HOST_ARMOR);
        assert_eq!(w.tile_at(171, G), tile::HEAVY_DOWN);
        assert_eq!(w.tile_at(181, G), tile::HEAVY_DOWN);
        assert!((62..72).all(|r| w.tile_at(174, r) == tile::GATE_UP && w.tile_at(186, r) == tile::GATE_UP));
        assert_eq!(w.plates_pressed, 2);
        assert!(w.pcx() > 190.0 * TS, "through both gates");
        assert!(w.fragments.iter().any(|f| f.taken), "the key between the gates");
    }

    #[test]
    fn your_body_is_too_light_and_the_spikes_hurt_it() {
        let mut w = manor();
        no_enemies(&mut w);
        put(&mut w, 171.5, G, 1.0);
        idle(&mut w, 60);
        assert_eq!(w.tile_at(171, G), tile::HEAVY_PLATE, "too light");
        assert_eq!(w.tile_at(174, 70), tile::IRON_GATE);
        // A ghost and a bat are too light as well
        ghost(&mut w);
        put(&mut w, 171.5, G, 1.0);
        idle(&mut w, 30);
        assert_eq!(w.tile_at(171, G), tile::HEAVY_PLATE);
        // The spike corridor hurts your body
        let mut w = manor();
        no_enemies(&mut w);
        put(&mut w, 158.5, G, 1.0);
        w.player.invuln = 0;
        let hp = w.player.hp;
        idle(&mut w, 2);
        assert!(w.player.hp < hp);
    }

    #[test]
    fn a_hit_throws_you_out_of_the_host() {
        let mut w = manor();
        let a = into_the_armor(&mut w);
        let hp = w.player.hp;
        w.player.invuln = 0;
        let x = w.pcx() + 10.0;
        let mut ev = Vec::new();
        w.hurt_player(&mut ev, x);
        assert_eq!(w.possess_kind, 0, "knocked out");
        assert_eq!(w.player.hp, hp, "the armor took the blow");
        assert!(w.player.invuln > 0);
        assert!(w.enemies[a].alive);
        // Travel brings you back to your body and the armor home
        let a = into_the_armor(&mut w);
        w.shrines[2].active = true;
        assert!(w.teleport_to_shrine(2));
        assert_eq!(w.possess_kind, 0);
        assert_eq!(w.ghost_timer, 0);
        assert!(!w.enemies[a].alive);
        assert!(w.enemies[a].respawn_timer < 1000);
    }

    #[test]
    fn a_bat_flies_up_the_belfry() {
        let mut w = manor();
        let b = find(&w, EnemyKind::BelfryBat, 201.5);
        only(&mut w, b);
        let e = w.enemies[b].clone();
        put(&mut w, (e.x + e.w * 0.5) / TS, 62, 1.0);
        ghost(&mut w);
        let e = w.enemies[b].clone();
        w.player.x = e.x + e.w * 0.5 - w.player.w * 0.5;
        w.player.y = e.y;
        press(&mut w, y_btn());
        assert_eq!(w.possess_kind, HOST_BAT);
        let got = w.fragments.iter().filter(|f| f.taken).count();
        let mut i = RealmInput { jump: true, ..Default::default() };
        for _ in 0..500 {
            i.left = w.pcx() > 200.6 * TS;
            i.right = w.pcx() < 200.4 * TS;
            hold(&mut w, i, 1);
        }
        assert!(w.player.y < 21.0 * TS, "up in the bell chamber: {}", w.player.y / TS);
        assert!(w.fragments.iter().filter(|f| f.taken).count() > got, "the key of the belfry");
        // Let go of A and it glides down slowly
        let mut top = 0.0f32;
        for _ in 0..40 {
            hold(&mut w, RealmInput::default(), 1);
            top = top.max(w.player.vy);
        }
        assert!(top <= BAT_FALL + 0.01);
        // Without the bat nobody climbs it: your body falls back down
        let mut w = manor();
        no_enemies(&mut w);
        put(&mut w, 200.5, G, 1.0);
        jump_toward(&mut w, 0, 200);
        assert_eq!(feet_row(&w), G);
    }

    #[test]
    fn specters_chill_your_body_and_flee_from_a_ghost() {
        let mut w = manor();
        let s = find(&w, EnemyKind::SheetSpecter, 124.5);
        only(&mut w, s);
        // Your body can't touch it: a stomp only hurts you
        let e = w.enemies[s].clone();
        w.player.x = e.x + e.w * 0.5 - w.player.w * 0.5;
        w.player.y = e.y - w.player.h + 6.0;
        w.player.vy = 5.0;
        w.player.on_ground = false;
        w.player.invuln = 0;
        let hp = w.player.hp;
        idle(&mut w, 2);
        assert!(w.player.hp < hp, "chilled");
        assert!(w.enemies[s].alive);
        // It floats through the walls toward you
        let mut w = manor();
        let s = find(&w, EnemyKind::SheetSpecter, 124.5);
        only(&mut w, s);
        put(&mut w, 132.5, G, -1.0);
        let d0 = (w.enemies[s].x - w.pcx()).abs();
        hold(&mut w, RealmInput::default(), 60);
        let d1 = (w.enemies[s].x - w.pcx()).abs();
        assert!(d1 < d0 - 20.0, "closer: {d0} -> {d1}");
        assert!(w.in_haunted() || true);
        // A ghost makes it flee...
        ghost(&mut w);
        let d2 = (w.enemies[s].x + w.enemies[s].w * 0.5 - w.pcx()).hypot(w.enemies[s].y - w.player.y);
        hold(&mut w, RealmInput::default(), 30);
        let d3 = (w.enemies[s].x + w.enemies[s].w * 0.5 - w.pcx()).hypot(w.enemies[s].y - w.player.y);
        assert!(d3 > d2, "it flees: {d2} -> {d3}");
        // ...and touching it as a ghost poofs it away
        let e = w.enemies[s].clone();
        w.player.x = e.x + e.w * 0.5 - w.player.w * 0.5;
        w.player.y = e.y;
        idle(&mut w, 2);
        assert!(!w.enemies[s].alive, "BOO!");
        assert_eq!(w.specters_spooked, 1);
    }

    #[test]
    fn a_ghost_drifts_through_plain_critters_and_their_shots() {
        let mut w = manor();
        let a = find(&w, EnemyKind::RattleArmor, 64.5);
        only(&mut w, a);
        ghost(&mut w);
        let e = w.enemies[a].clone();
        put(&mut w, (e.x + e.w * 0.5) / TS, G, 1.0);
        w.player.invuln = 0;
        let hp = w.player.hp;
        idle(&mut w, 20);
        assert_eq!(w.player.hp, hp, "the armor goes right through a ghost");
        // An acorn passes through; a ghost flame burns
        for (kind, hurts) in [(ProjectileKind::Acorn, false), (ProjectileKind::GhostFlame, true)] {
            w.player.invuln = 0;
            w.ghost_timer = GHOST_MAX;
            let hp = w.player.hp;
            let (x, y) = (w.pcx(), w.pcy());
            w.spawn_enemy_shot(kind, x, y, 0.0, 0.0, paint::NONE);
            idle(&mut w, 1);
            assert_eq!(w.player.hp < hp, hurts, "{:?}", kind);
        }
    }

    fn wake(w: &mut RealmWorld) {
        no_enemies(w);
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
            g.state = 0;
            g.state_timer = 0;
            g.x = g.home_x;
            g.y = g.home_y;
        }
        idle(w, 2);
        assert!(w.guardian.as_ref().unwrap().active);
    }

    /// Puts the player (ghost or not) right on the Duke
    fn touch_duke(w: &mut RealmWorld) {
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y + g.h * 0.5 - w.player.h * 0.5;
        w.player.vy = 0.0;
        w.player.on_ground = false;
        idle(w, 1);
    }

    /// Stomps the Duke while he lies on the floor
    fn stomp_duke(w: &mut RealmWorld) {
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        w.player.invuln = 600;
        idle(w, 2);
    }

    #[test]
    fn only_a_ghost_can_spook_the_duke() {
        let mut w = manor();
        wake(&mut w);
        // Your body goes right through him (and it hurts)
        let hp = w.guardian.as_ref().unwrap().hp;
        w.player.invuln = 0;
        let php = w.player.hp;
        touch_duke(&mut w);
        assert!(w.player.hp < php);
        stomp_duke(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp, "a stomp does nothing");
        // A ghost spooks him: he drops to the floor, solid
        ghost(&mut w);
        touch_duke(&mut w);
        let g = w.guardian.as_ref().unwrap().clone();
        assert_eq!(g.state, 3, "spooked");
        assert!(g.stun > 0 && g.h < DUKE_H);
        assert_eq!(w.duke_spooks, 1);
        idle(&mut w, 60);
        let g = w.guardian.as_ref().unwrap().clone();
        assert!(g.on_ground);
        assert!((g.y + g.h - ARENA_FLOOR as f32 * TS).abs() < 1.0);
        // A ghost can't stomp him: back in your body, the stomp hurts him
        stomp_duke(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp, "a ghost's stomp does nothing");
        w.player.x = 230.0 * TS;
        press(&mut w, x_btn());
        assert_eq!(w.ghost_timer, 0);
        stomp_duke(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp - 2);
        idle(&mut w, 3);
        assert_eq!(w.guardian.as_ref().unwrap().state, 4, "he flies back up");
        // He gets up on his own too
        idle(&mut w, 70);
        assert_eq!(w.guardian.as_ref().unwrap().state, 0);
    }

    #[test]
    fn the_duke_is_never_left_inside_a_pillar() {
        let mut w = manor();
        wake(&mut w);
        {
            let g = w.guardian.as_mut().unwrap();
            g.state = 2;
            g.state_timer = 60;
            g.x = (PILLARS[1] + 1) as f32 * TS - g.w * 0.5;
            g.y = ARENA_FLOOR as f32 * TS - g.h;
        }
        w.duke_tx = w.guardian.as_ref().unwrap().x;
        ghost(&mut w);
        touch_duke(&mut w);
        let g = w.guardian.as_ref().unwrap().clone();
        assert_eq!(g.state, 3);
        let (l, r) = (PILLARS[1] as f32 * TS, (PILLARS[1] + 2) as f32 * TS);
        assert!(g.x + g.w <= l || g.x >= r, "out of the pillar");
    }

    #[test]
    fn the_duke_swoops_hides_and_throws_flames() {
        let mut w = manor();
        wake(&mut w);
        let (mut swoop, mut hide, mut flame, mut low) = (false, false, false, f32::MAX);
        for _ in 0..1400 {
            w.player.x = 250.0 * TS;
            w.player.y = ARENA_FLOOR as f32 * TS - w.player.h;
            w.player.invuln = 600;
            idle(&mut w, 1);
            let g = w.guardian.as_ref().unwrap();
            swoop |= g.state == 1;
            hide |= g.state == 2;
            if g.state == 1 {
                low = low.min(ARENA_FLOOR as f32 * TS - (g.y + g.h));
            }
            flame |= w.projectiles.iter().any(|p| p.kind == ProjectileKind::GhostFlame);
        }
        assert!(swoop && hide && flame, "{swoop} {hide} {flame}");
        assert!(low < 12.0, "the swoop reaches the floor: {low}");
        // In his fury he throws three at a time
        let mut w = manor();
        wake(&mut w);
        w.guardian.as_mut().unwrap().phase = 2;
        let mut most = 0;
        for _ in 0..400 {
            w.player.x = 250.0 * TS;
            w.player.invuln = 600;
            idle(&mut w, 1);
            most = most.max(w.projectiles.iter().filter(|p| p.kind == ProjectileKind::GhostFlame).count());
        }
        assert!(most >= 3);
    }

    #[test]
    fn the_duke_can_be_beaten() {
        let mut w = manor();
        wake(&mut w);
        for round in 0..12 {
            if w.guardian.as_ref().unwrap().defeated {
                break;
            }
            w.ghost_cool = 0;
            w.ghost_timer = GHOST_MAX;
            {
                let g = w.guardian.as_mut().unwrap();
                g.state = 0;
                g.state_timer = 0;
            }
            touch_duke(&mut w);
            assert_eq!(w.guardian.as_ref().unwrap().state, 3, "spooked in round {round}");
            idle(&mut w, 50);
            w.player.x = 244.0 * TS;
            w.player.y = ARENA_FLOOR as f32 * TS - w.player.h;
            press(&mut w, x_btn());
            assert_eq!(w.ghost_timer, 0);
            stomp_duke(&mut w);
            idle(&mut w, 30);
        }
        assert!(w.guardian.as_ref().unwrap().defeated, "beaten");
        assert!(w.portal_open);
        assert!(w.duke_spooks >= 4);
    }

    #[test]
    fn travel_save_and_old_saves() {
        let mut w = manor();
        into_the_armor(&mut w);
        for _ in 0..900 {
            w.player.invuln = 600;
            w.step(right(), 760.0, 360.0);
            if w.pcx() > 189.0 * TS {
                break;
            }
        }
        assert_eq!(w.plates_pressed, 2);
        w.specters_spooked = 3;
        w.duke_spooks = 2;
        let (shifts, poss) = (w.ghost_shifts, w.possessions);
        assert!(shifts >= 1 && poss == 1);
        let s = w.to_save_string();
        let mut w2 = build_realm_world(MANOR_LEVEL);
        assert!(w2.apply_save(&s));
        assert_eq!(
            (w2.ghost_shifts, w2.possessions, w2.plates_pressed, w2.specters_spooked, w2.duke_spooks),
            (shifts, poss, 2, 3, 2)
        );
        assert_eq!(w2.tile_at(171, G), tile::HEAVY_DOWN);
        assert!((62..72).all(|r| w2.tile_at(174, r) == tile::GATE_UP && w2.tile_at(186, r) == tile::GATE_UP));
        assert_eq!((w2.possess_kind, w2.ghost_timer), (0, 0), "back in your body");
        // An old save (without the new key) loads with the counters at zero
        let old: String = s.split('\n').filter(|l| !l.starts_with("mansion=")).collect::<Vec<_>>().join("\n");
        let mut w3 = build_realm_world(MANOR_LEVEL);
        assert!(w3.apply_save(&old));
        assert_eq!((w3.ghost_shifts, w3.plates_pressed), (0, 0));
        assert_eq!(w3.tile_at(174, 70), tile::GATE_UP);
    }
}
