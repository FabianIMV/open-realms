// ============================================================================
// R-30 FLIPPER HEIGHTS: a towering pinball cabinet at night. Neon playfields
// stacked up a tower, chrome rails, pop bumpers that flash and chime, drop
// targets, rollover lanes that light their letters and a great backglass at
// the very top, where the Jackpot Warden keeps score.
//  - X swings every LEFT flipper, Y every RIGHT one (hold to keep them up).
//    Stand on a flipper and swing it to be launched up and away: the closer
//    to its tip, the higher; flip right as you land for a PERFECT FLIP. A
//    flipper also launches the steel balls and critters on it.
//  - Pop bumpers pop you (and balls) away; slingshots kick you sideways.
//  - Rollover lanes: run or fly through them to light their letter. Light
//    every lane of a group and its gate opens for good.
//  - Drop targets: solid until a steel ball (or a stomp) knocks them down.
//    A whole bank down opens its gate for good.
//  - Plungers: stand on one and hold ▼ to pull it back, let go to fly.
//  - Steel balls are heavy: they roll down the flippers to the tip, bounce
//    off bumpers, knock down targets and bowl over critters. When one
//    drains, its hopper drops it again.
//    Flippers, balls, bumpers and plungers are never saved: they go back to
//    how they were when you travel, respawn or load. Gates and targets live
//    in the tiles, so what you opened stays open.
//  - The Jackpot Warden floats atop the Backglass Arena with three glowing
//    targets on its chest behind a sliding shield. Stomps don't hurt it:
//    only steel balls get through. Flip balls up from the flippers below and
//    dim all three targets for one hit (a JACKPOT). Three jackpots beat it.
//    It throws tilt sparks; in its fury its targets dance and the hoppers
//    give multiball.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// The ground row of the village and the Bumper Garden
pub const G: i32 = 96;
/// The floor of the Tilt Mechanism (underground)
pub const MECH: i32 = 107;
/// The floor of the Backglass Arena (and of the exit beside it)
pub const ARENA: i32 = 22;
/// The arena's columns and where the Warden floats (centre column, the row
/// under it)
pub const ARENA_L: i32 = 236;
pub const ARENA_R: i32 = 300;
pub const WARDEN_C: i32 = 268;
pub const WARDEN_FOOT: i32 = 18;
pub const WARDEN_W: f32 = 160.0;
pub const WARDEN_H: f32 = 96.0;
pub const WARDEN_HP: i32 = 3;
/// How far either arena flipper's pivot is from the Warden's middle
pub const ARENA_FLIP_D: f32 = 161.0;
/// The hidden bonus lane room (column, row, width, height)
pub const BONUS: (i32, i32, i32, i32) = (30, 104, 8, 3);

/// Flipper angles (radians, positive is tip down), how fast it swings up and
/// falls back, and how long a tap keeps it up
pub const REST: f32 = 0.42;
pub const UP: f32 = -0.42;
pub const RISE: f32 = 0.21;
pub const FALL: f32 = 0.09;
pub const TAP_UP: i32 = 7;
/// A flipper's length
pub const FLIP_LEN: f32 = 4.0 * TS;
/// How high a flipper throws you: at its pivot, the extra at its tip, the
/// bonus of a perfect flip and how soon after landing it counts as perfect
pub const FLIP_V0: f32 = 13.0;
pub const FLIP_V1: f32 = 4.5;
pub const PERFECT: f32 = 1.25;
pub const PERFECT_WINDOW: i64 = 12;
/// A launch that rises this many tenths of a row is a sky shot
pub const SKY_SHOT: i32 = 120;

/// Steel balls: radius, gravity, launch speed (at the pivot, extra at the
/// tip) and how long a drained ball takes to drop out of its hopper again
pub const BALL_R: f32 = 10.0;
pub const BALL_G: f32 = 0.45;
pub const BALL_V0: f32 = 11.0;
pub const BALL_V1: f32 = 11.0;
pub const BALL_RESPAWN: i32 = 40;
/// Bumpers and slingshots
pub const BUMP: f32 = 9.5;
pub const SLING_VX: f32 = 9.5;
pub const SLING_VY: f32 = 6.5;
/// Plungers: frames to full pull, and the launch from none to full
pub const PLUNGE_MAX: i32 = 60;
pub const PLUNGE_V0: f32 = 12.0;
pub const PLUNGE_V1: f32 = 18.0;
/// The bonus lane's prize
pub const BONUS_ORBS: i32 = 25;

/// The Warden's chest targets (offsets from its centre), their half size,
/// the shield's half width and the frames before the targets light again
pub const TARGET_DX: [f32; 3] = [-50.0, 0.0, 50.0];
pub const TARGET_HW: f32 = 13.0;
pub const TARGET_HH: f32 = 11.0;
pub const SHIELD_HW: f32 = 22.0;
pub const RELIGHT: i32 = 90;
const SPARK_EVERY: [i32; 2] = [150, 90];

/// Which way a flipper's tip points (+1 right)
pub fn tip_dir(f: &Flipper) -> f32 {
    -(f.side as f32)
}

/// Where the top of a flipper is under `x` (its y), and how far along it
/// that is (0 at the pivot, 1 at the tip)
pub fn surface(f: &Flipper, x: f32) -> Option<(f32, f32)> {
    let reach = f.len * f.angle.cos();
    let d = (x - f.x) * tip_dir(f);
    if d < -4.0 || d > reach + 4.0 {
        return None;
    }
    let dd = d.clamp(0.0, reach);
    Some((f.y + dd * f.angle.tan(), dd / reach))
}

impl RealmWorld {
    pub(super) fn flipper_reset(&mut self) {
        if self.realm != RealmId::Flipper {
            return;
        }
        for f in self.flippers.iter_mut() {
            f.angle = REST;
            f.up_timer = 0;
            f.rising = false;
        }
        for b in self.steel_balls.iter_mut() {
            b.x = b.home_x;
            b.y = b.home_y;
            b.vx = 0.0;
            b.vy = 0.0;
            b.idle = 0;
            b.respawn = if b.fury_only { 1 } else { 0 };
        }
        for b in self.bumpers.iter_mut() {
            b.flash = 0;
        }
        for s in self.slings.iter_mut() {
            s.flash = 0;
        }
        for p in self.plungers.iter_mut() {
            p.charge = 0;
        }
        for l in self.lanes.iter_mut() {
            l.lit = false;
        }
        self.flip_held = [false; 2];
        self.riding_flipper = None;
        self.flip_launch_y = 0.0;
        self.flip_rise = 0;
        self.flip_prev_vy = 0.0;
        self.mirror_fling = 0;
    }

    // ------------------------------------------------------------------
    // X and Y: the flippers
    // ------------------------------------------------------------------

    /// X (left) and Y (right): a press swings every flipper of that side
    pub(super) fn flipper_tool(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput, fire_pressed: bool, spin_pressed: bool) {
        self.flip_held = [input.fire, input.spin];
        for (k, pressed) in [(0usize, fire_pressed), (1, spin_pressed)] {
            if !pressed {
                continue;
            }
            self.swing(events, if k == 0 { -1 } else { 1 });
        }
    }

    /// Swings every flipper of one side (-1 left, 1 right) at once
    pub fn swing(&mut self, events: &mut Vec<RealmEvent>, side: i8) {
        self.flips += 1;
        for f in self.flippers.iter_mut() {
            if f.side == side {
                f.up_timer = TAP_UP;
            }
        }
        events.push(RealmEvent::Sfx("flipper_clack"));
    }

    /// pe_debug 25: swings the left (1), right (2) or both (3) flippers
    pub fn debug_swing(&mut self, which: u32) -> bool {
        if self.realm != RealmId::Flipper || !(1..=3).contains(&which) {
            return false;
        }
        let mut ev = Vec::new();
        if which & 1 != 0 {
            self.swing(&mut ev, -1);
        }
        if which & 2 != 0 {
            self.swing(&mut ev, 1);
        }
        true
    }

    /// You stand (and ride) on the flippers
    pub(super) fn flipper_land(&mut self, prev_bottom: f32, input: RealmInput) {
        let was = self.riding_flipper;
        self.riding_flipper = None;
        let p = &self.player;
        if p.vy < 0.0 || p.swimming || p.climbing || p.death_timer > 0 || input.down || p.hooked {
            return;
        }
        let (px, feet) = (self.pcx(), p.y + p.h);
        let mut best: Option<(usize, f32)> = None;
        for (i, f) in self.flippers.iter().enumerate() {
            let Some((s, _)) = surface(f, px) else {
                continue;
            };
            if prev_bottom > s + 12.0 || feet < s - 1.0 {
                continue;
            }
            if best.is_none_or(|(_, bs)| s < bs) {
                best = Some((i, s));
            }
        }
        let Some((i, top)) = best else {
            return;
        };
        let (x, w, h) = (self.player.x, self.player.w, self.player.h);
        if !self.box_free(x, top - h, w, h) {
            return;
        }
        let p = &mut self.player;
        p.y = top - h;
        p.vy = 0.0;
        p.on_ground = true;
        p.slamming = false;
        self.riding_flipper = Some(i);
        if was != Some(i) {
            self.flip_landed = self.frame as i64;
        }
    }

    /// Swings the flippers up or down and launches what is on a rising one
    fn flippers_step(&mut self, events: &mut Vec<RealmEvent>) {
        for f in self.flippers.iter_mut() {
            if f.up_timer > 0 {
                f.up_timer -= 1;
            }
            let held = self.flip_held[if f.side < 0 { 0 } else { 1 }];
            let target = if held || f.up_timer > 0 { UP } else { REST };
            let old = f.angle;
            if f.angle > target {
                f.angle = (f.angle - RISE).max(target);
            } else {
                f.angle = (f.angle + FALL).min(target);
            }
            f.rising = f.angle < old - 0.0001;
        }
        for i in 0..self.flippers.len() {
            if !self.flippers[i].rising {
                continue;
            }
            self.launch_player(events, i);
            self.launch_critters(events, i);
        }
    }

