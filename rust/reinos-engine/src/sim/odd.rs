// ============================================================================
// 3.54: what makes R-25 Pastel Reverie and R-26 the Humming Halls so strange.
//  - Wrong doors (▲): a lone door in a meadow or a door set in a wall takes
//    you out through another one, never the one it should. Dreaming (R-25) or
//    in the dark (R-26) they lead the other way round.
//  - The dream under the dream (R-25): keep X pressed as you close your eyes
//    and you sink deeper. Down there both layers are solid, you weigh almost
//    nothing and no critter can touch you, for ten seconds. You wake up with
//    a jolt that throws you into the air (X wakes you up sooner).
//  - The hole that keeps going (R-25): a shaft you fall through again and
//    again until it gets bored of you, or until you sink deeper.
//  - Slipping (R-26, Y): face a wall and you slip through it to whatever is
//    on the other side; with ▲ or ▼, through the ceiling or the floor. Whole
//    rooms can only be reached that way.
//  - The shy hallway (R-26): its last door keeps its distance while you walk
//    towards it. Walk away and it lets you catch up.
//  - The Tenant (R-26): stay in the dark and someone very tall, with a
//    lampshade for a head, comes closer while you look the other way. He only
//    wants the lights back on.
//  - Oddities: eight strange things to find in each of the two realms. Only
//    which ones you've seen and a few counters are saved (key `raro`).
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// Oddities to find in each of the two realms, and the orbs each one pays
pub const ODDITIES: usize = 8;
pub const ODD_ORBS: i32 = 25;

/// Frames X has to stay pressed, how long the deep dream lasts, its gravity
/// and the speed of the jolt you wake up with
pub const DEEP_HOLD: i32 = 30;
pub const DEEP_TIME: i32 = 600;
pub const DEEP_GRAVITY: f32 = 0.4;
pub const JOLT_V: f32 = 16.5;

/// The hole that keeps going: its columns, the row you fall back from, how
/// many rows (it repeats every few rows) and after how many times it lets go
pub const HOLE_L: i32 = 236;
pub const HOLE_R: i32 = 241;
pub const HOLE_TOP: i32 = 8;
pub const HOLE_END: i32 = 52;
pub const HOLE_WRAP: i32 = 40;
pub const HOLE_SPAN: i32 = 16;
pub const HOLE_TIMES: i32 = 6;

/// Slipping: the thickest wall, how high a ceiling can be and frames between
/// two slips
pub const SLIP_MAX: i32 = 7;
pub const SLIP_AIR: i32 = 8;
pub const SLIP_COOL: i32 = 24;

/// The shy hallway: its columns and rows; walking right past SHY_R takes you
/// SHY_BACK columns back, walking left past SHY_L takes you SHY_ON columns on
/// (it looks the same every LOOP_PERIOD columns)
pub const SHY_C0: i32 = 84;
pub const SHY_C1: i32 = 182;
pub const SHY_TOP: i32 = 26;
pub const SHY_FLOOR: i32 = 31;
pub const SHY_L: i32 = 98;
pub const SHY_R: i32 = 136;
pub const SHY_BACK: i32 = 32;
pub const SHY_ON: i32 = 56;

/// The Tenant: frames in the dark before he comes, how far away he appears,
/// his speed while you look away and how close he gets
pub const TENANT_WAIT: i32 = 300;
pub const TENANT_FAR: f32 = 230.0;
pub const TENANT_SPEED: f32 = 1.5;
pub const TENANT_NEAR: f32 = 30.0;

/// A wrong door: column, foot row and the doors it leads to with your eyes
/// open (or the lights on) and closed (or off)
pub struct OddDoor {
    pub c: i32,
    pub r: i32,
    pub next: usize,
    pub back: usize,
}

const fn door(c: i32, r: i32, next: usize, back: usize) -> OddDoor {
    OddDoor { c, r, next, back }
}

pub const REVERIE_DOORS: [OddDoor; 9] = [
    door(50, 74, 1, 8),  // Lilac Village
    door(85, 41, 2, 0),  // the hanging street
    door(79, 60, 3, 1),  // the ledge of the Stairway Field
    door(230, 8, 4, 2),  // on top of the hole that keeps going
    door(226, 74, 5, 3), // Sunny Pools
    door(199, 40, 6, 4), // the pool with nothing under it
    door(274, 74, 7, 5), // the Hallway of Doors
    door(300, 22, 8, 6), // the meadow with two moons
    door(290, 74, 0, 7), // the Hallway of Doors
];

pub const HALLS_DOORS: [OddDoor; 10] = [
    door(54, 74, 1, 9),   // the Wallpaper Hall
    door(85, 51, 2, 0),   // the indoor meadow
    door(252, 74, 3, 1),  // the Stockroom
    door(191, 51, 4, 2),  // the office on the ceiling
    door(123, 63, 5, 3),  // the Looping Hallway (all its doors are this one)
    door(88, 31, 4, 4),   // the shy hallway (all its doors but the last)
    door(178, 31, 7, 7),  // its last door
    door(265, 49, 8, 6),  // the meeting
    door(304, 74, 9, 7),  // the Empty Garage
    door(24, 86, 0, 8),   // the break room, again
];

