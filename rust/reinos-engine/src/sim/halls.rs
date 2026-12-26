// ============================================================================
// R-26 HUMMING HALLS: an office that goes on and on. Mono-yellow wallpaper,
// damp beige carpet, low drop ceilings and fluorescent lights that never
// stop buzzing. Doorways open onto more of the same; stairs climb into the
// ceiling, doors are set into solid walls and the exit signs don't always
// tell the truth.
//  - X is the light switch. With the lights off the whole realm goes dark
//    (only you and the honest exit signs glow) and things that sit still in
//    the light start to move:
//      * the filing cabinets shuffle across the floor towards you, one step
//        at a time (stand where you want one and wait);
//      * the flicker tubes lose their grip on the ceiling and fall, dazed;
//      * the swivel chairs roll after you, while the caution hoppers can't
//        see you any more and the buzzflies drift after the only light left.
//  - Y is the chalk. Next to a seam in the wallpaper it draws a door that
//    opens it; anywhere else it leaves a chalk arrow on the wall. A mark in
//    the Looping Hallway stops it from looping: it can't pretend you're
//    somewhere else once you've marked it.
//  - Old Flicker, a giant light fixture, slides along the ceiling rail of the
//    Grand Room and drops buzzing sparks. Switch the lights off: it runs on
//    its backup battery for a moment, hurrying over you, then crashes to the
//    floor, dazed. Stomp it before it switches the lights back on and climbs
//    up again. In its fury it slides faster, drops three sparks at a time,
//    runs longer on its battery and gets up sooner.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Frames between two flips of the light switch
pub const SWITCH_COOL: i32 = 20;
/// Frames between two strokes of chalk
pub const CHALK_COOL: i32 = 16;
/// Chalk marks kept on the walls (the oldest one fades)
pub const MAX_MARKS: usize = 8;
/// How close a seam has to be for the chalk to open it (pixels)
pub const SEAM_REACH: f32 = 2.6 * TS;
/// Frames between two shuffles of the filing cabinets in the dark, and how
/// far away (columns, rows) they still hear you
pub const CABINET_STEP: i32 = 22;
pub const CABINET_REACH: i32 = 14;
pub const CABINET_ROWS: i32 = 6;
/// The Looping Hallway: while it isn't marked, walking past column LOOP_R
/// puts you back at LOOP_L (it looks exactly the same for LOOP_PAD columns
/// on each side). Its air rows are LOOP_TOP..LOOP_FLOOR
pub const LOOP_L: i32 = 100;
pub const LOOP_R: i32 = 140;
pub const LOOP_PAD: i32 = 20;
pub const LOOP_TOP: i32 = 58;
pub const LOOP_FLOOR: i32 = 63;
/// One stretch of the hallway (doors and signs repeat every LOOP_PERIOD)
pub const LOOP_PERIOD: i32 = 8;
/// The Grand Room: Old Flicker's rail (columns), the row its top hangs
/// from and the floor row
pub const ARENA_L: i32 = 312;
pub const ARENA_R: i32 = 342;
pub const RAIL_ROW: i32 = 50;
pub const ARENA_FLOOR: i32 = 74;
/// Size of Old Flicker
pub const FLICKER_W: f32 = 96.0;
pub const FLICKER_H: f32 = 40.0;
/// Old Flicker (phase 1, phase 2): sliding speed, frames between two sparks,
/// frames on its backup battery before it falls and frames it stays dazed
pub const FLICKER_SPEED: [f32; 2] = [1.4, 2.2];
pub const FLICKER_SHOT: [i32; 2] = [70, 52];
pub const FLICKER_BATTERY: [i32; 2] = [36, 60];
pub const FLICKER_DAZE: [i32; 2] = [180, 130];
/// Old Flicker's states
pub const FL_RAIL: u8 = 0;
pub const FL_BATTERY: u8 = 1;
pub const FL_FALL: u8 = 2;
pub const FL_DAZED: u8 = 3;
pub const FL_RISE: u8 = 4;
/// Flicker tube states: on the ceiling, fallen in the dark, climbing back
pub const TUBE_CLING: u8 = 0;
pub const TUBE_DOWN: u8 = 1;
pub const TUBE_CLIMB: u8 = 2;

/// Is the player's centre in the Looping Hallway (with its look-alike ends)?
pub fn in_loop_zone(c: i32, r: i32) -> bool {
    (LOOP_L - LOOP_PAD..LOOP_R + LOOP_PAD).contains(&c) && (LOOP_TOP - 1..=LOOP_FLOOR).contains(&r)
}

