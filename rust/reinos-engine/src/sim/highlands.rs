// ============================================================================
// R-31 WINDMILL HIGHLANDS: green hills, windmills and a sky full of wind.
//  - The wind is the same everywhere: it blows west, it blows east or the air
//    is calm. Y turns it: if it blows, Y calms it; if it's calm, Y makes it
//    blow the way you face. It takes a moment before you can turn it again.
//  - X opens (or folds) the pinwheel glider. Open, you fall slowly and the
//    wind carries you; over an updraft vent its warm air lifts you up.
//  - Windmills drive the sail-bridges: the sails of the west wind come down
//    while the wind blows west (and fold up again when it stops), the sails
//    of the east wind while it blows east.
//  - Critters: tumbleweeds roll with the wind, kestrels hover into it and
//    dive, and woolly rams charge... unless a headwind stops them.
//  - The Tempest Kite only flies while the wind blows. Calm the wind and it
//    flutters down to the grass, where it can be stomped; when it takes off
//    again it whips the wind back up. In its fury it swoops faster and sheds
//    feathers.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Frames between two turns of the wind
pub const WIND_COOL: i32 = 24;
/// Gliding: the slowest fall, how fast you steer and how hard the wind
/// carries you
pub const GLIDE_FALL: f32 = 1.5;
pub const GLIDE_STEER: f32 = 1.6;
pub const WIND_GLIDE: f32 = 2.6;
/// Updraft vents: how many rows up their warm air reaches and how fast it
/// lifts you. You float about 10 rows above the grate.
pub const VENT_REACH: f32 = 11.0;
pub const VENT_RISE: f32 = 4.0;
/// Frames per cell while a sail-bridge comes down or folds up
pub const SAIL_STEP: u64 = 2;
/// Enemy state of a ram stopped by a headwind (dizzy and harmless)
pub const DIZZY: u8 = 3;
pub const DIZZY_TIME: i32 = 90;
/// Kite Hill: arena columns and its floor; the Kite's size
pub const ARENA_L: i32 = 244;
pub const ARENA_R: i32 = 290;
pub const ARENA_FLOOR: i32 = 66;
pub const KITE_W: f32 = 80.0;
pub const KITE_H: f32 = 56.0;
/// Rows between the grass and the Kite's tail while it hovers
pub const KITE_HOVER: f32 = 6.0;
/// Frames on the grass, frames hovering before a swoop and frames winding up
/// (phase 1, phase 2)
pub const KITE_STUN: [i32; 2] = [240, 180];
pub const KITE_WAIT: [i32; 2] = [150, 100];
pub const KITE_WINDUP: [i32; 2] = [30, 20];
/// Downward speed at the start of a swoop
pub const SWOOP_V: f32 = 10.0;

fn wind_name(w: i32) -> &'static str {
    match w {
        -1 => "WIND: WEST ←",
        1 => "WIND: EAST →",
        _ => "CALM",
    }
}

fn sail_side(t: u8) -> i32 {
    match t {
        tile::SAIL_WEST | tile::SAIL_WEST_UP => -1,
        tile::SAIL_EAST | tile::SAIL_EAST_UP => 1,
        _ => 0,
    }
}

fn sail_tile(side: i32, down: bool) -> u8 {
    match (side < 0, down) {
        (true, true) => tile::SAIL_WEST,
        (true, false) => tile::SAIL_WEST_UP,
        (false, true) => tile::SAIL_EAST,
        (false, false) => tile::SAIL_EAST_UP,
    }
}

impl RealmWorld {
    // ------------------------------------------------------------------
    // Y: the wind
    // ------------------------------------------------------------------