    fn launch_player(&mut self, events: &mut Vec<RealmEvent>, i: usize) {
        let f = self.flippers[i];
        let p = &self.player;
        if p.climbing || p.swimming || p.death_timer > 0 || p.hooked {
            return;
        }
        let (px, feet) = (self.pcx(), p.y + p.h);
        let Some((s, u)) = surface(&f, px) else {
            return;
        };
        let riding = self.riding_flipper == Some(i);
        // Before the swing the top was lower: anything standing on it, or
        // just above it, goes flying
        let near = feet >= s - 18.0 && feet <= s + 40.0 && p.vy > -3.0;
        if !riding && !near {
            return;
        }
        let perfect = riding && self.frame as i64 - self.flip_landed <= PERFECT_WINDOW;
        let mut v = FLIP_V0 + FLIP_V1 * u;
        if perfect {
            v *= PERFECT;
        }
        let (w, h, x) = (self.player.w, self.player.h, self.player.x);
        let ny = s - h - 1.0;
        if self.box_free(x, ny, w, h) {
            self.player.y = ny;
        }
        let p = &mut self.player;
        p.vy = -v;
        p.vx = tip_dir(&f) * (2.0 + 2.5 * u);
        p.on_ground = false;
        p.coyote = 0;
        p.jump_buffer = 0;
        p.jump_rising = false;
        p.slamming = false;
        self.riding_flipper = None;
        self.flip_landed = -1000;
        self.flip_launch_y = s;
        self.flip_rise = 0;
        let (x, y) = (self.pcx(), s);
        self.fx(fxk::RING, x, y, if perfect { fxc::GOLD } else { fxc::CYAN }, 10);
        events.extend([RealmEvent::Sfx("flipper_launch"), RealmEvent::Haptic("light")]);
        if perfect {
            self.text(x, y - 36.0, "PERFECT FLIP!", fxc::GOLD);
            events.push(RealmEvent::Sfx("perfect_flip"));
        }
    }

    fn launch_critters(&mut self, events: &mut Vec<RealmEvent>, i: usize) {
        let f = self.flippers[i];
        for idx in 0..self.enemies.len() {
            let e = &self.enemies[idx];
            if !e.alive || e.kind.is_flyer() {
                continue;
            }
            let Some((s, u)) = surface(&f, e.x + e.w * 0.5) else {
                continue;
            };
            let foot = e.y + e.h;
            if foot < s - 14.0 || foot > s + 30.0 {
                continue;
            }
            let e = &mut self.enemies[idx];
            e.y = s - e.h - 1.0;
            e.vy = -(8.0 + 4.0 * u);
            e.on_ground = false;
            let (x, y) = (e.x + e.w * 0.5, e.y);
            self.fx(fxk::DUST, x, y, fxc::CYAN, 5);
            self.damage_enemy(events, idx, 1, tip_dir(&f));
        }
    }

    // ------------------------------------------------------------------
    // Bumpers, slingshots, lanes, gates, targets and plungers (you)
    // ------------------------------------------------------------------

    fn bumpers_player(&mut self, events: &mut Vec<RealmEvent>) {
        let (px, py) = (self.pcx(), self.pcy());
        let (hw, hh) = (self.player.w * 0.5, self.player.h * 0.5);
        for i in 0..self.bumpers.len() {
            let b = self.bumpers[i];
            if b.flash > 6 {
                continue;
            }
            // Nearest point of your body to the bumper
            let qx = b.x.clamp(px - hw, px + hw);
            let qy = b.y.clamp(py - hh, py + hh);
            let (dx, dy) = (qx - b.x, qy - b.y);
            if dx * dx + dy * dy > b.r * b.r {
                continue;
            }
            let (mut nx, mut ny) = (px - b.x, py - b.y);
            let d = nx.hypot(ny).max(0.01);
            nx /= d;
            ny /= d;
            let p = &mut self.player;
            p.vx = nx * BUMP;
            p.vy = if ny < 0.3 { (ny * BUMP).min(-6.5) } else { ny * 7.0 };
            p.on_ground = false;
            p.jump_rising = false;
            p.slamming = false;
            p.coyote = 0;
            self.mirror_fling = 24;
            self.bumpers[i].flash = 12;
            self.bumper_pops += 1;
            self.fx(fxk::RING, b.x, b.y, fxc::MAGENTA, 10);
            self.text(b.x, b.y - b.r - 12.0, "+100", fxc::YELLOW);
            self.score += 100;
            events.extend([RealmEvent::Sfx("bumper_pop"), RealmEvent::Haptic("light")]);
        }
    }

    fn slings_player(&mut self, events: &mut Vec<RealmEvent>) {
        let p = &self.player;
        let (x0, y0, x1, y1) = (p.x, p.y, p.x + p.w, p.y + p.h);
        for i in 0..self.slings.len() {
            let s = self.slings[i];
            if s.flash > 0 || x1 <= s.x || x0 >= s.x + s.w || y1 <= s.y || y0 >= s.y + s.h {
                continue;
            }
            let p = &mut self.player;
            p.vx = s.side as f32 * SLING_VX;
            p.vy = -SLING_VY;
            p.on_ground = false;
            p.jump_rising = false;
            p.coyote = 0;
            self.mirror_fling = 30;
            self.slings[i].flash = 16;
            self.fx(fxk::DUST, s.x + s.w * 0.5, s.y + s.h * 0.5, fxc::CYAN, 8);
            events.extend([RealmEvent::Sfx("slingshot"), RealmEvent::Haptic("light")]);
        }
    }

    /// Lights the lane at `i` (by you or a ball)
    fn light_lane(&mut self, events: &mut Vec<RealmEvent>, i: usize) {
        if self.lanes[i].lit {
            return;
        }
        self.lanes[i].lit = true;
        let l = self.lanes[i];
        self.fx(fxk::SPARKLE, l.x, l.y - 20.0, fxc::YELLOW, 8);
        events.push(RealmEvent::Sfx("rollover"));
        if l.group == 255 {
            if !self.bonus_lane_found {
                self.bonus_lane_found = true;
                self.orbs += BONUS_ORBS;
                self.text(l.x, l.y - 60.0, "BONUS LANE!", fxc::GOLD);
                self.fx(fxk::BURST, l.x, l.y - 30.0, fxc::GOLD, 16);
                events.extend([RealmEvent::Sfx("jackpot"), RealmEvent::Haptic("success")]);
            }
            return;
        }
        let letter = (l.letter as char).to_string();
        self.text(l.x, l.y - 56.0, &letter, fxc::YELLOW);
        let g = l.group as usize;
        let lit = self.lanes.iter().filter(|o| o.group == l.group && o.lit).count();
        let all = self.lanes.iter().filter(|o| o.group == l.group).count();
        if lit == all && !self.gate_open(g) {
            self.open_flip_gate(events, g, "LANES LIT! GATE OPEN!");
        }
    }

    fn lanes_step(&mut self, events: &mut Vec<RealmEvent>) {
        // Lanes of a gate already open stay lit (after a load or a trip)
        for i in 0..self.lanes.len() {
            let g = self.lanes[i].group;
            if g != 255 && !self.lanes[i].lit && self.gate_open(g as usize) {
                self.lanes[i].lit = true;
            }
        }
        let (px, py) = (self.pcx(), self.pcy());
        let balls: Vec<(f32, f32)> = self.steel_balls.iter().filter(|b| b.respawn == 0).map(|b| (b.x, b.y)).collect();
        for i in 0..self.lanes.len() {
            let l = self.lanes[i];
            if l.lit {
                continue;
            }
            let inside = |x: f32, y: f32| (x - l.x).abs() < 36.0 && y < l.y && y > l.y - 4.0 * TS;
            if inside(px, py) || balls.iter().any(|&(x, y)| inside(x, y)) {
                self.light_lane(events, i);
            }
        }
    }

    pub fn gate_open(&self, g: usize) -> bool {
        self.flip_gates.get(g).is_some_and(|cells| cells.iter().all(|&(c, r)| self.tile_at(c, r) != tile::FLIP_GATE))
    }

    fn open_flip_gate(&mut self, events: &mut Vec<RealmEvent>, g: usize, msg: &str) {
        let Some(cells) = self.flip_gates.get(g).cloned() else {
            return;
        };
        for &(c, r) in &cells {
            if self.tile_at(c, r) == tile::FLIP_GATE {
                self.set_tile(c, r, tile::AIR);
                self.fx(fxk::SPARKLE, c as f32 * TS + 16.0, r as f32 * TS + 16.0, fxc::CYAN, 4);
            }
        }
        if let Some(&(c, r)) = cells.first() {
            self.text(c as f32 * TS + 16.0, r as f32 * TS - 20.0, msg, fxc::CYAN);
        }
        self.shake = self.shake.max(4.0);
        events.extend([RealmEvent::Sfx("gate_open"), RealmEvent::Haptic("success")]);
    }

    /// Banks of drop targets: all of them down (and how many banks)
    pub fn banks_down(&self) -> (i32, i32) {
        let down = self
            .target_banks
            .iter()
            .filter(|b| b.cells.iter().all(|&(c, r)| self.tile_at(c, r) == tile::DROP_DOWN))
            .count();
        (down as i32, self.target_banks.len() as i32)
    }