impl RealmWorld {
    /// Switches the lights off (`off`) or on. `loud` plays the click.
    pub fn set_lights(&mut self, events: &mut Vec<RealmEvent>, off: bool, loud: bool) {
        if self.realm != RealmId::Halls || self.lights_off == off {
            return;
        }
        self.lights_off = off;
        // The cabinets wait a moment before the first shuffle
        self.cabinet_timer = CABINET_STEP;
        if loud {
            let (x, y) = (self.pcx(), self.player.y + 4.0);
            if off {
                self.fx(fxk::RING, x, y, fxc::PURPLE, 10);
                events.push(RealmEvent::Sfx("lights_off"));
            } else {
                self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 12);
                events.push(RealmEvent::Sfx("lights_on"));
            }
        }
    }

    /// X: the light switch
    pub(super) fn switch_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.switch_cool > 0 {
            return;
        }
        self.switch_cool = SWITCH_COOL;
        let off = !self.lights_off;
        self.set_lights(events, off, true);
        self.switches_flipped += 1;
    }

    /// Lights back on without a sound (respawn and fast travel)
    pub(crate) fn halls_reset(&mut self) {
        if self.realm != RealmId::Halls {
            return;
        }
        let mut ev = Vec::new();
        self.set_lights(&mut ev, false, false);
    }

    /// The seams close enough to chalk a door on (column, row)
    fn seam_in_reach(&self) -> Option<(i32, i32)> {
        let (px, py) = (self.pcx(), self.pcy());
        let (pc, pr) = ((px / TS).floor() as i32, (py / TS).floor() as i32);
        let mut best: Option<(f32, i32, i32)> = None;
        for r in pr - 3..=pr + 3 {
            for c in pc - 3..=pc + 3 {
                if self.tile_at(c, r) != tile::SEAM {
                    continue;
                }
                let d = (c as f32 * TS + TS * 0.5 - px).hypot(r as f32 * TS + TS * 0.5 - py);
                if d <= SEAM_REACH && best.is_none_or(|b| d < b.0) {
                    best = Some((d, c, r));
                }
            }
        }
        best.map(|(_, c, r)| (c, r))
    }

    /// Opens the seam at (c, r) and every seam cell joined to it
    pub fn open_seam(&mut self, c: i32, r: i32) -> usize {
        let mut stack = vec![(c, r)];
        let mut opened = 0;
        while let Some((c, r)) = stack.pop() {
            if opened >= 96 || self.tile_at(c, r) != tile::SEAM {
                continue;
            }
            self.set_tile(c, r, tile::SEAM_OPEN);
            opened += 1;
            stack.extend([(c + 1, r), (c - 1, r), (c, r + 1), (c, r - 1)]);
        }
        opened
    }

    /// Y: the chalk. Draws a door on a seam (it opens) or a mark on the wall
    pub(super) fn chalk_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.chalk_cool > 0 {
            return;
        }
        self.chalk_cool = CHALK_COOL;
        if let Some((c, r)) = self.seam_in_reach() {
            self.open_seam(c, r);
            self.seams_opened += 1;
            let (x, y) = (c as f32 * TS + TS * 0.5, r as f32 * TS + TS * 0.5);
            self.fx(fxk::DUST, x, y, fxc::WHITE, 16);
            self.fx(fxk::RING, x, y, fxc::CREAM, 12);
            self.text(x, y - 24.0, "A DOOR!", fxc::CREAM);
            events.extend([RealmEvent::Sfx("seam_open"), RealmEvent::Haptic("medium")]);
            return;
        }
        // 3.54: with a wall in front of you, you slip through it
        if self.slip_tool(events, false, false) {
            return;
        }
        let c = (self.pcx() / TS).floor() as i32;
        let r = ((self.player.y + self.player.h * 0.4) / TS).floor() as i32;
        let dir: i8 = if self.player.facing < 0.0 { -1 } else { 1 };
        self.chalk_marks.retain(|&(mc, mr, _)| (mc, mr) != (c, r));
        self.chalk_marks.push((c, r, dir));
        if self.chalk_marks.len() > MAX_MARKS {
            self.chalk_marks.remove(0);
        }
        self.chalk_drawn += 1;
        let (x, y) = (c as f32 * TS + TS * 0.5, r as f32 * TS + TS * 0.5);
        self.fx(fxk::DUST, x, y, fxc::WHITE, 6);
        events.push(RealmEvent::Sfx("chalk_draw"));
        if !self.loop_broken && in_loop_zone(c, r) {
            self.loop_broken = true;
            self.show_hint("The hallway can't fool you now: it remembers your mark", 300);
            events.push(RealmEvent::Sfx("loop_break"));
        }
    }

    // ------------------------------------------------------------------
    // The Looping Hallway
    // ------------------------------------------------------------------

    fn update_loop(&mut self, events: &mut Vec<RealmEvent>) {
        if self.loop_broken {
            return;
        }
        let (px, foot) = (self.pcx(), self.player.y + self.player.h);
        let fr = ((foot - 1.0) / TS).floor() as i32;
        let in_rows = (LOOP_TOP - 1..LOOP_FLOOR).contains(&fr);
        if !in_rows || px < LOOP_R as f32 * TS || px > (LOOP_R + LOOP_PAD) as f32 * TS {
            return;
        }
        // It looks exactly the same here: you never notice the jump
        let span = (LOOP_R - LOOP_L) as f32 * TS;
        self.player.x -= span;
        self.player.last_safe_x -= span;
        self.camera_x -= span;
        for p in self.projectiles.iter_mut() {
            if (p.y / TS) as i32 >= LOOP_TOP - 2 && (p.y / TS) as i32 <= LOOP_FLOOR && p.x > (LOOP_R - LOOP_PAD) as f32 * TS {
                p.x -= span;
            }
        }
        self.loop_trips += 1;
        if self.loop_trips == 2 || self.loop_trips % 5 == 0 {
            self.show_hint("Haven't you walked past that door before? (Y: chalk a mark on the wall)", 300);
            events.push(RealmEvent::Sfx("loop_hum"));
        }
    }

    // ------------------------------------------------------------------
    // Filing cabinets
    // ------------------------------------------------------------------

    /// A cabinet never shuffles onto a shrine, a house door or a villager
    fn cabinet_kept_off(&self, c: i32, r: i32) -> bool {
        let (x, y) = (c as f32 * TS + TS * 0.5, (r + 1) as f32 * TS);
        let near = |ox: f32, oy: f32, dx: f32| (ox - x).abs() < dx && (oy - y).abs() < 3.0 * TS;
        self.shrines.iter().any(|s| near(s.x + 13.0, s.y, 3.5 * TS))
            || self.home.doors.iter().any(|&(dx, dy)| near(dx, dy, 2.5 * TS))
            || self.npcs.iter().any(|n| near(n.x, n.y, 1.5 * TS))
            || self.fishing_spots.iter().any(|f| near(f.x, f.y, 1.5 * TS))
            || self.brawls.iter().any(|b| near(b.x, b.y, 8.0 * TS))
    }

    /// In the dark the cabinets near you shuffle one step towards you
    pub fn shuffle_cabinets(&mut self, events: &mut Vec<RealmEvent>) -> usize {
        let p = &self.player;
        let pc = (self.pcx() / TS).floor() as i32;
        let foot = ((p.y + p.h) / TS).round() as i32;
        let (p0, p1) = ((p.x / TS).floor() as i32, ((p.x + p.w - 1.0) / TS).floor() as i32);
        let (pr0, pr1) = ((p.y / TS).floor() as i32, ((p.y + p.h - 1.0) / TS).floor() as i32);
        let mut moves: Vec<(i32, i32, i32)> = Vec::new();
        for r in foot - CABINET_ROWS..=foot + 2 {
            for c in pc - CABINET_REACH..=pc + CABINET_REACH {
                if self.tile_at(c, r) != tile::CABINET || (c - pc).abs() <= 1 {
                    continue;
                }
                let dir = (pc - c).signum();
                let nc = c + dir;
                // Not with something stacked on it, nor with you standing on it
                if self.tile_at(c, r - 1) == tile::CABINET || ((p0..=p1).contains(&c) && foot == r) {
                    continue;
                }
                let to_you = (p0..=p1).contains(&nc) && (pr0..=pr1).contains(&r);
                if self.tile_at(nc, r) != tile::AIR
                    || !self.solid_at(nc, r + 1)
                    || to_you
                    || self.cabinet_kept_off(nc, r)
                    || moves.iter().any(|&(_, mr, mc)| mr == r && mc == nc)
                {
                    continue;
                }
                moves.push((c, r, nc));
            }
        }
        for &(c, r, nc) in &moves {
            self.set_tile(c, r, tile::AIR);
            self.set_tile(nc, r, tile::CABINET);
            self.fx(fxk::DUST, nc as f32 * TS + TS * 0.5, (r + 1) as f32 * TS, fxc::STONE, 3);
        }
        if !moves.is_empty() {
            events.push(RealmEvent::Sfx("cabinet_shuffle"));
        }
        moves.len()
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Touching a critter of the halls. A fallen tube, a chair in the light
    /// and a hopper in the dark are harmless (you can still stomp them).
    /// Returns true if the touch is handled (nothing else happens).
    pub(super) fn halls_contact(&mut self, idx: usize) -> bool {
        if self.realm != RealmId::Halls {
            return false;
        }
        let e = &self.enemies[idx];
        let harmless = match e.kind {
            EnemyKind::FlickerTube => e.state == TUBE_DOWN && e.on_ground,
            EnemyKind::SwivelChair => !self.lights_off,
            EnemyKind::CautionHopper => self.lights_off,
            _ => false,
        };
        if !harmless {
            return false;
        }
        let p = &self.player;
        let stomp = p.vy > 0.0 && p.y + p.h - p.vy <= e.y + e.h * 0.55;
        !stomp
    }

    /// Flicker tube: creeps along the ceiling and drops a buzzing spark when
    /// you walk under it. In the dark it falls, dazed; with the lights back
    /// on it climbs back up
    pub(super) fn tube_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let dark = self.lights_off;
        let state = self.enemies[idx].state;
        if dark && state != TUBE_DOWN {
            let e = &mut self.enemies[idx];
            e.state = TUBE_DOWN;
            e.vy = 0.0;
            e.on_ground = false;
            e.timer = 0;
        }
        match self.enemies[idx].state {
            TUBE_DOWN => {
                if !dark {
                    let e = &mut self.enemies[idx];
                    e.state = TUBE_CLIMB;
                    e.on_ground = false;
                    return;
                }
                self.walker_step(idx, 0.0);
            }
            TUBE_CLIMB => {
                let (c, top) = {
                    let e = &self.enemies[idx];
                    (((e.x + e.w * 0.5) / TS).floor() as i32, ((e.y - 3.0) / TS).floor() as i32)
                };
                let blocked = self.solid_at(c, top);
                let e = &mut self.enemies[idx];
                e.vy = 0.0;
                if blocked || e.y <= e.home_y {
                    e.y = if blocked { (top + 1) as f32 * TS } else { e.home_y };
                    e.state = TUBE_CLING;
                    e.timer = -40;
                } else {
                    e.y -= 2.5;
                }
            }
            _ => {
                // Creeps along the ceiling (it never leaves it)
                let (x, y, w, dir) = {
                    let e = &self.enemies[idx];
                    (e.x, e.y, e.w, e.dir)
                };
                let near = dx.abs() < 220.0 && dy > -20.0 && dy < 300.0;
                let speed = if near { 0.9 } else { 0.5 };
                let mut ndir = dir;
                if near && dx.abs() > 6.0 {
                    ndir = dx.signum();
                }
                let nx = x + ndir * speed;
                let c_edge = ((nx + if ndir > 0.0 { w } else { 0.0 }) / TS).floor() as i32;
                let r_top = ((y - 2.0) / TS).floor() as i32;
                let r_body = ((y + 4.0) / TS).floor() as i32;
                let ok = self.solid_at(c_edge, r_top) && !self.solid_at(c_edge, r_body);
                let far_home = {
                    let e = &self.enemies[idx];
                    (nx - e.home_x).abs() > 7.0 * TS
                };
                let mut drop: Option<(f32, f32)> = None;
                {
                    let e = &mut self.enemies[idx];
                    e.vy = 0.0;
                    e.on_ground = false;
                    if ok && !far_home {
                        e.x = nx;
                        e.dir = ndir;
                    } else {
                        e.dir = -ndir;
                    }
                    if e.timer < 0 {
                        e.timer += 1;
                    }
                    let under = dx.abs() < 26.0 && dy > 20.0 && dy < 260.0;
                    if under && e.timer >= 0 && e.hurt_timer == 0 {
                        e.timer = -95;
                        drop = Some((e.x + e.w * 0.5, e.y + e.h + 6.0));
                    }
                }
                if let Some((sx, sy)) = drop {
                    self.spawn_enemy_shot(ProjectileKind::BuzzSpark, sx, sy, 0.0, 1.0, paint::NONE);
                    events.push(RealmEvent::Sfx("tube_buzz"));
                }
            }
        }
    }

    /// Swivel chair: sits still in the light; in the dark it rolls after you
    pub(super) fn chair_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let speed = if self.lights_off {
            let e = &mut self.enemies[idx];
            let near = dx.abs() < 280.0 && dy.abs() < 70.0;
            if near && dx.abs() > 6.0 && e.hurt_timer == 0 {
                e.dir = dx.signum();
            }
            e.state = 1;
            if near {
                2.4
            } else {
                0.8
            }
        } else {
            self.enemies[idx].state = 0;
            0.0
        };
        self.walker_step(idx, speed);
    }

    /// Caution hopper: a wet-floor sign that hops after you while it can see
    /// you; in the dark it stands still
    pub(super) fn hopper_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let dark = self.lights_off;
        let mut hop = false;
        let speed = {
            let e = &mut self.enemies[idx];
            match e.state {
                1 => {
                    e.timer += 1;
                    if e.on_ground && e.timer > 4 {
                        e.state = 0;
                        e.timer = -60;
                    }
                    2.2
                }
                _ => {
                    if e.timer < 0 {
                        e.timer += 1;
                    }
                    if !dark && e.timer >= 0 && e.hurt_timer == 0 && e.on_ground && dx.abs() < 170.0 && dy.abs() < 60.0 {
                        if dx.abs() > 4.0 {
                            e.dir = dx.signum();
                        }
                        e.state = 1;
                        e.timer = 0;
                        e.vy = -7.0;
                        e.on_ground = false;
                        hop = true;
                    }
                    if dark {
                        0.0
                    } else {
                        0.5
                    }
                }
            }
        };
        if hop {
            events.push(RealmEvent::Sfx("caution_hop"));
        }
        self.walker_step(idx, speed);
    }

    /// Buzzfly: circles its lamp in the light; in the dark it drifts after
    /// you, the only light left
    pub(super) fn buzzfly_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let dark = self.lights_off;
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        e.vy = 0.0;
        let t = e.tick as f32;
        let (cx, cy) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
        let (hx, hy) = (e.home_x + e.w * 0.5, e.home_y + e.h * 0.5);
        let near = dark && dx.abs() < 280.0 && dy.abs() < 200.0 && (cx - hx).abs() < 260.0 && (cy - hy).abs() < 200.0;
        let (tx, ty) = if near && e.hurt_timer == 0 {
            (cx + dx + (t * 0.1).sin() * 20.0, cy + dy - 8.0 + (t * 0.14).cos() * 14.0)
        } else {
            (hx + (t * 0.05).cos() * 34.0, hy + (t * 0.05).sin() * 16.0)
        };
        let sp = if near { 1.4 } else { 1.1 };
        e.x += ((tx - cx) * 0.06).clamp(-sp, sp);
        e.y += ((ty - cy) * 0.06).clamp(-sp, sp);
        e.state = if dark { 1 } else { 0 };
        let vx = tx - cx;
        if vx.abs() > 2.0 {
            e.dir = vx.signum();
        }
    }

    // ------------------------------------------------------------------
    // Old Flicker
    // ------------------------------------------------------------------

    fn rail_bounds(&self, w: f32) -> (f32, f32) {
        (ARENA_L as f32 * TS, (ARENA_R + 1) as f32 * TS - w)
    }

    /// Where Old Flicker's top hangs on the rail
    pub fn rail_y() -> f32 {
        RAIL_ROW as f32 * TS
    }

    fn update_old_flicker(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::OldFlicker || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let (px, py) = (self.pcx(), self.pcy());
        let (lo, hi) = self.rail_bounds(g.w);
        let dark = self.lights_off;
        let mut sparks: Vec<(f32, f32, f32, f32)> = Vec::new();
        let mut landed = false;
        let mut relight = false;
        let gx = g.x + g.w * 0.5;
        let toward = if (px - gx).abs() > 6.0 { (px - gx).signum() } else { 0.0 };
        match g.state {
            FL_BATTERY => {
                // On its backup battery: it hurries over you, then falls
                if !dark {
                    g.state = FL_RAIL;
                    g.state_timer = 0;
                } else {
                    g.x = (g.x + toward * FLICKER_SPEED[ph] * 1.7).clamp(lo, hi);
                    if g.state_timer >= FLICKER_BATTERY[ph] {
                        g.state = FL_FALL;
                        g.state_timer = 0;
                        g.vy = 0.0;
                        events.push(RealmEvent::Sfx("flicker_fall"));
                    }
                }
                if toward != 0.0 {
                    self.flicker_dir = toward;
                }
            }
            FL_FALL => {
                g.vy = (g.vy + 0.6).min(13.0);
                g.y += g.vy;
                let floor_y = self.floor_under(g.x + g.w * 0.5, g.y + g.h) - g.h;
                if g.y >= floor_y {
                    g.y = floor_y;
                    g.vy = 0.0;
                    g.state = FL_DAZED;
                    g.state_timer = 0;
                    g.stun = FLICKER_DAZE[ph];
                    g.on_ground = true;
                    landed = true;
                }
            }
            FL_DAZED => {
                g.stun -= 1;
                if g.stun <= 0 || !dark {
                    g.stun = 0;
                    g.state = FL_RISE;
                    g.state_timer = 0;
                }
            }
            FL_RISE => {
                // It switches the lights back on and climbs up its cord
                if g.state_timer <= 1 {
                    relight = true;
                }
                g.on_ground = false;
                g.y -= 5.0;
                if g.y <= Self::rail_y() {
                    g.y = Self::rail_y();
                    g.state = FL_RAIL;
                    g.state_timer = 0;
                }
            }
            _ => {
                if dark {
                    g.state = FL_BATTERY;
                    g.state_timer = 0;
                } else {
                    // Slides along the rail after you
                    if toward != 0.0 {
                        self.flicker_dir = toward;
                    }
                    if (px - gx).abs() > 20.0 {
                        g.x = (g.x + self.flicker_dir * FLICKER_SPEED[ph]).clamp(lo, hi);
                    }
                    g.y = Self::rail_y() + (self.frame as f32 * 0.08).sin() * 2.0;
                    let close = (px - gx).abs() < 520.0 && (py - g.y).abs() < 900.0;
                    if close && g.state_timer > 20 && g.state_timer % FLICKER_SHOT[ph] == 0 {
                        let (sx, sy) = (gx, g.y + g.h + 6.0);
                        let aim = ((px - sx) / 140.0).clamp(-1.6, 1.6);
                        let spread: &[f32] = if ph == 1 { &[-1.4, 0.0, 1.4] } else { &[0.0] };
                        for s in spread {
                            sparks.push((sx + s * 10.0, sy, aim + s, 1.2));
                        }
                    }
                }
            }
        }
        g.vx = self.flicker_dir;
        self.guardian = Some(g.clone());
        if landed {
            self.flicker_falls += 1;
            self.shake = self.shake.max(9.0);
            self.fx(fxk::DEBRIS, g.x + g.w * 0.5, g.y + g.h, fxc::CREAM, 16);
            self.fx(fxk::DUST, g.x + g.w * 0.5, g.y + g.h, fxc::STONE, 12);
            self.text(g.x + g.w * 0.5, g.y - 16.0, "STOMP IT!", fxc::YELLOW);
            events.extend([RealmEvent::Sfx("slam"), RealmEvent::Haptic("heavy")]);
        }
        if relight {
            self.set_lights(events, false, true);
            self.text(g.x + g.w * 0.5, g.y - 16.0, "THE LIGHTS ARE BACK ON!", fxc::YELLOW);
        }
        if !sparks.is_empty() {
            for (x, y, vx, vy) in sparks {
                self.spawn_enemy_shot(ProjectileKind::BuzzSpark, x, y, vx, vy, paint::NONE);
            }
            events.push(RealmEvent::Sfx("flicker_buzz"));
        }
    }

    /// The top of the first solid floor under (x, y)
    fn floor_under(&self, x: f32, y: f32) -> f32 {
        let c = (x / TS).floor() as i32;
        let mut r = (y / TS).floor() as i32;
        while r < self.play_rows() as i32 - 1 && !self.solid_at(c, r) {
            r += 1;
        }
        r as f32 * TS
    }

    pub(super) fn update_halls(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Halls {
            return;
        }
        if self.switch_cool > 0 {
            self.switch_cool -= 1;
        }
        if self.chalk_cool > 0 {
            self.chalk_cool -= 1;
        }
        if self.lights_off && self.home.inside < 0 {
            self.cabinet_timer -= 1;
            if self.cabinet_timer <= 0 {
                self.cabinet_timer = CABINET_STEP;
                self.shuffle_cabinets(events);
            }
        }
        self.update_loop(events);
        // Buzz sparks crackle as they fall
        if self.frame % 4 == 0 {
            let sparks: Vec<(f32, f32)> = self
                .projectiles
                .iter()
                .filter(|p| p.kind == ProjectileKind::BuzzSpark)
                .map(|p| (p.x, p.y))
                .take(6)
                .collect();
            for (x, y) in sparks {
                self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 1);
            }
        }
        self.update_old_flicker(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const HALLS_LEVEL: usize = 25;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn press(w: &mut RealmWorld, input: RealmInput) {
        w.step(input, 760.0, 360.0);
        w.step(RealmInput::default(), 760.0, 360.0);
    }

    /// Puts the player with its centre on column `c`, its feet on row `foot`
    fn put(w: &mut RealmWorld, c: f32, foot: i32) {
        w.player.x = c * TS - w.player.w * 0.5;
        w.player.y = foot as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.on_ground = true;
        w.player.invuln = 600;
        w.camera_x = w.player.x - 380.0;
        w.camera_y = w.player.y - 180.0;
        idle(w, 3);
    }

    fn halls() -> RealmWorld {
        let mut w = build_realm_world(HALLS_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    fn x_btn() -> RealmInput {
        RealmInput { fire: true, ..Default::default() }
    }

    fn y_btn() -> RealmInput {
        RealmInput { spin: true, ..Default::default() }
    }

    fn lights(w: &mut RealmWorld, off: bool) {
        w.switch_cool = 0;
        if w.lights_off != off {
            press(w, x_btn());
        }
        assert_eq!(w.lights_off, off);
    }

    fn chalk(w: &mut RealmWorld) {
        w.chalk_cool = 0;
        press(w, y_btn());
    }

    fn walk(w: &mut RealmWorld, right: bool, jump: bool, n: usize) {
        let i = RealmInput { right, left: !right, jump, ..Default::default() };
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(i, 760.0, 360.0);
        }
    }

    fn foot(w: &RealmWorld) -> f32 {
        (w.player.y + w.player.h) / TS
    }

    fn count(w: &RealmWorld, t: u8) -> usize {
        w.tiles.iter().filter(|&&v| v == t).count()
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena).expect("critter")
    }

    /// Hops right (and up) from where you stand; true if you land on row `r`
    fn hop_to(w: &mut RealmWorld, r: i32) -> bool {
        let jump = RealmInput { right: true, jump: true, ..Default::default() };
        for i in 0..90 {
            w.player.invuln = 600;
            w.step(if i < 14 { jump } else { RealmInput { right: i < 30, ..Default::default() } }, 760.0, 360.0);
            if i > 10 && w.player.on_ground {
                break;
            }
        }
        (foot(w) - r as f32).abs() < 0.05
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = build_realm_world(HALLS_LEVEL);
        assert_eq!(w.realm, RealmId::Halls);
        assert!(!w.lights_off);
        assert!(!w.loop_broken);
        assert!(count(&w, tile::CARPET) > 300, "carpet");
        assert!(count(&w, tile::SEAM) > 20, "seams");
        assert_eq!(count(&w, tile::SEAM_OPEN), 0);
        assert!(count(&w, tile::CABINET) >= 5, "cabinets");
        assert!(count(&w, tile::POOL_TILE) > 60, "pool tiles");
        for k in [EnemyKind::FlickerTube, EnemyKind::SwivelChair, EnemyKind::CautionHopper, EnemyKind::Buzzfly] {
            assert!(w.enemies.iter().filter(|e| e.kind == k && !e.arena).count() >= 4, "{:?}", k);
        }
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::OldFlicker);
        assert_eq!((g.w, g.h), (FLICKER_W, FLICKER_H));
        assert_eq!(g.y, RealmWorld::rail_y());
        let (lo, hi) = w.rail_bounds(g.w);
        assert!(g.x >= lo && g.x <= hi);
        // The rail hangs from the Grand Room's ceiling, over open floor
        for c in ARENA_L..=ARENA_R {
            assert!(w.solid_at(c, RAIL_ROW - 1));
            assert!(w.solid_at(c, ARENA_FLOOR));
            for r in RAIL_ROW..ARENA_FLOOR {
                assert!(!w.solid_at(c, r), "open air at {c},{r}");
            }
        }
        // The Looping Hallway looks the same every LOOP_PERIOD columns
        for c in LOOP_L - LOOP_PAD..LOOP_R + LOOP_PAD - LOOP_PERIOD {
            for r in LOOP_TOP - 1..=LOOP_FLOOR + 1 {
                assert_eq!(w.tile_at(c, r), w.tile_at(c + LOOP_PERIOD, r), "tile at {c},{r}");
            }
        }
    }

    #[test]
    fn the_switch_turns_the_lights_off_and_on() {
        let mut w = halls();
        no_enemies(&mut w);
        put(&mut w, 30.5, 74);
        press(&mut w, x_btn());
        assert!(w.lights_off);
        assert_eq!(w.switches_flipped, 1);
        // Too soon to flip it again
        press(&mut w, x_btn());
        assert!(w.lights_off);
        idle(&mut w, SWITCH_COOL as usize);
        press(&mut w, x_btn());
        assert!(!w.lights_off);
        assert_eq!(w.switches_flipped, 2);
        // The debug command
        assert!(crate::sim::halls::tests::debug_lights(&mut w, true));
        assert!(w.lights_off);
    }

    pub(crate) fn debug_lights(w: &mut RealmWorld, off: bool) -> bool {
        let mut ev = Vec::new();
        w.set_lights(&mut ev, off, false);
        w.switch_cool = 0;
        w.lights_off == off
    }

    #[test]
    fn cabinets_shuffle_to_you_only_in_the_dark() {
        let mut w = halls();
        no_enemies(&mut w);
        assert_eq!(w.tile_at(37, 73), tile::CABINET);
        put(&mut w, 41.5, 74);
        idle(&mut w, 200);
        assert_eq!(w.tile_at(37, 73), tile::CABINET, "it sits still in the light");
        lights(&mut w, true);
        idle(&mut w, CABINET_STEP as usize * 6);
        assert_eq!(w.tile_at(37, 73), tile::AIR);
        assert_eq!(w.tile_at(40, 73), tile::CABINET, "it stops next to you");
        assert_eq!(w.tile_at(41, 73), tile::AIR);
        // From its top the high shelf is one hop away
        lights(&mut w, false);
        put(&mut w, 40.4, 73);
        assert!(hop_to(&mut w, 70), "on the top shelf, foot {}", foot(&w));
        assert!(w.pcx() / TS >= 42.0);
        // The stacked cabinets of the Stockroom never move
        let mut w = halls();
        no_enemies(&mut w);
        assert_eq!((w.tile_at(256, 72), w.tile_at(256, 73)), (tile::CABINET, tile::CABINET));
        put(&mut w, 262.5, 74);
        lights(&mut w, true);
        idle(&mut w, CABINET_STEP as usize * 4);
        assert_eq!((w.tile_at(256, 72), w.tile_at(256, 73)), (tile::CABINET, tile::CABINET));
        // ... and a moved cabinet stays where it is in a save
        let mut w = halls();
        no_enemies(&mut w);
        put(&mut w, 41.5, 74);
        lights(&mut w, true);
        idle(&mut w, CABINET_STEP as usize * 6);
        let save = w.to_save_string();
        let mut w2 = build_realm_world(HALLS_LEVEL);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.tile_at(40, 73), tile::CABINET);
        assert_eq!(w2.tile_at(37, 73), tile::AIR);
    }

    #[test]
    fn the_parking_ledge_is_reached_with_a_cabinet() {
        let mut w = halls();
        no_enemies(&mut w);
        assert_eq!(w.tile_at(285, 73), tile::CABINET);
        lights(&mut w, true);
        // Lure it over in two goes
        put(&mut w, 295.5, 74);
        idle(&mut w, CABINET_STEP as usize * 12);
        put(&mut w, 302.5, 74);
        idle(&mut w, CABINET_STEP as usize * 12);
        assert_eq!(w.tile_at(301, 73), tile::CABINET);
        lights(&mut w, false);
        put(&mut w, 301.4, 73);
        assert!(hop_to(&mut w, 70), "on the parking ledge, foot {}", foot(&w));
    }

    #[test]
    fn chalk_opens_the_stairwell_and_the_small_room() {
        let mut w = halls();
        no_enemies(&mut w);
        let seams = count(&w, tile::SEAM);
        // Standing on the third step the ceiling is right above you
        put(&mut w, 62.5, 70);
        assert_eq!(w.tile_at(62, 68), tile::SEAM);
        chalk(&mut w);
        assert_eq!(w.tile_at(62, 68), tile::SEAM_OPEN);
        assert_eq!(w.tile_at(77, 59), tile::SEAM_OPEN, "the whole stairwell opens");
        assert_eq!(w.seams_opened, 1);
        assert!(count(&w, tile::SEAM) < seams);
        // Climb the stairs to the hallway upstairs
        for i in 0..400 {
            walk(&mut w, true, i % 24 < 12, 1);
        }
        walk(&mut w, true, false, 60);
        assert!((foot(&w) - LOOP_FLOOR as f32).abs() < 0.05, "upstairs, foot {}", foot(&w));
        assert!(w.pcx() / TS > 78.0);
        // The Small Room under the stairs
        let mut w = halls();
        no_enemies(&mut w);
        put(&mut w, 56.5, 74);
        assert_eq!(w.tile_at(58, 73), tile::SEAM);
        walk(&mut w, true, false, 30);
        assert!(w.pcx() / TS < 58.0, "the seam is a wall");
        chalk(&mut w);
        assert_eq!(w.tile_at(58, 73), tile::SEAM_OPEN);
        walk(&mut w, true, false, 120);
        assert!(w.pcx() / TS > 70.0, "through the one-row tunnel: {}", w.pcx() / TS);
        // Away from seams the chalk leaves a mark
        let mut w = halls();
        no_enemies(&mut w);
        put(&mut w, 30.5, 74);
        chalk(&mut w);
        assert_eq!(w.chalk_marks.len(), 1);
        assert_eq!(w.chalk_drawn, 1);
        assert_eq!(w.seams_opened, 0);
        for i in 0..12 {
            put(&mut w, 4.5 + i as f32 * 2.0, 74);
            chalk(&mut w);
        }
        assert_eq!(w.chalk_marks.len(), MAX_MARKS, "the oldest marks fade");
    }

    #[test]
    fn the_looping_hallway_loops_until_you_mark_it() {
        let mut w = halls();
        no_enemies(&mut w);
        put(&mut w, 125.5, LOOP_FLOOR);
        walk(&mut w, true, false, 800);
        assert!(w.loop_trips >= 2, "trips {}", w.loop_trips);
        assert!(w.pcx() / TS < (LOOP_R + 1) as f32, "still in the loop: {}", w.pcx() / TS);
        assert!(w.pcx() / TS > LOOP_L as f32 - 1.0);
        // A chalk mark breaks it
        chalk(&mut w);
        assert!(w.loop_broken);
        walk(&mut w, true, false, 600);
        assert!(w.pcx() / TS > 165.0, "out of the loop: {}", w.pcx() / TS);
        // Before the loop the hallway is just a hallway
        let mut w = halls();
        no_enemies(&mut w);
        put(&mut w, 79.5, LOOP_FLOOR);
        walk(&mut w, true, false, 60);
        assert_eq!(w.loop_trips, 0);
    }

    #[test]
    fn critters_change_with_the_lights() {
        // Swivel chair: still in the light, rolls after you in the dark
        let mut w = halls();
        let c = first(&w, EnemyKind::SwivelChair);
        let x0 = w.enemies[c].x;
        let foot0 = ((w.enemies[c].y + w.enemies[c].h) / TS).round() as i32;
        put(&mut w, x0 / TS - 4.0, foot0);
        idle(&mut w, 60);
        assert!((w.enemies[c].x - x0).abs() < 1.0, "a chair in the light doesn't move");
        lights(&mut w, true);
        put(&mut w, x0 / TS - 5.0, foot0);
        idle(&mut w, 30);
        assert!(w.enemies[c].x < x0 - 20.0, "it rolls after you in the dark");
        // Caution hopper: hops in the light, frozen in the dark
        let mut w = halls();
        let h = first(&w, EnemyKind::CautionHopper);
        let (hx, hy) = (w.enemies[h].x, w.enemies[h].y + w.enemies[h].h);
        let mut hopped = false;
        for _ in 0..120 {
            put(&mut w, hx / TS + 3.0, (hy / TS).round() as i32);
            hopped |= w.enemies[h].state == 1;
        }
        assert!(hopped, "the hopper hops at you");
        let mut w = halls();
        lights(&mut w, true);
        idle(&mut w, 2);
        let x0 = w.enemies[h].x;
        let mut hopped = false;
        for _ in 0..60 {
            put(&mut w, hx / TS + 3.0, (hy / TS).round() as i32);
            hopped |= w.enemies[h].state == 1;
        }
        assert!(!hopped && (w.enemies[h].x - x0).abs() < 1.0, "frozen in the dark");
        // Flicker tube: drops sparks from the ceiling; falls in the dark
        let mut w = halls();
        let t = first(&w, EnemyKind::FlickerTube);
        let mut fired = false;
        for _ in 0..200 {
            let e = w.enemies[t].clone();
            w.player.x = e.x + e.w * 0.5 - w.player.w * 0.5;
            w.player.y = e.y + 120.0;
            idle(&mut w, 1);
            fired |= w.projectiles.iter().any(|p| p.kind == ProjectileKind::BuzzSpark);
        }
        assert!(fired, "the tube drops sparks");
        let mut w = halls();
        let home = w.enemies[t].home_y;
        let tc = ((w.enemies[t].x + w.enemies[t].w * 0.5) / TS).floor() as i32 + 4;
        let mut tf = (home / TS) as i32;
        while !w.solid_at(tc, tf) {
            tf += 1;
        }
        put(&mut w, tc as f32 + 0.5, tf);
        lights(&mut w, true);
        idle(&mut w, 120);
        let e = w.enemies[t].clone();
        assert_eq!(e.state, TUBE_DOWN);
        assert!(e.on_ground && e.y > home + 64.0, "it fell to the floor");
        // On the floor it can't hurt you
        let hp = w.player.hp;
        w.player.invuln = 0;
        w.player.x = e.x + e.w * 0.5 - w.player.w * 0.5;
        w.player.y = e.y + e.h - w.player.h;
        w.player.vy = 0.0;
        w.step(RealmInput::default(), 760.0, 360.0);
        assert_eq!(w.player.hp, hp);
        // With the lights back on it climbs back up
        lights(&mut w, false);
        idle(&mut w, 200);
        assert_eq!(w.enemies[t].state, TUBE_CLING);
        assert!((w.enemies[t].y - home).abs() < 1.0);
        // Buzzfly: follows the only light left
        let mut w = halls();
        let b = first(&w, EnemyKind::Buzzfly);
        let e = w.enemies[b].clone();
        let mut ev = Vec::new();
        w.set_lights(&mut ev, true, false);
        w.player.x = e.home_x + 150.0;
        w.player.y = e.home_y;
        let d0 = (w.enemies[b].x - w.player.x).abs();
        for _ in 0..90 {
            w.player.invuln = 600;
            w.player.x = e.home_x + 150.0;
            w.player.y = e.home_y;
            w.player.vy = 0.0;
            w.step(RealmInput::default(), 760.0, 360.0);
        }
        assert!((w.enemies[b].x - w.player.x).abs() < d0 - 60.0, "it drifts after you");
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

    fn mid() -> f32 {
        (ARENA_L + ARENA_R + 1) as f32 * 0.5
    }

    /// Switches the lights off and waits for Old Flicker to hit the floor
    fn drop_flicker(w: &mut RealmWorld) {
        put(w, mid(), ARENA_FLOOR);
        lights(w, true);
        for _ in 0..200 {
            w.player.invuln = 600;
            // Stay out from under it
            let g = w.guardian.as_ref().unwrap();
            let gx = g.x + g.w * 0.5;
            w.player.x = if gx > mid() * TS { (ARENA_L as f32 + 1.5) * TS } else { (ARENA_R as f32 - 1.5) * TS };
            w.step(RealmInput::default(), 760.0, 360.0);
            if w.guardian.as_ref().unwrap().state == FL_DAZED {
                return;
            }
        }
        panic!("Old Flicker never fell");
    }

    fn stomp(w: &mut RealmWorld) {
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 8.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        w.player.invuln = 600;
        idle(w, 4);
    }

    #[test]
    fn nothing_reaches_old_flicker_on_its_rail() {
        let mut w = halls();
        wake(&mut w);
        let hp = w.guardian.as_ref().unwrap().hp;
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 2, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
        // With the lights on it keeps sliding and dropping sparks
        let mut fired = false;
        for _ in 0..300 {
            put(&mut w, mid(), ARENA_FLOOR);
            fired |= w.projectiles.iter().any(|p| p.kind == ProjectileKind::BuzzSpark);
        }
        assert!(fired);
        assert_eq!(w.guardian.as_ref().unwrap().state, FL_RAIL);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
    }

    #[test]
    fn old_flicker_falls_in_the_dark_and_is_stomped() {
        let mut w = halls();
        wake(&mut w);
        let hp = w.guardian.as_ref().unwrap().hp;
        drop_flicker(&mut w);
        assert_eq!(w.flicker_falls, 1);
        let g = w.guardian.as_ref().unwrap().clone();
        assert!((g.y + g.h - ARENA_FLOOR as f32 * TS).abs() < 1.0, "on the floor");
        assert!(g.stun > 0);
        // Walking into it while it's dazed doesn't hurt
        let php = w.player.hp;
        w.player.invuln = 0;
        w.player.x = g.x - w.player.w + 6.0;
        w.player.y = ARENA_FLOOR as f32 * TS - w.player.h;
        w.step(RealmInput::default(), 760.0, 360.0);
        assert_eq!(w.player.hp, php);
        stomp(&mut w);
        let g = w.guardian.as_ref().unwrap().clone();
        assert!(g.hp < hp, "the stomp hurt it");
        assert_eq!(g.state, FL_RISE);
        assert!(!w.lights_off, "it switched the lights back on");
        idle(&mut w, 200);
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.state, FL_RAIL, "back on its rail");
        assert!((g.y - RealmWorld::rail_y()).abs() < 4.0);
    }

    #[test]
    fn old_flicker_gets_up_if_you_wait() {
        let mut w = halls();
        wake(&mut w);
        let hp = w.guardian.as_ref().unwrap().hp;
        drop_flicker(&mut w);
        idle(&mut w, FLICKER_DAZE[0] as usize + 10);
        assert!(!w.lights_off);
        idle(&mut w, 200);
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.state, FL_RAIL);
        assert_eq!(g.hp, hp);
    }

    #[test]
    fn old_flicker_can_be_beaten() {
        let mut w = halls();
        wake(&mut w);
        for round in 0..12 {
            if w.guardian.as_ref().unwrap().defeated {
                break;
            }
            drop_flicker(&mut w);
            stomp(&mut w);
            idle(&mut w, 200);
            assert!(round < 11, "Old Flicker should have fallen");
        }
        assert!(w.guardian.as_ref().unwrap().defeated, "beaten");
        assert!(w.flicker_falls >= 4);
    }

    #[test]
    fn its_fury_drops_three_sparks() {
        let mut w = halls();
        wake(&mut w);
        w.guardian.as_mut().unwrap().phase = 2;
        let mut most = 0;
        for _ in 0..300 {
            put(&mut w, mid(), ARENA_FLOOR);
            most = most.max(w.projectiles.iter().filter(|p| p.kind == ProjectileKind::BuzzSpark).count());
        }
        assert!(most >= 3, "three sparks at a time");
    }

    #[test]
    fn travel_save_and_old_saves() {
        let mut w = halls();
        no_enemies(&mut w);
        put(&mut w, 62.5, 70);
        chalk(&mut w);
        put(&mut w, 125.5, LOOP_FLOOR);
        chalk(&mut w);
        assert!(w.loop_broken);
        lights(&mut w, true);
        w.flicker_falls = 2;
        let save = w.to_save_string();
        let mut w2 = build_realm_world(HALLS_LEVEL);
        assert!(w2.apply_save(&save));
        assert_eq!(
            (w2.switches_flipped, w2.chalk_drawn, w2.seams_opened, w2.flicker_falls),
            (1, 1, 1, 2)
        );
        assert!(w2.loop_broken);
        assert_eq!(w2.chalk_marks, w.chalk_marks);
        assert!(!w2.lights_off, "you load with the lights on");
        assert_eq!(w2.tile_at(62, 68), tile::SEAM_OPEN, "opened seams stay open");
        // Fast travel switches the lights back on
        assert!(w.teleport_to_shrine(0));
        assert!(!w.lights_off);
        // An old save (without the new keys) loads with the counters at zero
        let old: String = save
            .split('\n')
            .filter(|l| !l.starts_with("zumbido=") && !l.starts_with("tiza="))
            .collect::<Vec<_>>()
            .join("\n");
        let mut w3 = build_realm_world(HALLS_LEVEL);
        assert!(w3.apply_save(&old));
        assert_eq!((w3.switches_flipped, w3.chalk_drawn, w3.flicker_falls), (0, 0, 0));
        assert!(!w3.loop_broken);
        assert!(w3.chalk_marks.is_empty());
    }

    #[test]
    fn the_fury_rematch_can_be_won() {
        let mut w = halls();
        wake(&mut w);
        for _ in 0..12 {
            if w.guardian.as_ref().unwrap().defeated {
                break;
            }
            drop_flicker(&mut w);
            stomp(&mut w);
            idle(&mut w, 200);
        }
        assert!(w.guardian.as_ref().unwrap().defeated);
        // Ring the gong
        lights(&mut w, false);
        w.player.x = w.gong_x - w.player.w * 0.5;
        w.player.y = w.gong_y - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        idle(&mut w, 10);
        w.step(RealmInput { up: true, ..Default::default() }, 760.0, 360.0);
        idle(&mut w, 2);
        assert!(w.fury, "the gong brings the rematch");
        let g = w.guardian.as_ref().unwrap();
        assert_eq!((g.phase, g.state), (2, FL_RAIL));
        // Its fury is beaten the same way, in more stomps
        let falls = w.flicker_falls;
        for round in 0..16 {
            if !w.fury {
                break;
            }
            drop_flicker(&mut w);
            stomp(&mut w);
            idle(&mut w, 200);
            assert!(round < 15, "the fury should have been tamed");
        }
        assert!(!w.fury);
        assert_eq!(w.fury_wins, 1);
        assert!(w.flicker_falls - falls >= 6);
    }

    #[test]
    fn down_the_hole_through_the_pools_and_up_the_stockroom() {
        let mut w = halls();
        no_enemies(&mut w);
        w.loop_broken = true;
        // The hole at the end of the Looping Hallway drops into the Pool Rooms
        put(&mut w, 170.5, LOOP_FLOOR);
        walk(&mut w, true, false, 60);
        idle(&mut w, 40);
        assert!((foot(&w) - 74.0).abs() < 0.05 || (foot(&w) - 65.0).abs() < 0.05 || (foot(&w) - 68.0).abs() < 0.05);
        // The tiled steps lead back up to the hallway
        for (c, r, to) in [(184.6, 74, 71), (180.4, 71, 68), (176.4, 68, 65), (172.4, 65, LOOP_FLOOR)] {
            put(&mut w, c, r);
            let go = RealmInput { left: true, jump: true, ..Default::default() };
            for i in 0..90 {
                w.player.invuln = 600;
                w.step(if i < 14 { go } else { RealmInput { left: i < 22, ..Default::default() } }, 760.0, 360.0);
                if i > 10 && w.player.on_ground {
                    break;
                }
            }
            assert!((foot(&w) - to as f32).abs() < 0.05, "up a tiled step from row {r}: foot {}", foot(&w));
        }
        // The diving boards reach the seam of the hidden tile room
        for (c, r, right, to) in [(241.4, 74, false, 71), (236.4, 71, false, 68), (234.4, 68, true, 65)] {
            put(&mut w, c, r);
            let go = RealmInput { right, left: !right, jump: true, ..Default::default() };
            for i in 0..90 {
                w.player.invuln = 600;
                let side = RealmInput { right: right && i < 22, left: !right && i < 22, ..Default::default() };
                w.step(if i < 14 { go } else { side }, 760.0, 360.0);
                if i > 10 && w.player.on_ground {
                    break;
                }
            }
            assert!((foot(&w) - to as f32).abs() < 0.05, "up a diving board from row {r}: foot {}", foot(&w));
        }
        put(&mut w, 243.5, 65);
        chalk(&mut w);
        assert_eq!(w.tile_at(245, 63), tile::SEAM_OPEN);
        walk(&mut w, true, false, 40);
        assert!(w.pcx() / TS > 247.0, "in the hidden tile room");
        // The Stockroom shelves climb to its top
        for (c, r, right) in [(257.4, 74, true), (265.6, 71, true), (267.4, 68, false), (265.6, 65, true), (267.4, 62, false)] {
            put(&mut w, c, r);
            let go = RealmInput { right, left: !right, jump: true, ..Default::default() };
            for i in 0..90 {
                w.player.invuln = 600;
                let side = RealmInput { right: right && i < 24, left: !right && i < 24, ..Default::default() };
                w.step(if i < 14 { go } else { side }, 760.0, 360.0);
                if i > 10 && w.player.on_ground {
                    break;
                }
            }
            assert!((foot(&w) - (r - 3) as f32).abs() < 0.05, "up a shelf from row {r}: foot {}", foot(&w));
        }
    }
}
