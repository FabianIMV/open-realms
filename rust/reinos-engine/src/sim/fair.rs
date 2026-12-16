// ============================================================================
// R-29 BOUNCE FAIR: a funfair of inflatables at dusk, turning to night.
// Bounce castles, balloon arches, giant slides, a lagoon of foam balls,
// bunting and fairy lights, candy-striped tents and a Ferris wheel against
// the sky.
//  - X is PUMP: the inflatable in front of you (or under your feet) takes
//    one stage more of air. Y is VALVE: it lets one stage out. Each
//    inflatable has three stages:
//      * flat: a thin skin you walk through;
//      * puffy: a soft, solid block;
//      * taut: solid and bouncy (higher than a spring).
//    Pump a taut one and it shakes, then sighs back to puffy (no harm).
//    A pump or valve works on the whole inflatable (every piece of it that
//    touches), and an inflatable can't puff up into you or a critter.
//      * puffy blocks stack into steps and walls;
//      * bounce domes sit on the floor: puffy they throw you a little,
//        taut they throw you very high;
//      * tubes fill gaps (deflated, the gap is a pit) or block halls
//        (deflate them to slip past);
//      * balloon platforms: taut they rise slowly, carrying you; puffy
//        they hover; flat they sink back down. A gentle elevator.
//    The air isn't saved: everything goes back to how it was built when you
//    travel, respawn or load.
//  - The Ball Pit Lagoon: you sink slowly through the foam balls and can
//    swim back up (you never run out of air in there).
//  - Grand Puff, the Bounce Dragon, bounces around the Big Top. Stomping it
//    only bounces you off. After its big bounce it sits dazed for a moment:
//    stand by the air valve on its tail and PUMP (X) until a seam bursts.
//    It patches itself up and bounces higher and faster. Letting air out of
//    its valve (Y) only makes it angry. In its fury it bounces twice as
//    often and puffs out bursts of confetti.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// The ground row of the map
pub const G: i32 = 74;
/// The floor of the Air Pump Works (underground)
pub const WORKS: i32 = 85;
/// The hidden prize booth (column, row, width, height)
pub const PRIZE: (i32, i32, i32, i32) = (148, 81, 10, 4);

/// Frames between two pumps (or valves)
pub const PUMP_COOL: i32 = 10;
/// The most pieces one pump or valve works on
pub const GROUP_MAX: usize = 48;
/// How long an over-pumped inflatable shakes
pub const WOBBLE: i32 = 40;

/// Bounces: a taut block or tube, a puffy dome and a taut dome (and how much
/// more holding jump gives)
pub const PUFF_BOUNCE: f32 = 17.0;
pub const DOME_SOFT_BOUNCE: f32 = 12.5;
pub const DOME_TAUT_BOUNCE: f32 = 19.5;
pub const BOUNCE_JUMP: f32 = 1.5;

/// Balloon platforms: the board's size and how fast they rise and sink
pub const BALLOON_W: f32 = 96.0;
pub const BOARD_H: f32 = 12.0;
pub const BALLOON_RISE: f32 = 1.8;
pub const BALLOON_SINK: f32 = 2.0;

/// The Big Top: the arena's columns, Grand Puff's home, size and health
pub const TOP_L: i32 = 301;
pub const TOP_R: i32 = 359;
pub const PUFF_HOME_C: i32 = 330;
pub const PUFF_SIZE: f32 = 80.0;
pub const PUFF_HP: i32 = 3;
/// Pumps into its valve that burst a seam
pub const PUMPS_TO_BURST: i8 = 3;
/// Small hops, big bounces, rests between hops and how long it sits dazed,
/// by the seams already burst
pub const HOP_V: [f32; 3] = [7.0, 8.0, 9.0];
pub const BIG_V: [f32; 3] = [13.0, 14.0, 15.0];
pub const REST: [i32; 3] = [50, 40, 32];
pub const DAZE: [i32; 3] = [160, 135, 110];
const PUFF_GRAV: f32 = 0.5;
const BURST_FRAMES: i32 = 70;
const REFILL_FRAMES: i32 = 50;

/// What Grand Puff is doing
pub const PUFF_REST: u8 = 0;
pub const PUFF_HOP: u8 = 1;
pub const PUFF_BIG: u8 = 2;
pub const PUFF_DAZED: u8 = 3;
pub const PUFF_BURST: u8 = 4;
pub const PUFF_REFILL: u8 = 5;

/// Pump targets (what the HUD shows)
pub const TARGET_NONE: u8 = 0;
pub const TARGET_PUFF: u8 = 1;
pub const TARGET_DOME: u8 = 2;
pub const TARGET_TUBE: u8 = 3;
pub const TARGET_BALLOON: u8 = 4;
pub const TARGET_VALVE: u8 = 5;

/// The small balloon hound (after its first pop)
pub const HOUND_SMALL: (f32, f32) = (20.0, 16.0);
/// A jack popped out of its crate
pub const JACK_UP_H: f32 = 50.0;
/// How far a streamer snake's tongue reaches
pub const TONGUE: f32 = 4.5 * TS;

/// Family of an inflatable tile (0 none, 1 puffy block, 2 dome, 3 tube)
pub fn family(t: u8) -> u8 {
    match t {
        tile::PUFF_FLAT | tile::PUFF_SOFT | tile::PUFF_TAUT => 1,
        tile::DOME_FLAT | tile::DOME_SOFT | tile::DOME_TAUT => 2,
        tile::TUBE_FLAT | tile::TUBE_SOFT | tile::TUBE_TAUT => 3,
        _ => 0,
    }
}

/// Stage of an inflatable tile (0 flat, 1 puffy, 2 taut)
pub fn stage(t: u8) -> u8 {
    match t {
        tile::PUFF_SOFT | tile::DOME_SOFT | tile::TUBE_SOFT => 1,
        tile::PUFF_TAUT | tile::DOME_TAUT | tile::TUBE_TAUT => 2,
        _ => 0,
    }
}

pub fn is_inflatable(t: u8) -> bool {
    family(t) != 0
}

/// The tile of a family at a stage
pub fn tile_of(fam: u8, st: u8) -> u8 {
    let base = match fam {
        1 => tile::PUFF_FLAT,
        2 => tile::DOME_FLAT,
        _ => tile::TUBE_FLAT,
    };
    base + st.min(2)
}

/// How hard an inflatable throws you when you land on it (0: it doesn't)
pub fn bounce_of(t: u8) -> f32 {
    match t {
        tile::PUFF_TAUT | tile::TUBE_TAUT => PUFF_BOUNCE,
        tile::DOME_SOFT => DOME_SOFT_BOUNCE,
        tile::DOME_TAUT => DOME_TAUT_BOUNCE,
        _ => 0.0,
    }
}

/// A streamer snake's tongue at frame `t` of its lash
pub fn tongue_len(t: u32) -> f32 {
    match t {
        0..=9 => TONGUE * (t as f32 + 1.0) / 10.0,
        10..=25 => TONGUE,
        26..=35 => TONGUE * (36 - t) as f32 / 10.0,
        _ => 0.0,
    }
}

/// What the pump or the valve would work on
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FairTarget {
    None,
    Valve,
    Balloon(usize),
    Cell(i32, i32),
}

impl RealmWorld {
    pub(super) fn fair_reset(&mut self) {
        if self.realm != RealmId::Fair {
            return;
        }
        // Every inflatable goes back to how it was built
        for i in 0..self.tiles.len().min(self.pristine_tiles.len()) {
            let p = self.pristine_tiles[i];
            if is_inflatable(p) && self.tiles[i] != p {
                let (c, r) = ((i % self.cols) as i32, (i / self.cols) as i32);
                self.set_tile(c, r, p);
            }
        }
        for b in self.balloons.iter_mut() {
            b.stage = b.start_stage;
            b.y = b.start_y;
            b.wobble = 0;
        }
        self.riding_balloon = None;
        self.wobble_cells.clear();
        self.wobble_timer = 0;
        self.pump_cool = 0;
        self.dome_chain = 0;
    }

    // ------------------------------------------------------------------
    // What the pump works on
    // ------------------------------------------------------------------

    /// You stand by Grand Puff's tail valve
    pub(crate) fn near_valve(&self) -> bool {
        let Some(g) = self.guardian.as_ref() else {
            return false;
        };
        if g.kind != GuardianKind::GrandPuff || !g.active || g.defeated {
            return false;
        }
        let (vx, vy) = self.valve_pos();
        let (px, py) = (self.pcx(), self.pcy());
        let gx = g.x + g.w * 0.5;
        (px - vx).abs() < 44.0 && (py - vy).abs() < 44.0 && (px - gx) * self.puff_face <= 0.0
    }

    /// Where the air valve on Grand Puff's tail is
    pub fn valve_pos(&self) -> (f32, f32) {
        let Some(g) = self.guardian.as_ref() else {
            return (0.0, 0.0);
        };
        let x = if self.puff_face > 0.0 { g.x + 10.0 } else { g.x + g.w - 10.0 };
        (x, g.y + g.h - 18.0)
    }