    pub(super) fn wind_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.wind_cool > 0 {
            return;
        }
        let to = if self.wind != 0 {
            0
        } else if self.player.facing < 0.0 {
            -1
        } else {
            1
        };
        self.set_wind(events, to);
        let (x, y) = (self.pcx(), self.player.y - 12.0);
        self.text(x, y, wind_name(to), fxc::SKY);
        let hint = match to {
            -1 => "The wind blows WEST ← • sails of the west wind come down • Y calms it",
            1 => "The wind blows EAST → • sails of the east wind come down • Y calms it",
            _ => "The air is calm • sails fold up • Y makes the wind blow the way you face",
        };
        self.show_hint(hint, 200);
    }

    /// Turns the wind (from the Y button, the Kite or a debug command)
    pub fn set_wind(&mut self, events: &mut Vec<RealmEvent>, to: i32) {
        let to = to.clamp(-1, 1);
        if to == self.wind {
            return;
        }
        self.wind = to;
        self.wind_cool = WIND_COOL;
        self.wind_turns += 1;
        let (x, y) = (self.pcx(), self.pcy());
        self.fx(fxk::DUST, x - to as f32 * 30.0, y, fxc::WHITE, 8);
        events.push(RealmEvent::Sfx(if to == 0 { "wind_calm" } else { "wind_turn" }));
    }

    // ------------------------------------------------------------------
    // X: the pinwheel glider
    // ------------------------------------------------------------------

    pub(super) fn glider_tool(&mut self, events: &mut Vec<RealmEvent>) {
        self.glider = !self.glider;
        let (x, y) = (self.pcx(), self.player.y - 12.0);
        if self.glider {
            self.glider_opens += 1;
            self.text(x, y, "GLIDER!", fxc::YELLOW);
            events.push(RealmEvent::Sfx("glider_open"));
            if self.glider_opens <= 2 {
                self.show_hint("Glider open: you fall slowly and the wind carries you • warm air over a vent lifts you • X folds it", 260);
            }
        } else {
            self.player.gliding = false;
            events.push(RealmEvent::Sfx("glider_close"));
        }
    }

    /// How strongly an updraft lifts you right now (0 to 1), if you're above
    /// a vent and within reach of its warm air
    pub fn updraft_lift(&self) -> Option<f32> {
        let p = &self.player;
        let foot = p.y + p.h;
        let c0 = ((p.x + 3.0) / TS).floor() as i32;
        let c1 = ((p.x + p.w - 3.0) / TS).floor() as i32;
        let r0 = (foot / TS).floor() as i32;
        let mut best: Option<f32> = None;
        for c in c0..=c1 {
            let mut r = r0.max(0);
            while r <= r0 + VENT_REACH as i32 + 1 {
                let t = self.tile_at(c, r);
                if is_solid(t) {
                    if t == tile::UPDRAFT {
                        let dist = (r as f32 * TS - foot) / TS;
                        if dist < VENT_REACH {
                            let s = ((VENT_REACH - dist) / 2.5).clamp(0.0, 1.0);
                            best = Some(best.map_or(s, |b: f32| b.max(s)));
                        }
                    }
                    break;
                }
                r += 1;
            }
        }
        best
    }

    /// Gravity with the glider open. Returns false when the usual gravity
    /// applies (glider folded, or rising from a jump).
    pub(super) fn highlands_float(&mut self) -> bool {
        if self.realm != RealmId::Highlands || !self.glider {
            return false;
        }
        let lift = self.updraft_lift();
        let p = &mut self.player;
        if let Some(s) = lift {
            // Warm air: you rise toward a height where it holds you up
            let target = GLIDE_FALL - (VENT_RISE + GLIDE_FALL) * s;
            p.vy += (target - p.vy).clamp(-0.5, 0.5);
            p.gliding = true;
            return true;
        }
        if p.on_ground || p.vy < 0.0 {
            return false;
        }
        p.gliding = true;
        if p.vy > GLIDE_FALL {
            p.vy = (p.vy - 0.6).max(GLIDE_FALL);
        } else {
            p.vy = (p.vy + 0.12).min(GLIDE_FALL);
        }
        true
    }

    /// Sideways speed you aim for while gliding: you steer a little and the
    /// wind does the rest (an updraft shelters you from most of it)
    pub(super) fn glide_target_vx(&self, dir_x: f32) -> Option<f32> {
        if self.realm != RealmId::Highlands || !self.glider || self.player.on_ground || !self.player.gliding {
            return None;
        }
        let shelter = if self.on_updraft { 0.3 } else { 1.0 };
        Some(dir_x * GLIDE_STEER + self.wind as f32 * WIND_GLIDE * shelter)
    }

    // ------------------------------------------------------------------
    // Sail-bridges
    // ------------------------------------------------------------------

    /// Finds the sail-bridges in the tiles: runs of sails of one wind on a row
    pub fn rescan_sails(&mut self) {
        self.sail_spans.clear();
        for r in 0..self.rows as i32 {
            let mut c = 0;
            while c < self.cols as i32 {
                let side = sail_side(self.tile_at(c, r));
                if side == 0 {
                    c += 1;
                    continue;
                }
                let c0 = c;
                while c + 1 < self.cols as i32 && sail_side(self.tile_at(c + 1, r)) == side {
                    c += 1;
                }
                self.sail_spans.push([c0, c, r, side]);
                c += 1;
            }
        }
    }

    /// Puts every sail-bridge where the wind wants it, at once
    pub fn set_sails_now(&mut self) {
        if self.sail_spans.is_empty() {
            self.rescan_sails();
        }
        for k in 0..self.sail_spans.len() {
            let [c0, c1, r, side] = self.sail_spans[k];
            let down = self.wind == side;
            for c in c0..=c1 {
                self.set_tile(c, r, sail_tile(side, down));
            }
        }
    }

    /// The windmills turn: each bridge lays one more sail down (from its
    /// windmill out) or folds the farthest one up
    fn animate_sails(&mut self, events: &mut Vec<RealmEvent>) {
        if self.sail_creak > 0 {
            self.sail_creak -= 1;
        }
        if self.frame % SAIL_STEP != 0 {
            return;
        }
        let mut moved = false;
        let mut finished = false;
        for k in 0..self.sail_spans.len() {
            let [c0, c1, r, side] = self.sail_spans[k];
            let down = self.wind == side;
            // From the windmill out: east sails hinge on their west end
            let order: Vec<i32> = if side > 0 { (c0..=c1).collect() } else { (c0..=c1).rev().collect() };
            let next = if down {
                order.iter().copied().find(|&c| self.tile_at(c, r) == sail_tile(side, false))
            } else {
                order.iter().rev().copied().find(|&c| self.tile_at(c, r) == sail_tile(side, true))
            };
            if let Some(c) = next {
                self.set_tile(c, r, sail_tile(side, down));
                moved = true;
                if down && c == *order.last().unwrap() {
                    finished = true;
                    self.fx(fxk::DUST, c as f32 * TS + TS * 0.5, r as f32 * TS, fxc::CREAM, 4);
                }
            }
        }
        if moved {
            if self.sail_creak == 0 {
                events.push(RealmEvent::Sfx("sail_creak"));
            }
            self.sail_creak = 12;
        }
        if finished {
            events.push(RealmEvent::Sfx("bridge_down"));
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Tumbleweed: the wind rolls it along (and off ledges), hopping; in calm
    /// air it wobbles toward you. In a Combat Challenge it ignores the wind.
    pub(super) fn tumbleweed_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let wind = if self.enemies[idx].arena { 0 } else { self.wind };
        if wind != 0 {
            {
                let e = &mut self.enemies[idx];
                e.dir = wind as f32;
                if e.on_ground && e.hurt_timer == 0 && e.tick % 36 == 0 {
                    e.vy = -3.2;
                    e.on_ground = false;
                }
            }
            self.slide_step(idx, wind as f32 * 3.0);
            return;
        }
        {
            let e = &mut self.enemies[idx];
            if dx.abs() < 220.0 && dy.abs() < 80.0 && dx.abs() > 4.0 && e.hurt_timer == 0 {
                e.dir = dx.signum();
            }
            if e.on_ground && e.hurt_timer == 0 && e.tick % 70 == 0 {
                e.vy = -2.4;
                e.on_ground = false;
            }
        }
        self.walker_step(idx, 0.55);
    }

    /// Kestrel: hovers into the wind near its home (drifting downwind) and
    /// dives at you when you pass below
    pub(super) fn kestrel_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let wind = self.wind as f32;
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        e.vy = 0.0;
        let mut dive = false;
        match e.state {
            1 => {
                // Diving
                e.timer += 1;
                e.x += e.vx;
                e.y += 4.8;
                if e.timer > 38 || e.hurt_timer > 0 {
                    e.state = 2;
                    e.timer = 0;
                }
            }
            2 => {
                // Back up to where it hovers
                let (ddx, ddy) = (e.home_x - e.x, e.home_y - e.y);
                let d = ddx.hypot(ddy).max(1.0);
                e.x += ddx / d * 2.6;
                e.y += ddy / d * 2.6;
                if d < 6.0 {
                    e.state = 0;
                    e.timer = -90;
                }
            }
            _ => {
                if e.timer < 0 {
                    e.timer += 1;
                }
                let t = e.tick as f32;
                let tx = e.home_x + wind * 56.0 + (t * 0.03).sin() * 24.0;
                let ty = e.home_y + (t * 0.09).sin() * 6.0;
                e.x += ((tx - e.x) * 0.06).clamp(-2.2, 2.2);
                e.y += ((ty - e.y) * 0.08).clamp(-1.6, 1.6);
                if e.timer >= 0 && e.hurt_timer == 0 && dx.abs() < 150.0 && dy > 40.0 && dy < 280.0 {
                    e.state = 1;
                    e.timer = 0;
                    e.vx = (dx / 36.0).clamp(-3.8, 3.8);
                    dive = true;
                }
            }
        }
        // It faces into the wind while it hovers
        let face = match e.state {
            0 if wind != 0.0 => -wind,
            0 => dx,
            1 => e.vx,
            _ => e.home_x - e.x,
        };
        if face.abs() > 0.3 {
            e.dir = face.signum();
        }
        if dive {
            events.push(RealmEvent::Sfx("kestrel_dive"));
        }
    }

    /// Woolly ram: grazes along, lowers its head when you're close and
    /// charges. A headwind stops a charge dead (dizzy for a while); a
    /// tailwind makes it faster.
    pub(super) fn woolly_ram_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let wind = if self.enemies[idx].arena { 0 } else { self.wind };
        let mut stopped = false;
        let mut charge = false;
        let speed = {
            let e = &mut self.enemies[idx];
            match e.state {
                1 => {
                    // Head down, pawing the grass
                    e.timer -= 1;
                    if e.timer <= 0 {
                        e.state = 2;
                        e.timer = 70;
                        charge = true;
                    }
                    0.0
                }
                2 => {
                    // Charging
                    e.timer -= 1;
                    if wind != 0 && wind as f32 == -e.dir {
                        e.state = DIZZY;
                        e.timer = DIZZY_TIME;
                        e.vx = 0.0;
                        stopped = true;
                        0.0
                    } else {
                        if e.timer <= 0 {
                            e.state = 0;
                            e.timer = -90;
                        }
                        if wind as f32 == e.dir {
                            4.6
                        } else {
                            3.4
                        }
                    }
                }
                DIZZY => {
                    e.timer -= 1;
                    if e.timer <= 0 {
                        e.state = 0;
                        e.timer = -60;
                    }
                    0.0
                }
                _ => {
                    if e.timer < 0 {
                        e.timer += 1;
                    }
                    if e.timer >= 0 && e.hurt_timer == 0 && e.on_ground && dx.abs() < 200.0 && dy.abs() < 40.0 {
                        e.dir = dx.signum();
                        e.state = 1;
                        e.timer = 28;
                    }
                    0.6
                }
            }
        };
        self.walker_step(idx, speed);
        if charge {
            events.push(RealmEvent::Sfx("ram_charge"));
        }
        if stopped {
            self.ram_stops += 1;
            let e = &self.enemies[idx];
            let (x, y) = (e.x + e.w * 0.5, e.y - 6.0);
            self.text(x, y, "HEADWIND!", fxc::SKY);
            self.fx(fxk::DUST, x, y + 20.0, fxc::WHITE, 8);
            events.push(RealmEvent::Sfx("ram_dizzy"));
            if self.ram_stops == 1 {
                self.show_hint("A headwind stopped the ram! While it's dizzy it can't hurt you", 220);
            }
        }
    }

    /// A dizzy ram is harmless
    pub(super) fn highlands_contact(&self, idx: usize) -> bool {
        let e = &self.enemies[idx];
        e.kind == EnemyKind::WoollyRam && e.state == DIZZY
    }

    // ------------------------------------------------------------------
    // The Tempest Kite
    // ------------------------------------------------------------------

    fn kite_bounds(&self, w: f32) -> (f32, f32) {
        (ARENA_L as f32 * TS + 2.0, (ARENA_R + 1) as f32 * TS - w - 2.0)
    }

    /// The Kite only flies while the wind blows. Calm the wind and it
    /// flutters down to the grass (stomp it there); it takes off again,
    /// whipping the wind back up.
    fn update_kite(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::TempestKite || !g0.active || g0.defeated {
            return;
        }
        let mut g = g0.clone();
        let ph = if g.phase == 2 { 1 } else { 0 };
        let px = self.pcx();
        let (lo, hi) = self.kite_bounds(g.w);
        let floor = ARENA_FLOOR as f32 * TS;
        let hover_y = floor - KITE_HOVER * TS - g.h;
        let mut sfx: Vec<&'static str> = Vec::new();
        let mut whip = 0;
        let mut landed = false;
        let mut feathers = false;
        let grounded = g.y + g.h >= floor - 1.0;
        // No wind: it can't stay up
        if self.wind == 0 && matches!(g.state, 0 | 1 | 2 | 4) {
            if grounded {
                // Resting on the grass (just woken, or the rematch): it
                // whips the wind up and takes off
                whip = if px < g.x + g.w * 0.5 { 1 } else { -1 };
                g.state = 4;
                g.state_timer = 0;
            } else {
                g.state = 5;
                g.state_timer = 0;
                g.vx = 0.0;
                g.vy = g.vy.max(0.0);
                sfx.push("kite_fall");
            }
        }
        match g.state {
            0 => {
                // Hovering on the wind, drifting downwind
                g.stun = 0;
                let t = self.frame as f32;
                let tx = (px - g.w * 0.5 + self.wind as f32 * 70.0 + (t * 0.03).sin() * 50.0).clamp(lo, hi);
                let ty = hover_y + (t * 0.06).sin() * 10.0;
                g.x += ((tx - g.x) * 0.04).clamp(-2.4, 2.4);
                g.y += ((ty - g.y) * 0.08).clamp(-2.4, 2.4);
                self.kite_dir = if px < g.x + g.w * 0.5 { -1.0 } else { 1.0 };
                if g.state_timer >= KITE_WAIT[ph] {
                    g.state = 1;
                    g.state_timer = 0;
                    sfx.push("kite_whip");
                }
            }
            1 => {
                // Winding up: it shivers in the air
                g.x += if self.frame % 4 < 2 { 1.0 } else { -1.0 };
                g.y -= 0.6;
                if g.state_timer >= KITE_WINDUP[ph] {
                    g.state = 2;
                    g.state_timer = 0;
                    let cx = g.x + g.w * 0.5;
                    g.vx = ((px - cx) / 34.0).clamp(-6.0, 6.0);
                    g.vy = SWOOP_V;
                    self.kite_dir = if g.vx < 0.0 { -1.0 } else { 1.0 };
                    sfx.push("kite_swoop");
                }
            }
            2 => {
                // Swooping down at you and back up
                let was_down = g.vy > 0.0;
                g.vy = (g.vy - 0.3).max(-7.0);
                g.x = (g.x + g.vx).clamp(lo, hi);
                g.y += g.vy;
                if g.y + g.h > floor - 6.0 {
                    g.y = floor - 6.0 - g.h;
                }
                if was_down && g.vy <= 0.0 && ph == 1 {
                    feathers = true;
                }
                if g.vy < 0.0 && g.y <= hover_y {
                    g.y = hover_y;
                    g.vy = 0.0;
                    g.vx = 0.0;
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            3 => {
                // On the grass, crumpled: stomp it!
                g.vy = 0.0;
                g.y = floor - g.h;
                g.stun -= 1;
                let caught = self.wind != 0 && g.state_timer >= 30;
                if g.stun <= 0 || caught {
                    g.stun = 0;
                    g.state = 4;
                    g.state_timer = 0;
                    if self.wind == 0 {
                        whip = if px < g.x + g.w * 0.5 { 1 } else { -1 };
                    }
                }
            }
            4 => {
                // Taking off
                g.stun = 0;
                g.y -= 2.6;
                let mid = (lo + hi) * 0.5;
                g.x += ((mid - g.x) * 0.02).clamp(-1.5, 1.5);
                if g.y <= hover_y {
                    g.y = hover_y;
                    g.state = 0;
                    g.state_timer = 0;
                }
            }
            5 => {
                // Fluttering down (it can be stomped on the way)
                g.stun = 1;
                g.vy = (g.vy + 0.2).min(3.0);
                g.x = (g.x + (self.frame as f32 * 0.12).sin() * 1.2).clamp(lo, hi);
                g.y += g.vy;
                if g.y + g.h >= floor {
                    g.y = floor - g.h;
                    g.vy = 0.0;
                    g.state = 3;
                    g.state_timer = 0;
                    g.stun = KITE_STUN[ph];
                    landed = true;
                } else if self.wind != 0 {
                    g.stun = 0;
                    g.state = 4;
                    g.state_timer = 0;
                }
            }
            _ => {
                g.state = 0;
                g.state_timer = 0;
            }
        }
        let (fx, fy) = (g.x + g.w * 0.5, g.y + g.h);
        self.guardian = Some(g);
        if landed {
            self.kite_drops += 1;
            self.shake = self.shake.max(5.0);
            self.text(fx, fy - 70.0, "GROUNDED!", fxc::GOLD);
            self.fx(fxk::DUST, fx, fy, fxc::WHITE, 14);
            events.extend([RealmEvent::Sfx("kite_crash"), RealmEvent::Haptic("heavy")]);
            if self.kite_drops == 1 {
                self.show_hint("No wind, no flight! Stomp the Kite before it takes off again", 260);
            }
        }
        if whip != 0 {
            self.set_wind(events, whip);
            // A moment before you can calm it again
            self.wind_cool = 40;
            self.text(fx, fy - 80.0, "THE KITE WHIPS UP THE WIND!", fxc::SKY);
            self.fx(fxk::RING, fx, fy - 30.0, fxc::SKY, 18);
            sfx.push("kite_whip");
            if self.kite_drops == 0 {
                self.show_hint("The Tempest Kite flies only while the wind blows • calm it (Y) to ground the Kite", 300);
            }
        }
        if feathers {
            for k in 0..3 {
                let off = k as f32 - 1.0;
                self.spawn_enemy_shot(ProjectileKind::Feather, fx + off * 22.0, fy - 6.0, off * 0.6, 0.8, paint::NONE);
            }
        }
        for s in sfx {
            events.push(RealmEvent::Sfx(s));
        }
    }

    /// On travel and respawn the glider folds up (the wind stays: it's saved)
    pub(super) fn highlands_reset(&mut self) {
        if self.realm != RealmId::Highlands {
            return;
        }
        self.glider = false;
        self.on_updraft = false;
        self.player.gliding = false;
    }

    pub(super) fn update_highlands(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Highlands {
            return;
        }
        if self.wind_cool > 0 {
            self.wind_cool -= 1;
        }
        // Riding warm air
        let riding = self.glider && self.updraft_lift().is_some_and(|s| s > 0.0);
        if riding && !self.on_updraft {
            self.updraft_rides += 1;
            events.push(RealmEvent::Sfx("updraft"));
            if self.updraft_rides == 1 {
                self.show_hint("Warm air! It lifts you while the glider is open • steer off it to land", 220);
            }
        }
        self.on_updraft = riding;
        if riding && self.frame % 6 == 0 {
            let (x, y) = (self.pcx(), self.player.y + self.player.h + 8.0);
            self.fx(fxk::DUST, x, y, fxc::WHITE, 1);
        }
        self.animate_sails(events);
        self.update_kite(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const HIGHLANDS_LEVEL: usize = 30;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.step(RealmInput::default(), 760.0, 360.0);
        }
    }

    fn press(w: &mut RealmWorld, input: RealmInput) {
        w.step(input, 760.0, 360.0);
        w.step(RealmInput::default(), 760.0, 360.0);
    }

    /// Puts the player with its centre on column `c`, its feet on row `foot`,
    /// facing `dir`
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
        idle(w, 3);
        w.player.facing = dir;
    }

    fn highlands() -> RealmWorld {
        let mut w = build_realm_world(HIGHLANDS_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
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

    /// Turns the wind with Y, facing `dir`
    fn turn(w: &mut RealmWorld, dir: f32) {
        w.wind_cool = 0;
        w.player.facing = dir;
        w.player.invuln = 600;
        press(w, y_btn());
    }

    /// Sets the wind to `to` with Y (one or two presses)
    fn wind_to(w: &mut RealmWorld, to: i32) {
        for _ in 0..3 {
            if w.wind == to {
                return;
            }
            let dir = if to < 0 { -1.0 } else { 1.0 };
            turn(w, dir);
        }
        assert_eq!(w.wind, to);
    }

    fn walk(w: &mut RealmWorld, right: bool, n: usize) {
        let mut i = RealmInput::default();
        if right {
            i.right = true;
        } else {
            i.left = true;
        }
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(i, 760.0, 360.0);
        }
    }

    fn foot(w: &RealmWorld) -> i32 {
        ((w.player.y + w.player.h) / TS).round() as i32
    }

    fn col(w: &RealmWorld) -> f32 {
        w.pcx() / TS
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena).unwrap()
    }

    /// Revives critter `idx` with its feet on (c, foot)
    fn revive(w: &mut RealmWorld, idx: usize, c: f32, foot: i32) {
        let e = &mut w.enemies[idx];
        e.alive = true;
        e.hp = e.max_hp;
        e.respawn_timer = 0;
        e.state = 0;
        e.timer = 0;
        e.hurt_timer = 0;
        e.x = c * TS - e.w * 0.5;
        e.y = foot as f32 * TS - e.h;
        e.home_x = e.x;
        e.home_y = e.y;
        e.vx = 0.0;
        e.vy = 0.0;
    }

    fn bridge_down(w: &RealmWorld, c0: i32, c1: i32, row: i32) -> bool {
        (c0..=c1).all(|c| matches!(w.tile_at(c, row), tile::SAIL_WEST | tile::SAIL_EAST))
    }

    fn bridge_up(w: &RealmWorld, c0: i32, c1: i32, row: i32) -> bool {
        (c0..=c1).all(|c| matches!(w.tile_at(c, row), tile::SAIL_WEST_UP | tile::SAIL_EAST_UP))
    }

    #[test]
    fn the_map_has_its_pieces() {
        let w = highlands();
        assert_eq!(w.realm, RealmId::Highlands);
        assert_eq!(w.wind, 0, "it starts calm");
        assert!(count(&w, tile::UPDRAFT) >= 12, "vents: {}", count(&w, tile::UPDRAFT));
        assert!(count(&w, tile::SAIL_EAST_UP) >= 26);
        assert!(count(&w, tile::SAIL_WEST_UP) >= 26);
        assert_eq!(count(&w, tile::SAIL_EAST) + count(&w, tile::SAIL_WEST), 0, "sails folded");
        assert_eq!(w.sail_spans.len(), 4);
        assert!(w.shrines.len() >= 6 && w.fragments.len() == 6 && w.chests.len() >= 8);
        assert!(w.secrets.len() >= 3);
        for (k, n) in [(EnemyKind::Tumbleweed, 5), (EnemyKind::Kestrel, 5), (EnemyKind::WoollyRam, 4)] {
            assert!(w.enemies.iter().filter(|e| e.kind == k && !e.arena).count() >= n, "{:?}", k);
        }
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::TempestKite);
        assert!((g.y + g.h - ARENA_FLOOR as f32 * TS).abs() < 1.0, "the Kite rests on the grass");
        assert!(w.gong_x > 0.0);
    }

    #[test]
    fn y_turns_the_wind_and_the_sails_follow() {
        let mut w = highlands();
        no_enemies(&mut w);
        put(&mut w, 64.5, 66, 1.0);
        turn(&mut w, 1.0);
        assert_eq!(w.wind, 1, "calm -> blows the way you face");
        assert_eq!(w.wind_turns, 1);
        // The cooldown: a second press right away does nothing
        press(&mut w, y_btn());
        assert_eq!(w.wind, 1);
        idle(&mut w, 40);
        assert!(bridge_down(&w, 70, 83, 66), "the east sails came down");
        assert!(bridge_up(&w, 96, 108, 66), "the west sails stay folded");
        // It lowers from the windmill out
        turn(&mut w, 1.0);
        assert_eq!(w.wind, 0, "blowing -> calm");
        idle(&mut w, 8);
        assert_eq!(w.tile_at(83, 66), tile::SAIL_EAST_UP, "the far end folds first");
        assert_eq!(w.tile_at(70, 66), tile::SAIL_EAST);
        idle(&mut w, 40);
        assert!(bridge_up(&w, 70, 83, 66));
        turn(&mut w, -1.0);
        assert_eq!(w.wind, -1);
        idle(&mut w, 40);
        assert!(bridge_down(&w, 96, 108, 66) && bridge_down(&w, 216, 229, 66));
        assert!(bridge_up(&w, 115, 127, 66));
    }

    #[test]
    fn you_walk_across_a_lowered_sail_bridge() {
        let mut w = highlands();
        no_enemies(&mut w);
        put(&mut w, 66.5, 66, 1.0);
        wind_to(&mut w, 1);
        idle(&mut w, 40);
        walk(&mut w, true, 220);
        assert!(col(&w) > 85.0, "across the Millrace Gap: {}", col(&w));
        assert_eq!(foot(&w), 66);
        // With the sails folded you fall in
        let mut w = highlands();
        no_enemies(&mut w);
        put(&mut w, 66.5, 66, 1.0);
        walk(&mut w, true, 60);
        assert!(foot(&w) > 66, "fell into the gap");
    }

    #[test]
    fn the_glider_falls_slowly_and_rides_the_wind() {
        let mut w = highlands();
        no_enemies(&mut w);
        // On the ground X does nothing harmful
        put(&mut w, 200.5, 66, 1.0);
        press(&mut w, x_btn());
        assert!(w.glider && w.glider_opens == 1);
        idle(&mut w, 5);
        assert_eq!(foot(&w), 66);
        assert!(w.player.on_ground);
        // Dropped from high up, it falls slowly
        w.player.y = 50.0 * TS;
        w.player.vy = 0.0;
        w.player.on_ground = false;
        idle(&mut w, 30);
        assert!(w.player.vy <= GLIDE_FALL + 0.01, "slow fall: {}", w.player.vy);
        assert!(w.player.gliding);
        // The east wind carries it east, the west wind west
        let x0 = w.pcx();
        w.wind = 1;
        idle(&mut w, 40);
        let east = w.pcx() - x0;
        assert!(east > 70.0, "drifted east: {}", east);
        w.wind = -1;
        let x1 = w.pcx();
        idle(&mut w, 60);
        assert!(x1 - w.pcx() > 70.0, "drifted west");
        // Folded, you fall fast again
        press(&mut w, x_btn());
        assert!(!w.glider);
        idle(&mut w, 20);
        assert!(w.player.vy > 5.0);
    }

    #[test]
    fn an_updraft_lifts_you_to_the_loft() {
        let mut w = highlands();
        no_enemies(&mut w);
        // Standing on the village vent with the glider open lifts you
        put(&mut w, 44.5, 74, 1.0);
        assert_eq!(w.tile_at(44, 74), tile::UPDRAFT);
        press(&mut w, x_btn());
        idle(&mut w, 150);
        assert_eq!(w.updraft_rides, 1);
        let f = (w.player.y + w.player.h) / TS;
        assert!(f < 65.0 && f > 62.5, "floating above the loft: {}", f);
        // Steer east onto the loft
        walk(&mut w, true, 50);
        idle(&mut w, 30);
        assert_eq!(foot(&w), 65, "on the loft ledge");
        assert!(w.player.on_ground);
        // Without the glider the vent is just a grate
        let mut w = highlands();
        no_enemies(&mut w);
        put(&mut w, 44.5, 74, 1.0);
        idle(&mut w, 60);
        assert_eq!(foot(&w), 74);
    }

    #[test]
    fn critters_and_the_wind() {
        let mut w = highlands();
        no_enemies(&mut w);
        put(&mut w, 200.5, 66, 1.0);
        // A tumbleweed rolls with the wind
        let t = first(&w, EnemyKind::Tumbleweed);
        revive(&mut w, t, 180.5, 66);
        w.wind = -1;
        let x0 = w.enemies[t].x;
        idle(&mut w, 30);
        assert!(x0 - w.enemies[t].x > 60.0, "rolled west");
        // A ram charging into a headwind is stopped and dizzy
        let r = first(&w, EnemyKind::WoollyRam);
        w.enemies[t].alive = false;
        w.wind = 0;
        revive(&mut w, r, 195.5, 66);
        w.player.x = 200.0 * TS;
        let mut charged = false;
        for _ in 0..60 {
            w.player.invuln = 600;
            idle(&mut w, 1);
            if w.enemies[r].state == 2 {
                charged = true;
                break;
            }
        }
        assert!(charged, "the ram charged");
        // Charging east: an west wind blows in its face
        assert_eq!(w.enemies[r].dir, 1.0);
        w.wind = -1;
        idle(&mut w, 2);
        assert_eq!(w.enemies[r].state, DIZZY);
        assert_eq!(w.ram_stops, 1);
        // Dizzy, it can't hurt you
        let hp = w.player.hp;
        w.player.invuln = 0;
        w.player.x = w.enemies[r].x;
        w.player.y = w.enemies[r].y;
        idle(&mut w, 2);
        assert_eq!(w.player.hp, hp);
        // A kestrel hovers into the wind
        let k = first(&w, EnemyKind::Kestrel);
        revive(&mut w, k, 210.5, 56);
        w.player.x = 200.0 * TS;
        w.player.invuln = 600;
        w.wind = -1;
        idle(&mut w, 10);
        assert_eq!(w.enemies[k].dir, 1.0, "faces into the west wind");
        w.wind = 1;
        idle(&mut w, 10);
        assert_eq!(w.enemies[k].dir, -1.0, "faces into the east wind");
    }

    fn wake(w: &mut RealmWorld) {
        no_enemies(w);
        put(w, 250.5, ARENA_FLOOR, 1.0);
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

    fn stomp(w: &mut RealmWorld) {
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 6.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        w.player.invuln = 600;
        idle(w, 2);
        idle(w, 30);
    }

    #[test]
    fn the_kite_whips_up_the_wind_and_falls_when_it_is_calm() {
        let mut w = highlands();
        wake(&mut w);
        assert_ne!(w.wind, 0, "it whipped up the wind");
        idle(&mut w, 60);
        let g = w.guardian.as_ref().unwrap();
        assert!(g.y + g.h < ARENA_FLOOR as f32 * TS - 4.0 * TS, "it flies");
        // A stomp on a flying kite does nothing
        let hp = g.hp;
        stomp(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
        // Calm the wind: it flutters down
        idle(&mut w, 40);
        w.player.x = 250.0 * TS;
        w.player.y = ARENA_FLOOR as f32 * TS - w.player.h;
        wind_to(&mut w, 0);
        let mut grounded = false;
        for _ in 0..300 {
            w.player.invuln = 600;
            idle(&mut w, 1);
            if w.guardian.as_ref().unwrap().state == 3 {
                grounded = true;
                break;
            }
        }
        assert!(grounded, "grounded");
        assert_eq!(w.kite_drops, 1);
        let g = w.guardian.as_ref().unwrap();
        assert!((g.y + g.h - ARENA_FLOOR as f32 * TS).abs() < 1.0);
        assert!(g.stun > 0);
        // It takes off again, whipping the wind up
        idle(&mut w, KITE_STUN[0] as usize + 10);
        assert_ne!(w.wind, 0);
        assert_ne!(w.guardian.as_ref().unwrap().state, 3);
    }

    #[test]
    fn the_kite_can_be_beaten() {
        let mut w = highlands();
        wake(&mut w);
        for round in 0..12 {
            if w.guardian.as_ref().unwrap().defeated {
                break;
            }
            idle(&mut w, 45);
            wind_to(&mut w, 0);
            for _ in 0..300 {
                w.player.invuln = 600;
                idle(&mut w, 1);
                let g = w.guardian.as_ref().unwrap();
                if g.defeated || g.state == 3 {
                    break;
                }
            }
            for _ in 0..4 {
                let g = w.guardian.as_ref().unwrap().clone();
                if g.defeated || g.stun <= 0 {
                    break;
                }
                stomp(&mut w);
            }
            assert!(round < 11, "the Kite should have fallen");
        }
        assert!(w.guardian.as_ref().unwrap().defeated, "beaten");
    }

    #[test]
    fn in_its_fury_the_kite_sheds_feathers() {
        let mut w = highlands();
        wake(&mut w);
        w.guardian.as_mut().unwrap().phase = 2;
        let mut feathers = false;
        for _ in 0..600 {
            w.player.x = 262.5 * TS - w.player.w * 0.5;
            w.player.y = ARENA_FLOOR as f32 * TS - w.player.h;
            w.player.invuln = 600;
            idle(&mut w, 1);
            feathers |= w.projectiles.iter().any(|p| p.kind == ProjectileKind::Feather);
            if feathers {
                break;
            }
        }
        assert!(feathers, "feathers in its fury");
    }

    /// The whole way east, from the village to the hamlet, with the wind,
    /// the glider and the sail-bridges
    #[test]
    fn the_route_through_the_highlands() {
        let mut w = highlands();
        no_enemies(&mut w);
        // Up the slope to the Millrace Gap; east wind lowers its sails
        put(&mut w, 62.5, 66, 1.0);
        wind_to(&mut w, 1);
        idle(&mut w, 40);
        walk(&mut w, true, 280);
        assert!(col(&w) > 88.0 && foot(&w) == 66, "Mill Ridge: {}", col(&w));
        // West wind for the first Twin Mills bridge
        put(&mut w, 94.5, 66, -1.0);
        wind_to(&mut w, -1);
        idle(&mut w, 40);
        walk(&mut w, true, 155);
        assert!(col(&w) > 109.0 && foot(&w) == 66, "on the island: {}", col(&w));
        put(&mut w, 113.5, 66, 1.0);
        wind_to(&mut w, 1);
        idle(&mut w, 40);
        walk(&mut w, true, 160);
        assert!(col(&w) > 126.5 && foot(&w) == 66, "past the Twin Mills: {}", col(&w));
        // Gusty Vale: ride its east vent up to Shepherd's Rise
        put(&mut w, 164.5, 74, 1.0);
        assert_eq!(w.tile_at(164, 74), tile::UPDRAFT);
        w.glider = true;
        idle(&mut w, 150);
        walk(&mut w, true, 60);
        idle(&mut w, 40);
        assert!(col(&w) > 166.0 && foot(&w) == 66, "up on Shepherd's Rise: {} {}", col(&w), foot(&w));
        w.glider = false;
        // The River Gorge needs the west wind
        put(&mut w, 214.5, 66, -1.0);
        wind_to(&mut w, -1);
        idle(&mut w, 40);
        walk(&mut w, true, 200);
        assert!(col(&w) > 231.0 && foot(&w) == 66, "past the gorge: {}", col(&w));
    }

    #[test]
    fn travel_save_and_old_saves() {
        let mut w = highlands();
        no_enemies(&mut w);
        put(&mut w, 64.5, 66, 1.0);
        wind_to(&mut w, 1);
        idle(&mut w, 40);
        press(&mut w, x_btn());
        w.updraft_rides = 4;
        w.ram_stops = 2;
        w.kite_drops = 3;
        let (wt, go) = (w.wind_turns, w.glider_opens);
        let save = w.to_save_string();
        let mut w2 = build_realm_world(HIGHLANDS_LEVEL);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.wind, 1);
        assert_eq!((w2.wind_turns, w2.glider_opens, w2.updraft_rides, w2.ram_stops, w2.kite_drops), (wt, go, 4, 2, 3));
        assert!(bridge_down(&w2, 70, 83, 66), "the sails are down after loading");
        assert!(!w2.glider, "the glider starts folded");
        // An old save (without the new key) loads calm, with folded sails
        let old: String = save.split('\n').filter(|l| !l.starts_with("altos=")).collect::<Vec<_>>().join("\n");
        let mut w3 = build_realm_world(HIGHLANDS_LEVEL);
        assert!(w3.apply_save(&old));
        assert_eq!((w3.wind, w3.wind_turns), (0, 0));
        assert!(bridge_up(&w3, 70, 83, 66));
    }
}