/// Rooms and places that count as an oddity: (bit, column, row, width, height)
type Spot = (usize, i32, i32, i32, i32);
const REVERIE_SPOTS: [Spot; 4] = [
    (2, 82, 36, 45, 5),
    (4, 171, 34, 32, 13),
    (5, 296, 12, 38, 10),
    (6, 95, 71, 4, 3),
];
const HALLS_SPOTS: [Spot; 5] = [
    (1, 82, 46, 41, 5),
    (2, 188, 46, 49, 5),
    (3, 262, 40, 37, 9),
    (5, 50, 62, 6, 2),
    (6, 5, 79, 24, 7),
];

const REVERIE_ODD: [&str; ODDITIES] = [
    "ODDITY {}/8 • A DREAM UNDER THE DREAM",
    "ODDITY {}/8 • THE DOOR THAT WAS WRONG",
    "ODDITY {}/8 • THE STREET THAT HANGS",
    "ODDITY {}/8 • THE HOLE THAT KEEPS GOING",
    "ODDITY {}/8 • THE POOL WITH NOTHING UNDER IT",
    "ODDITY {}/8 • THE MEADOW WITH TWO MOONS",
    "ODDITY {}/8 • THE CALL WAS FROM YOU",
    "ODDITY {}/8 • THE SUN NOTICED YOU",
];
const HALLS_ODD: [&str; ODDITIES] = [
    "ODDITY {}/8 • THE INSIDE OF A WALL",
    "ODDITY {}/8 • THE MEADOW INDOORS",
    "ODDITY {}/8 • THE OFFICE ON THE CEILING",
    "ODDITY {}/8 • THE MEETING ABOUT YOU",
    "ODDITY {}/8 • THE HALLWAY THAT IS SHY",
    "ODDITY {}/8 • THE EVEN SMALLER ROOM",
    "ODDITY {}/8 • THE BREAK ROOM, AGAIN",
    "ODDITY {}/8 • THE TENANT",
];

/// Bits of the oddities that aren't places
pub const ODD_DEEP: usize = 0;
pub const ODD_DOOR: usize = 1;
pub const ODD_HOLE: usize = 3;
pub const ODD_SUN: usize = 7;
pub const ODD_SLIP: usize = 0;
pub const ODD_SHY: usize = 4;
pub const ODD_TENANT: usize = 7;
/// Blinks before the sun looks back at you
pub const SUN_BLINKS: i32 = 12;

impl RealmWorld {
    pub fn is_odd(&self) -> bool {
        matches!(self.realm, RealmId::Reverie | RealmId::Halls)
    }

    /// Finds oddity `bit` of this realm (once)
    pub(super) fn find_oddity(&mut self, events: &mut Vec<RealmEvent>, bit: usize) {
        if self.odd_seen & (1 << bit) != 0 {
            return;
        }
        self.odd_seen |= 1 << bit;
        let list = if self.realm == RealmId::Reverie { &REVERIE_ODD } else { &HALLS_ODD };
        let n = self.odd_seen.count_ones();
        self.show_hint(&list[bit].replace("{}", &n.to_string()), 330);
        self.orbs += ODD_ORBS;
        self.score += 500;
        let (x, y) = (self.pcx(), self.player.y);
        self.text(x, y - 26.0, &format!("+{} ●", ODD_ORBS), fxc::PINK);
        self.fx(fxk::SPARKLE, x, y, fxc::PINK, 16);
        events.extend([RealmEvent::Sfx("oddity"), RealmEvent::Haptic("success")]);
    }

    /// Moves you somewhere else at once (doors and slips)
    fn odd_move(&mut self, x: f32, y: f32) {
        self.fail_trial();
        self.fishing = None;
        let p = &mut self.player;
        p.x = x;
        p.y = y;
        p.vx = 0.0;
        p.vy = 0.0;
        p.on_ground = false;
        p.slamming = false;
        p.dash_timer = 0;
        p.drill_up = 0;
        p.climbing = false;
        p.stuck = StuckState::None;
        p.invuln = p.invuln.max(30);
        p.last_safe_x = x;
        p.last_safe_y = y;
    }

    // ------------------------------------------------------------------
    // Wrong doors
    // ------------------------------------------------------------------