    /// A balloon whose board is within reach, in front of you (or the one
    /// you ride)
    fn balloon_in_reach(&self) -> Option<usize> {
        if let Some(i) = self.riding_balloon {
            return Some(i);
        }
        let p = &self.player;
        let (px, f) = (self.pcx(), if p.facing < 0.0 { -1.0 } else { 1.0 });
        let mut best: Option<(f32, usize)> = None;
        for (i, b) in self.balloons.iter().enumerate() {
            let bx = b.x + BALLOON_W * 0.5;
            let ahead = (bx - px) * f >= -BALLOON_W * 0.5;
            let near_x = px > b.x - 30.0 && px < b.x + BALLOON_W + 30.0;
            let near_y = b.y > p.y - 2.0 * TS && b.y < p.y + p.h + 1.5 * TS;
            if ahead && near_x && near_y {
                let d = (bx - px).abs();
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, i));
                }
            }
        }
        best.map(|(_, i)| i)
    }

    /// The inflatable cell the pump would work on
    fn cell_in_reach(&self, front_only: bool) -> Option<(i32, i32)> {
        let p = &self.player;
        let f = if p.facing < 0.0 { -1 } else { 1 };
        let pc = (self.pcx() / TS).floor() as i32;
        let top = ((p.y + 2.0) / TS).floor() as i32;
        let bot = ((p.y + p.h - 2.0) / TS).floor() as i32;
        let foot = ((p.y + p.h + 2.0) / TS).floor() as i32;
        let (lc, rc) = (((p.x + 2.0) / TS).floor() as i32, ((p.x + p.w - 2.0) / TS).floor() as i32);
        let mut cand: Vec<(i32, i32)> = Vec::with_capacity(16);
        for k in [1, 2] {
            let c = pc + f * k;
            for r in (top..=bot).rev() {
                cand.push((c, r));
            }
            if !front_only {
                cand.push((c, foot));
            }
        }
        if front_only {
            return cand.into_iter().find(|&(c, r)| is_inflatable(self.tile_at(c, r)));
        }
        cand.push((pc, foot));
        cand.push((lc, foot));
        cand.push((rc, foot));
        cand.push((pc + f, top - 1));
        cand.push((pc, top - 1));
        // Your own cell (a flat skin you stand in)
        for r in (top..=bot).rev() {
            cand.push((pc, r));
        }
        cand.into_iter().find(|&(c, r)| is_inflatable(self.tile_at(c, r)))
    }

    pub(crate) fn fair_target(&self) -> FairTarget {
        if self.near_valve() {
            return FairTarget::Valve;
        }
        if let Some(i) = self.riding_balloon {
            // On a balloon: what's in front of you, else the balloon itself
            if let Some((c, r)) = self.cell_in_reach(true) {
                return FairTarget::Cell(c, r);
            }
            return FairTarget::Balloon(i);
        }
        if let Some((c, r)) = self.cell_in_reach(false) {
            return FairTarget::Cell(c, r);
        }
        if let Some(i) = self.balloon_in_reach() {
            return FairTarget::Balloon(i);
        }
        FairTarget::None
    }

    /// The pieces of the inflatable at (c, r): every cell of its family that
    /// touches it
    pub(crate) fn inflatable_group(&self, c: i32, r: i32) -> Vec<(i32, i32)> {
        let fam = family(self.tile_at(c, r));
        if fam == 0 {
            return Vec::new();
        }
        let mut out = vec![(c, r)];
        let mut i = 0;
        while i < out.len() && out.len() < GROUP_MAX {
            let (cc, rr) = out[i];
            i += 1;
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (cc + dc, rr + dr);
                if family(self.tile_at(n.0, n.1)) == fam && !out.contains(&n) {
                    out.push(n);
                    if out.len() >= GROUP_MAX {
                        break;
                    }
                }
            }
        }
        out
    }

    /// Something (you, a critter, the dragon, a balloon) in the way of these
    /// cells puffing up
    fn cells_blocked(&self, cells: &[(i32, i32)]) -> bool {
        let hit = |x: f32, y: f32, w: f32, h: f32| {
            cells.iter().any(|&(c, r)| {
                let (cx, cy) = (c as f32 * TS, r as f32 * TS);
                x + w > cx + 1.0 && x < cx + TS - 1.0 && y + h > cy + 1.0 && y < cy + TS - 1.0
            })
        };
        let p = &self.player;
        if hit(p.x, p.y, p.w, p.h) {
            return true;
        }
        if self.enemies.iter().any(|e| e.alive && hit(e.x, e.y, e.w, e.h)) {
            return true;
        }
        if let Some(g) = self.guardian.as_ref() {
            if g.active && !g.defeated && hit(g.x, g.y, g.w, g.h) {
                return true;
            }
        }
        self.balloons.iter().any(|b| hit(b.x, b.y, BALLOON_W, BOARD_H))
    }

    fn set_cells(&mut self, cells: &[(i32, i32)], fam: u8, st: u8) {
        let t = tile_of(fam, st);
        for &(c, r) in cells {
            self.set_tile(c, r, t);
        }
        self.wobble_cells.retain(|cell| !cells.contains(cell));
        if self.wobble_cells.is_empty() {
            self.wobble_timer = 0;
        }
    }

    /// pe_debug 24: sets the whole inflatable at (c, r) to a stage
    pub fn debug_inflate(&mut self, c: i32, r: i32, st: u8) -> bool {
        let fam = family(self.tile_at(c, r));
        if fam == 0 || st > 2 {
            return false;
        }
        let cells = self.inflatable_group(c, r);
        self.set_cells(&cells, fam, st);
        self.pump_cool = 0;
        true
    }

    // ------------------------------------------------------------------
    // X: PUMP, Y: VALVE
    // ------------------------------------------------------------------

    pub(super) fn pump_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.pump_cool > 0 {
            return;
        }
        let (px, py) = (self.pcx(), self.player.y);
        match self.fair_target() {
            FairTarget::Valve => self.puff_pump(events),
            FairTarget::Balloon(i) => {
                self.pump_cool = PUMP_COOL;
                self.fair_pumps += 1;
                let b = &mut self.balloons[i];
                let (bx, by) = (b.x + BALLOON_W * 0.5, b.y - 40.0);
                if b.stage >= 2 {
                    b.wobble = WOBBLE;
                    self.text(bx, by - 30.0, "TOO MUCH AIR!", fxc::ORANGE);
                    events.push(RealmEvent::Sfx("inflate_wobble"));
                } else {
                    b.stage += 1;
                    let up = b.stage == 2;
                    self.fx(fxk::RING, bx, by, fxc::PINK, 10);
                    events.push(RealmEvent::Sfx("pump"));
                    if up && self.fair_pumps <= 12 && self.hint_timer == 0 {
                        self.show_hint("A taut balloon rises slowly and carries you • Y lets it sink", 220);
                    }
                }
            }
            FairTarget::Cell(c, r) => {
                let t = self.tile_at(c, r);
                let (fam, st) = (family(t), stage(t));
                let cells = self.inflatable_group(c, r);
                let (cx, cy) = (c as f32 * TS + TS * 0.5, r as f32 * TS + TS * 0.5);
                if st >= 2 {
                    // Too much air: it shakes, then sighs back to puffy
                    self.pump_cool = PUMP_COOL;
                    self.fair_pumps += 1;
                    self.wobble_cells = cells;
                    self.wobble_timer = WOBBLE;
                    self.text(cx, cy - 20.0, "TOO MUCH AIR!", fxc::ORANGE);
                    self.shake = self.shake.max(2.0);
                    events.push(RealmEvent::Sfx("inflate_wobble"));
                    return;
                }
                if st == 0 && self.cells_blocked(&cells) {
                    self.text(px, py - 12.0, "NO ROOM TO INFLATE", fxc::STONE);
                    events.push(RealmEvent::Sfx("bump"));
                    self.pump_cool = PUMP_COOL;
                    return;
                }
                self.pump_cool = PUMP_COOL;
                self.fair_pumps += 1;
                self.set_cells(&cells, fam, st + 1);
                self.fx(fxk::RING, cx, cy, if st + 1 == 2 { fxc::YELLOW } else { fxc::PINK }, 10);
                events.extend([RealmEvent::Sfx(if st + 1 == 2 { "pump_taut" } else { "pump" }), RealmEvent::Haptic("light")]);
                if self.fair_pumps == 1 {
                    self.show_hint("PUMP! Flat → puffy → taut • Taut ones are bouncy • Y lets air out", 260);
                }
            }
            FairTarget::None => {
                self.pump_cool = PUMP_COOL;
                self.fx(fxk::DUST, px + self.player.facing * 14.0, py + 14.0, fxc::WHITE, 3);
                events.push(RealmEvent::Sfx("pump_empty"));
                if self.hint_timer == 0 {
                    self.show_hint("Nothing to pump here • Face an inflatable (or stand on it)", 160);
                }
            }
        }
    }

    pub(super) fn valve_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.pump_cool > 0 {
            return;
        }
        let (px, py) = (self.pcx(), self.player.y);
        match self.fair_target() {
            FairTarget::Valve => self.puff_anger(events),
            FairTarget::Balloon(i) => {
                self.pump_cool = PUMP_COOL;
                let b = &mut self.balloons[i];
                let (bx, by) = (b.x + BALLOON_W * 0.5, b.y - 40.0);
                if b.stage == 0 {
                    self.text(bx, by - 30.0, "ALREADY FLAT", fxc::STONE);
                    events.push(RealmEvent::Sfx("bump"));
                } else {
                    b.stage -= 1;
                    b.wobble = 0;
                    self.fair_valves += 1;
                    self.fx(fxk::DUST, bx, by, fxc::WHITE, 8);
                    events.push(RealmEvent::Sfx("valve_hiss"));
                }
            }
            FairTarget::Cell(c, r) => {
                let t = self.tile_at(c, r);
                let (fam, st) = (family(t), stage(t));
                let (cx, cy) = (c as f32 * TS + TS * 0.5, r as f32 * TS + TS * 0.5);
                self.pump_cool = PUMP_COOL;
                if st == 0 {
                    self.text(cx, cy - 20.0, "ALREADY FLAT", fxc::STONE);
                    events.push(RealmEvent::Sfx("bump"));
                    return;
                }
                let cells = self.inflatable_group(c, r);
                self.fair_valves += 1;
                self.set_cells(&cells, fam, st - 1);
                self.fx(fxk::DUST, cx, cy, fxc::WHITE, 8);
                events.extend([RealmEvent::Sfx("valve_hiss"), RealmEvent::Haptic("light")]);
                if self.fair_valves == 1 {
                    self.show_hint("VALVE! Air out: taut → puffy → flat • Flat ones are thin skins you walk through", 260);
                }
            }
            FairTarget::None => {
                self.pump_cool = PUMP_COOL;
                events.push(RealmEvent::Sfx("pump_empty"));
                if self.hint_timer == 0 {
                    self.text(px, py - 12.0, "NOTHING TO LET AIR OUT OF", fxc::STONE);
                }
            }
        }
    }

    /// Called from the physics: you land on an inflatable that throws you
    pub(super) fn fair_bounce(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32, t: u8, jump: bool) {
        let v = bounce_of(t) + if jump { BOUNCE_JUMP } else { 0.0 };
        self.player.vy = -v;
        self.player.jump_rising = false;
        self.player.air_jumps = if self.upgrades.double_jump { 1 } else { 0 };
        let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS);
        if t == tile::DOME_TAUT {
            self.dome_chain += 1;
            self.dome_chain_best = self.dome_chain_best.max(self.dome_chain);
            if self.dome_chain == 3 {
                self.text(x, y - 40.0, "BOING BOING BOING!", fxc::GOLD);
            }
            self.fx(fxk::RING, x, y, fxc::YELLOW, 12);
            events.extend([RealmEvent::Sfx("boing_big"), RealmEvent::Haptic("medium")]);
        } else {
            self.fx(fxk::BURST, x, y, fxc::PINK, 8);
            events.extend([RealmEvent::Sfx("boing"), RealmEvent::Haptic("light")]);
        }
    }

    // ------------------------------------------------------------------
    // Balloon platforms
    // ------------------------------------------------------------------

    /// Called from the physics: you land on (or keep standing on) a balloon
    pub(super) fn balloon_land(&mut self, prev_bottom: f32, input: RealmInput) {
        self.riding_balloon = None;
        let p = &self.player;
        if p.vy < 0.0 || p.swimming || p.climbing || p.death_timer > 0 || input.down {
            return;
        }
        let feet = p.y + p.h;
        let mut found = None;
        for (i, b) in self.balloons.iter().enumerate() {
            if p.x + p.w <= b.x + 2.0 || p.x >= b.x + BALLOON_W - 2.0 {
                continue;
            }
            if prev_bottom > b.y + 6.0 || feet < b.y - 0.5 {
                continue;
            }
            if p.on_ground && b.y > feet + 0.5 {
                continue;
            }
            found = Some((i, b.y));
            break;
        }
        let Some((i, top)) = found else {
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
        self.riding_balloon = Some(i);
        self.dome_chain = 0;
    }

    fn balloons_step(&mut self, events: &mut Vec<RealmEvent>) {
        for i in 0..self.balloons.len() {
            let mut b = self.balloons[i];
            if b.wobble > 0 {
                b.wobble -= 1;
                if b.wobble == 0 {
                    b.stage = 1;
                    let (x, y) = (b.x + BALLOON_W * 0.5, b.y - 40.0);
                    self.fx(fxk::DUST, x, y, fxc::WHITE, 6);
                    events.push(RealmEvent::Sfx("valve_hiss"));
                }
            }
            let dy = match b.stage {
                0 => BALLOON_SINK.min(b.low_y - b.y),
                2 => -BALLOON_RISE.min(b.y - b.high_y),
                _ => 0.0,
            };
            if dy.abs() < 0.001 {
                self.balloons[i] = b;
                continue;
            }
            let riding = self.riding_balloon == Some(i);
            if riding {
                let p = &self.player;
                let (px, pw, ph) = (p.x, p.w, p.h);
                let ny = b.y + dy - ph;
                if !self.box_free(px, ny, pw, ph) {
                    // No headroom: it stops (or you'd be squashed)
                    self.balloons[i] = b;
                    continue;
                }
                b.y += dy;
                self.player.y = b.y - ph;
            } else {
                b.y += dy;
            }
            if self.frame % 40 == 0 && b.stage == 2 {
                events.push(RealmEvent::Sfx("balloon_creak"));
            }
            self.balloons[i] = b;
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Contact with a critter of the fair; true if it was handled here
    pub(super) fn fair_contact(&mut self, events: &mut Vec<RealmEvent>, idx: usize) -> bool {
        if self.realm != RealmId::Fair {
            return false;
        }
        let e = &self.enemies[idx];
        let p = &self.player;
        let stomp = p.vy > 0.0 && p.y + p.h - p.vy <= e.y + e.h * 0.55;
        let ex = e.x + e.w * 0.5;
        match e.kind {
            EnemyKind::BalloonHound => {
                // A small one only squeaks and runs; a stomp pops it
                e.state == 1 && !stomp && p.dash_timer == 0 && !p.slamming
            }
            EnemyKind::JackCrate => {
                if e.state != 0 {
                    return false;
                }
                if stomp {
                    // A shut crate: a stomp only clonks the lid
                    self.player.vy = if self.prev_jump { -10.0 } else { -8.0 };
                    self.player.jump_rising = self.prev_jump;
                    let y = e.y;
                    self.fx(fxk::DUST, ex, y, fxc::CREAM, 5);
                    events.push(RealmEvent::Sfx("bump"));
                }
                true
            }
            _ => false,
        }
    }

    /// The first hit on a big balloon hound pops it into a small one that
    /// runs away. Returns true when that happened
    pub(super) fn shrink_hound(&mut self, events: &mut Vec<RealmEvent>, idx: usize, amount: i32, dir: f32) -> bool {
        let e = &self.enemies[idx];
        if e.state != 0 || amount >= 99 || e.hp - amount <= 0 {
            return false;
        }
        let (cx, foot) = (e.x + e.w * 0.5, e.y + e.h);
        let (sw, sh) = HOUND_SMALL;
        let e = &mut self.enemies[idx];
        e.hp -= amount;
        e.hurt_timer = 14;
        e.state = 1;
        e.timer = 0;
        e.w = sw;
        e.h = sh;
        e.x = cx - sw * 0.5;
        e.y = foot - sh;
        e.dir = if dir < 0.0 { -1.0 } else { 1.0 };
        e.vx = e.dir * 3.0;
        e.vy = -4.0;
        e.on_ground = false;
        self.fx(fxk::BURST, cx, foot - 12.0, fxc::PINK, 12);
        self.text(cx, foot - 40.0, "POP!", fxc::PINK);
        events.extend([RealmEvent::Sfx("balloon_squeak"), RealmEvent::Haptic("light")]);
        true
    }

    /// Balloon hound: hops after you. A small one hops away, squeaking
    pub(super) fn hound_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let small = self.enemies[idx].state == 1;
        let mut squeak = false;
        {
            let e = &mut self.enemies[idx];
            if e.on_ground && e.hurt_timer == 0 {
                e.timer += 1;
                let near = dx.abs() < 320.0 && dy.abs() < 160.0;
                if small {
                    if e.timer >= 16 {
                        e.timer = 0;
                        e.dir = if dx > 0.0 { -1.0 } else { 1.0 };
                        e.vy = -5.0;
                        e.on_ground = false;
                        squeak = near && e.tick % 3 == 0;
                    }
                } else if (near && e.timer >= 60) || e.timer >= 130 {
                    if near {
                        e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                    }
                    e.timer = 0;
                    e.vy = -7.5;
                    e.on_ground = false;
                }
            }
        }
        let speed = if small { 3.0 } else { 2.0 };
        let vx = if self.enemies[idx].on_ground { 0.0 } else { self.enemies[idx].dir * speed };
        self.slide_step(idx, vx);
        // Turn back at walls so it doesn't hop in place
        let e = &self.enemies[idx];
        if !e.on_ground {
            let c_edge = ((e.x + if e.dir > 0.0 { e.w + 2.0 } else { -2.0 }) / TS).floor() as i32;
            let r_mid = ((e.y + e.h * 0.5) / TS).floor() as i32;
            if self.solid_at(c_edge, r_mid) {
                self.enemies[idx].dir = -self.enemies[idx].dir;
            }
        }
        if squeak {
            events.push(RealmEvent::Sfx("balloon_squeak"));
        }
    }

    /// Jack-in-the-crate: shut until you come near, then it springs up out of
    /// its crate for a while
    pub(super) fn jack_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let (_, crate_h, _) = EnemyKind::JackCrate.stats();
        let e = &mut self.enemies[idx];
        let foot = e.y + e.h;
        e.timer += 1;
        let mut popped = false;
        if e.state == 0 {
            if e.timer >= 0 && dx.abs() < 3.5 * TS && dy.abs() < 3.0 * TS && e.hurt_timer == 0 {
                e.state = 1;
                e.timer = 0;
                e.h = JACK_UP_H;
                e.y = foot - JACK_UP_H;
                e.dir = if dx > 0.0 { 1.0 } else { -1.0 };
                popped = true;
            }
        } else if e.timer >= 100 {
            e.state = 0;
            e.timer = -70;
            e.h = crate_h;
            e.y = foot - crate_h;
        }
        let (x, y) = (e.x + e.w * 0.5, e.y);
        self.slide_step(idx, 0.0);
        if popped {
            self.fx(fxk::SPARKLE, x, y, fxc::YELLOW, 8);
            events.push(RealmEvent::Sfx("jack_pop"));
        }
    }

    /// Streamer snake: slithers up and down its wall and lashes out a long
    /// streamer tongue when you're level with it
    pub(super) fn snake_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let (x, y, w, h, home_y, vy0, state) = {
            let e = &self.enemies[idx];
            (e.x, e.y, e.w, e.h, e.home_y, e.vy, e.state)
        };
        // The wall it clings to: on its left (-1) or right (1)
        let rmid = ((y + h * 0.5) / TS).floor() as i32;
        let lc = ((x - 10.0) / TS).floor() as i32;
        let rc = ((x + w + 10.0) / TS).floor() as i32;
        let side = if self.solid_at(lc, rmid) {
            -1.0
        } else if self.solid_at(rc, rmid) {
            1.0
        } else {
            0.0
        };
        // Flat against it
        let snap_x = if side < 0.0 {
            (lc + 1) as f32 * TS
        } else if side > 0.0 {
            rc as f32 * TS - w
        } else {
            x
        };
        let cc = ((snap_x + w * 0.5) / TS).floor() as i32;
        let vy = if vy0 == 0.0 { 0.9 } else { vy0 };
        let ny = y + vy;
        let blocked = if vy > 0.0 {
            self.solid_at(cc, ((ny + h + 1.0) / TS).floor() as i32)
        } else {
            self.solid_at(cc, ((ny - 1.0) / TS).floor() as i32)
        };
        let wall_there = side == 0.0
            || self.solid_at(if side < 0.0 { lc } else { rc }, ((ny + h * 0.5) / TS).floor() as i32);
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        e.vx = 0.0;
        e.x = snap_x;
        if e.hurt_timer > 0 {
            return;
        }
        let open = if side == 0.0 { e.dir } else { -side };
        e.dir = open;
        if state == 0 {
            e.timer += 1;
            let (lo, hi) = (home_y - 2.5 * TS, home_y + TS);
            if ny < lo || ny > hi || blocked || !wall_there {
                e.vy = -vy;
            } else {
                e.vy = vy;
                e.y = ny;
            }
            if e.timer >= 90 && dy.abs() < 14.0 && dx * open > 0.0 && dx.abs() < TONGUE + 24.0 {
                e.state = 1;
                e.timer = 0;
                e.tick = 0;
                events.push(RealmEvent::Sfx("streamer_lash"));
            }
        } else {
            e.timer += 1;
            if e.timer >= 36 {
                e.state = 0;
                e.timer = 0;
            }
        }
        // The tongue
        let e = &self.enemies[idx];
        if e.state == 1 {
            let len = tongue_len(e.tick);
            let ty = e.y + e.h * 0.5;
            let (tx0, tx1) = if e.dir > 0.0 { (e.x + e.w, e.x + e.w + len) } else { (e.x - len, e.x) };
            let p = &self.player;
            if len > 4.0 && p.x + p.w > tx0 && p.x < tx1 && p.y + p.h > ty - 5.0 && p.y < ty + 5.0 {
                let sx = e.x + e.w * 0.5;
                self.hurt_player(events, sx);
            }
        }
    }

    /// Bouncing ball: a big striped ball that ricochets around
    pub(super) fn ball_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize) {
        let e = &mut self.enemies[idx];
        if e.hurt_timer > 0 {
            e.vx *= 0.9;
        } else {
            e.vx = e.dir * 2.6;
        }
        e.vy = (e.vy + 0.4).min(9.0);
        let (x, y, w, h, vx, vy) = (e.x, e.y, e.w, e.h, e.vx, e.vy);
        let mut thump = false;
        if self.box_free(x + vx, y, w, h) {
            self.enemies[idx].x = x + vx;
        } else {
            self.enemies[idx].dir = -self.enemies[idx].dir;
            thump = true;
        }
        let x = self.enemies[idx].x;
        let e_on;
        if self.box_free(x, y + vy, w, h) {
            self.enemies[idx].y = y + vy;
            e_on = false;
        } else if vy > 0.0 {
            let ny = ((y + vy + h) / TS).floor() * TS - h - 0.01;
            self.enemies[idx].y = if self.box_free(x, ny, w, h) { ny } else { y };
            self.enemies[idx].vy = -7.5;
            e_on = true;
            thump = vy > 3.0;
        } else {
            self.enemies[idx].vy = 0.5;
            e_on = false;
        }
        let e = &mut self.enemies[idx];
        e.on_ground = e_on;
        if e.y > self.rows as f32 * TS {
            e.alive = false;
            e.respawn_timer = super::actors::ENEMY_RESPAWN;
        }
        if thump && self.frame % 3 == 0 && (self.pcx() - (x + w * 0.5)).abs() < 400.0 {
            events.push(RealmEvent::Sfx("ball_thump"));
        }
    }

    // ------------------------------------------------------------------
    // Grand Puff, the Bounce Dragon
    // ------------------------------------------------------------------

    fn puff_hits(g: &Guardian) -> usize {
        (g.max_hp - g.hp).clamp(0, 2) as usize
    }

    /// X by the tail valve
    fn puff_pump(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        let (vx, vy) = self.valve_pos();
        self.pump_cool = PUMP_COOL;
        if g.state != PUFF_DAZED {
            self.text(vx, vy - 30.0, "WAIT TILL IT SITS DOWN!", fxc::STONE);
            events.push(RealmEvent::Sfx("pump_empty"));
            return;
        }
        self.fair_pumps += 1;
        let g = self.guardian.as_mut().unwrap();
        g.polarity += 1;
        let n = g.polarity;
        self.fx(fxk::RING, vx, vy, fxc::YELLOW, 10);
        self.shake = self.shake.max(2.0);
        if n < PUMPS_TO_BURST {
            self.text(vx, vy - 30.0, &format!("PUMP! {}/{}", n, PUMPS_TO_BURST), fxc::YELLOW);
            events.extend([RealmEvent::Sfx("pump_taut"), RealmEvent::Haptic("light")]);
            return;
        }
        // Too much air: a seam bursts
        let g = self.guardian.as_mut().unwrap();
        g.state = PUFF_BURST;
        g.state_timer = 0;
        g.polarity = 0;
        g.stun = 1;
        g.hurt_timer = 0;
        let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.4);
        self.puff_bursts += 1;
        self.fx(fxk::BURST, gx, gy, fxc::YELLOW, 20);
        self.fx(fxk::SPARKLE, gx, gy, fxc::PINK, 16);
        self.fx(fxk::SPARKLE, gx, gy, fxc::CYAN, 12);
        self.shake = self.shake.max(8.0);
        events.extend([RealmEvent::Sfx("seam_burst"), RealmEvent::Haptic("heavy")]);
        self.damage_guardian(events, 1, None);
        if let Some(g) = self.guardian.as_mut() {
            g.stun = 0;
        }
        if self.guardian.as_ref().is_some_and(|g| g.defeated) {
            self.puff_fight = false;
            return;
        }
        self.text(gx, gy - 50.0, "A SEAM BURST!", fxc::GOLD);
    }

    /// Y by the tail valve: it hates that
    fn puff_anger(&mut self, events: &mut Vec<RealmEvent>) {
        self.pump_cool = PUMP_COOL;
        self.fair_valves += 1;
        let (px, _) = (self.pcx(), self.pcy());
        let hits;
        {
            let Some(g) = self.guardian.as_mut() else {
                return;
            };
            if !matches!(g.state, PUFF_REST | PUFF_DAZED) {
                return;
            }
            hits = Self::puff_hits(g);
            g.state = PUFF_BIG;
            g.state_timer = 0;
            g.polarity = 0;
            g.vy = -BIG_V[hits];
            let gx = g.x + g.w * 0.5;
            g.vx = ((px - gx) / 70.0).clamp(-3.0, 3.0);
            g.on_ground = false;
        }
        self.puff_hops = 0;
        let (vx, vy) = self.valve_pos();
        self.fx(fxk::DUST, vx, vy, fxc::WHITE, 10);
        self.text(vx, vy - 40.0, "HISSS! IT HATES THAT!", fxc::RED);
        events.extend([RealmEvent::Sfx("valve_hiss"), RealmEvent::Sfx("boss_roar")]);
    }

    /// Touching Grand Puff
    pub(super) fn puff_contact(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g) = self.guardian.as_ref() else {
            return;
        };
        let p = &self.player;
        let stomp = (p.vy > 0.0 && p.y + p.h - p.vy <= g.y + g.h * 0.5) || p.slamming;
        let (gx, gy, state) = (g.x + g.w * 0.5, g.y, g.state);
        if stomp {
            // Stomping an inflatable only bounces you off
            let jump = self.prev_jump;
            let p = &mut self.player;
            p.vy = -(13.5 + if jump { 1.5 } else { 0.0 });
            p.jump_rising = false;
            p.slamming = false;
            p.y = gy - p.h;
            self.fx(fxk::RING, self.pcx(), gy, fxc::PINK, 10);
            events.extend([RealmEvent::Sfx("boing"), RealmEvent::Haptic("light")]);
            if self.hint_timer == 0 {
                self.show_hint("BOING! Stomping it only bounces you • When it sits down, PUMP its tail valve (X)", 240);
            }
            return;
        }
        if matches!(state, PUFF_DAZED | PUFF_BURST | PUFF_REFILL) {
            // Soft and still: it only pushes you aside
            let away = if self.pcx() < gx { -1.0 } else { 1.0 };
            let p = &self.player;
            let (pw, ph, py) = (p.w, p.h, p.y);
            let g = self.guardian.as_ref().unwrap();
            let nx = if away < 0.0 { g.x + 3.0 - pw } else { g.x + g.w - 3.0 };
            if self.box_free(nx, py, pw, ph) {
                self.player.x = nx;
            }
            self.player.vx = away * 1.5;
            return;
        }
        self.hurt_player(events, gx);
    }

    fn update_puff(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::GrandPuff {
            return;
        }
        if !g0.active || g0.defeated {
            self.puff_fight = false;
            return;
        }
        let px = self.pcx();
        let mut g = g0.clone();
        if !self.puff_fight {
            // A fight starts
            self.puff_fight = true;
            self.puff_hops = 0;
            g.state = PUFF_REST;
            g.state_timer = 0;
            g.x = g.home_x;
            g.y = g.home_y;
            g.vx = 0.0;
            g.vy = 0.0;
            g.polarity = 0;
            g.on_ground = true;
            self.puff_face = if px > g.x + g.w * 0.5 { 1.0 } else { -1.0 };
        }
        let hits = Self::puff_hits(&g);
        let fury = self.fury;
        let floor_y = G as f32 * TS - g.h;
        let lo = TOP_L as f32 * TS + 4.0;
        let hi = (TOP_R + 1) as f32 * TS - g.w - 4.0;
        let gx = g.x + g.w * 0.5;
        let mut landed: Option<bool> = None;
        match g.state {
            PUFF_REST => {
                g.y = floor_y;
                g.on_ground = true;
                self.puff_face = if px > gx { 1.0 } else { -1.0 };
                let rest = if fury { REST[hits] / 2 } else { REST[hits] };
                if g.state_timer >= rest {
                    g.state_timer = 0;
                    g.on_ground = false;
                    if self.puff_hops < 2 {
                        self.puff_hops += 1;
                        g.state = PUFF_HOP;
                        g.vy = -HOP_V[hits];
                        g.vx = ((px - gx) / 45.0).clamp(-2.6, 2.6) * (1.0 + hits as f32 * 0.15);
                        events.push(RealmEvent::Sfx("boing"));
                    } else {
                        self.puff_hops = 0;
                        g.state = PUFF_BIG;
                        g.vy = -BIG_V[hits];
                        g.vx = ((px - gx) / 70.0).clamp(-3.0, 3.0);
                        let y = g.y;
                        self.text(gx, y - 20.0, "BIG BOUNCE!", fxc::ORANGE);
                        events.push(RealmEvent::Sfx("boing_big"));
                    }
                }
            }
            PUFF_HOP | PUFF_BIG => {
                g.vy = (g.vy + PUFF_GRAV).min(12.0);
                g.x += g.vx;
                if g.x < lo {
                    g.x = lo;
                    g.vx = g.vx.abs();
                } else if g.x > hi {
                    g.x = hi;
                    g.vx = -g.vx.abs();
                }
                if g.vx.abs() > 0.1 {
                    self.puff_face = g.vx.signum();
                }
                g.y += g.vy;
                if g.vy > 0.0 && g.y >= floor_y {
                    g.y = floor_y;
                    g.vy = 0.0;
                    g.on_ground = true;
                    landed = Some(g.state == PUFF_BIG);
                    g.state = if g.state == PUFF_BIG { PUFF_DAZED } else { PUFF_REST };
                    g.state_timer = 0;
                    g.polarity = 0;
                    g.vx = 0.0;
                }
            }
            PUFF_DAZED => {
                g.y = floor_y;
                let daze = if fury { DAZE[hits] * 3 / 4 } else { DAZE[hits] };
                if g.state_timer >= daze {
                    g.state = PUFF_REST;
                    g.state_timer = 0;
                    g.polarity = 0;
                    let y = g.y;
                    self.text(gx, y - 20.0, "IT SHOOK IT OFF", fxc::STONE);
                }
            }
            PUFF_BURST => {
                g.y = floor_y;
                if g.state_timer % 10 == 0 {
                    let y = g.y + g.h * 0.4;
                    self.fx(fxk::DUST, gx, y, fxc::WHITE, 4);
                }
                if g.state_timer >= BURST_FRAMES {
                    g.state = PUFF_REFILL;
                    g.state_timer = 0;
                    events.push(RealmEvent::Sfx("puff_refill"));
                }
            }
            PUFF_REFILL => {
                g.y = floor_y;
                if g.state_timer >= REFILL_FRAMES {
                    g.state = PUFF_REST;
                    g.state_timer = 0;
                    self.puff_hops = 0;
                    let y = g.y;
                    self.text(gx, y - 20.0, "IT PATCHED THE SEAM!", fxc::PINK);
                }
            }
            _ => g.state = PUFF_REST,
        }
        g.vx = if matches!(g.state, PUFF_HOP | PUFF_BIG) { g.vx } else { 0.0 };
        let (gx, foot) = (g.x + g.w * 0.5, g.y + g.h);
        self.guardian = Some(g);
        if let Some(big) = landed {
            self.shake = self.shake.max(if big { 8.0 } else { 3.0 });
            self.fx(fxk::DUST, gx, foot, fxc::CREAM, if big { 14 } else { 6 });
            events.push(RealmEvent::Sfx(if big { "puff_thud" } else { "boing" }));
            if big {
                events.push(RealmEvent::Haptic("heavy"));
                if self.hint_timer == 0 && !fury {
                    self.show_hint("It sits dazed! Run round to its tail and PUMP the valve (X)", 200);
                }
            }
            if fury {
                // Bursts of confetti fly out of its seams
                let n = if big { 7 } else { 5 };
                for k in 0..n {
                    let t = k as f32 / (n - 1) as f32;
                    let vx = -4.0 + 8.0 * t;
                    let vy = -6.5 + (t - 0.5).abs() * 3.0;
                    self.spawn_enemy_shot(ProjectileKind::Confetti, gx, foot - 50.0, vx, vy, paint::NONE);
                    if let Some(pr) = self.projectiles.last_mut() {
                        pr.life = 220;
                        pr.max_life = 220;
                    }
                }
                events.push(RealmEvent::Sfx("confetti"));
            }
        }
    }

    // ------------------------------------------------------------------

    pub(super) fn update_fair(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Fair {
            return;
        }
        if self.pump_cool > 0 {
            self.pump_cool -= 1;
        }
        // An over-pumped inflatable sighs back to puffy
        if self.wobble_timer > 0 {
            self.wobble_timer -= 1;
            if self.wobble_timer == 0 {
                let cells = std::mem::take(&mut self.wobble_cells);
                for &(c, r) in &cells {
                    let t = self.tile_at(c, r);
                    if stage(t) == 2 {
                        self.set_tile(c, r, tile_of(family(t), 1));
                    }
                }
                if let Some(&(c, r)) = cells.first() {
                    self.fx(fxk::DUST, c as f32 * TS + 16.0, r as f32 * TS, fxc::WHITE, 6);
                    events.push(RealmEvent::Sfx("valve_hiss"));
                }
            }
        }
        self.balloons_step(events);
        // What the pump works on now (for the HUD)
        self.pump_target = match self.fair_target() {
            FairTarget::None => [TARGET_NONE as f32, 0.0, 0.0, 0.0],
            FairTarget::Valve => {
                let (x, y) = self.valve_pos();
                let pumps = self.guardian.as_ref().map(|g| g.polarity.max(0)).unwrap_or(0);
                [TARGET_VALVE as f32, pumps as f32, x, y]
            }
            FairTarget::Balloon(i) => {
                let b = &self.balloons[i];
                [TARGET_BALLOON as f32, b.stage as f32, b.x + BALLOON_W * 0.5, b.y - 40.0]
            }
            FairTarget::Cell(c, r) => {
                let t = self.tile_at(c, r);
                let kind = match family(t) {
                    1 => TARGET_PUFF,
                    2 => TARGET_DOME,
                    _ => TARGET_TUBE,
                };
                [kind as f32, stage(t) as f32, c as f32 * TS + TS * 0.5, r as f32 * TS + TS * 0.5]
            }
        };
        // The hidden prize booth under the fair
        if !self.prize_booth_found {
            let (c0, r0, w, h) = PRIZE;
            let (pc, pr) = ((self.pcx() / TS).floor() as i32, (self.pcy() / TS).floor() as i32);
            if (c0..c0 + w).contains(&pc) && (r0..r0 + h).contains(&pr) {
                self.prize_booth_found = true;
                let (x, y) = (self.pcx(), self.player.y);
                self.text(x, y - 24.0, "HIDDEN PRIZE BOOTH!", fxc::GOLD);
                self.fx(fxk::SPARKLE, x, y, fxc::PINK, 20);
                events.extend([RealmEvent::Sfx("secret"), RealmEvent::Haptic("success")]);
            }
        }
        self.update_puff(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const FAIR_LEVEL: usize = 28;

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

    fn press(w: &mut RealmWorld, input: RealmInput) {
        w.player.invuln = 600;
        w.step(input, 760.0, 360.0);
        w.step(RealmInput::default(), 760.0, 360.0);
    }

    /// Puts the player with its centre on column `c`, its feet on row
    /// `foot`, facing right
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

    fn fair() -> RealmWorld {
        let mut w = build_realm_world(FAIR_LEVEL);
        idle(&mut w, 5);
        w
    }

    fn no_enemies(w: &mut RealmWorld) {
        for e in w.enemies.iter_mut() {
            e.alive = false;
            e.respawn_timer = 1_000_000;
        }
    }

    fn pump(w: &mut RealmWorld) {
        w.pump_cool = 0;
        press(w, RealmInput { fire: true, ..Default::default() });
    }

    fn valve(w: &mut RealmWorld) {
        w.pump_cool = 0;
        press(w, RealmInput { spin: true, ..Default::default() });
    }

    fn feet(w: &RealmWorld) -> f32 {
        (w.player.y + w.player.h) / TS
    }

    fn count(w: &RealmWorld, t: u8) -> usize {
        w.tiles.iter().filter(|&&v| v == t).count()
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena).expect("critter")
    }

    #[test]
    fn fair_builds_with_its_pieces() {
        let w = fair();
        assert_eq!(w.realm, RealmId::Fair);
        assert_eq!(w.realm.as_str(), "fair");
        for t in [tile::PUFF_FLAT, tile::PUFF_SOFT, tile::DOME_FLAT, tile::TUBE_FLAT, tile::TUBE_SOFT] {
            assert!(count(&w, t) >= 2, "tile {}", t);
        }
        assert!(count(&w, tile::BALL_PIT) >= 300);
        assert_eq!(w.balloons.len(), 2);
        for k in [EnemyKind::BalloonHound, EnemyKind::JackCrate, EnemyKind::StreamerSnake, EnemyKind::BouncyBall] {
            assert!(w.enemies.iter().any(|e| e.kind == k && !e.arena), "{:?}", k);
        }
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::GrandPuff);
        assert_eq!(g.max_hp, PUFF_HP);
        assert_eq!(w.fishing_spots.len(), 2);
        assert_eq!(crate::sim::music_for(&w), "fair");
        assert_eq!(crate::sim::home::house_name(FAIR_LEVEL, 0), "PUFFY TENT");
        // Stages, families and bounces
        for fam in 1..=3 {
            for st in 0..=2 {
                let t = tile_of(fam, st);
                assert_eq!((family(t), stage(t)), (fam, st));
                assert_eq!(is_solid(t), st > 0, "flat is a skin, puffy and taut are solid");
            }
        }
        assert!(bounce_of(tile::DOME_TAUT) > bounce_of(tile::PUFF_TAUT));
        assert!(bounce_of(tile::PUFF_TAUT) > bounce_of(tile::DOME_SOFT));
        assert_eq!(bounce_of(tile::PUFF_SOFT), 0.0);
        assert!(!is_solid(tile::BALL_PIT));
    }

    #[test]
    fn the_valve_lets_a_puffy_wall_go_flat_and_the_pump_takes_it_back_up() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 45.5, G);
        assert_eq!(w.tile_at(47, 72), tile::PUFF_SOFT);
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 40);
        assert!(w.pcx() < 47.0 * TS, "the puffy wall blocks the lane");
        put(&mut w, 45.5, G);
        assert_eq!(w.pump_target[0] as u8, TARGET_PUFF);
        assert_eq!(w.pump_target[1] as u8, 1);
        valve(&mut w);
        for r in 70..74 {
            assert_eq!(w.tile_at(47, r), tile::PUFF_FLAT);
            assert_eq!(w.tile_at(48, r), tile::PUFF_FLAT);
        }
        assert_eq!(w.fair_valves, 1);
        valve(&mut w);
        assert_eq!(w.tile_at(47, 72), tile::PUFF_FLAT, "already flat");
        assert_eq!(w.fair_valves, 1);
        // Through the skin, and the pump can't puff it up into you
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 10);
        put(&mut w, 47.5, G);
        pump(&mut w);
        assert_eq!(w.tile_at(47, 72), tile::PUFF_FLAT, "no room to inflate");
        put(&mut w, 45.5, G);
        pump(&mut w);
        assert_eq!(w.tile_at(48, 70), tile::PUFF_SOFT);
        pump(&mut w);
        assert_eq!(w.tile_at(48, 70), tile::PUFF_TAUT);
        // Too much air: it shakes, then sighs back to puffy
        pump(&mut w);
        assert!(w.wobble_timer > WOBBLE - 4, "it shakes");
        assert_eq!(w.tile_at(47, 73), tile::PUFF_TAUT);
        idle(&mut w, WOBBLE as usize + 2);
        assert_eq!(w.tile_at(47, 73), tile::PUFF_SOFT);
        assert!(w.wobble_cells.is_empty());
        assert_eq!(w.fair_pumps, 3);
        assert!(w.player.hp > 0);
    }

    #[test]
    fn a_taut_dome_throws_you_much_higher_than_a_puffy_one() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 76.5, G);
        assert_eq!(w.tile_at(78, 73), tile::DOME_FLAT);
        pump(&mut w);
        assert_eq!(w.tile_at(80, 73), tile::DOME_SOFT);
        let rise = |w: &mut RealmWorld| {
            put(w, 79.5, 73);
            let mut top = feet(w);
            for _ in 0..70 {
                idle(w, 1);
                top = top.min(feet(w));
            }
            73.0 - top
        };
        let soft = rise(&mut w);
        assert!(soft > 3.5 && soft < 6.0, "puffy dome: {}", soft);
        put(&mut w, 76.5, G);
        pump(&mut w);
        assert_eq!(w.tile_at(79, 73), tile::DOME_TAUT);
        let taut = rise(&mut w);
        assert!(taut > 9.5, "taut dome: {}", taut);
        assert!(w.dome_chain_best >= 1);
        // Standing on it, it keeps throwing you: three in a row
        put(&mut w, 79.5, 73);
        idle(&mut w, 260);
        assert!(w.dome_chain_best >= 3, "best run {}", w.dome_chain_best);
    }

    #[test]
    fn puffy_steps_and_the_dome_climb_to_the_castle_deck() {
        let mut w = fair();
        no_enemies(&mut w);
        // From the ledge in the hall, puff up the first step and climb it
        put(&mut w, 89.5, 65);
        pump(&mut w);
        assert_eq!(w.tile_at(91, 63), tile::PUFF_SOFT);
        put(&mut w, 92.0, 63);
        assert!((feet(&w) - 63.0).abs() < 0.05, "on the first step");
        // The second one, taut, throws you up through the hole in the deck
        pump(&mut w);
        pump(&mut w);
        assert_eq!(w.tile_at(94, 61), tile::PUFF_TAUT);
        put(&mut w, 95.0, 61);
        let mut top = feet(&w);
        for _ in 0..60 {
            idle(&mut w, 1);
            top = top.min(feet(&w));
        }
        assert!(top < DECK_ROW as f32 - 1.0, "above the deck: {}", top);
        // Steer onto the deck
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 40);
        idle(&mut w, 30);
        assert!((feet(&w) - DECK_ROW as f32).abs() < 0.05, "on the deck: {}", feet(&w));
    }

    const DECK_ROW: i32 = 56;

    #[test]
    fn a_balloon_rises_carrying_you_and_sinks_back_when_flat() {
        let mut w = fair();
        no_enemies(&mut w);
        let b = w.balloons[0];
        assert_eq!(b.stage, 0);
        w.player.x = b.x + 40.0;
        w.player.y = b.y - w.player.h;
        w.player.vy = 0.0;
        w.player.facing = 1.0;
        idle(&mut w, 4);
        assert_eq!(w.riding_balloon, Some(0));
        assert_eq!(w.pump_target[0] as u8, TARGET_BALLOON);
        pump(&mut w);
        assert_eq!(w.balloons[0].stage, 1);
        idle(&mut w, 30);
        assert!((w.balloons[0].y - b.y).abs() < 0.5, "puffy: it hovers");
        pump(&mut w);
        assert_eq!(w.balloons[0].stage, 2);
        idle(&mut w, 700);
        let top = w.balloons[0].high_y;
        assert!((w.balloons[0].y - top).abs() < 0.5, "at the top");
        assert!((w.player.y + w.player.h - top).abs() < 1.0, "it carried you up");
        assert_eq!(w.riding_balloon, Some(0));
        // Walk off onto the slide tower
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 30);
        assert!((feet(&w) - 44.0).abs() < 0.05 && w.pcx() > 135.0 * TS);
        // Called back down from the tower: the valve lets it sink
        w.player.facing = -1.0;
        put(&mut w, 135.5, 44);
        w.player.facing = -1.0;
        idle(&mut w, 1);
        valve(&mut w);
        valve(&mut w);
        assert_eq!(w.balloons[0].stage, 0);
        idle(&mut w, 700);
        assert!((w.balloons[0].y - b.low_y).abs() < 0.5, "back at the bottom");
        // Over-pumped, it shakes and goes back to puffy
        w.balloons[0].stage = 2;
        w.fair_target();
        let mut ev = Vec::new();
        w.player.x = w.balloons[0].x + 40.0;
        w.player.y = w.balloons[0].y - w.player.h;
        idle(&mut w, 3);
        w.pump_cool = 0;
        w.pump_tool(&mut ev);
        assert_eq!(w.balloons[0].wobble, WOBBLE);
        idle(&mut w, WOBBLE as usize + 2);
        assert_eq!(w.balloons[0].stage, 1);
    }

    #[test]
    fn a_tube_fills_the_pit_and_a_flat_tube_lets_you_slip_past() {
        let mut w = fair();
        no_enemies(&mut w);
        // A deflated tube in a gap is a pit
        put(&mut w, 68.5, WORKS);
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 30);
        assert!(feet(&w) > WORKS as f32 + 0.5, "fell in the pit");
        put(&mut w, 68.5, WORKS);
        assert_eq!(w.pump_target[0] as u8, TARGET_TUBE);
        pump(&mut w);
        for c in 70..79 {
            assert_eq!(w.tile_at(c, WORKS), tile::TUBE_SOFT);
        }
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 130);
        assert!(w.pcx() > 80.0 * TS, "across the gap: {}", w.pcx() / TS);
        assert!((feet(&w) - WORKS as f32).abs() < 0.05, "on the tube");
        // A puffy tube across the hall blocks it; flat, you walk past
        put(&mut w, 94.5, WORKS);
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 30);
        assert!(w.pcx() < 96.0 * TS);
        put(&mut w, 94.5, WORKS);
        valve(&mut w);
        assert_eq!(w.tile_at(96, WORKS - 2), tile::TUBE_FLAT);
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 60);
        assert!(w.pcx() > 99.0 * TS, "slipped past the tube: {}", w.pcx() / TS);
    }

    #[test]
    fn the_hatch_lid_opens_to_the_air_pump_works() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 52.0, G);
        assert!((feet(&w) - G as f32).abs() < 0.05, "standing on the lid");
        valve(&mut w);
        assert_eq!(w.tile_at(51, G), tile::TUBE_FLAT);
        idle(&mut w, 40);
        assert!(feet(&w) > G as f32 + 2.0, "down the hatch: {}", feet(&w));
    }

    #[test]
    fn you_sink_slowly_through_the_ball_pit_and_never_run_out_of_air() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 190.5, G);
        idle(&mut w, 20);
        assert!(w.player.swimming, "in the foam balls");
        let air = w.player.max_oxygen;
        let mut max_vy: f32 = 0.0;
        for _ in 0..300 {
            idle(&mut w, 1);
            max_vy = max_vy.max(w.player.vy);
        }
        assert!(max_vy <= 1.81, "sinks slowly: {}", max_vy);
        assert!(feet(&w) > G as f32 + 8.0, "at the bottom: {}", feet(&w));
        assert_eq!(w.player.oxygen, air, "plenty of air");
        // Swim back up
        for _ in 0..40 {
            press(&mut w, RealmInput { jump: true, ..Default::default() });
            for _ in 0..6 {
                w.player.invuln = 600;
                w.step(RealmInput { up: true, ..Default::default() }, 760.0, 360.0);
            }
        }
        assert!(feet(&w) < G as f32 + 2.0, "back up: {}", feet(&w));
    }

    #[test]
    fn balloon_hounds_pop_small_then_for_good() {
        let mut w = fair();
        let i = first(&w, EnemyKind::BalloonHound);
        let mut ev = Vec::new();
        let (w0, h0) = (w.enemies[i].w, w.enemies[i].h);
        w.damage_enemy(&mut ev, i, 2, 1.0);
        let e = &w.enemies[i];
        assert!(e.alive && e.state == 1, "small and running");
        assert!(e.w < w0 && e.h < h0);
        // A small one is harmless unless stomped
        let e = w.enemies[i].clone();
        w.player.x = e.x;
        w.player.y = e.y;
        w.player.vy = 0.0;
        assert!(w.fair_contact(&mut ev, i));
        w.enemies[i].hurt_timer = 0;
        w.damage_enemy(&mut ev, i, 2, 1.0);
        assert!(!w.enemies[i].alive);
        assert_eq!(w.hound_pops, 1);
        assert!(ev.iter().any(|e| matches!(e, RealmEvent::Sfx("balloon_pop"))));
    }

    #[test]
    fn jacks_pop_up_snakes_lash_and_balls_bounce() {
        let mut w = fair();
        no_enemies(&mut w);
        // A jack in its crate, shut until you come near
        let j = first(&w, EnemyKind::JackCrate);
        let (jx, jfoot) = (w.enemies[j].home_x, w.enemies[j].home_y + w.enemies[j].h);
        w.enemies[j].alive = true;
        put(&mut w, jx / TS - 8.0, (jfoot / TS) as i32);
        assert_eq!(w.enemies[j].state, 0);
        let mut ev = Vec::new();
        w.player.x = w.enemies[j].x;
        w.player.y = w.enemies[j].y - 2.0;
        w.player.vy = 0.0;
        assert!(w.fair_contact(&mut ev, j), "a shut crate is harmless");
        put(&mut w, jx / TS - 2.0, (jfoot / TS) as i32);
        assert_eq!(w.enemies[j].state, 1, "popped up");
        assert!((w.enemies[j].h - JACK_UP_H).abs() < 0.1);
        assert!((w.enemies[j].y + w.enemies[j].h - jfoot).abs() < 1.0, "still in its crate");
        idle(&mut w, 130);
        assert_eq!(w.enemies[j].state, 0, "back in its crate");
        // A streamer snake on the Midway pillar lashes you
        let s = w.enemies.iter().position(|e| e.kind == EnemyKind::StreamerSnake && e.home_x > 241.0 * TS && e.home_x < 242.0 * TS).unwrap();
        w.enemies[s].alive = true;
        put(&mut w, 237.5, G);
        let hp = w.player.hp;
        let mut lashed = false;
        for _ in 0..300 {
            w.player.invuln = 0;
            w.player.x = 237.5 * TS - w.player.w * 0.5;
            w.step(RealmInput::default(), 760.0, 360.0);
            if w.player.hp < hp {
                lashed = true;
                break;
            }
            w.player.hp = hp;
        }
        assert!(lashed, "the streamer tongue reached you");
        assert!(w.enemies[s].dir < 0.0, "it faces away from its wall");
        // A bouncing ball keeps bouncing
        put(&mut w, 300.0, G);
        let b = first(&w, EnemyKind::BouncyBall);
        w.enemies[b].alive = true;
        w.enemies[b].x = 290.0 * TS;
        w.enemies[b].y = 70.0 * TS;
        w.enemies[b].vy = 0.0;
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let x0 = w.enemies[b].x;
        for _ in 0..200 {
            idle(&mut w, 1);
            lo = lo.min(w.enemies[b].y);
            hi = hi.max(w.enemies[b].y);
        }
        assert!(hi - lo > 40.0, "it bounces");
        assert!((w.enemies[b].x - x0).abs() > 30.0, "and rolls");
        assert!(w.enemies[b].alive);
    }

    fn puff_fight() -> RealmWorld {
        let mut w = fair();
        no_enemies(&mut w);
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
        }
        put(&mut w, 312.0, G);
        idle(&mut w, 2);
        w
    }

    /// Waits for Grand Puff to sit dazed after a big bounce
    fn wait_dazed(w: &mut RealmWorld) {
        for _ in 0..1500 {
            idle(w, 1);
            if w.guardian.as_ref().unwrap().state == PUFF_DAZED {
                return;
            }
        }
        panic!("it never sat down");
    }

    /// Stands behind Grand Puff, by its tail valve
    fn to_the_tail(w: &mut RealmWorld) {
        let g = w.guardian.as_ref().unwrap().clone();
        let x = if w.puff_face > 0.0 { g.x - 4.0 - w.player.w } else { g.x + g.w + 4.0 };
        w.player.x = x;
        w.player.y = G as f32 * TS - w.player.h;
        w.player.vy = 0.0;
        w.player.facing = -w.puff_face;
        idle(w, 1);
    }

    #[test]
    fn stomping_grand_puff_only_bounces_you_and_the_valve_angers_it() {
        let mut w = puff_fight();
        let hp = w.guardian.as_ref().unwrap().hp;
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 2, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp, "an inflatable");
        // Land on its head
        let g = w.guardian.as_ref().unwrap().clone();
        w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
        w.player.y = g.y - w.player.h - 2.0;
        w.player.vy = 6.0;
        w.player.on_ground = false;
        idle(&mut w, 2);
        assert!(w.player.vy < -10.0, "bounced off: {}", w.player.vy);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
        // Pumping before it sits down does nothing
        wait_dazed(&mut w);
        let g = w.guardian.as_ref().unwrap().clone();
        // In front of it (not at the tail) the pump doesn't reach the valve
        let front = if w.puff_face > 0.0 { g.x + g.w + 4.0 } else { g.x - 4.0 - w.player.w };
        w.player.x = front;
        w.player.y = G as f32 * TS - w.player.h;
        idle(&mut w, 1);
        assert!(!w.near_valve());
        // Y at the valve: it hates that and bounces off at once
        to_the_tail(&mut w);
        assert!(w.near_valve());
        assert_eq!(w.pump_target[0] as u8, TARGET_VALVE);
        valve(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().state, PUFF_BIG, "angry bounce");
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
    }

    #[test]
    fn grand_puff_is_beaten_by_pumping_its_tail_valve_three_times() {
        let mut w = puff_fight();
        for n in 1..=3 {
            wait_dazed(&mut w);
            to_the_tail(&mut w);
            pump(&mut w);
            pump(&mut w);
            assert_eq!(w.guardian.as_ref().unwrap().polarity, 2, "two pumps in");
            pump(&mut w);
            let g = w.guardian.as_ref().unwrap();
            assert_eq!(g.hp, PUFF_HP - n, "a seam burst");
            assert_eq!(w.puff_bursts, n);
            if n < 3 {
                assert_eq!(g.state, PUFF_BURST);
                // It patches itself up and hops again, higher
                for _ in 0..200 {
                    idle(&mut w, 1);
                    if w.guardian.as_ref().unwrap().state == PUFF_REST {
                        break;
                    }
                }
                assert_eq!(w.guardian.as_ref().unwrap().state, PUFF_REST);
            }
        }
        let g = w.guardian.as_ref().unwrap();
        assert!(g.defeated);
        assert!(w.portal_open);
        assert!(HOP_V[2] > HOP_V[0] && BIG_V[2] > BIG_V[0] && REST[2] < REST[0], "higher and faster");
    }

    #[test]
    fn fury_rematch_grand_puff_bounces_twice_as_often_and_throws_confetti() {
        let mut w = puff_fight();
        for _ in 0..3 {
            wait_dazed(&mut w);
            to_the_tail(&mut w);
            for _ in 0..3 {
                pump(&mut w);
            }
        }
        assert!(w.guardian.as_ref().unwrap().defeated);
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
        assert!(g.active && !g.defeated && g.max_hp > PUFF_HP);
        // The first hop comes after half the rest
        let mut first_hop = 0;
        for f in 0..200 {
            idle(&mut w, 1);
            if w.guardian.as_ref().unwrap().state == PUFF_HOP {
                first_hop = f;
                break;
            }
        }
        assert!(first_hop > 0 && first_hop <= REST[0] as usize / 2 + 3, "hops at {}", first_hop);
        let mut confetti = false;
        for _ in 0..400 {
            idle(&mut w, 1);
            if w.projectiles.iter().any(|p| p.kind == ProjectileKind::Confetti) {
                confetti = true;
                break;
            }
        }
        assert!(confetti, "confetti bursts on landing");
        // Still beaten the same way
        for _ in 0..4 {
            wait_dazed(&mut w);
            to_the_tail(&mut w);
            for _ in 0..3 {
                pump(&mut w);
            }
            if w.guardian.as_ref().unwrap().defeated {
                break;
            }
        }
        assert!(w.guardian.as_ref().unwrap().defeated);
        assert!(!w.fury);
    }

    #[test]
    fn the_air_is_not_saved_and_goes_back_on_travel_and_respawn() {
        let mut w = fair();
        no_enemies(&mut w);
        put(&mut w, 45.5, G);
        valve(&mut w);
        assert_eq!(w.tile_at(47, 72), tile::PUFF_FLAT);
        w.balloons[0].stage = 2;
        w.balloons[0].y -= 100.0;
        let save = w.to_save_string();
        let mut w2 = build_realm_world(FAIR_LEVEL);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.tile_at(47, 72), tile::PUFF_SOFT, "loaded as built");
        assert_eq!(w2.fair_valves, 1);
        assert_eq!(w2.balloons[0].stage, 0);
        assert!(w.teleport_to_shrine(0));
        assert_eq!(w.tile_at(47, 72), tile::PUFF_SOFT, "travel puts the air back");
        assert_eq!(w.balloons[0].stage, 0);
        assert_eq!(w.balloons[0].y, w.balloons[0].start_y);
        put(&mut w, 45.5, G);
        valve(&mut w);
        assert_eq!(w.tile_at(47, 72), tile::PUFF_FLAT);
        w.player.hp = 1;
        w.player.invuln = 0;
        let mut ev = Vec::new();
        let x = w.player.x + 50.0;
        w.hurt_player(&mut ev, x);
        idle(&mut w, 400);
        assert_eq!(w.tile_at(47, 72), tile::PUFF_SOFT, "so does waking up at a shrine");
    }

    #[test]
    fn old_saves_without_fair_keys_load() {
        let mut w = fair();
        w.fair_pumps = 7;
        w.hound_pops = 3;
        let save = w.to_save_string();
        let stripped: String = save
            .split('\n')
            .filter(|l| !l.starts_with("feria="))
            .collect::<Vec<_>>()
            .join("\n");
        let mut w2 = build_realm_world(FAIR_LEVEL);
        assert!(w2.apply_save(&stripped));
        assert_eq!(w2.fair_pumps, 0);
        assert!(!w2.prize_booth_found);
        let mut w3 = build_realm_world(FAIR_LEVEL);
        assert!(w3.apply_save(&save));
        assert_eq!(w3.fair_pumps, 7);
        assert_eq!(w3.hound_pops, 3);
    }

    #[test]
    fn the_hidden_prize_booth_is_found_behind_the_cracked_wall() {
        let mut w = fair();
        no_enemies(&mut w);
        let (c0, r0, bw, bh) = PRIZE;
        assert_eq!(w.tile_at(c0 - 1, r0 + 1), tile::CRACKED);
        assert!(w.npcs.iter().any(|n| (c0..c0 + bw).contains(&((n.x / TS).floor() as i32))));
        put(&mut w, (c0 + 3) as f32, r0 + bh);
        assert!(w.prize_booth_found);
        assert!(w.to_step_json(&[], 760.0, 360.0).contains("\"prizeBoothFound\":true"));
    }

    #[test]
    fn pe_debug_sets_the_air_in_an_inflatable() {
        let mut w = fair();
        assert!(w.debug_inflate(47, 70, 0));
        assert_eq!(w.tile_at(48, 73), tile::PUFF_FLAT);
        assert!(w.debug_inflate(48, 71, 2));
        assert_eq!(w.tile_at(47, 70), tile::PUFF_TAUT);
        assert!(!w.debug_inflate(10, 70, 1), "not an inflatable");
        let json = w.to_step_json(&[], 760.0, 360.0);
        assert!(json.contains("\"pumpTarget\":[") && json.contains("\"balloons\":["));
        let h = crate::pe_create(FAIR_LEVEL as u32);
        assert_eq!(crate::pe_debug(h, 24, (47 << 16) | (70 << 2) | 2), 1);
        assert_eq!(crate::pe_debug(h, 24, (10 << 16) | (70 << 2) | 1), 0);
        assert_eq!(crate::pe_debug(h, 24, (47 << 16) | (70 << 2) | 3), 0);
        crate::pe_destroy(h);
        let h = crate::pe_create(0);
        assert_eq!(crate::pe_debug(h, 24, (47 << 16) | (70 << 2) | 1), 0, "only in the fair");
        crate::pe_destroy(h);
    }
    #[test]
    fn a_tube_bridge_and_a_dome_lead_over_the_balloon_arches() {
        let mut w = fair();
        no_enemies(&mut w);
        const ARCH: i32 = 34;
        put(&mut w, 170.5, ARCH);
        assert_eq!(w.tile_at(173, ARCH), tile::TUBE_FLAT);
        pump(&mut w);
        assert_eq!(w.tile_at(182, ARCH), tile::TUBE_SOFT, "the whole bridge puffs up");
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 135);
        assert!(w.pcx() > 183.0 * TS && (feet(&w) - ARCH as f32).abs() < 0.05, "over the bridge {} {}", w.pcx() / TS, feet(&w));
        put(&mut w, 184.5, ARCH);
        pump(&mut w);
        pump(&mut w);
        assert_eq!(w.tile_at(186, ARCH - 1), tile::DOME_TAUT);
        put(&mut w, 186.5, ARCH - 1);
        for _ in 0..12 {
            idle(&mut w, 1);
        }
        hold(&mut w, RealmInput { right: true, ..Default::default() }, 70);
        idle(&mut w, 30);
        assert!((feet(&w) - 25.0).abs() < 0.05 && w.pcx() > 189.0 * TS, "on the highest arch: {} {}", feet(&w), w.pcx() / TS);
    }
}