    /// Knocks a drop target down
    pub(super) fn knock_target(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        if self.tile_at(c, r) != tile::DROP_TARGET {
            return;
        }
        self.set_tile(c, r, tile::DROP_DOWN);
        self.targets_dropped += 1;
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS + 16.0);
        self.fx(fxk::DEBRIS, x, y, fxc::ORANGE, 6);
        self.text(x, y - 20.0, "+500", fxc::ORANGE);
        self.score += 500;
        events.push(RealmEvent::Sfx("target_drop"));
        let Some(bi) = self.target_banks.iter().position(|b| b.cells.contains(&(c, r))) else {
            return;
        };
        let bank = self.target_banks[bi].clone();
        if !bank.cells.iter().all(|&(cc, rr)| self.tile_at(cc, rr) == tile::DROP_DOWN) {
            return;
        }
        self.fx(fxk::BURST, x, y, fxc::GOLD, 14);
        events.push(RealmEvent::Sfx("bank_down"));
        if bank.gate >= 0 && !self.gate_open(bank.gate as usize) {
            self.open_flip_gate(events, bank.gate as usize, "BANK DOWN! GATE OPEN!");
        } else {
            self.text(x, y - 44.0, "BANK DOWN!", fxc::GOLD);
        }
    }

    /// A stomp (or a dash) knocks a drop target down
    fn targets_player(&mut self, events: &mut Vec<RealmEvent>) {
        let p = &self.player;
        if p.on_ground && self.flip_prev_vy > 3.0 {
            let fr = ((p.y + p.h + 2.0) / TS).floor() as i32;
            let (c0, c1) = (((p.x + 3.0) / TS).floor() as i32, ((p.x + p.w - 3.0) / TS).floor() as i32);
            for c in c0..=c1 {
                if self.tile_at(c, fr) == tile::DROP_TARGET {
                    self.knock_target(events, c, fr);
                    let p = &mut self.player;
                    p.vy = -7.5;
                    p.on_ground = false;
                }
            }
        }
        let p = &self.player;
        if p.dash_timer > 0 {
            let c = ((p.x + if p.facing > 0.0 { p.w + 3.0 } else { -3.0 }) / TS).floor() as i32;
            let (r0, r1) = (((p.y + 3.0) / TS).floor() as i32, ((p.y + p.h - 3.0) / TS).floor() as i32);
            for r in r0..=r1 {
                if self.tile_at(c, r) == tile::DROP_TARGET {
                    self.knock_target(events, c, r);
                }
            }
        }
    }

    fn plungers_step(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        let (px, feet) = (self.pcx(), self.player.y + self.player.h);
        let grounded = self.player.on_ground;
        for i in 0..self.plungers.len() {
            let pl = self.plungers[i];
            let on = grounded && (px - pl.x).abs() < 20.0 && (feet - pl.y).abs() < 3.0;
            if !on {
                self.plungers[i].charge = 0;
                continue;
            }
            if input.down {
                let c = (pl.charge + 1).min(PLUNGE_MAX);
                if c % 15 == 1 && c < PLUNGE_MAX {
                    events.push(RealmEvent::Sfx("plunger_pull"));
                }
                self.plungers[i].charge = c;
                continue;
            }
            if pl.charge == 0 {
                continue;
            }
            let k = pl.charge as f32 / PLUNGE_MAX as f32;
            self.plungers[i].charge = 0;
            let p = &mut self.player;
            p.vy = -(PLUNGE_V0 + PLUNGE_V1 * k);
            p.vx = 0.0;
            p.on_ground = false;
            p.coyote = 0;
            p.jump_rising = false;
            self.fx(fxk::RING, pl.x, pl.y, fxc::YELLOW, 12);
            self.shake = self.shake.max(3.0);
            events.extend([RealmEvent::Sfx("plunger"), RealmEvent::Haptic("medium")]);
        }
    }

    /// Follows how high a flipper launch takes you
    fn track_rise(&mut self, events: &mut Vec<RealmEvent>) {
        if self.flip_launch_y <= 0.0 {
            return;
        }
        let feet = self.player.y + self.player.h;
        let rise = ((self.flip_launch_y - feet) / TS * 10.0) as i32;
        self.flip_rise = self.flip_rise.max(rise);
        if self.player.vy >= 0.0 || self.player.on_ground || self.player.swimming || self.player.climbing {
            let r = self.flip_rise;
            if r >= SKY_SHOT && self.flip_best_rise < SKY_SHOT {
                let (x, y) = (self.pcx(), self.player.y);
                self.text(x, y - 30.0, "SKY SHOT!", fxc::GOLD);
                events.push(RealmEvent::Sfx("jackpot"));
            }
            self.flip_best_rise = self.flip_best_rise.max(r);
            self.flip_launch_y = 0.0;
        }
    }

    // ------------------------------------------------------------------
    // Steel balls
    // ------------------------------------------------------------------

    fn drain_ball(&mut self, i: usize) {
        let b = &mut self.steel_balls[i];
        b.respawn = BALL_RESPAWN;
        b.idle = 0;
        b.vx = 0.0;
        b.vy = 0.0;
    }

    fn balls_step(&mut self, events: &mut Vec<RealmEvent>) {
        let fury_balls = self.fury && self.warden_fight;
        for i in 0..self.steel_balls.len() {
            let mut b = self.steel_balls[i];
            if b.fury_only && !fury_balls {
                b.respawn = 1;
                self.steel_balls[i] = b;
                continue;
            }
            if b.respawn > 0 {
                b.respawn -= 1;
                if b.respawn == 0 {
                    b.x = b.home_x;
                    b.y = b.home_y;
                    b.vx = 0.0;
                    b.vy = 0.0;
                    b.idle = 0;
                }
                self.steel_balls[i] = b;
                continue;
            }
            let prev_bottom = b.y + BALL_R;
            b.vy = (b.vy + BALL_G).min(13.0);
            let mut knocks: Vec<(i32, i32)> = Vec::new();
            // Across
            let nx = b.x + b.vx;
            if b.vx.abs() > 0.001 {
                let c = ((nx + b.vx.signum() * BALL_R) / TS).floor() as i32;
                let r = (b.y / TS).floor() as i32;
                let t = self.tile_at(c, r);
                if t == tile::DROP_TARGET {
                    knocks.push((c, r));
                    b.vx *= 0.75;
                    b.x = nx;
                } else if is_solid(t) {
                    b.vx = -b.vx * 0.6;
                } else {
                    b.x = nx;
                }
            }
            // Up and down
            let ny = b.y + b.vy;
            let c = (b.x / TS).floor() as i32;
            if b.vy > 0.0 {
                let r = ((ny + BALL_R) / TS).floor() as i32;
                let t = self.tile_at(c, r);
                if t == tile::DROP_TARGET {
                    knocks.push((c, r));
                    b.y = ny;
                } else if is_solid(t) {
                    b.y = r as f32 * TS - BALL_R;
                    b.vy = if b.vy > 3.0 { -b.vy * 0.3 } else { 0.0 };
                    b.vx *= 0.94;
                } else {
                    b.y = ny;
                }
            } else {
                let r = ((ny - BALL_R) / TS).floor() as i32;
                let t = self.tile_at(c, r);
                if t == tile::DROP_TARGET {
                    knocks.push((c, r));
                    b.vy *= 0.8;
                    b.y = ny;
                } else if is_solid(t) {
                    b.y = (r + 1) as f32 * TS + BALL_R;
                    b.vy = -b.vy * 0.4;
                } else {
                    b.y = ny;
                }
            }
            // The flippers
            let mut on_flip = false;
            let mut launched = false;
            for f in &self.flippers {
                let Some((s, u)) = surface(f, b.x) else {
                    continue;
                };
                let slack = if f.rising { 44.0 } else { 14.0 };
                if b.y + BALL_R < s || prev_bottom > s + slack {
                    continue;
                }
                on_flip = true;
                b.y = s - BALL_R;
                let dir = tip_dir(f);
                if f.rising {
                    let v = BALL_V0 + BALL_V1 * u;
                    b.vx = dir * (1.5 + 4.5 * u);
                    b.vy = -v;
                    launched = true;
                } else {
                    b.vy = 0.0;
                    b.vx = (b.vx + dir * BALL_G * f.angle.sin()) * 0.995;
                    // A rubber stop at the tip holds it there, ready to shoot
                    let stop = f.len * f.angle.cos() - BALL_R * 0.5;
                    if (b.x - f.x) * dir >= stop && b.vx * dir > 0.0 {
                        b.x = f.x + dir * stop;
                        b.vx = 0.0;
                    }
                }
                break;
            }
            if launched {
                events.push(RealmEvent::Sfx("ball_launch"));
            }
            // Bumpers
            for k in 0..self.bumpers.len() {
                let bu = self.bumpers[k];
                let (dx, dy) = (b.x - bu.x, b.y - bu.y);
                let d = dx.hypot(dy);
                if d >= BALL_R + bu.r || d < 0.01 {
                    continue;
                }
                let (nx, ny) = (dx / d, dy / d);
                b.x = bu.x + nx * (BALL_R + bu.r + 1.0);
                b.y = bu.y + ny * (BALL_R + bu.r + 1.0);
                let v = b.vx.hypot(b.vy).max(7.5);
                b.vx = nx * v;
                b.vy = ny * v;
                self.bumpers[k].flash = 12;
                self.bumper_pops += 1;
                self.fx(fxk::RING, bu.x, bu.y, fxc::MAGENTA, 6);
                events.push(RealmEvent::Sfx("bumper_pop"));
            }
            // Slingshots
            for k in 0..self.slings.len() {
                let s = self.slings[k];
                if b.x + BALL_R <= s.x || b.x - BALL_R >= s.x + s.w || b.y + BALL_R <= s.y || b.y - BALL_R >= s.y + s.h {
                    continue;
                }
                b.vx = s.side as f32 * 7.5;
                b.vy = -5.5;
                self.slings[k].flash = 12;
                events.push(RealmEvent::Sfx("slingshot"));
            }
            // Critters in the way get bowled over
            let speed = b.vx.hypot(b.vy);
            if speed > 3.0 {
                for idx in 0..self.enemies.len() {
                    let e = &self.enemies[idx];
                    if !e.alive || e.hurt_timer > 0 {
                        continue;
                    }
                    if b.x + BALL_R <= e.x || b.x - BALL_R >= e.x + e.w || b.y + BALL_R <= e.y || b.y - BALL_R >= e.y + e.h {
                        continue;
                    }
                    let dir = if b.vx >= 0.0 { 1.0 } else { -1.0 };
                    b.vx = -b.vx * 0.5;
                    b.vy = -3.0;
                    self.damage_enemy(events, idx, 1, dir);
                    events.push(RealmEvent::Sfx("ball_hit"));
                    break;
                }
            }
            // You can nudge a ball with your body
            if !on_flip {
                let p = &self.player;
                let touch = b.x + BALL_R > p.x && b.x - BALL_R < p.x + p.w && b.y + BALL_R > p.y && b.y - BALL_R < p.y + p.h;
                if touch && b.vx.hypot(b.vy) < 4.0 {
                    let away = if b.x >= p.x + p.w * 0.5 { 1.0 } else { -1.0 };
                    b.vx = away * 5.0;
                    b.vy = -2.5;
                    events.push(RealmEvent::Sfx("ball_roll"));
                }
            }
            // Resting off a flipper, too far from home or in the water: it
            // drains back to its hopper
            if !on_flip && b.vx.abs() + b.vy.abs() < 0.6 {
                b.idle += 1;
            } else {
                b.idle = 0;
            }
            let cc = (b.x / TS).floor() as i32;
            let rr = (b.y / TS).floor() as i32;
            let tt = self.tile_at(cc, rr);
            let far = (b.x - b.home_x).abs() > 24.0 * TS || (b.y - b.home_y).abs() > 24.0 * TS;
            self.steel_balls[i] = b;
            for (c, r) in knocks {
                self.knock_target(events, c, r);
            }
            if b.idle > 30 || far || is_water(tt) || is_hazard_sea(tt) || b.y > self.rows as f32 * TS {
                self.drain_ball(i);
            }
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Contact with a critter of Flipper Heights; true if it was handled here
    pub(super) fn flipper_contact(&mut self, events: &mut Vec<RealmEvent>, idx: usize) -> bool {
        if self.realm != RealmId::Flipper {
            return false;
        }
        let e = &self.enemies[idx];
        let p = &self.player;
        let stomp = p.vy > 0.0 && p.y + p.h - p.vy <= e.y + e.h * 0.55;
        let (ex, ey) = (e.x + e.w * 0.5, e.y);
        match e.kind {
            EnemyKind::PopBug => {
                if stomp || p.dash_timer > 0 || p.slamming {
                    return false;
                }
                // Its bumper shell knocks you back
                let away = if self.pcx() < ex { -1.0 } else { 1.0 };
                let p = &mut self.player;
                p.vx = away * 8.5;
                p.vy = -5.0;
                p.on_ground = false;
                p.coyote = 0;
                self.mirror_fling = 20;
                let e = &mut self.enemies[idx];
                e.state = 1;
                e.timer = 0;
                self.fx(fxk::RING, ex, ey + 10.0, fxc::MAGENTA, 6);
                events.push(RealmEvent::Sfx("bumper_pop"));
                true
            }
            EnemyKind::ScoreSprite => {
                if stomp {
                    return false;
                }
                if e.state != 2 {
                    let took = self.orbs.min(3);
                    self.orbs -= took;
                    let e = &mut self.enemies[idx];
                    e.state = 2;
                    e.timer = 0;
                    if took > 0 {
                        self.text(ex, ey - 10.0, &format!("-{} ORBS!", took), fxc::ORANGE);
                    }
                    self.fx(fxk::SPARKLE, ex, ey + 8.0, fxc::YELLOW, 6);
                    events.push(RealmEvent::Sfx("sprite_steal"));
                }
                true
            }
            _ => false,
        }
    }

    /// Tilt gremlin: scurries about and now and then twitches the nearest
    /// flipper
    pub(super) fn gremlin_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize) {
        self.walker_step(idx, 1.3);
        let e = &mut self.enemies[idx];
        e.timer += 1;
        if e.state == 1 && e.timer > 24 {
            e.state = 0;
        }
        if e.timer < 170 || e.hurt_timer > 0 {
            return;
        }
        e.timer = 0;
        let (ex, ey) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
        let near = self
            .flippers
            .iter()
            .enumerate()
            .map(|(i, f)| (i, (f.x - ex).hypot(f.y - ey)))
            .filter(|&(_, d)| d < 7.0 * TS)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = near {
            self.flippers[i].up_timer = TAP_UP + 2;
            self.enemies[idx].state = 1;
            self.text(ex, ey - 26.0, "TWITCH!", fxc::ORANGE);
            events.push(RealmEvent::Sfx("tilt_buzz"));
        }
    }

    /// Pop bug: plods back and forth
    pub(super) fn pop_bug_step(&mut self, idx: usize) {
        self.walker_step(idx, 0.9);
        let e = &mut self.enemies[idx];
        e.timer += 1;
        if e.state == 1 && e.timer > 16 {
            e.state = 0;
        }
    }

    /// Rail roller: slow on the floor, fast on the rails
    pub(super) fn rail_roller_step(&mut self, idx: usize) {
        let e = &self.enemies[idx];
        let c = ((e.x + e.w * 0.5) / TS).floor() as i32;
        let r = ((e.y + e.h + 2.0) / TS).floor() as i32;
        let on_rail = self.tile_at(c, r) == tile::FLIP_RAIL;
        self.walker_step(idx, if on_rail { 3.4 } else { 1.5 });
        self.enemies[idx].state = on_rail as u8;
    }

    /// Score sprite: hovers, flashes numbers, swoops at you for your orbs
    pub(super) fn score_sprite_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let (hx, hy) = (self.enemies[idx].home_x, self.enemies[idx].home_y);
        let (px, py) = (self.pcx(), self.pcy());
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        e.vy = 0.0;
        e.timer += 1;
        if e.hurt_timer > 0 {
            return;
        }
        let flash = e.tick % 150 == 0 && e.state == 0;
        let (fx_x, fx_y) = (e.x + e.w * 0.5, e.y);
        match e.state {
            0 => {
                let t = e.tick as f32 * 0.05;
                let (tx, ty) = (hx + t.cos() * 60.0, hy + (t * 1.7).sin() * 16.0);
                e.x += ((tx - e.x) * 0.08).clamp(-2.2, 2.2);
                e.y += ((ty - e.y) * 0.08).clamp(-2.2, 2.2);
                if dx.abs() < 190.0 && dy > 10.0 && dy < 220.0 && e.timer > 100 {
                    e.state = 1;
                    e.timer = 0;
                }
            }
            1 => {
                let (cx, cy) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
                let d = (px - cx).hypot(py - cy).max(1.0);
                e.x += (px - cx) / d * 3.8;
                e.y += (py - cy) / d * 3.8;
                e.dir = if px > cx { 1.0 } else { -1.0 };
                if e.timer > 70 {
                    e.state = 2;
                    e.timer = 0;
                }
            }
            _ => {
                e.x += ((hx - e.x) * 0.06).clamp(-3.2, 3.2);
                e.y += ((hy - e.y) * 0.06).clamp(-3.2, 3.2);
                if (e.x - hx).abs() < 6.0 && (e.y - hy).abs() < 6.0 {
                    e.state = 0;
                    e.timer = 0;
                }
            }
        }
        if flash {
            self.text(fx_x, fx_y - 10.0, "+500", fxc::YELLOW);
        }
    }

    // ------------------------------------------------------------------
    // The Jackpot Warden
    // ------------------------------------------------------------------

    /// Where target `k` of the Warden is (its centre)
    pub fn warden_target(&self, k: usize) -> (f32, f32) {
        let Some(g) = self.guardian.as_ref() else {
            return (0.0, 0.0);
        };
        let mut dx = TARGET_DX[k];
        if self.fury && self.warden_fight {
            dx += (self.frame as f32 * 0.05 + k as f32 * 2.1).sin() * 16.0;
        }
        (g.x + g.w * 0.5 + dx, g.y + g.h - 16.0)
    }

    /// The centre of the Warden's sliding shield
    pub fn warden_shield(&self) -> f32 {
        let Some(g) = self.guardian.as_ref() else {
            return 0.0;
        };
        let speed = if self.fury { 0.045 } else { 0.03 };
        g.x + g.w * 0.5 + (self.frame as f32 * speed).sin() * 62.0
    }

    /// Touching the Warden
    pub(super) fn warden_contact(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        let p = &self.player;
        let stomp = (p.vy > 0.0 && p.y + p.h - p.vy <= g.y + g.h * 0.5) || p.slamming;
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        if stomp {
            let p = &mut self.player;
            p.vy = -11.0;
            p.jump_rising = false;
            p.slamming = false;
            p.y = gy - p.h;
            self.fx(fxk::SPARKLE, self.pcx(), gy, fxc::CYAN, 8);
            events.extend([RealmEvent::Sfx("shield_clang"), RealmEvent::Haptic("light")]);
            if self.hint_timer == 0 {
                self.show_hint("CLANG! Stomps can't hurt it • Flip steel balls at its three targets", 240);
            }
            return;
        }
        self.hurt_player(events, gx);
    }

    fn update_warden(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::JackpotWarden {
            return;
        }
        if !g0.active || g0.defeated {
            self.warden_fight = false;
            return;
        }
        if !self.warden_fight {
            self.warden_fight = true;
            self.warden_lit = [true; 3];
            self.warden_relight = 0;
            self.warden_spark = 120;
            for b in self.steel_balls.iter_mut() {
                if b.fury_only {
                    b.respawn = 1;
                }
            }
        }
        let fury = self.fury;
        // It hovers from side to side over the arena
        let sway = (self.frame as f32 * 0.012).sin() * if fury { 72.0 } else { 48.0 };
        if let Some(g) = self.guardian.as_mut() {
            g.x = g.home_x + sway;
            g.y = g.home_y + (self.frame as f32 * 0.04).sin() * 4.0;
        }
        let g = self.guardian.as_ref().unwrap().clone();
        let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h);
        // Tilt sparks
        self.warden_spark -= 1;
        if self.warden_spark <= 0 {
            self.warden_spark = SPARK_EVERY[fury as usize] - if g.phase == 2 { 20 } else { 0 };
            let (px, py) = (self.pcx(), self.pcy());
            let d = (px - gx).hypot(py - gy).max(1.0);
            let sp = if fury { 4.4 } else { 3.6 };
            let spread: &[f32] = if fury { &[-0.25, 0.25] } else { &[0.0] };
            for &a in spread {
                let (ux, uy) = ((px - gx) / d, (py - gy) / d);
                let (vx, vy) = (ux * a.cos() - uy * a.sin(), ux * a.sin() + uy * a.cos());
                self.spawn_enemy_shot(ProjectileKind::TiltSpark, gx, gy - 10.0, vx * sp, vy * sp, paint::NONE);
            }
            events.push(RealmEvent::Sfx("tilt_buzz"));
        }
        if self.warden_relight > 0 {
            self.warden_relight -= 1;
            if self.warden_relight == 0 {
                self.warden_lit = [true; 3];
                self.text(gx, g.y - 16.0, "TARGETS RELIT", fxc::CYAN);
                events.push(RealmEvent::Sfx("targets_relit"));
            }
            return;
        }
        // Steel balls against its targets, shield and body
        let shield = self.warden_shield();
        for i in 0..self.steel_balls.len() {
            let b = self.steel_balls[i];
            if b.respawn > 0 {
                continue;
            }
            let mut hit: Option<usize> = None;
            for k in 0..3 {
                let (tx, ty) = self.warden_target(k);
                // (a ball coming up from below at a target's x hits it, however
                // fast it comes)
                if (b.x - tx).abs() < TARGET_HW + BALL_R && b.y > ty - TARGET_HH - BALL_R && b.y < g.y + g.h + BALL_R {
                    hit = Some(k);
                    break;
                }
            }
            let body = b.x + BALL_R > g.x && b.x - BALL_R < g.x + g.w && b.y + BALL_R > g.y && b.y - BALL_R < g.y + g.h;
            if hit.is_none() && !body {
                continue;
            }
            // Bounces back down
            let bm = &mut self.steel_balls[i];
            bm.vy = bm.vy.abs() * 0.4 + 2.0;
            bm.y = bm.y.max(g.y + g.h + BALL_R - 4.0);
            let Some(k) = hit else {
                events.push(RealmEvent::Sfx("shield_clang"));
                continue;
            };
            let (tx, ty) = self.warden_target(k);
            if (shield - tx).abs() < SHIELD_HW + 4.0 {
                self.text(tx, ty + 30.0, "CLANG!", fxc::STONE);
                self.fx(fxk::SPARKLE, tx, ty + 14.0, fxc::WHITE, 5);
                events.push(RealmEvent::Sfx("shield_clang"));
                continue;
            }
            if !self.warden_lit[k] {
                continue;
            }
            self.warden_lit[k] = false;
            self.fx(fxk::BURST, tx, ty, fxc::YELLOW, 10);
            events.extend([RealmEvent::Sfx("target_hit"), RealmEvent::Haptic("light")]);
            if self.warden_lit.iter().any(|&l| l) {
                let left = self.warden_lit.iter().filter(|&&l| l).count();
                self.text(tx, ty + 30.0, &format!("{} TO GO!", left), fxc::YELLOW);
                continue;
            }
            // All three dark: JACKPOT
            self.jackpots += 1;
            self.warden_relight = RELIGHT;
            if let Some(gm) = self.guardian.as_mut() {
                gm.stun = 1;
                gm.hurt_timer = 0;
            }
            self.text(gx, g.y - 30.0, "JACKPOT!", fxc::GOLD);
            self.fx(fxk::SPARKLE, gx, g.y + 40.0, fxc::MAGENTA, 18);
            events.push(RealmEvent::Sfx("jackpot"));
            self.damage_guardian(events, 1, None);
            if let Some(gm) = self.guardian.as_mut() {
                gm.stun = 0;
            }
            if self.guardian.as_ref().is_some_and(|g| g.defeated) {
                self.warden_fight = false;
                for b in self.steel_balls.iter_mut() {
                    if b.fury_only {
                        b.respawn = 1;
                    }
                }
            }
            return;
        }
    }

    // ------------------------------------------------------------------

    pub(super) fn update_flipper(&mut self, events: &mut Vec<RealmEvent>, input: RealmInput) {
        if self.realm != RealmId::Flipper {
            return;
        }
        if self.player.on_ground {
            self.mirror_fling = 0;
        } else if self.mirror_fling > 0 {
            self.mirror_fling -= 1;
        }
        for b in self.bumpers.iter_mut() {
            b.flash = (b.flash - 1).max(0);
        }
        for s in self.slings.iter_mut() {
            s.flash = (s.flash - 1).max(0);
        }
        self.flippers_step(events);
        self.bumpers_player(events);
        self.slings_player(events);
        self.targets_player(events);
        self.plungers_step(events, input);
        self.balls_step(events);
        self.lanes_step(events);
        self.track_rise(events);
        self.update_warden(events);
        self.flip_prev_vy = self.player.vy;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;
    use crate::gen::tc;

    pub const FLIPPER_LEVEL: usize = 29;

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
        w.player.facing = 1.0;
        w.player.invuln = 600;
        w.camera_x = w.player.x - 380.0;
        w.camera_y = w.player.y - 180.0;
        idle(w, 3);
    }

    fn heights() -> RealmWorld {
        let mut w = build_realm_world(FLIPPER_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    const X: RealmInput = RealmInput { left: false, right: false, up: false, down: false, jump: false, run: false, fire: true, spin: false, build: false, assist: false, smash: false, rebuild: false };

    fn press_side(w: &mut RealmWorld, side: i8, steer: f32) {
        let mut inp = RealmInput { left: steer < 0.0, right: steer > 0.0, ..Default::default() };
        if side < 0 {
            inp.fire = true;
        } else {
            inp.spin = true;
        }
        hold(w, inp, 1);
    }

    /// Rides the zigzag: on a flipper, swing it; in the air, steer toward
    /// the next flipper up (or past the top). Returns the lowest row your
    /// feet reached
    fn climb(w: &mut RealmWorld, frames: usize, verbose: bool) -> f32 {
        let mut best = 1e9_f32;
        let mut target: Option<usize> = None;
        let mut wait = 0;
        for f in 0..frames {
            let feet = w.player.y + w.player.h;
            best = best.min(feet / TS);
            if let Some(i) = w.riding_flipper {
                wait += 1;
                if wait >= 2 {
                    let fl = w.flippers[i];
                    // The next flipper up the shaft (the other wall)
                    target = (0..w.flippers.len())
                        .filter(|&j| w.flippers[j].side != fl.side && w.flippers[j].y < fl.y - 10.0 && (w.flippers[j].x - fl.x).abs() < 20.0 * TS)
                        .min_by(|&a, &b| (fl.y - w.flippers[a].y).total_cmp(&(fl.y - w.flippers[b].y)));
                    if verbose {
                        eprintln!("{f}: on {i} at {:.2},{:.2} -> {:?}", w.pcx() / TS, feet / TS, target);
                    }
                    press_side(w, fl.side, 0.0);
                    wait = 0;
                    continue;
                }
                idle(w, 1);
                continue;
            }
            wait = 0;
            if verbose && f % 3 == 0 {
                eprintln!("  {f}: {:.2},{:.2} v {:.1},{:.1}", w.pcx() / TS, feet / TS, w.player.vx, w.player.vy);
            }
            let tx = match target {
                Some(j) => {
                    let fl = w.flippers[j];
                    fl.x + tip_dir(&fl) * fl.len * 0.75
                }
                None => 140.0 * TS,
            };
            let steer = (tx - w.pcx()).signum();
            let steer = if (tx - w.pcx()).abs() < 6.0 { 0.0 } else { steer };
            hold(w, RealmInput { left: steer < 0.0, right: steer > 0.0, ..Default::default() }, 1);
        }
        best
    }


    const RAMP_C_T: i32 = 143;
    const RAMP_TOP_T: i32 = 52;

    const Y: RealmInput = RealmInput { left: false, right: false, up: false, down: false, jump: false, run: false, fire: false, spin: true, build: false, assist: false, smash: false, rebuild: false };
    const RIGHT: RealmInput = RealmInput { left: false, right: true, up: false, down: false, jump: false, run: false, fire: false, spin: false, build: false, assist: false, smash: false, rebuild: false };
    const LEFT: RealmInput = RealmInput { left: true, right: false, up: false, down: false, jump: false, run: false, fire: false, spin: false, build: false, assist: false, smash: false, rebuild: false };

    fn feet(w: &RealmWorld) -> f32 {
        (w.player.y + w.player.h) / TS
    }

    fn count(w: &RealmWorld, t: u8) -> usize {
        w.tiles.iter().filter(|&&x| x == t).count()
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena).unwrap()
    }

    /// Stands you on flipper `i`, `u` of the way from its pivot to its tip
    fn on_flipper(w: &mut RealmWorld, i: usize, u: f32) {
        let f = w.flippers[i];
        let x = f.x + tip_dir(&f) * f.len * f.angle.cos() * u;
        let (s, _) = surface(&f, x).unwrap();
        w.player.x = x - w.player.w * 0.5;
        w.player.y = s - w.player.h - 4.0;
        w.player.vx = 0.0;
        w.player.vy = 1.0;
        w.player.on_ground = false;
        idle(w, 2);
        assert_eq!(w.riding_flipper, Some(i), "riding flipper {}", i);
    }

    /// The flipper nearest column `c`, row `r`
    fn flipper_at(w: &RealmWorld, c: f32, r: f32) -> usize {
        (0..w.flippers.len())
            .min_by(|&a, &b| {
                let d = |i: usize| (w.flippers[i].x / TS - c).hypot(w.flippers[i].y / TS - r);
                d(a).total_cmp(&d(b))
            })
            .unwrap()
    }

    /// The lowest row your feet reach in `n` frames, steering `steer`
    fn apex(w: &mut RealmWorld, steer: RealmInput, n: usize) -> f32 {
        let mut top = feet(w);
        for _ in 0..n {
            hold(w, steer, 1);
            top = top.min(feet(w));
        }
        top
    }

    #[test]
    fn flipper_heights_builds_with_its_pieces() {
        let w = heights();
        assert_eq!(w.realm, RealmId::Flipper);
        assert_eq!(w.realm.as_str(), "flipper");
        for t in [tile::FLIP_FLOOR, tile::FLIP_WALL, tile::FLIP_RAIL, tile::DROP_TARGET, tile::FLIP_GATE] {
            assert!(count(&w, t) >= 9, "tile {}", t);
        }
        assert!(is_solid(tile::DROP_TARGET) && is_solid(tile::FLIP_GATE));
        assert!(!is_solid(tile::FLIP_RAIL) && is_one_way(tile::FLIP_RAIL, false), "rails are jump-through");
        assert!(!is_solid(tile::DROP_DOWN));
        assert_eq!(w.flippers.len(), 13);
        assert_eq!(w.flippers.iter().filter(|f| f.side < 0).count(), 9);
        assert_eq!(w.steel_balls.len(), 5);
        assert_eq!(w.steel_balls.iter().filter(|b| b.fury_only).count(), 2);
        assert!(w.bumpers.len() >= 7);
        assert_eq!(w.slings.len(), 2);
        assert_eq!(w.plungers.len(), 2);
        assert_eq!(w.lanes.len(), 7);
        assert_eq!(w.flip_gates.len(), 4);
        assert_eq!(w.target_banks.len(), 3);
        assert_eq!(w.banks_down(), (0, 3));
        for k in [EnemyKind::TiltGremlin, EnemyKind::PopBug, EnemyKind::RailRoller, EnemyKind::ScoreSprite] {
            assert!(w.enemies.iter().any(|e| e.kind == k && !e.arena), "{:?}", k);
        }
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::JackpotWarden);
        assert_eq!(g.max_hp, WARDEN_HP);
        assert_eq!(w.fishing_spots.len(), 2);
        assert_eq!(w.shrines.len(), 7);
        assert_eq!(crate::sim::music_for(&w), "flipper");
        assert_eq!(crate::sim::home::house_name(FLIPPER_LEVEL, 0), "ARCADE ATTIC");
        // The rematch gong is not under a flipper
        assert!(w.gong_x > 0.0);
        assert!(w.flippers.iter().all(|f| {
            let tip = f.x - f.side as f32 * f.len;
            w.gong_x < f.x.min(tip) - TS || w.gong_x > f.x.max(tip) + TS
        }));
    }

    #[test]
    fn x_swings_the_left_flippers_and_y_the_right_ones() {
        let mut w = heights();
        no_enemies(&mut w);
        put(&mut w, 10.0, G);
        let flips = w.flips;
        hold(&mut w, X, 1);
        assert_eq!(w.flips, flips + 1);
        assert_eq!(w.flip_held, [true, false]);
        for f in &w.flippers {
            if f.side < 0 {
                assert!(f.angle < REST, "a left flipper swings up");
            } else {
                assert_eq!(f.angle, REST, "a right flipper stays down");
            }
        }
        // Held, it stays up
        hold(&mut w, X, 10);
        assert!(w.flippers.iter().filter(|f| f.side < 0).all(|f| f.angle == UP));
        assert_eq!(w.flips, flips + 1, "holding is one flip");
        idle(&mut w, 30);
        assert!(w.flippers.iter().all(|f| f.angle == REST), "back down");
        hold(&mut w, Y, 1);
        idle(&mut w, 1);
        assert!(w.flippers.iter().filter(|f| f.side > 0).all(|f| f.angle < REST));
        assert!(w.flippers.iter().filter(|f| f.side < 0).all(|f| f.angle == REST));
        assert_eq!(w.flips, flips + 2);
        // A tap keeps it up a moment
        idle(&mut w, 3);
        assert!(w.flippers.iter().filter(|f| f.side > 0).all(|f| f.angle == UP));
    }

    #[test]
    fn a_flipper_throws_you_higher_from_its_tip_and_higher_still_with_a_perfect_flip() {
        let mut w = heights();
        no_enemies(&mut w);
        let i = flipper_at(&w, 52.0, G as f32);
        on_flipper(&mut w, i, 0.1);
        idle(&mut w, 20);
        hold(&mut w, X, 1);
        let low = G as f32 - apex(&mut w, RealmInput::default(), 60);
        idle(&mut w, 60);
        on_flipper(&mut w, i, 0.95);
        idle(&mut w, 20);
        hold(&mut w, X, 1);
        let tip = G as f32 - apex(&mut w, RealmInput::default(), 60);
        assert!(tip > low + 1.5, "pivot {} tip {}", low, tip);
        assert!(w.flip_best_rise < SKY_SHOT, "no sky shot yet: {}", w.flip_best_rise);
        idle(&mut w, 60);
        // Flip right as you land: a perfect flip
        on_flipper(&mut w, i, 0.95);
        hold(&mut w, X, 1);
        let perfect = G as f32 - apex(&mut w, RealmInput::default(), 60);
        assert!(perfect > tip + 3.0, "tip {} perfect {}", tip, perfect);
        assert!(perfect >= 12.0, "a sky shot: {}", perfect);
        idle(&mut w, 60);
        assert!(w.flip_best_rise >= SKY_SHOT, "best rise {}", w.flip_best_rise);
        // And the practice flipper reaches the ledge by the Coin Slot
        on_flipper(&mut w, i, 0.95);
        idle(&mut w, 20);
        hold(&mut w, X, 1);
        hold(&mut w, RIGHT, 70);
        idle(&mut w, 20);
        assert!((feet(&w) - (G - 6) as f32).abs() < 0.05 && w.pcx() > 57.0 * TS, "on the ledge: {} {}", feet(&w), w.pcx() / TS);
    }

    #[test]
    fn the_flippers_zigzag_up_the_shaft_to_the_rail_ramps() {
        let mut w = heights();
        no_enemies(&mut w);
        put(&mut w, 125.0, G);
        let top = climb(&mut w, 900, false);
        assert!(top < 50.0, "highest {}", top);
        assert!((feet(&w) - 52.0).abs() < 0.05 && w.pcx() > 128.0 * TS, "on the ramp ledge: {} {}", feet(&w), w.pcx() / TS);
        // A rail roller races on the rails, and plods on the floor
        let speed = |c: f32, r: i32| {
            let mut w = heights();
            let k = w.enemies.iter().position(|e| e.kind == EnemyKind::RailRoller && !e.arena && (e.home_x / TS - c).abs() < 3.0 && (e.home_y / TS - r as f32).abs() < 3.0).unwrap();
            no_enemies(&mut w);
            w.enemies[k].alive = true;
            w.enemies[k].respawn_timer = 0;
            put(&mut w, c - 6.0, r);
            let mut top = 0.0_f32;
            for _ in 0..30 {
                let a = w.enemies[k].x;
                idle(&mut w, 1);
                top = top.max((w.enemies[k].x - a).abs());
            }
            (top, w.enemies[k].state)
        };
        let k = 3;
        let (rail, st) = speed((RAMP_C_T + (k - 1) * 7 + 2) as f32, RAMP_TOP_T - 2 * k);
        let (floor, _) = speed(180.0, G);
        assert!(rail > 3.0 && floor < 2.0 && floor > 0.5, "rail {} floor {}", rail, floor);
        assert_eq!(st, 1);
    }

    #[test]
    fn a_ball_waits_at_the_tip_and_one_flip_knocks_the_gallery_bank_down() {
        let mut w = heights();
        no_enemies(&mut w);
        put(&mut w, 188.0, crate::gen::flipper::GALLERY);
        idle(&mut w, 90);
        let bi = w.steel_balls.iter().position(|b| (b.home_x / TS - 193.0).abs() < 1.5).unwrap();
        let fi = flipper_at(&w, 192.0, 40.0);
        let f = w.flippers[fi];
        let b = w.steel_balls[bi];
        assert!(b.vx.abs() < 0.01 && ((b.x - f.x) - f.len * f.angle.cos()).abs() < 12.0, "at the tip: {}", (b.x - f.x) / TS);
        assert_eq!(w.tile_at(214, 37), tile::FLIP_GATE);
        hold(&mut w, X, 1);
        idle(&mut w, 60);
        assert_eq!(w.banks_down(), (1, 3), "one shot, three targets");
        assert!(w.targets_dropped >= 3);
        assert!(w.gate_open(2));
        assert_eq!(w.tile_at(214, 37), tile::AIR, "the gate to the spire opened");
        // The drained ball comes back to its hopper
        idle(&mut w, 200);
        let b = w.steel_balls[bi];
        assert_eq!(b.respawn, 0);
        assert!((b.x - b.home_x).abs() < 4.0 * TS);
    }

    #[test]
    fn a_stomp_knocks_down_drop_targets_and_a_full_bank_opens_its_gate() {
        let mut w = heights();
        no_enemies(&mut w);
        assert_eq!(w.tile_at(94, MECH - 2), tile::FLIP_GATE);
        // Walking into a target: it is solid
        put(&mut w, 84.0, MECH);
        hold(&mut w, RIGHT, 40);
        assert!(w.pcx() < 86.0 * TS, "blocked: {}", w.pcx() / TS);
        assert_eq!(w.tile_at(86, MECH - 1), tile::DROP_TARGET);
        for c in [86, 88, 90] {
            w.player.x = tc(c) - w.player.w * 0.5;
            w.player.y = (MECH - 4) as f32 * TS;
            w.player.vx = 0.0;
            w.player.vy = 6.0;
            w.player.on_ground = false;
            idle(&mut w, 30);
            assert_eq!(w.tile_at(c, MECH - 1), tile::DROP_DOWN, "stomped {}", c);
        }
        assert!(w.gate_open(1));
        assert_eq!(w.tile_at(94, MECH - 2), tile::AIR);
        assert_eq!(w.targets_dropped, 3);
        // A dash knocks one down too (the garden bank, which opens nothing)
        put(&mut w, 108.0, G);
        w.player.facing = 1.0;
        hold(&mut w, RealmInput { run: true, right: true, ..Default::default() }, 1);
        hold(&mut w, RIGHT, 20);
        assert_eq!(w.tile_at(110, G - 1), tile::DROP_DOWN, "dashed through it");
        // Targets live in the tiles: a save keeps them down
        let save = w.to_save_string();
        let mut w2 = build_realm_world(FLIPPER_LEVEL);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.tile_at(86, MECH - 1), tile::DROP_DOWN);
        assert!(w2.gate_open(1));
        assert_eq!(w2.banks_down(), (1, 3));
    }

    #[test]
    fn rollover_lanes_light_their_letters_and_open_the_tower_gate() {
        let mut w = heights();
        no_enemies(&mut w);
        assert!(!w.gate_open(0));
        // The garden flipper throws you up to the lane shelf
        let i = flipper_at(&w, 87.0, G as f32);
        on_flipper(&mut w, i, 0.95);
        hold(&mut w, X, 1);
        hold(&mut w, RIGHT, 50);
        idle(&mut w, 30);
        assert!((feet(&w) - (G - 7) as f32).abs() < 0.05, "on the shelf: {} {}", feet(&w), w.pcx() / TS);
        let lit = |w: &RealmWorld| w.lanes.iter().filter(|l| l.group == 0 && l.lit).count();
        let before = lit(&w);
        assert!(before < 3);
        // Hop over the posts between the lanes
        for _ in 0..5 {
            hold(&mut w, RealmInput { right: true, jump: true, ..Default::default() }, 14);
            hold(&mut w, RIGHT, 24);
        }
        assert_eq!(lit(&w), 3, "T, O and P lit");
        assert!(w.gate_open(0), "the tower gate opened");
        assert_eq!(w.tile_at(120, G - 1), tile::AIR);
        // After a load the lanes of an open gate show lit
        let save = w.to_save_string();
        let mut w2 = build_realm_world(FLIPPER_LEVEL);
        assert!(w2.apply_save(&save));
        idle(&mut w2, 2);
        assert_eq!(lit(&w2), 3);
    }

    #[test]
    fn bumpers_pop_you_away_and_slingshots_kick_you_sideways() {
        let mut w = heights();
        no_enemies(&mut w);
        let b = w.bumpers.iter().position(|b| (b.x / TS - 79.5).abs() < 0.6 && (b.y / TS - 89.5).abs() < 0.6).unwrap();
        let bu = w.bumpers[b];
        // Fall onto it from above
        w.player.x = bu.x - w.player.w * 0.5;
        w.player.y = bu.y - bu.r - w.player.h - 20.0;
        w.player.vy = 4.0;
        w.player.vx = 0.0;
        w.player.on_ground = false;
        let pops = w.bumper_pops;
        let mut up = 0.0_f32;
        for _ in 0..8 {
            idle(&mut w, 1);
            up = up.min(w.player.vy);
        }
        assert!(w.bumper_pops > pops, "popped");
        assert!(up < -6.0, "thrown up: {}", up);
        assert!(w.bumpers[b].flash > 0);
        // A slingshot
        let s = w.slings[0];
        put(&mut w, s.x / TS - 1.5, G);
        let mut vx = 0.0_f32;
        for _ in 0..30 {
            hold(&mut w, RIGHT, 1);
            vx = vx.max(w.player.vx);
            if w.slings[0].flash > 0 {
                break;
            }
        }
        assert!(w.slings[0].flash > 0, "kicked");
        assert!(w.player.vx >= SLING_VX - 0.5 && w.player.vy < -4.0, "kicked {} {}", w.player.vx, w.player.vy);
    }

    #[test]
    fn a_plunger_shoots_you_up_the_spire_to_the_win_lanes_and_the_arena() {
        let mut w = heights();
        no_enemies(&mut w);
        // The gallery gate is open (the bank is down)
        for (c, r) in w.target_banks[2].cells.clone() {
            let mut ev = Vec::new();
            w.knock_target(&mut ev, c, r);
        }
        put(&mut w, 220.0, crate::gen::flipper::GALLERY);
        hold(&mut w, RIGHT, 100);
        assert!(w.pcx() > 230.0 * TS, "under the crawl gap: {}", w.pcx() / TS);
        let pl = w.plungers.iter().position(|p| p.x > 200.0 * TS).unwrap();
        w.player.x = w.plungers[pl].x - w.player.w * 0.5;
        idle(&mut w, 3);
        // A short pull: a short hop
        hold(&mut w, RealmInput { down: true, ..Default::default() }, 10);
        assert_eq!(w.plungers[pl].charge, 10);
        let short = crate::gen::flipper::GALLERY as f32 - apex(&mut w, RealmInput::default(), 60);
        idle(&mut w, 40);
        hold(&mut w, RealmInput { down: true, ..Default::default() }, PLUNGE_MAX as usize + 10);
        assert_eq!(w.plungers[pl].charge, PLUNGE_MAX);
        idle(&mut w, 1);
        let mut top = feet(&w);
        for _ in 0..45 {
            idle(&mut w, 1);
            top = top.min(feet(&w));
        }
        assert!(crate::gen::flipper::GALLERY as f32 - top > short + 8.0, "short {} full {}", short, top);
        assert!(top < ARENA as f32 - 1.0, "up past the ledge: {}", top);
        hold(&mut w, LEFT, 40);
        idle(&mut w, 30);
        assert!((feet(&w) - crate::gen::flipper::LEDGE as f32).abs() < 0.05, "on the ledge: {} {}", feet(&w), w.pcx() / TS);
        assert!(!w.gate_open(3));
        for _ in 0..4 {
            hold(&mut w, RealmInput { left: true, jump: true, ..Default::default() }, 14);
            hold(&mut w, LEFT, 24);
        }
        assert!(w.gate_open(3), "W-I-N lit {:?} at {} {}", w.lanes.iter().filter(|l| l.group == 3).map(|l| l.lit).collect::<Vec<_>>(), w.pcx() / TS, feet(&w));
        // Back east, a running jump over the plunger lane into the arena
        put(&mut w, 229.0, crate::gen::flipper::LEDGE);
        hold(&mut w, RIGHT, 12);
        hold(&mut w, RealmInput { right: true, run: false, jump: true, ..Default::default() }, 14);
        hold(&mut w, RIGHT, 60);
        assert!(w.pcx() > ARENA_L as f32 * TS && (feet(&w) - ARENA as f32).abs() < 0.05, "in the arena: {} {}", w.pcx() / TS, feet(&w));
    }

    #[test]
    fn critters_twitch_flippers_pop_you_back_and_steal_your_orbs() {
        let mut w = heights();
        no_enemies(&mut w);
        // A tilt gremlin twitches the nearest flipper
        let gi = w.enemies.iter().position(|e| e.kind == EnemyKind::TiltGremlin && (e.x / TS - 82.0).abs() < 3.0).unwrap();
        w.enemies[gi].alive = true;
        w.enemies[gi].respawn_timer = 0;
        put(&mut w, 74.0, G);
        w.enemies[gi].timer = 168;
        let mut twitched = false;
        for _ in 0..4 {
            idle(&mut w, 1);
            twitched |= w.flippers.iter().any(|f| f.up_timer > 0);
        }
        assert!(twitched, "a flipper twitched");
        assert_eq!(w.enemies[gi].state, 1);
        // A pop bug's shell knocks you back
        let p = first(&w, EnemyKind::PopBug);
        w.enemies[p].alive = true;
        let mut ev = Vec::new();
        w.player.x = w.enemies[p].x - w.player.w - 2.0;
        w.player.y = w.enemies[p].y + w.enemies[p].h - w.player.h;
        w.player.vy = 0.0;
        assert!(w.flipper_contact(&mut ev, p));
        assert!(w.player.vx < -6.0 && w.player.vy < 0.0, "knocked back");
        assert!(ev.iter().any(|e| matches!(e, RealmEvent::Sfx("bumper_pop"))));
        // A score sprite steals up to three orbs once per swoop
        let s = first(&w, EnemyKind::ScoreSprite);
        w.enemies[s].alive = true;
        w.orbs = 5;
        w.player.vy = 0.0;
        w.player.y = w.enemies[s].y + 10.0;
        assert!(w.flipper_contact(&mut ev, s));
        assert_eq!(w.orbs, 2);
        assert!(w.flipper_contact(&mut ev, s));
        assert_eq!(w.orbs, 2, "once per swoop");
        // A stomp beats it the usual way
        w.enemies[s].state = 0;
        w.player.vy = 5.0;
        w.player.y = w.enemies[s].y - w.player.h + 2.0;
        assert!(!w.flipper_contact(&mut ev, s));
    }

    /// Where the Warden's target `k` will be `t` frames from now (and its
    /// shield)
    fn target_ahead(w: &mut RealmWorld, k: usize, t: u64) -> (f32, f32) {
        let amp = if w.fury { 72.0 } else { 48.0 };
        let sway = |f: u64| (f as f32 * 0.012).sin() * amp;
        let shift = sway(w.frame + t) - sway(w.frame);
        w.frame += t;
        let (x, _) = w.warden_target(k);
        let sh = w.warden_shield() + shift;
        w.frame -= t;
        (x + shift, sh)
    }

    /// Plays the arena like a player: when a ball waits at a flipper's tip
    /// and a lit target (clear of the shield) is about to pass over its shot
    /// line, flip. Returns the frames it took to beat the Warden
    fn beat_warden(w: &mut RealmWorld, frames: usize) -> Option<usize> {
        let c = tc(WARDEN_C);
        let rest_y = ARENA as f32 * TS - 12.4;
        for f in 0..frames {
            if w.guardian.as_ref().unwrap().defeated {
                return Some(f);
            }
            let mut fire: Option<i8> = None;
            for side in [-1i8, 1] {
                let tip = c + side as f32 * (ARENA_FLIP_D - FLIP_LEN * REST.cos() + BALL_R * 0.5);
                let ready = w.steel_balls.iter().any(|b| b.respawn == 0 && (b.x - tip).abs() < 2.0 && b.vx == 0.0 && b.y > rest_y - 30.0);
                if !ready || w.warden_relight > 0 {
                    continue;
                }
                let line = c + side as f32 * 26.0;
                for k in 0..3 {
                    if !w.warden_lit[k] {
                        continue;
                    }
                    let (tx, sh) = target_ahead(w, k, 5);
                    if (tx - line).abs() < 10.0 && (sh - tx).abs() > SHIELD_HW + 8.0 {
                        fire = Some(side);
                    }
                }
            }
            match fire {
                Some(side) => press_side(w, side, 0.0),
                None => idle(w, 1),
            }
        }
        None
    }

    fn warden_fight() -> RealmWorld {
        let mut w = heights();
        no_enemies(&mut w);
        put(&mut w, 290.0, ARENA);
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
        }
        idle(&mut w, 2);
        w
    }

    #[test]
    fn stomps_and_swords_only_clang_off_the_jackpot_warden() {
        let mut w = warden_fight();
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 3, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, WARDEN_HP, "only steel balls get through");
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 2.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(&mut w, 2);
        assert!(w.player.vy < -8.0, "bounced off: {}", w.player.vy);
        assert_eq!(w.guardian.as_ref().unwrap().hp, WARDEN_HP);
        // A ball against the shield clangs off too
        idle(&mut w, 60);
        let shield = w.warden_shield();
        let k = (0..3).min_by(|&a, &b| (w.warden_target(a).0 - shield).abs().total_cmp(&(w.warden_target(b).0 - shield).abs())).unwrap();
        let (tx, ty) = w.warden_target(k);
        if (tx - shield).abs() < SHIELD_HW {
            let bi = w.steel_balls.iter().position(|b| !b.fury_only && b.home_x > ARENA_L as f32 * TS).unwrap();
            w.steel_balls[bi].x = tx;
            w.steel_balls[bi].y = ty + 12.0;
            w.steel_balls[bi].vy = -10.0;
            w.steel_balls[bi].vx = 0.0;
            idle(&mut w, 1);
            assert!(w.warden_lit[k], "the shield took it");
        }
        // It throws tilt sparks
        let mut sparks = false;
        for _ in 0..200 {
            idle(&mut w, 1);
            sparks |= w.projectiles.iter().any(|p| p.kind == ProjectileKind::TiltSpark);
        }
        assert!(sparks);
    }

    #[test]
    fn three_jackpots_from_the_steel_balls_beat_the_jackpot_warden() {
        let mut w = warden_fight();
        assert!(w.warden_fight);
        assert!(w.steel_balls.iter().filter(|b| b.fury_only).all(|b| b.respawn > 0), "no multiball yet");
        // Dimming two targets is not enough: they light again
        let f = beat_warden(&mut w, 6000);
        assert!(f.is_some(), "beaten");
        assert_eq!(w.jackpots, 3);
        let g = w.guardian.as_ref().unwrap();
        assert!(g.defeated);
        assert!(w.portal_open);
        assert!(!w.warden_fight);
    }

    #[test]
    fn a_jackpot_relights_the_targets_after_a_while() {
        let mut w = warden_fight();
        for _ in 0..4000 {
            if w.jackpots > 0 {
                break;
            }
            let _ = beat_warden(&mut w, 1);
        }
        assert_eq!(w.jackpots, 1);
        assert_eq!(w.guardian.as_ref().unwrap().hp, WARDEN_HP - 1);
        assert_eq!(w.warden_lit, [false; 3]);
        assert!(w.warden_relight > 0);
        idle(&mut w, RELIGHT as usize + 2);
        assert_eq!(w.warden_lit, [true; 3]);
    }

    #[test]
    fn fury_rematch_brings_multiball_and_dancing_targets() {
        let mut w = warden_fight();
        assert!(beat_warden(&mut w, 6000).is_some());
        assert!(w.gong_x > 0.0, "the rematch gong has a spot");
        w.player.x = w.gong_x - w.player.w * 0.5;
        w.player.y = w.gong_y - w.player.h;
        w.player.vy = 0.0;
        for _ in 0..4 {
            w.player.invuln = 600;
            w.step(RealmInput { up: true, ..Default::default() }, 760.0, 360.0);
            w.step(RealmInput::default(), 760.0, 360.0);
        }
        assert!(w.fury, "fury rematch started");
        let g = w.guardian.as_ref().unwrap();
        assert!(g.active && !g.defeated && g.max_hp > WARDEN_HP);
        idle(&mut w, 30);
        assert!(w.warden_fight);
        assert!(w.steel_balls.iter().filter(|b| b.fury_only).all(|b| b.respawn == 0), "multiball");
        // The targets dance
        let a = w.warden_target(1).0 - w.guardian.as_ref().unwrap().x;
        idle(&mut w, 20);
        let b = w.warden_target(1).0 - w.guardian.as_ref().unwrap().x;
        assert!((a - b).abs() > 1.0, "dancing: {} {}", a, b);
        let mut sparks = 0;
        for _ in 0..200 {
            idle(&mut w, 1);
            sparks = sparks.max(w.projectiles.iter().filter(|p| p.kind == ProjectileKind::TiltSpark).count());
        }
        assert!(sparks >= 2, "a spread of sparks");
        // Still beaten the same way
        assert!(beat_warden(&mut w, 12000).is_some(), "beaten again");
        assert!(!w.fury);
        assert!(w.steel_balls.iter().filter(|b| b.fury_only).all(|b| b.respawn > 0), "multiball over");
    }

    #[test]
    fn flippers_and_balls_reset_on_travel_and_respawn() {
        let mut w = heights();
        no_enemies(&mut w);
        put(&mut w, 10.0, G);
        hold(&mut w, X, 3);
        w.steel_balls[0].x += 200.0;
        w.lanes[0].lit = true;
        w.plungers[0].charge = 30;
        assert!(w.teleport_to_shrine(0));
        assert!(w.flippers.iter().all(|f| f.angle == REST && f.up_timer == 0));
        assert_eq!(w.steel_balls[0].x, w.steel_balls[0].home_x);
        assert!(!w.lanes[0].lit, "a lane of a shut gate goes dark");
        assert_eq!(w.plungers[0].charge, 0);
        hold(&mut w, X, 3);
        w.player.hp = 1;
        w.player.invuln = 0;
        let mut ev = Vec::new();
        let x = w.player.x + 50.0;
        w.hurt_player(&mut ev, x);
        idle(&mut w, 400);
        assert!(w.flippers.iter().all(|f| f.angle == REST));
        assert_eq!(w.flip_held, [false, false]);
    }

    #[test]
    fn old_saves_without_flipper_keys_load() {
        let mut w = heights();
        w.flips = 300;
        w.jackpots = 2;
        w.flip_best_rise = 131;
        w.bonus_lane_found = true;
        let save = w.to_save_string();
        let stripped: String = save.split('\n').filter(|l| !l.starts_with("flipper=")).collect::<Vec<_>>().join("\n");
        assert_ne!(stripped, save);
        let mut w2 = build_realm_world(FLIPPER_LEVEL);
        assert!(w2.apply_save(&stripped));
        assert_eq!(w2.flips, 0);
        assert!(!w2.bonus_lane_found);
        let mut w3 = build_realm_world(FLIPPER_LEVEL);
        assert!(w3.apply_save(&save));
        assert_eq!(w3.flips, 300);
        assert_eq!(w3.jackpots, 2);
        assert_eq!(w3.flip_best_rise, 131);
        assert!(w3.bonus_lane_found);
        let json = w3.to_step_json(&[], 760.0, 360.0);
        for k in ["\"flips\":300", "\"jackpots\":2", "\"flipBestRise\":131", "\"bonusLaneFound\":true", "\"flippers\":[", "\"steelBalls\":[", "\"lanes\":[", "\"warden\":["] {
            assert!(json.contains(k), "{}", k);
        }
    }

    #[test]
    fn the_hidden_bonus_lane_is_behind_the_cracked_wall() {
        let mut w = heights();
        no_enemies(&mut w);
        let (c0, r0, bw, bh) = BONUS;
        assert_eq!(w.tile_at(c0 + bw, r0 + 1), tile::CRACKED);
        let orbs = w.orbs;
        put(&mut w, (c0 + 3) as f32, r0 + bh);
        hold(&mut w, RIGHT, 40);
        assert!(w.bonus_lane_found);
        assert!(w.orbs >= orbs + BONUS_ORBS);
        let orbs = w.orbs;
        assert!(w.npcs.iter().any(|n| (c0..c0 + bw).contains(&((n.x / TS).floor() as i32))), "the high scorer's shop");
        hold(&mut w, LEFT, 60);
        hold(&mut w, RIGHT, 40);
        assert_eq!(w.orbs, orbs, "only once");
    }

    #[test]
    fn pe_debug_swings_the_flippers() {
        let mut w = heights();
        assert!(w.debug_swing(1));
        assert!(w.flippers.iter().filter(|f| f.side < 0).all(|f| f.up_timer == TAP_UP));
        assert!(w.flippers.iter().filter(|f| f.side > 0).all(|f| f.up_timer == 0));
        assert!(w.debug_swing(3));
        assert!(w.flippers.iter().all(|f| f.up_timer == TAP_UP));
        assert!(!w.debug_swing(0));
        assert!(!w.debug_swing(4));
        let h = crate::pe_create(FLIPPER_LEVEL as u32);
        assert_eq!(crate::pe_debug(h, 25, 2), 1);
        assert_eq!(crate::pe_debug(h, 25, 7), 0);
        crate::pe_destroy(h);
        let h = crate::pe_create(0);
        assert_eq!(crate::pe_debug(h, 25, 1), 0, "only in Flipper Heights");
        crate::pe_destroy(h);
    }
}