    fn odd_doors(&self) -> &'static [OddDoor] {
        match self.realm {
            RealmId::Reverie => &REVERIE_DOORS,
            RealmId::Halls => &HALLS_DOORS,
            _ => &[],
        }
    }

    /// The wrong door you stand at, if ▲ would open it
    pub fn odd_door_at(&self) -> Option<usize> {
        if !self.is_odd() || !self.player.on_ground || self.home.inside >= 0 || self.player.swimming {
            return None;
        }
        let (x, foot) = (self.pcx(), self.player.y + self.player.h);
        let list = self.odd_doors();
        let near = |c: i32, r: i32| (c as f32 * TS + TS * 0.5 - x).abs() < 22.0 && (r as f32 * TS - foot).abs() < 8.0;
        if let Some(i) = list.iter().position(|d| near(d.c, d.r)) {
            return Some(i);
        }
        if self.realm != RealmId::Halls {
            return None;
        }
        // The hallways repeat: every one of their doors is the same door
        let c = (x / TS).floor() as i32;
        let row = (foot / TS).round() as i32;
        let hall = |c0: i32, c1: i32, r: i32, i: usize| {
            let dc = (c - list[i].c).rem_euclid(super::halls::LOOP_PERIOD);
            (row == r && (c0..=c1).contains(&c) && dc == 0).then_some(i)
        };
        hall(
            super::halls::LOOP_L - super::halls::LOOP_PAD,
            super::halls::LOOP_R + super::halls::LOOP_PAD,
            super::halls::LOOP_FLOOR,
            4,
        )
        .or_else(|| hall(SHY_C0, 160, SHY_FLOOR, 5))
    }

    /// ▲ at a wrong door: you come out of another one
    pub(super) fn open_odd_door(&mut self, events: &mut Vec<RealmEvent>) -> bool {
        let Some(i) = self.odd_door_at() else {
            return false;
        };
        if self.guardian.as_ref().is_some_and(|g| g.active && !g.defeated && (g.x - self.player.x).abs() < 700.0)
            || self.active_brawl.is_some()
            || self.fury
        {
            self.show_hint("The door won't open in the middle of a fight", 160);
            events.push(RealmEvent::Sfx("goal_locked"));
            return true;
        }
        let list = self.odd_doors();
        let other = if self.eyes_closed || self.lights_off { list[i].back } else { list[i].next };
        let d = &list[other];
        let (x, y) = (d.c as f32 * TS + TS * 0.5, d.r as f32 * TS);
        let (w, h) = (self.player.w, self.player.h);
        self.odd_move(x - w * 0.5, y - h);
        self.player.on_ground = true;
        self.camera_x = self.pcx() - 320.0;
        self.camera_y = self.pcy() - 190.0;
        self.wrong_doors += 1;
        self.fx(fxk::RING, x, y - 20.0, fxc::CREAM, 16);
        events.extend([RealmEvent::Sfx("wrong_door"), RealmEvent::Haptic("medium")]);
        if self.realm == RealmId::Reverie {
            self.find_oddity(events, ODD_DOOR);
        }
        true
    }

    // ------------------------------------------------------------------
    // R-25: the dream under the dream, and the hole that keeps going
    // ------------------------------------------------------------------

    /// Sinks you into the deep dream: the waking layer turns solid too
    pub fn sink_deeper(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Reverie || !self.eyes_closed || self.deep > 0 {
            return;
        }
        self.deep = DEEP_TIME;
        self.deep_hold = -1;
        self.deep_dreams += 1;
        for idx in 0..self.cols * self.play_rows() {
            if self.tiles[idx] != tile::WAKE_FAINT {
                continue;
            }
            if self.player_overlaps_cell(idx) {
                self.blink_pending.push(idx);
            } else {
                self.set_tile((idx % self.cols) as i32, (idx / self.cols) as i32, tile::WAKE_SOLID);
            }
        }
        let (x, y) = (self.pcx(), self.pcy());
        self.fx(fxk::RING, x, y, fxc::PURPLE, 24);
        events.extend([RealmEvent::Sfx("deep_in"), RealmEvent::Haptic("heavy")]);
        self.find_oddity(events, ODD_DEEP);
    }

    /// Wakes you up from the deep dream with a jolt
    pub(super) fn deep_wake(&mut self, events: &mut Vec<RealmEvent>) {
        if self.deep <= 0 {
            return;
        }
        self.set_eyes(events, false, false);
        if !self.player.swimming && !self.player.climbing && self.home.inside < 0 {
            let p = &mut self.player;
            p.vy = -JOLT_V;
            p.on_ground = false;
            p.coyote = 0;
            p.jump_rising = false;
            p.slamming = false;
            p.stuck = StuckState::None;
            p.invuln = p.invuln.max(40);
        }
        let (x, y) = (self.pcx(), self.player.y + self.player.h);
        self.fx(fxk::BURST, x, y, fxc::PINK, 18);
        self.shake = self.shake.max(5.0);
        events.extend([RealmEvent::Sfx("deep_out"), RealmEvent::Haptic("heavy")]);
    }

    fn update_deep(&mut self, events: &mut Vec<RealmEvent>) {
        if self.deep > 0 {
            self.deep -= 1;
            if self.deep == 0 {
                self.deep = 1;
                self.deep_wake(events);
            }
        } else if self.deep_hold >= 0 {
            // X still pressed since your eyes closed (`prev_fire` is this step's)
            if self.eyes_closed && self.prev_fire && self.home.inside < 0 {
                self.deep_hold += 1;
                if self.deep_hold >= DEEP_HOLD {
                    self.sink_deeper(events);
                }
            } else {
                self.deep_hold = -1;
            }
        }
    }

    fn update_hole(&mut self, events: &mut Vec<RealmEvent>) {
        let c = (self.pcx() / TS).floor() as i32;
        let inside = (HOLE_L..=HOLE_R).contains(&c)
            && self.player.y > HOLE_TOP as f32 * TS
            && self.player.y < HOLE_END as f32 * TS;
        if !inside {
            if self.hole_trips > 0 && self.player.on_ground {
                self.hole_trips = 0;
            }
            return;
        }
        if self.player.y < HOLE_WRAP as f32 * TS || self.player.vy <= 0.0 || self.deep > 0 || self.hole_trips >= HOLE_TIMES {
            return;
        }
        // It looks exactly the same up there: you never stop falling
        let span = HOLE_SPAN as f32 * TS;
        self.player.y -= span;
        self.camera_y -= span;
        self.hole_trips += 1;
        match self.hole_trips {
            2 => self.find_oddity(events, ODD_HOLE),
            HOLE_TIMES => self.show_hint("The hole got bored of you", 240),
            _ => {}
        }
        events.push(RealmEvent::Sfx("loop_hum"));
    }

    // ------------------------------------------------------------------
    // R-26: slipping through walls
    // ------------------------------------------------------------------

    /// Can you slip through cell (c, r)? Not through bedrock or past the map
    fn slippable(&self, c: i32, r: i32) -> bool {
        c > 0
            && r > 0
            && c < self.cols as i32 - 1
            && r < self.play_rows() as i32 - 1
            && self.tile_at(c, r) != tile::BEDROCK
    }

    fn open_box(&self, c0: i32, c1: i32, r0: i32, r1: i32) -> bool {
        (c0..=c1).all(|c| (r0..=r1).all(|r| self.slippable(c, r) && !self.solid_at(c, r)))
    }

    /// Where slipping towards (dx, dy) would leave you (top left corner)
    fn slip_target(&self, dx: i32, dy: i32) -> Result<(f32, f32), &'static str> {
        let p = &self.player;
        let (w, h) = (p.w, p.h);
        let (l, rr) = (((p.x + 1.0) / TS).floor() as i32, ((p.x + w - 1.0) / TS).floor() as i32);
        let (t, b) = (((p.y + 2.0) / TS).floor() as i32, ((p.y + h - 2.0) / TS).floor() as i32);
        const NOTHING: &str = "NOTHING BEHIND IT";
        if dx != 0 {
            let edge = if dx > 0 { ((p.x + w + 10.0) / TS).floor() as i32 } else { ((p.x - 10.0) / TS).floor() as i32 };
            if !(t..=b).any(|r| self.solid_at(edge, r)) {
                return Err("");
            }
            for k in 1..=SLIP_MAX {
                let c = edge + dx * k;
                if !self.slippable(c, b) {
                    break;
                }
                if self.open_box(c, c, t, b) {
                    return Ok((c as f32 * TS + (TS - w) * 0.5, p.y));
                }
            }
            return Err(NOTHING);
        }
        // Up or down you slip along the column of your centre
        let c = (self.pcx() / TS).floor() as i32;
        let x = c as f32 * TS + (TS - w) * 0.5;
        let _ = (l, rr);
        if dy > 0 {
            if !p.on_ground {
                return Err("");
            }
            let floor = ((p.y + h + 2.0) / TS).floor() as i32;
            for k in 1..=SLIP_MAX {
                if !self.slippable(c, floor + k) {
                    break;
                }
                if self.open_box(c, c, floor + k, floor + k) {
                    return Ok((x, (floor + k) as f32 * TS + 1.0));
                }
            }
        } else {
            let Some(ceil) = (0..=SLIP_AIR).map(|k| t - 1 - k).find(|&r| self.solid_at(c, r)) else {
                return Err("THE CEILING IS TOO HIGH");
            };
            for k in 1..=SLIP_MAX {
                if !self.slippable(c, ceil - k) {
                    break;
                }
                if self.open_box(c, c, ceil - k, ceil - k) {
                    // You come up standing on it
                    return Ok((x, (ceil - k + 1) as f32 * TS - h));
                }
            }
        }
        Err(NOTHING)
    }

    /// Y with ▲, ▼ or facing a wall: slips through it. Returns false when
    /// there is nothing to slip through (then Y is the chalk)
    pub(super) fn slip_tool(&mut self, events: &mut Vec<RealmEvent>, up: bool, down: bool) -> bool {
        let (dx, dy) = if up {
            (0, -1)
        } else if down {
            (0, 1)
        } else {
            (if self.player.facing < 0.0 { -1 } else { 1 }, 0)
        };
        if self.player.swimming {
            return false;
        }
        match self.slip_target(dx, dy) {
            Ok((x, y)) => {
                let (ox, oy) = (self.pcx(), self.pcy());
                self.fx(fxk::DUST, ox, oy, fxc::CREAM, 14);
                self.odd_move(x, y);
                self.chalk_cool = SLIP_COOL;
                self.slip_time = 16;
                self.slips += 1;
                let (nx, ny) = (self.pcx(), self.pcy());
                self.fx(fxk::RING, nx, ny, fxc::CREAM, 16);
                events.extend([RealmEvent::Sfx("slip"), RealmEvent::Haptic("medium")]);
                self.find_oddity(events, ODD_SLIP);
                true
            }
            // A plain Y next to a solid wall still draws a mark on it
            Err(why) if dy != 0 && !why.is_empty() => {
                let (x, y) = (self.pcx(), self.player.y - 12.0);
                self.text(x, y, why, fxc::WHITE);
                events.push(RealmEvent::Sfx("goal_locked"));
                true
            }
            Err(_) => false,
        }
    }

    fn update_shy(&mut self, events: &mut Vec<RealmEvent>) {
        let foot = self.player.y + self.player.h;
        let row = ((foot - 1.0) / TS).floor() as i32;
        if !(SHY_TOP..SHY_FLOOR).contains(&row) {
            self.shy_trips = 0;
            return;
        }
        let c = self.pcx() / TS;
        let jump = if self.player.vx > 0.0 && c >= SHY_R as f32 && c < (SHY_R + 4) as f32 {
            self.shy_trips += 1;
            if self.shy_trips == 2 {
                self.show_hint("The door at the end keeps its distance. Maybe it's shy: don't walk at it", 300);
            }
            -SHY_BACK
        } else if self.player.vx < 0.0 && c <= SHY_L as f32 && c > (SHY_L - 4) as f32 {
            self.find_oddity(events, ODD_SHY);
            SHY_ON
        } else {
            return;
        };
        let dx = jump as f32 * TS;
        self.player.x += dx;
        self.player.last_safe_x += dx;
        self.camera_x += dx;
        events.push(RealmEvent::Sfx("loop_hum"));
    }

    fn update_tenant(&mut self, events: &mut Vec<RealmEvent>) {
        let busy = self.guardian.as_ref().is_some_and(|g| g.active && !g.defeated) || self.active_brawl.is_some();
        if !self.lights_off || self.home.inside >= 0 || busy {
            self.tenant_time = 0;
            self.tenant_x = None;
            return;
        }
        let px = self.pcx();
        let foot = self.player.y + self.player.h;
        let Some(x) = self.tenant_x else {
            self.tenant_time += 1;
            if self.tenant_time >= TENANT_WAIT && self.player.on_ground {
                // He is always behind you first
                self.tenant_x = Some(px - self.player.facing.signum() * TENANT_FAR);
                self.tenant_y = foot;
                events.push(RealmEvent::Sfx("tenant"));
            }
            return;
        };
        // He walks along your floor, wherever that is, and only unwatched
        if self.player.on_ground {
            self.tenant_y += (foot - self.tenant_y).clamp(-6.0, 6.0);
        }
        let side = if px > x { 1.0 } else { -1.0 };
        let watched = self.player.facing * side < 0.0;
        if !watched {
            self.tenant_x = Some(x + side * TENANT_SPEED);
        }
        if (px - x).abs() > 520.0 {
            // You left him behind: he starts over
            self.tenant_x = None;
            self.tenant_time = TENANT_WAIT / 2;
            return;
        }
        if (px - x).abs() < TENANT_NEAR && (foot - self.tenant_y).abs() < 40.0 {
            self.tenant_x = None;
            self.tenant_time = 0;
            self.set_lights(events, false, true);
            let ty = self.player.y;
            self.text(px, ty - 40.0, "SOME OF US ARE TRYING TO SLEEP", fxc::CREAM);
            self.find_oddity(events, ODD_TENANT);
        }
    }

    // ------------------------------------------------------------------

    /// Everything strange back to normal (fast travel and respawns)
    pub(crate) fn odd_reset(&mut self) {
        self.deep = 0;
        self.deep_hold = -1;
        self.hole_trips = 0;
        self.shy_trips = 0;
        self.slip_time = 0;
        self.tenant_time = 0;
        self.tenant_x = None;
    }

    pub(super) fn update_odd(&mut self, events: &mut Vec<RealmEvent>) {
        if !self.is_odd() {
            return;
        }
        self.slip_time = (self.slip_time - 1).max(0);
        let spots: &[Spot] = if self.realm == RealmId::Reverie {
            self.update_deep(events);
            self.update_hole(events);
            if self.blinks >= SUN_BLINKS && !self.eyes_closed && self.pcy() < 75.0 * TS && self.home.inside < 0 {
                self.find_oddity(events, ODD_SUN);
            }
            &REVERIE_SPOTS
        } else {
            self.update_shy(events);
            self.update_tenant(events);
            &HALLS_SPOTS
        };
        let (c, r) = ((self.pcx() / TS).floor() as i32, (self.pcy() / TS).floor() as i32);
        let here = spots
            .iter()
            .find(|s| (s.1..s.1 + s.3).contains(&c) && (s.2..s.2 + s.4).contains(&r) && self.odd_seen & (1 << s.0) == 0)
            .map(|s| s.0);
        if let Some(bit) = here {
            self.find_oddity(events, bit);
        }
    }

    /// Are you in one of the strange places? (they have their own music)
    pub fn odd_place(&self) -> bool {
        if !self.is_odd() || self.home.inside >= 0 {
            return false;
        }
        if self.deep > 0 {
            return true;
        }
        let (c, r) = ((self.pcx() / TS).floor() as i32, (self.pcy() / TS).floor() as i32);
        if self.realm == RealmId::Reverie {
            return r < 47;
        }
        r < 55 && !(300..=360).contains(&c)
            || HALLS_SPOTS[3..].iter().any(|s| (s.1..s.1 + s.3).contains(&c) && (s.2..s.2 + s.4).contains(&r))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    const NONE: RealmInput = RealmInput {
        left: false,
        right: false,
        up: false,
        down: false,
        jump: false,
        run: false,
        fire: false,
        spin: false,
        build: false,
        assist: false,
        rebuild: false,
        smash: false,
    };

    fn hold(w: &mut RealmWorld, i: RealmInput, n: usize) {
        for _ in 0..n {
            w.step(i, 640.0, 360.0);
        }
    }

    /// Stands on the floor of (c, foot row) with nobody around
    fn put(w: &mut RealmWorld, c: i32, r: i32) {
        w.player.x = c as f32 * TS + (TS - w.player.w) * 0.5;
        w.player.y = r as f32 * TS - w.player.h;
        w.player.vx = 0.0;
        w.player.vy = 0.0;
        w.player.invuln = 0;
        hold(w, NONE, 30);
    }

    fn realm(level: usize) -> RealmWorld {
        let mut w = build_realm_world(level);
        w.enemies.iter_mut().for_each(|e| {
            e.alive = false;
            e.respawn_timer = i32::MAX / 2;
        });
        w
    }

    fn at(w: &RealmWorld) -> (i32, i32) {
        ((w.pcx() / TS).floor() as i32, ((w.player.y + w.player.h) / TS).round() as i32)
    }

    fn up() -> RealmInput {
        RealmInput { up: true, ..NONE }
    }

    #[test]
    fn every_wrong_door_stands_on_firm_ground_and_none_is_a_dead_end() {
        for (level, list) in [(24, &REVERIE_DOORS[..]), (25, &HALLS_DOORS[..])] {
            let mut w = realm(level);
            for (i, d) in list.iter().enumerate() {
                assert!(
                    w.decor.iter().any(|x| matches!(x.kind, DecorKind::LoneDoor | DecorKind::WallDoor)
                        && (x.x / TS).floor() as i32 == d.c
                        && (x.y / TS).round() as i32 == d.r),
                    "R-{} door {i} is drawn",
                    level + 1
                );
                put(&mut w, d.c, d.r);
                assert_eq!(at(&w), (d.c, d.r), "R-{} door {i}", level + 1);
                assert_eq!(w.odd_door_at(), Some(i));
                hold(&mut w, up(), 1);
                hold(&mut w, NONE, 20);
                assert_eq!(at(&w), (list[d.next].c, list[d.next].r), "R-{} through door {i}", level + 1);
                // Dreaming, or in the dark, they lead somewhere else
                put(&mut w, d.c, d.r);
                let mut ev = Vec::new();
                w.set_eyes(&mut ev, true, false);
                w.set_lights(&mut ev, true, false);
                hold(&mut w, up(), 1);
                hold(&mut w, NONE, 20);
                assert_eq!(at(&w), (list[d.back].c, list[d.back].r), "R-{} back through door {i}", level + 1);
                w.set_eyes(&mut ev, false, false);
                w.set_lights(&mut ev, false, false);
            }
            // From the first door you get to see every one of them
            let mut seen = vec![false; list.len()];
            let mut todo = vec![0];
            while let Some(i) = todo.pop() {
                if !std::mem::replace(&mut seen[i], true) {
                    todo.extend([list[i].next, list[i].back]);
                }
            }
            // (the last door of the shy hallway is reached on foot)
            seen.iter().enumerate().for_each(|(i, s)| assert!(*s, "R-{} door {i} can be reached", level + 1));
        }
    }

    #[test]
    fn holding_x_sinks_you_into_the_deep_dream_and_a_jolt_wakes_you() {
        let mut w = realm(24);
        put(&mut w, 90, 74);
        let x = RealmInput { fire: true, ..NONE };
        // A short press only blinks
        hold(&mut w, x, 5);
        hold(&mut w, NONE, 60);
        assert!(w.eyes_closed && w.deep == 0);
        hold(&mut w, x, 1);
        hold(&mut w, NONE, 20);
        assert!(!w.eyes_closed);
        hold(&mut w, x, DEEP_HOLD as usize + 5);
        assert!(w.eyes_closed && w.deep > 0 && w.odd_seen & 1 == 1);
        let count = |w: &RealmWorld, t: u8| w.tiles.iter().filter(|&&v| v == t).count();
        assert_eq!((count(&w, tile::DREAM_FAINT), count(&w, tile::WAKE_FAINT)), (0, 0), "both layers are solid");
        // You weigh almost nothing down there
        hold(&mut w, NONE, 5);
        let top = |w: &mut RealmWorld, i: RealmInput| {
            let y0 = w.player.y;
            let mut best = y0;
            for _ in 0..120 {
                w.step(i, 640.0, 360.0);
                best = best.min(w.player.y);
            }
            (y0 - best) / TS
        };
        let high = top(&mut w, RealmInput { jump: true, ..NONE });
        assert!(high > 6.0, "a deep jump goes {high} tiles up");
        // X wakes you up with a jolt; so does the time running out
        put(&mut w, 90, 74);
        w.step(x, 640.0, 360.0);
        assert!(!w.eyes_closed && w.deep == 0 && w.player.vy < -14.0);
        assert!(count(&w, tile::WAKE_FAINT) == 0 && count(&w, tile::DREAM_SOLID) == 0);
        put(&mut w, 90, 74);
        hold(&mut w, x, DEEP_HOLD as usize + 5);
        let high = top(&mut w, NONE);
        assert!(high < 0.1 && w.deep > 0);
        w.deep = 2;
        let high = top(&mut w, NONE);
        assert!(high > 7.0 && !w.eyes_closed, "the jolt throws you {high} tiles up");
    }

    #[test]
    fn nobody_follows_you_into_the_deep_dream() {
        let mut w = build_realm_world(24);
        let mut ev = Vec::new();
        w.set_eyes(&mut ev, true, false);
        w.sink_deeper(&mut ev);
        let own = |w: &RealmWorld| (0..w.enemies.len()).filter(|&i| w.enemies[i].alive).all(|i| w.reverie_faint(i));
        assert!(own(&w));
        w.deep = 0;
        assert!(!own(&w));
    }

    #[test]
    fn the_hole_keeps_going_until_it_gets_bored() {
        let fall = |deep: bool| {
            let mut w = realm(24);
            put(&mut w, 230, 8);
            w.player.x = 239.0 * TS;
            if deep {
                let mut ev = Vec::new();
                w.set_eyes(&mut ev, true, false);
                w.sink_deeper(&mut ev);
            }
            let mut n = 0;
            while !(w.player.on_ground && w.player.y > 60.0 * TS) {
                hold(&mut w, NONE, 1);
                n += 1;
                assert!(n < 1500, "it lets go in the end");
            }
            (n, w.odd_seen & (1 << ODD_HOLE) != 0, at(&w))
        };
        let (long, seen, end) = fall(false);
        let (short, unseen, _) = fall(true);
        assert!(seen && !unseen && long > short + 60, "{long} {short}");
        assert_eq!(end, (239, 74));
    }

    #[test]
    fn you_slip_through_ceilings_floors_and_walls() {
        let mut w = realm(25);
        // (from, up or down, where you come out)
        for (c, r, dy, out) in [
            (100, 63, -1, 51), // the Looping Hallway -> the meadow indoors
            (100, 51, 1, 63),
            (52, 74, -1, 64), // the Wallpaper Hall -> the even smaller room
            (52, 64, 1, 74),
            (20, 74, 1, 86), // the Break Room -> the break room, again
            (20, 86, -1, 74),
            (240, 65, -1, 0), // nothing over there
            (230, 68, -1, 0),
            (270, 59, -1, 0),
            (263, 59, -1, 49), // the Stockroom's top shelf -> the meeting
            (270, 49, 1, 62),
            (225, 51, 1, 74), // the office -> the Pool Rooms (into the water)
        ] {
            put(&mut w, c, r);
            hold(&mut w, NONE, 30);
            if at(&w).1 != r {
                continue;
            }
            let i = if dy < 0 { up() } else { RealmInput { down: true, ..NONE } };
            hold(&mut w, i, 1);
            hold(&mut w, RealmInput { spin: true, ..i }, 1);
            hold(&mut w, NONE, 120);
            if out == 0 {
                assert_eq!(at(&w).1, r, "({c}, {r})");
            } else {
                assert!((at(&w).1 - out).abs() <= 5, "({c}, {r}) -> {:?}, not {out}", at(&w));
            }
        }
        assert!(w.slips >= 7 && w.odd_seen & 1 == 1, "{}", w.slips);
        // Walls, both ways
        for (c, face, out) in [(203, 1.0, 207), (207, -1.0, 203)] {
            put(&mut w, c, 74);
            hold(&mut w, RealmInput { right: face > 0.0, left: face < 0.0, ..NONE }, 25);
            w.chalk_cool = 0;
            hold(&mut w, RealmInput { spin: true, ..NONE }, 1);
            assert_eq!(at(&w), (out, 74), "through the wall from {c}");
        }
        put(&mut w, 82, 51);
        w.player.facing = -1.0;
        w.chalk_cool = 0;
        let marks = w.chalk_marks.len();
        hold(&mut w, RealmInput { spin: true, ..NONE }, 1);
        assert_eq!(w.chalk_marks.len(), marks + 1, "nothing behind it: Y leaves a mark");
        // Never out of the map, whatever you try
        put(&mut w, 2, 74);
        w.player.facing = -1.0;
        w.chalk_cool = 0;
        hold(&mut w, RealmInput { spin: true, ..NONE }, 1);
        assert!(w.player.x > TS);
    }

    #[test]
    fn you_always_slip_somewhere_you_can_leave() {
        // From every floor of the realm, both ways: you never end up inside a wall
        let mut w = realm(25);
        for r in 3..88 {
            for c in 2..378 {
                if !w.solid_at(c, r) || w.solid_at(c, r - 1) {
                    continue;
                }
                w.player.x = c as f32 * TS + (TS - w.player.w) * 0.5;
                w.player.y = r as f32 * TS - w.player.h;
                w.player.on_ground = true;
                for (dx, dy) in [(0, -1), (0, 1), (1, 0), (-1, 0)] {
                    if let Ok((x, y)) = w.slip_target(dx, dy) {
                        let (l, t) = ((x / TS).floor() as i32, (y / TS).floor() as i32);
                        let (rr, b) = (((x + w.player.w - 1.0) / TS).floor() as i32, ((y + w.player.h - 1.0) / TS).floor() as i32);
                        assert!((l..=rr).all(|c| (t..=b).all(|r| !w.solid_at(c, r))), "({c}, {r}) {dx} {dy}");
                        assert!(t > 0 && b < w.play_rows() as i32 - 1);
                    }
                }
            }
        }
    }

    #[test]
    fn the_shy_hallway_only_lets_you_reach_its_end_backwards() {
        let mut w = realm(25);
        put(&mut w, 100, SHY_FLOOR);
        let right = RealmInput { right: true, run: false, ..NONE };
        hold(&mut w, right, 1500);
        assert!(at(&w).0 < 141 && w.shy_trips >= 3, "{:?} {}", at(&w), w.shy_trips);
        let mut n = 0;
        while at(&w).0 < 145 {
            hold(&mut w, RealmInput { left: true, ..NONE }, 1);
            n += 1;
            assert!(n < 1500, "walking away takes you to its end");
        }
        assert!(w.odd_seen & (1 << ODD_SHY) != 0);
        hold(&mut w, right, 700);
        assert!(at(&w).0 >= 178, "{:?}", at(&w));
    }

    #[test]
    fn the_tenant_walks_only_while_you_look_away() {
        let mut w = realm(25);
        put(&mut w, 26, 74);
        w.player.facing = 1.0;
        let mut ev = Vec::new();
        w.set_lights(&mut ev, true, false);
        hold(&mut w, NONE, TENANT_WAIT as usize + 2);
        let x0 = w.tenant_x.expect("he is there");
        assert!(x0 < w.pcx() - 200.0, "behind you");
        w.player.facing = -1.0;
        hold(&mut w, NONE, 2);
        let x1 = w.tenant_x.unwrap();
        hold(&mut w, NONE, 60);
        assert_eq!(w.tenant_x, Some(x1), "he stands still while you look at him");
        w.player.facing = 1.0;
        let hp = w.player.hp;
        hold(&mut w, NONE, 200);
        assert!(!w.lights_off && w.tenant_x.is_none(), "he switches the lights back on");
        assert_eq!(w.player.hp, hp, "and that's all he does");
        assert!(w.odd_seen & (1 << ODD_TENANT) != 0);
    }

    #[test]
    fn oddities_pay_once_and_are_saved() {
        for (level, spots) in [(24, &REVERIE_SPOTS[..]), (25, &HALLS_SPOTS[..])] {
            let mut w = realm(level);
            let orbs = w.orbs;
            let mut ev = Vec::new();
            for s in spots {
                w.player.x = (s.1 + s.3 / 2) as f32 * TS;
                w.player.y = (s.2 + s.4 - 1) as f32 * TS;
                w.update_odd(&mut ev);
                w.update_odd(&mut ev);
            }
            assert_eq!(w.odd_seen.count_ones() as usize, spots.len());
            assert_eq!(w.orbs, orbs + ODD_ORBS * spots.len() as i32);
            w.wrong_doors = 3;
            let mut b = build_realm_world(level);
            assert!(b.apply_save(&w.to_save_string()));
            assert_eq!((b.odd_seen, b.wrong_doors, b.deep), (w.odd_seen, 3, 0));
            // A save from before 3.54 has none of it
            let old: String = w.to_save_string().split('\n').filter(|l| !l.starts_with("raro")).collect::<Vec<_>>().join("\n");
            let mut c = build_realm_world(level);
            assert!(old.len() < w.to_save_string().len() && c.apply_save(&old));
            assert_eq!((c.odd_seen, c.wrong_doors), (0, 0));
        }
    }
}
