// ============================================================================
// R-28 DUSK PLAZA: an empty shopping mall at sunset. Pink and teal light
// pours through the skylights, the marble floors are checkered, the palms
// are potted, the fountains are dry and the elevator music never stops.
//  - X is FLIP: every escalator and moving walkway in the realm runs the
//    other way at once (a short cooldown). The way they run isn't saved:
//    they run their own way again when you travel, respawn or load.
//      * an escalator that runs up carries you up step by step;
//      * on an escalator that runs down you can't jump: it carries you down
//        and there is no climbing it;
//      * a walkway carries you (and anything on it) along.
//  - Y is CART: you drop a shopping cart in front of you (Y again calls it
//    back). Push it, ride it, let the escalators and walkways carry it. A
//    cart that rolls (or drops) onto a cart plate fast enough presses it and
//    the plate raises its store shutter for good. A cart rolling fast bowls
//    critters over. The cart isn't saved.
//  - The Marble Bust rolls along the two moving decks over the fountain of
//    the Fountain Court. Stomping marble does nothing: flip the decks while
//    it rolls towards the broken gap and they carry it over the edge into
//    the fountain. If it isn't heading for the gap when you flip, it grips
//    the rail until the decks run the other way again. Each splash hurts it
//    and it climbs back up faster. In its fury it flips them itself.
// ============================================================================

use crate::types::*;

use super::RealmEvent;

/// The ground row of the map
pub const G: i32 = 74;
/// How fast the escalators and the walkways carry things
pub const ESC_SPEED: f32 = 2.2;
pub const WALK_SPEED: f32 = 2.0;
/// Frames between two flips
pub const FLIP_COOL: i32 = 36;
/// The shopping cart: size, cooldown of Y and how fast you push it
pub const CART_W: f32 = 28.0;
pub const CART_H: f32 = 24.0;
pub const CART_COOL: i32 = 16;
pub const PUSH_SPEED: f32 = 1.5;
/// A cart this fast presses a cart plate (rolling or dropping onto it) and
/// bowls critters over
pub const PRESS_SPEED: f32 = 2.0;
pub const KNOCK_SPEED: f32 = 2.0;
/// Frames of a lift up one escalator step, and how much each frame lifts
const LIFT_FRAMES: i32 = 6;
const LIFT_STEP: f32 = 9.0;
/// The Closed Wing (the hidden store behind the shutters): columns, rows
pub const STORE: (i32, i32, i32, i32) = (202, 66, 26, 8);
/// The Fountain Court: the arena's columns, the decks' row, the left deck's
/// first column, the broken gap over the fountain, the right deck's last
/// column and the feet of its two escalators
pub const COURT_L: i32 = 299;
pub const COURT_R: i32 = 356;
pub const DECK: i32 = 64;
pub const LDECK_L: i32 = 310;
pub const HOLE_L: i32 = 324;
pub const HOLE_R: i32 = 331;
pub const RDECK_R: i32 = 345;
pub const LE_FOOT: i32 = 302;
pub const RE_FOOT: i32 = 353;
/// The Marble Bust: size, health (one per splash) and where it starts
pub const BUST_SIZE: f32 = 56.0;
pub const BUST_HP: i32 = 3;
pub const BUST_HOME_C: i32 = 316;
/// How fast it rolls after 0, 1 and 2 splashes (and the extra in its fury)
pub const ROLL: [f32; 3] = [1.3, 1.7, 2.1];
pub const FURY_ROLL: f32 = 0.4;
/// How close to the gap it has to be (heading for it) for a flip to catch it
pub const CATCH_DIST: f32 = 5.0 * TS;
/// Frames between two of its own flips in its fury
pub const BUST_FURY_FLIP: i32 = 280;
/// The Marble Bust's states
pub const BUST_ROLL: u8 = 0;
pub const BUST_FALL: u8 = 1;
pub const BUST_SURFACE: u8 = 2;
pub const BUST_FLOOR: u8 = 3;
pub const BUST_CLIMB: u8 = 4;

/// An escalator step (the stairs rise one way, and run one way by default)
pub fn is_escalator(t: u8) -> bool {
    matches!(t, tile::ESC_UR | tile::ESC_UL | tile::ESC_DR | tile::ESC_DL)
}

/// Anything that carries you: escalators and walkways
pub fn is_conveyor(t: u8) -> bool {
    is_escalator(t) || t == tile::WALK_R || t == tile::WALK_L
}

/// Which way the stairs rise (1 right, -1 left; 0 for a walkway)
pub fn rise_of(t: u8) -> f32 {
    match t {
        tile::ESC_UR | tile::ESC_DR => 1.0,
        tile::ESC_UL | tile::ESC_DL => -1.0,
        _ => 0.0,
    }
}

/// Which way a conveyor carries things (1 right, -1 left, 0 not a conveyor)
pub fn carry_dir(t: u8, flipped: bool) -> f32 {
    let d = match t {
        tile::ESC_UR | tile::ESC_DL | tile::WALK_R => 1.0,
        tile::ESC_UL | tile::ESC_DR | tile::WALK_L => -1.0,
        _ => 0.0,
    };
    if flipped {
        -d
    } else {
        d
    }
}

/// How fast a conveyor carries things
pub fn carry_speed(t: u8) -> f32 {
    if is_escalator(t) {
        ESC_SPEED
    } else if is_conveyor(t) {
        WALK_SPEED
    } else {
        0.0
    }
}

/// An escalator that is running down right now
pub fn runs_down(t: u8, flipped: bool) -> bool {
    is_escalator(t) && carry_dir(t, flipped) * rise_of(t) < 0.0
}

/// An escalator that is running up right now
pub fn runs_up(t: u8, flipped: bool) -> bool {
    is_escalator(t) && carry_dir(t, flipped) * rise_of(t) > 0.0
}

impl RealmWorld {
    /// No solid cell inside this box
    pub(super) fn box_free(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let (c0, c1) = (((x + 1.0) / TS).floor() as i32, ((x + w - 1.0) / TS).floor() as i32);
        let (r0, r1) = (((y + 1.0) / TS).floor() as i32, ((y + h - 1.0) / TS).floor() as i32);
        (c0..=c1).all(|c| (r0..=r1).all(|r| !self.solid_at(c, r)))
    }

    /// The conveyor under a body standing with its feet at `foot` (AIR if none)
    pub fn conveyor_under(&self, x: f32, w: f32, foot: f32) -> u8 {
        let r = ((foot + 2.0) / TS).floor() as i32;
        let cc = ((x + w * 0.5) / TS).floor() as i32;
        let t = self.tile_at(cc, r);
        if is_conveyor(t) {
            return t;
        }
        if is_solid(t) {
            return tile::AIR;
        }
        for c in [((x + 2.0) / TS).floor() as i32, ((x + w - 2.0) / TS).floor() as i32] {
            let t = self.tile_at(c, r);
            if is_conveyor(t) {
                return t;
            }
        }
        tile::AIR
    }

    /// You stand on an escalator that runs down: no jumping there
    pub(super) fn on_down_escalator(&self) -> bool {
        let p = &self.player;
        p.on_ground && !self.riding_cart && runs_down(self.conveyor_under(p.x, p.w, p.y + p.h), self.esc_flipped)
    }

    pub(super) fn plaza_reset(&mut self) {
        self.esc_flipped = false;
        self.flip_cool = 0;
        self.esc_lift = 0;
        self.trolley = None;
        self.riding_cart = false;
        self.cart_cool = 0;
    }

    // ------------------------------------------------------------------
    // X: FLIP
    // ------------------------------------------------------------------

    pub(super) fn flip_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.flip_cool > 0 {
            let (x, y) = (self.pcx(), self.player.y);
            self.text(x, y - 12.0, "ESCALATORS STILL TURNING", fxc::STONE);
            events.push(RealmEvent::Sfx("bump"));
            return;
        }
        self.flip_cool = FLIP_COOL;
        self.plaza_flips += 1;
        self.do_flip(events, true);
        if self.plaza_flips == 1 {
            self.show_hint("FLIP! Every escalator and walkway now runs the other way", 240);
        }
    }

    /// Every escalator and walkway runs the other way
    pub(super) fn do_flip(&mut self, events: &mut Vec<RealmEvent>, by_player: bool) {
        self.esc_flipped = !self.esc_flipped;
        let (x, y) = (self.pcx(), self.pcy());
        if by_player {
            self.fx(fxk::RING, x, y, fxc::PINK, 18);
            self.fx(fxk::SPARKLE, x, y, fxc::CYAN, 10);
        }
        self.shake = self.shake.max(2.0);
        events.extend([RealmEvent::Sfx("esc_flip"), RealmEvent::Haptic("light")]);
        // A runaway cart on a belt that suddenly runs the other way tips over
        let flipped = self.esc_flipped;
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if !e.alive || e.kind != EnemyKind::RunawayCart || e.state != 0 || !e.on_ground {
                continue;
            }
            let belt = self.conveyor_under(e.x, e.w, e.y + e.h);
            if carry_dir(belt, flipped) == 0.0 {
                continue;
            }
            let (cx, cy) = (e.x + e.w * 0.5, e.y);
            let e = &mut self.enemies[i];
            e.state = 1;
            e.timer = 240;
            e.vx = 0.0;
            self.fx(fxk::DUST, cx, cy + 16.0, fxc::CREAM, 8);
            self.text(cx, cy - 8.0, "TIPPED OVER!", fxc::PINK);
            events.push(RealmEvent::Sfx("cart_rattle"));
        }
        self.bust_on_flip(events, by_player);
    }

    // ------------------------------------------------------------------
    // Y: CART
    // ------------------------------------------------------------------

    pub(super) fn trolley_tool(&mut self, events: &mut Vec<RealmEvent>) {
        if self.cart_cool > 0 {
            return;
        }
        let p = &self.player;
        let (px, py) = (self.pcx(), p.y);
        if p.swimming {
            self.text(px, py - 12.0, "NO CARTS IN THE WATER", fxc::STONE);
            events.push(RealmEvent::Sfx("bump"));
            return;
        }
        let f = if p.facing < 0.0 { -1.0 } else { 1.0 };
        let x = if f > 0.0 { p.x + p.w + 4.0 } else { p.x - 4.0 - CART_W };
        let y = p.y + p.h - CART_H - 0.5;
        if !self.box_free(x, y, CART_W, CART_H) {
            self.text(px, py - 12.0, "NO ROOM FOR THE CART", fxc::STONE);
            events.push(RealmEvent::Sfx("bump"));
            return;
        }
        self.cart_cool = CART_COOL;
        if let Some(t) = self.trolley {
            self.fx(fxk::DUST, t.x + CART_W * 0.5, t.y + CART_H * 0.5, fxc::CREAM, 8);
            self.text(px, py - 12.0, "CART CALLED BACK", fxc::CYAN);
        } else {
            self.cart_drops += 1;
            if self.cart_drops == 1 {
                self.show_hint("Your cart! Push it, ride it, let the escalators carry it • Y again calls it back", 260);
            }
        }
        self.trolley = Some(Trolley { x, y, vx: 0.0, vy: 0.0, on_ground: false, lift: 0 });
        self.riding_cart = false;
        self.fx(fxk::SPARKLE, x + CART_W * 0.5, y + CART_H * 0.5, fxc::PINK, 8);
        events.push(RealmEvent::Sfx("cart_drop"));
    }

    /// Called from the physics: you land on (or keep standing on) your cart
    pub(super) fn cart_land(&mut self, prev_bottom: f32, input: RealmInput) {
        self.riding_cart = false;
        let Some(t) = self.trolley else {
            return;
        };
        let p = &self.player;
        if p.vy < 0.0 || p.swimming || p.climbing || p.death_timer > 0 || input.down {
            return;
        }
        let feet = p.y + p.h;
        let top = t.y;
        if p.x + p.w <= t.x + 2.0 || p.x >= t.x + CART_W - 2.0 || prev_bottom > top + 6.0 || feet < top - 0.5 {
            return;
        }
        if p.on_ground && top > feet + 0.5 {
            return;
        }
        if !self.box_free(p.x, top - p.h, p.w, p.h) {
            return;
        }
        let p = &mut self.player;
        p.y = top - p.h;
        p.vy = 0.0;
        p.on_ground = true;
        self.riding_cart = true;
    }

    /// The cart rolls: gravity, belts, escalator steps, plates and critters
    fn trolley_step(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(mut t) = self.trolley else {
            return;
        };
        let (ox, oy) = (t.x, t.y);
        let mid_c = ((t.x + CART_W * 0.5) / TS).floor() as i32;
        let in_water = is_water(self.tile_at(mid_c, ((t.y + CART_H * 0.5) / TS).floor() as i32));
        if in_water {
            t.vy = (t.vy + 0.15).min(2.5);
            t.vx *= 0.92;
        } else {
            t.vy = (t.vy + 0.5).min(10.0);
        }
        let belt = if t.on_ground { self.conveyor_under(t.x, CART_W, t.y + CART_H) } else { tile::AIR };
        let d = carry_dir(belt, self.esc_flipped);
        if d != 0.0 {
            t.vx = d * carry_speed(belt);
        }
        // Across: lifted up the next step of an escalator that runs up
        let nx = t.x + t.vx;
        if t.vx != 0.0 && self.box_free(nx, t.y, CART_W, CART_H) {
            t.x = nx;
            t.lift = 0;
        } else if t.vx != 0.0 {
            let climbing = t.lift != 0 || (d != 0.0 && runs_up(belt, self.esc_flipped));
            if climbing && self.box_free(t.x, t.y - LIFT_STEP, CART_W, CART_H) {
                let left = if t.lift != 0 { t.lift.abs() - 1 } else { LIFT_FRAMES };
                t.y -= LIFT_STEP;
                t.vy = 0.0;
                t.lift = if left > 0 { left } else { 0 };
            } else {
                if t.vx.abs() >= 2.6 {
                    self.fx(fxk::DEBRIS, t.x + CART_W * 0.5, t.y + CART_H * 0.5, fxc::STONE, 6);
                    events.push(RealmEvent::Sfx("cart_rattle"));
                }
                t.vx = 0.0;
                t.lift = 0;
            }
        }
        // Down (or up)
        let fall_v = t.vy;
        let ny = t.y + t.vy;
        let mut landed = false;
        t.on_ground = false;
        if self.box_free(t.x, ny, CART_W, CART_H) {
            t.y = ny;
        } else if t.vy > 0.0 {
            t.y = ((ny + CART_H) / TS).floor() * TS - CART_H - 0.01;
            if !self.box_free(t.x, t.y, CART_W, CART_H) {
                t.y = oy;
            }
            t.vy = 0.0;
            t.on_ground = true;
            landed = fall_v >= PRESS_SPEED;
        } else {
            t.y = ((ny / TS).floor() + 1.0) * TS + 0.01;
            if !self.box_free(t.x, t.y, CART_W, CART_H) {
                t.y = oy;
            }
            t.vy = 0.0;
        }
        if t.y > self.rows as f32 * TS {
            self.trolley = None;
            self.riding_cart = false;
            return;
        }
        // A cart plate under it
        if t.on_ground && (landed || t.vx.abs() >= PRESS_SPEED) {
            let r = ((t.y + CART_H + 2.0) / TS).floor() as i32;
            for c in [mid_c, ((t.x + 4.0) / TS).floor() as i32, ((t.x + CART_W - 4.0) / TS).floor() as i32] {
                if self.tile_at(c, r) == tile::CART_PLATE {
                    self.press_cart_plate(events, c, r);
                    break;
                }
            }
        }
        if t.on_ground && d == 0.0 {
            t.vx *= 0.85;
            if t.vx.abs() < 0.05 {
                t.vx = 0.0;
            }
        }
        // A rolling cart bowls critters over
        if t.vx.abs() >= KNOCK_SPEED || fall_v >= 5.0 {
            let dir = if t.vx < 0.0 { -1.0 } else { 1.0 };
            for i in 0..self.enemies.len() {
                let e = &self.enemies[i];
                if !e.alive || e.hurt_timer > 0 || self.enemy_dormant(i) {
                    continue;
                }
                if e.x + e.w > t.x && e.x < t.x + CART_W && e.y + e.h > t.y && e.y < t.y + CART_H {
                    let (ex, ey) = (e.x + e.w * 0.5, e.y);
                    self.damage_enemy(events, i, 99, dir);
                    self.cart_knocks += 1;
                    self.text(ex, ey - 10.0, "STRIKE!", fxc::PINK);
                    events.push(RealmEvent::Sfx("cart_knock"));
                }
            }
        }
        let (dx, dy) = (t.x - ox, t.y - oy);
        self.trolley = Some(t);
        // Riding it
        if self.riding_cart {
            let p = &self.player;
            let (pw, ph) = (p.w, p.h);
            let nx = p.x + dx;
            if dx != 0.0 && self.box_free(nx, p.y, pw, ph) {
                self.player.x = nx;
            }
            let ny = t.y - ph;
            if dy != 0.0 && self.box_free(self.player.x, ny, pw, ph) {
                self.player.y = ny;
            }
        }
        if t.vx.abs() > 1.0 && t.on_ground && self.frame % 14 == 0 {
            events.push(RealmEvent::Sfx("cart_roll"));
        }
    }

    /// You walk into the cart: you shove it along, but you can't walk
    /// through it
    fn push_cart(&mut self) {
        let Some(mut t) = self.trolley else {
            return;
        };
        if self.riding_cart {
            return;
        }
        let p = &self.player;
        let overlap = p.x + p.w > t.x && p.x < t.x + CART_W && p.y + p.h > t.y + 6.0 && p.y < t.y + CART_H;
        if !overlap {
            return;
        }
        let dir = if self.pcx() < t.x + CART_W * 0.5 { 1.0 } else { -1.0 };
        if p.vx * dir > 0.2 && t.on_ground && t.vx * dir < PUSH_SPEED {
            t.vx = dir * PUSH_SPEED;
            self.trolley = Some(t);
        }
        let nx = if dir > 0.0 { t.x - p.w } else { t.x + CART_W };
        if self.box_free(nx, p.y, p.w, p.h) {
            self.player.x = nx;
        }
    }

    /// A cart plate pressed: it stays down and raises its shutter
    fn press_cart_plate(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        // The whole plate (it may be wider than one cell)
        let mut c0 = c;
        while self.tile_at(c0 - 1, r) == tile::CART_PLATE {
            c0 -= 1;
        }
        let mut c1 = c;
        while self.tile_at(c1 + 1, r) == tile::CART_PLATE {
            c1 += 1;
        }
        for cc in c0..=c1 {
            self.set_tile(cc, r, tile::CART_PLATE_DOWN);
        }
        let (x, y) = ((c0 + c1 + 1) as f32 * TS * 0.5, r as f32 * TS);
        self.fx(fxk::RING, x, y, fxc::CYAN, 14);
        self.text(x, y - 30.0, "PLATE PRESSED!", fxc::CYAN);
        events.extend([RealmEvent::Sfx("cart_plate"), RealmEvent::Haptic("medium")]);
        let links: Vec<[i32; 4]> =
            self.shutter_links.iter().copied().filter(|l| l[1] == r && l[0] >= c0 && l[0] <= c1).collect();
        for l in links {
            self.raise_shutter(events, l[2], l[3]);
        }
    }

    /// Raises every shutter cell joined to (c, r)
    pub(super) fn raise_shutter(&mut self, events: &mut Vec<RealmEvent>, c: i32, r: i32) {
        let mut stack = vec![(c, r)];
        let mut opened = 0;
        while let Some((cc, rr)) = stack.pop() {
            if self.tile_at(cc, rr) != tile::SHUTTER || opened > 64 {
                continue;
            }
            self.set_tile(cc, rr, tile::AIR);
            opened += 1;
            self.fx(fxk::DUST, cc as f32 * TS + 16.0, rr as f32 * TS + 16.0, fxc::STONE, 3);
            stack.extend([(cc + 1, rr), (cc - 1, rr), (cc, rr + 1), (cc, rr - 1)]);
        }
        if opened > 0 {
            self.shake = self.shake.max(4.0);
            let (x, y) = (c as f32 * TS + 16.0, r as f32 * TS);
            self.text(x, y - 20.0, "SHUTTER RAISED!", fxc::GOLD);
            events.push(RealmEvent::Sfx("shutter_open"));
        }
    }

    /// The escalators and walkways carry you
    fn carry_player(&mut self) {
        let p = &self.player;
        if p.death_timer > 0 || p.climbing || p.swimming || p.stuck != StuckState::None || self.riding_cart {
            self.esc_lift = 0;
            return;
        }
        let (x, y, w, h) = (p.x, p.y, p.w, p.h);
        let belt = if p.on_ground { self.conveyor_under(x, w, y + h) } else { tile::AIR };
        let d = if self.esc_lift != 0 {
            self.esc_lift.signum() as f32 * ESC_SPEED
        } else {
            carry_dir(belt, self.esc_flipped) * carry_speed(belt)
        };
        if d == 0.0 {
            return;
        }
        if self.esc_lift != 0 {
            // Up over the riser: step well onto the next stair, not its edge
            let far = d.signum() * 12.0;
            if self.box_free(x + far, y, w, h) {
                self.player.x = x + far;
                self.esc_lift = 0;
                return;
            }
        }
        if self.box_free(x + d, y, w, h) {
            self.player.x = x + d;
            self.esc_lift = 0;
            return;
        }
        let climbing = self.esc_lift != 0 || runs_up(belt, self.esc_flipped);
        if climbing && self.box_free(x, y - LIFT_STEP, w, h) {
            let left = if self.esc_lift != 0 { self.esc_lift.abs() - 1 } else { LIFT_FRAMES };
            self.player.y = y - LIFT_STEP;
            self.player.vy = 0.0;
            self.esc_lift = if left > 0 { left * d.signum() as i32 } else { 0 };
        } else {
            self.esc_lift = 0;
        }
    }

    pub(super) fn plaza_no_jump(&mut self) {
        if self.hint_timer == 0 {
            self.show_hint("NO JUMPING ON A DOWN ESCALATOR! Flip it (X) to ride it up", 200);
        }
    }

    // ------------------------------------------------------------------
    // Critters
    // ------------------------------------------------------------------

    /// Contact with a critter of the plaza; true if it was handled here
    pub(super) fn plaza_contact(&mut self, events: &mut Vec<RealmEvent>, idx: usize) -> bool {
        if self.realm != RealmId::Plaza {
            return false;
        }
        let e = &self.enemies[idx];
        let p = &self.player;
        let stomp = p.vy > 0.0 && p.y + p.h - p.vy <= e.y + e.h * 0.55;
        let ex = e.x + e.w * 0.5;
        match e.kind {
            EnemyKind::RunawayCart => {
                if e.state == 0 {
                    if stomp {
                        // A stomp only clangs off its basket
                        self.player.vy = if self.prev_jump { -10.0 } else { -8.0 };
                        self.player.jump_rising = self.prev_jump;
                        let y = e.y;
                        self.fx(fxk::SPARKLE, ex, y, fxc::WHITE, 6);
                        events.push(RealmEvent::Sfx("bump"));
                        if self.hint_timer == 0 {
                            self.show_hint("CLANG! Flip the walkway under it (X) to tip it over", 220);
                        }
                        return true;
                    }
                    false
                } else {
                    // Tipped over: harmless, and a stomp beats it
                    !stomp
                }
            }
            EnemyKind::FloorSweeper => {
                if stomp {
                    return false;
                }
                // It shoves you out of its way
                let away = if self.pcx() < ex { -1.0 } else { 1.0 };
                self.player.vx = away * 5.0;
                let nx = self.player.x + away * 4.0;
                let (y, w, h) = (self.player.y, self.player.w, self.player.h);
                if self.box_free(nx, y, w, h) {
                    self.player.x = nx;
                }
                if self.frame % 10 == 0 {
                    events.push(RealmEvent::Sfx("bump"));
                }
                true
            }
            EnemyKind::Mannequin => {
                // Frozen while you look at it: just a dummy
                e.state == 1 && !stomp
            }
            EnemyKind::CourtGull => {
                if stomp {
                    return false;
                }
                if e.state != 2 {
                    let took = self.orbs.min(3);
                    self.orbs -= took;
                    let y = e.y;
                    let e = &mut self.enemies[idx];
                    e.state = 2;
                    e.timer = 0;
                    if took > 0 {
                        self.text(ex, y - 10.0, &format!("-{} ORBS!", took), fxc::ORANGE);
                    }
                    self.fx(fxk::DUST, ex, y + 8.0, fxc::WHITE, 6);
                    events.push(RealmEvent::Sfx("gull_steal"));
                }
                true
            }
            _ => false,
        }
    }

    /// Runaway cart: rolls after you and speeds up; tipped over it lies
    /// still for a while
    pub(super) fn runaway_cart_step(&mut self, events: &mut Vec<RealmEvent>, idx: usize, dx: f32, dy: f32) {
        let flipped = self.esc_flipped;
        let (x, y, w, h, on_ground) = {
            let e = &self.enemies[idx];
            (e.x, e.y, e.w, e.h, e.on_ground)
        };
        let belt = if on_ground { self.conveyor_under(x, w, y + h) } else { tile::AIR };
        let carry = carry_dir(belt, flipped) * carry_speed(belt);
        let e = &mut self.enemies[idx];
        e.vy = (e.vy + 0.45).min(8.0);
        if e.state == 1 {
            e.vx = 0.0;
            e.timer -= 1;
            if e.timer <= 0 {
                e.state = 0;
            }
        } else if e.hurt_timer == 0 {
            if dx.abs() < 420.0 && dy.abs() < 140.0 {
                e.vx = (e.vx + dx.signum() * 0.07).clamp(-2.4, 2.4);
            } else {
                e.vx *= 0.96;
            }
            if e.vx != 0.0 {
                e.dir = e.vx.signum();
            }
        }
        let step = if e.state == 0 { e.vx + carry } else { 0.0 };
        let nx = x + step;
        let c_edge = ((nx + if step > 0.0 { w } else { 0.0 }) / TS).floor() as i32;
        let wall = step != 0.0 && self.solid_at(c_edge, ((y + h * 0.5) / TS).floor() as i32);
        let e = &mut self.enemies[idx];
        let mut crashed = None;
        if wall {
            if e.vx.abs() >= 1.8 && e.state == 0 {
                e.state = 1;
                e.timer = 200;
                crashed = Some((e.x + e.w * 0.5, e.y + e.h * 0.5));
            }
            e.vx = -e.vx * 0.3;
        } else {
            e.x = nx;
        }
        e.y += e.vy;
        let c_bot = ((e.x + e.w * 0.5) / TS).floor() as i32;
        let r_bot = ((e.y + e.h) / TS).floor() as i32;
        let tb = self.tile_at(c_bot, r_bot);
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        if is_solid(tb) || is_one_way(tb, false) {
            e.y = r_bot as f32 * TS - e.h;
            e.vy = 0.0;
            e.on_ground = true;
        }
        if e.y > self.rows as f32 * TS {
            e.alive = false;
            e.respawn_timer = super::actors::ENEMY_RESPAWN;
        }
        if let Some((cx, cy)) = crashed {
            self.fx(fxk::DEBRIS, cx, cy, fxc::STONE, 6);
            events.push(RealmEvent::Sfx("cart_rattle"));
        }
    }

    /// Floor sweeper: back and forth on its rounds, humming
    pub(super) fn sweeper_step(&mut self, idx: usize) {
        self.walker_step(idx, 1.0);
        let e = &mut self.enemies[idx];
        e.timer += 1;
    }

    /// Mannequin: stands perfectly still while you face it, and walks
    /// towards you the moment you turn your back
    pub(super) fn mannequin_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let facing = self.player.facing;
        let watched = dx.abs() < 1.0 || facing * -dx > 0.0;
        let near = dx.abs() < 360.0 && dy.abs() < 120.0;
        let e = &mut self.enemies[idx];
        if watched || !near {
            e.state = 1;
            self.walker_step(idx, 0.0);
        } else {
            e.state = 0;
            e.dir = dx.signum();
            self.walker_step(idx, 2.0);
        }
    }

    /// Food court gull: circles its spot, swoops on you when you pass under
    /// it and flies off with whatever orbs it snatched
    pub(super) fn court_gull_step(&mut self, idx: usize, dx: f32, dy: f32) {
        let (hx, hy) = (self.enemies[idx].home_x, self.enemies[idx].home_y);
        let (px, py) = (self.pcx(), self.pcy());
        let e = &mut self.enemies[idx];
        e.on_ground = false;
        e.vy = 0.0;
        e.timer += 1;
        if e.hurt_timer > 0 {
            return;
        }
        match e.state {
            0 => {
                let t = e.tick as f32 * 0.04;
                let (tx, ty) = (hx + t.cos() * 70.0, hy + (t * 2.0).sin() * 10.0);
                e.x += ((tx - e.x) * 0.08).clamp(-2.0, 2.0);
                e.y += ((ty - e.y) * 0.08).clamp(-2.0, 2.0);
                if dx.abs() < 200.0 && dy > 20.0 && dy < 230.0 && e.timer > 90 {
                    e.state = 1;
                    e.timer = 0;
                }
            }
            1 => {
                // The swoop
                let (cx, cy) = (e.x + e.w * 0.5, e.y + e.h * 0.5);
                let d = (px - cx).hypot(py - cy).max(1.0);
                e.x += (px - cx) / d * 3.6;
                e.y += (py - cy) / d * 3.6;
                e.dir = if px > cx { 1.0 } else { -1.0 };
                if e.timer > 70 {
                    e.state = 2;
                    e.timer = 0;
                }
            }
            _ => {
                // Off home with its loot
                e.x += ((hx - e.x) * 0.06).clamp(-3.0, 3.0);
                e.y += ((hy - e.y) * 0.06).clamp(-3.0, 3.0);
                if (e.x - hx).abs() < 6.0 && (e.y - hy).abs() < 6.0 {
                    e.state = 0;
                    e.timer = 0;
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // The Marble Bust
    // ------------------------------------------------------------------

    /// Where the left (-1) or right (1) escalator of the court starts its
    /// climb, and the feet of the bust on it at centre x `cx`
    fn court_climb(side: i32, cx: f32) -> f32 {
        let floor = G as f32 * TS;
        let deck = DECK as f32 * TS;
        let lift = if side < 0 {
            cx - (LE_FOOT as f32 - 1.0) * TS
        } else {
            (RE_FOOT as f32 + 2.0) * TS - cx
        };
        (floor - lift).clamp(deck, floor)
    }

    fn bust_on_flip(&mut self, events: &mut Vec<RealmEvent>, by_player: bool) {
        let flipped = self.esc_flipped;
        let Some(g) = self.guardian.as_mut() else {
            return;
        };
        if g.kind != GuardianKind::MarbleBust || !g.active || g.defeated || g.state != BUST_ROLL {
            return;
        }
        if !flipped {
            // The decks run away from the gap again: it lets go of the rail
            g.polarity = 0;
            return;
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y);
        let hole_mid = (HOLE_L + HOLE_R + 1) as f32 * TS * 0.5;
        let toward = if gx < hole_mid { 1.0 } else { -1.0 };
        let dist = if toward > 0.0 { HOLE_L as f32 * TS - (g.x + g.w) } else { g.x - (HOLE_R + 1) as f32 * TS };
        if by_player && g.vx * toward > 0.0 && dist <= CATCH_DIST {
            g.polarity = 0;
            self.text(gx, gy - 16.0, "CAUGHT IT!", fxc::CYAN);
        } else {
            g.polarity = 1;
            if by_player {
                self.text(gx, gy - 16.0, "IT GRIPS THE RAIL!", fxc::PINK);
                events.push(RealmEvent::Sfx("goal_locked"));
            }
        }
    }

    fn update_bust(&mut self, events: &mut Vec<RealmEvent>) {
        let Some(g0) = self.guardian.as_ref() else {
            return;
        };
        if g0.kind != GuardianKind::MarbleBust {
            return;
        }
        if !g0.active || g0.defeated {
            self.bust_flip_timer = -1;
            return;
        }
        let mut g = g0.clone();
        if self.bust_flip_timer < 0 {
            // A fight starts
            self.bust_flip_timer = 0;
            self.bust_floorless = true;
            g.state = BUST_ROLL;
            g.x = g.home_x;
            g.y = g.home_y;
            g.vx = 1.0;
            g.vy = 0.0;
            g.polarity = if self.esc_flipped { 1 } else { 0 };
        }
        let hits = (g.max_hp - g.hp).clamp(0, 2) as usize;
        let speed = ROLL[hits] + if self.fury { FURY_ROLL } else { 0.0 };
        let deck_y = DECK as f32 * TS - g.h;
        let floor_y = G as f32 * TS - g.h;
        let hole_l = HOLE_L as f32 * TS;
        let hole_r = (HOLE_R + 1) as f32 * TS;
        let hole_mid = (hole_l + hole_r) * 0.5;
        let mut splash = false;
        match g.state {
            BUST_ROLL => {
                let left = g.x + g.w * 0.5 < hole_mid;
                let toward = if left { 1.0 } else { -1.0 };
                let (lo, hi) = if left {
                    (LDECK_L as f32 * TS, hole_l - g.w)
                } else {
                    (hole_r, (RDECK_R + 1) as f32 * TS - g.w)
                };
                let belt_toward = self.esc_flipped;
                if !belt_toward {
                    g.polarity = 0;
                }
                if belt_toward && g.polarity == 0 {
                    // Carried towards the broken gap, and over the edge
                    g.vx = toward;
                    g.x += toward * (speed + WALK_SPEED);
                    let cx = g.x + g.w * 0.5;
                    if (left && cx > hole_l) || (!left && cx < hole_r) {
                        g.state = BUST_FALL;
                        g.state_timer = 0;
                        g.vy = 0.0;
                        let (x, y) = (cx, g.y);
                        self.text(x, y - 12.0, "OVER THE EDGE!", fxc::GOLD);
                        events.push(RealmEvent::Sfx("bust_tumble"));
                    }
                } else {
                    if g.vx == 0.0 {
                        g.vx = toward;
                    }
                    g.x += g.vx.signum() * speed;
                    if g.x <= lo {
                        g.x = lo;
                        g.vx = 1.0;
                    } else if g.x >= hi {
                        g.x = hi;
                        g.vx = -1.0;
                    }
                }
                if g.state == BUST_ROLL {
                    g.y = deck_y;
                }
                if g.state_timer % 45 == 0 {
                    events.push(RealmEvent::Sfx("bust_roll"));
                }
            }
            BUST_FALL => {
                g.vy = (g.vy + 0.6).min(12.0);
                g.y += g.vy;
                g.x = (g.x + g.vx * 1.2).clamp(hole_l - g.w * 0.3, hole_r - g.w * 0.7);
                if g.y + g.h >= G as f32 * TS + 8.0 {
                    g.state = BUST_SURFACE;
                    g.state_timer = 0;
                    g.vy = 0.0;
                    g.y = G as f32 * TS + 14.0 - g.h;
                    splash = true;
                }
            }
            BUST_SURFACE => {
                g.y = G as f32 * TS + 14.0 - g.h + (g.state_timer as f32 * 0.2).sin() * 3.0;
                if g.state_timer >= 70 {
                    // Climbs out on the side it fell from
                    let from_left = g.vx > 0.0;
                    g.state = BUST_FLOOR;
                    g.state_timer = 0;
                    g.x = if from_left { hole_l - g.w - 2.0 } else { hole_r + 2.0 };
                    g.y = floor_y;
                    g.vx = if from_left { -1.0 } else { 1.0 };
                    let (x, y) = (g.x + g.w * 0.5, g.y + g.h);
                    self.fx(fxk::SPLASH, x, y, fxc::SKY, 10);
                }
            }
            BUST_FLOOR => {
                // Rolls back to the foot of its escalator
                let side = if g.vx < 0.0 { -1 } else { 1 };
                let tx = if side < 0 { (LE_FOOT as f32 - 1.0) * TS } else { (RE_FOOT as f32 + 2.0) * TS };
                let cx = g.x + g.w * 0.5;
                let step = (speed * 1.3).min((tx - cx).abs());
                g.x += (tx - cx).signum() * step;
                g.y = floor_y;
                if ((g.x + g.w * 0.5) - tx).abs() < 1.0 {
                    g.state = BUST_CLIMB;
                    g.state_timer = 0;
                }
            }
            BUST_CLIMB => {
                let side = if g.vx < 0.0 { -1 } else { 1 };
                let dir = -side as f32;
                let esc = if side < 0 { tile::ESC_UR } else { tile::ESC_UL };
                let cs = if runs_up(esc, self.esc_flipped) { 1.8 } else { 0.9 };
                g.x += dir * cs;
                let cx = g.x + g.w * 0.5;
                g.y = Self::court_climb(side, cx) - g.h;
                let on_deck = if side < 0 { g.x >= LDECK_L as f32 * TS } else { g.x + g.w <= (RDECK_R + 1) as f32 * TS };
                if on_deck && g.y <= deck_y + 0.5 {
                    g.state = BUST_ROLL;
                    g.state_timer = 0;
                    g.y = deck_y;
                    g.vx = dir;
                    g.polarity = if self.esc_flipped { 1 } else { 0 };
                }
            }
            _ => g.state = BUST_ROLL,
        }
        let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h);
        self.guardian = Some(g);
        if splash {
            self.bust_splashes += 1;
            self.fx(fxk::SPLASH, gx, G as f32 * TS, fxc::SKY, 24);
            self.fx(fxk::RING, gx, G as f32 * TS, fxc::CYAN, 16);
            self.shake = self.shake.max(6.0);
            events.extend([RealmEvent::Sfx("bust_splash"), RealmEvent::Haptic("heavy")]);
            if let Some(g) = self.guardian.as_mut() {
                g.stun = 1;
                g.hurt_timer = 0;
            }
            let floorless = self.bust_floorless;
            self.damage_guardian(events, 1, None);
            if let Some(g) = self.guardian.as_mut() {
                g.stun = 0;
            }
            if self.guardian.as_ref().is_some_and(|g| g.defeated) {
                if floorless {
                    self.bust_skyhigh += 1;
                    self.text(gx, gy - 90.0, "NEVER TOUCHED THE FLOOR!", fxc::GOLD);
                }
                self.bust_flip_timer = -1;
                return;
            }
            self.text(gx, gy - 70.0, "SPLASH!", fxc::SKY);
        }
        // Did you set foot on the floor of the court?
        let p = &self.player;
        let (pc, pr) = ((self.pcx() / TS).floor() as i32, ((p.y + p.h + 2.0) / TS).floor() as i32);
        if (LDECK_L..=RDECK_R).contains(&pc) && ((p.on_ground && pr >= G) || (p.swimming && pr >= G - 1)) {
            self.bust_floorless = false;
        }
        // In its fury it flips the escalators itself now and then
        if self.fury {
            self.bust_flip_timer += 1;
            if self.bust_flip_timer == BUST_FURY_FLIP - 60 {
                self.text(gx, gy - 80.0, "THE BUST REACHES FOR THE SWITCH!", fxc::ORANGE);
                events.push(RealmEvent::Sfx("thunder_warn"));
            }
            if self.bust_flip_timer >= BUST_FURY_FLIP {
                self.bust_flip_timer = 0;
                self.do_flip(events, false);
                self.text(gx, gy - 80.0, "IT FLIPPED THE ESCALATORS!", fxc::ORANGE);
            }
        }
    }

    // ------------------------------------------------------------------

    pub(super) fn update_plaza(&mut self, events: &mut Vec<RealmEvent>) {
        if self.realm != RealmId::Plaza {
            return;
        }
        if self.flip_cool > 0 {
            self.flip_cool -= 1;
        }
        if self.cart_cool > 0 {
            self.cart_cool -= 1;
        }
        self.carry_player();
        self.trolley_step(events);
        self.push_cart();
        // The hidden store behind the shutters of the Closed Wing
        if !self.hidden_store_found {
            let (c0, r0, w, h) = STORE;
            let (pc, pr) = ((self.pcx() / TS).floor() as i32, (self.pcy() / TS).floor() as i32);
            if (c0..c0 + w).contains(&pc) && (r0..r0 + h).contains(&pr) {
                self.hidden_store_found = true;
                let (x, y) = (self.pcx(), self.player.y);
                self.text(x, y - 24.0, "HIDDEN STORE FOUND!", fxc::GOLD);
                self.fx(fxk::SPARKLE, x, y, fxc::PINK, 20);
                events.extend([RealmEvent::Sfx("secret"), RealmEvent::Haptic("success")]);
            }
        }
        self.update_bust(events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::build_realm_world;

    pub const PLAZA_LEVEL: usize = 27;

    fn idle(w: &mut RealmWorld, n: usize) {
        for _ in 0..n {
            w.player.invuln = 600;
            w.step(RealmInput::default(), 760.0, 360.0);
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

    fn plaza() -> RealmWorld {
        let mut w = build_realm_world(PLAZA_LEVEL);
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

    fn flip(w: &mut RealmWorld) {
        w.flip_cool = 0;
        press(w, x_btn());
    }

    fn drop_cart(w: &mut RealmWorld) {
        w.cart_cool = 0;
        press(w, y_btn());
    }

    fn foot(w: &RealmWorld) -> f32 {
        (w.player.y + w.player.h) / TS
    }

    fn count(w: &RealmWorld, t: u8) -> usize {
        w.tiles.iter().filter(|&&v| v == t).count()
    }

    fn first(w: &RealmWorld, k: EnemyKind) -> usize {
        w.enemies.iter().position(|e| e.kind == k && !e.arena && e.alive).expect("critter")
    }

    /// Where an escalator of `t` starts: its lowest step (column, row)
    fn lowest_step(w: &RealmWorld, t: u8, near_c: i32) -> (i32, i32) {
        let mut best = (0, 0);
        for r in 0..w.rows as i32 {
            for c in (near_c - 12)..=(near_c + 12) {
                if w.tile_at(c, r) == t && r > best.1 {
                    best = (c, r);
                }
            }
        }
        best
    }

    #[test]
    fn plaza_builds_with_its_pieces() {
        let w = plaza();
        assert_eq!(w.realm, RealmId::Plaza);
        assert_eq!(w.realm.as_str(), "plaza");
        assert!(count(&w, tile::ESC_UR) >= 8);
        assert!(count(&w, tile::ESC_UL) >= 8);
        assert!(count(&w, tile::ESC_DR) >= 8);
        assert!(count(&w, tile::ESC_DL) >= 8);
        assert!(count(&w, tile::WALK_R) >= 8 && count(&w, tile::WALK_L) >= 8);
        assert!(count(&w, tile::SHUTTER) >= 12);
        assert!(w.shutter_links.len() >= 4);
        for l in &w.shutter_links {
            assert_eq!(w.tile_at(l[0], l[1]), tile::CART_PLATE);
            assert_eq!(w.tile_at(l[2], l[3]), tile::SHUTTER);
        }
        for k in [EnemyKind::RunawayCart, EnemyKind::FloorSweeper, EnemyKind::Mannequin, EnemyKind::CourtGull] {
            assert!(w.enemies.iter().any(|e| e.kind == k && !e.arena), "{:?}", k);
        }
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.kind, GuardianKind::MarbleBust);
        assert_eq!(g.max_hp, BUST_HP);
        assert!(!w.esc_flipped && w.trolley.is_none());
        assert_eq!(crate::sim::music_for(&w), "plaza");
    }

    #[test]
    fn flip_reverses_every_escalator_and_has_a_cooldown() {
        let mut w = plaza();
        no_enemies(&mut w);
        assert!(!w.esc_flipped);
        assert!(runs_up(tile::ESC_UR, w.esc_flipped));
        assert!(runs_down(tile::ESC_DR, w.esc_flipped));
        press(&mut w, x_btn());
        assert!(w.esc_flipped);
        assert_eq!(w.plaza_flips, 1);
        assert!(runs_down(tile::ESC_UR, w.esc_flipped));
        assert!(runs_up(tile::ESC_DL, w.esc_flipped));
        assert_eq!(carry_dir(tile::WALK_R, w.esc_flipped), -1.0);
        // Too soon: nothing happens
        press(&mut w, x_btn());
        assert!(w.esc_flipped);
        assert_eq!(w.plaza_flips, 1);
        idle(&mut w, FLIP_COOL as usize + 2);
        press(&mut w, x_btn());
        assert!(!w.esc_flipped);
        assert_eq!(w.plaza_flips, 2);
    }

    #[test]
    fn an_up_escalator_carries_you_to_the_top() {
        let mut w = plaza();
        no_enemies(&mut w);
        let (c, r) = lowest_step(&w, tile::ESC_UR, 70);
        put(&mut w, c as f32 + 0.5, r);
        assert!(foot(&w) <= r as f32 + 0.05, "on the escalator: {}", foot(&w));
        for _ in 0..260 {
            idle(&mut w, 1);
        }
        assert!(foot(&w) <= (r - 7) as f32 + 0.05, "carried up: foot {}", foot(&w));
        assert!(w.pcx() > (c + 7) as f32 * TS);
    }

    #[test]
    fn a_down_escalator_carries_you_down_and_cannot_be_climbed() {
        let mut w = plaza();
        no_enemies(&mut w);
        // The same escalator, flipped: it runs down
        let (c, r) = lowest_step(&w, tile::ESC_UR, 70);
        flip(&mut w);
        put(&mut w, (c + 5) as f32 + 0.5, r - 5);
        assert!(w.on_down_escalator());
        // Walking up against it and jumping doesn't get you anywhere higher
        let start = foot(&w);
        for i in 0..200 {
            w.player.invuln = 600;
            w.step(RealmInput { right: true, jump: i % 10 < 5, ..Default::default() }, 760.0, 360.0);
            assert!(foot(&w) >= start - 0.5, "no climbing a down escalator");
        }
        idle(&mut w, 200);
        assert!(foot(&w) >= G as f32 - 0.05, "carried down to the floor: {}", foot(&w));
    }

    #[test]
    fn walkways_carry_you_along_and_flip_with_x() {
        let mut w = plaza();
        no_enemies(&mut w);
        let c = (0..w.cols as i32).find(|&c| w.tile_at(c, G) == tile::WALK_L).unwrap();
        put(&mut w, (c + 4) as f32 + 0.5, G);
        let x0 = w.player.x;
        idle(&mut w, 20);
        assert!(w.player.x < x0 - 20.0, "carried left");
        flip(&mut w);
        let x1 = w.player.x;
        idle(&mut w, 20);
        assert!(w.player.x > x1 + 20.0, "carried right once flipped");
    }

    #[test]
    fn the_cart_drops_in_front_and_y_again_calls_it_back() {
        let mut w = plaza();
        no_enemies(&mut w);
        put(&mut w, 12.5, G);
        drop_cart(&mut w);
        let t = w.trolley.expect("a cart");
        assert!(t.x > w.player.x);
        assert_eq!(w.cart_drops, 1);
        idle(&mut w, 10);
        assert!(w.trolley.unwrap().on_ground);
        // Walk away and call it back
        for _ in 0..40 {
            w.player.invuln = 600;
            w.step(RealmInput { left: true, ..Default::default() }, 760.0, 360.0);
        }
        idle(&mut w, 30);
        w.player.facing = 1.0;
        drop_cart(&mut w);
        let t2 = w.trolley.unwrap();
        assert!((t2.x - (w.player.x + w.player.w + 4.0)).abs() < 2.0, "back in front of you");
        assert_eq!(w.cart_drops, 1, "one cart at a time");
        // Travel: the cart goes home
        assert!(w.teleport_to_shrine(0));
        assert!(w.trolley.is_none());
    }

    #[test]
    fn you_push_the_cart_and_can_ride_it() {
        let mut w = plaza();
        no_enemies(&mut w);
        put(&mut w, 10.5, G);
        drop_cart(&mut w);
        idle(&mut w, 5);
        let x0 = w.trolley.unwrap().x;
        for _ in 0..40 {
            w.player.invuln = 600;
            w.step(RealmInput { right: true, ..Default::default() }, 760.0, 360.0);
        }
        let t = w.trolley.unwrap();
        assert!(t.x > x0 + 20.0, "pushed along");
        assert!(w.player.x + w.player.w <= t.x + 1.0, "but not walked through");
        // Hop on top of it
        w.player.x = t.x + 4.0;
        w.player.y = t.y - w.player.h - 10.0;
        w.player.vy = 1.0;
        idle(&mut w, 10);
        assert!(w.riding_cart, "riding the cart");
        assert!((w.player.y + w.player.h - w.trolley.unwrap().y).abs() < 1.0);
    }

    #[test]
    fn escalators_and_walkways_carry_the_cart() {
        let mut w = plaza();
        no_enemies(&mut w);
        let (c, r) = lowest_step(&w, tile::ESC_UR, 70);
        w.trolley = Some(Trolley { x: c as f32 * TS + 2.0, y: r as f32 * TS - CART_H - 0.5, ..Default::default() });
        put(&mut w, 5.5, G);
        idle(&mut w, 300);
        let t = w.trolley.unwrap();
        assert!(t.y + CART_H <= (r - 7) as f32 * TS + 1.0, "the cart rode up: {}", (t.y + CART_H) / TS);
        // On a walkway it rides along
        let wc = (0..w.cols as i32).find(|&c| w.tile_at(c, G) == tile::WALK_L).unwrap();
        w.trolley = Some(Trolley { x: (wc + 5) as f32 * TS, y: G as f32 * TS - CART_H - 0.5, ..Default::default() });
        idle(&mut w, 30);
        assert!(w.trolley.unwrap().x < (wc + 5) as f32 * TS - 30.0);
    }

    #[test]
    fn a_rolling_cart_presses_a_plate_and_raises_its_shutter() {
        let mut w = plaza();
        no_enemies(&mut w);
        let link = w.shutter_links[0];
        let (pc, pr, sc, sr) = (link[0], link[1], link[2], link[3]);
        // Pushing it by hand is too slow to press the plate
        w.trolley = Some(Trolley { x: (pc - 1) as f32 * TS, y: pr as f32 * TS - CART_H - 0.5, vx: 1.5, ..Default::default() });
        put(&mut w, 3.5, G);
        idle(&mut w, 30);
        assert_eq!(w.tile_at(pc, pr), tile::CART_PLATE, "a slow cart doesn't press it");
        // The tutorial walkway runs away from the plate until you flip it
        let wc = (0..w.cols as i32).find(|&c| w.tile_at(c, G) == tile::WALK_L).unwrap();
        assert!(wc < pc);
        w.trolley = Some(Trolley { x: (wc + 1) as f32 * TS, y: G as f32 * TS - CART_H - 0.5, ..Default::default() });
        flip(&mut w);
        idle(&mut w, 200);
        assert_eq!(w.tile_at(pc, pr), tile::CART_PLATE_DOWN);
        assert_eq!(w.tile_at(sc, sr), tile::AIR, "shutter raised");
        assert_eq!(count(&w, tile::CART_PLATE_DOWN), 1);
    }

    #[test]
    fn critters_of_the_plaza_behave() {
        let mut w = plaza();
        // A mannequin freezes while you face it
        let m = first(&w, EnemyKind::Mannequin);
        let (mx, my) = (w.enemies[m].x, w.enemies[m].y + w.enemies[m].h);
        for (i, e) in w.enemies.iter_mut().enumerate() {
            if i != m {
                e.alive = false;
                e.respawn_timer = 1_000_000;
            }
        }
        put(&mut w, (mx / TS) - 5.0, (my / TS).round() as i32);
        w.player.facing = 1.0;
        let x0 = w.enemies[m].x;
        idle(&mut w, 30);
        assert!((w.enemies[m].x - x0).abs() < 0.5, "frozen while watched");
        assert_eq!(w.enemies[m].state, 1);
        // Turn your back: it creeps closer
        for _ in 0..30 {
            w.player.facing = -1.0;
            w.player.invuln = 600;
            w.step(RealmInput::default(), 760.0, 360.0);
            w.player.facing = -1.0;
        }
        assert!(w.enemies[m].x < x0 - 10.0, "it moved while you looked away");

        // A gull swoops and steals orbs
        let mut w = plaza();
        let gi = first(&w, EnemyKind::CourtGull);
        for (i, e) in w.enemies.iter_mut().enumerate() {
            if i != gi {
                e.alive = false;
                e.respawn_timer = 1_000_000;
            }
        }
        w.orbs = 10;
        let (gx, gy) = (w.enemies[gi].x, w.enemies[gi].y);
        w.player.x = gx;
        w.player.y = gy;
        w.player.vy = 0.0;
        assert!(w.plaza_contact(&mut Vec::new(), gi));
        assert_eq!(w.orbs, 7);
        assert_eq!(w.enemies[gi].state, 2);
        // A floor sweeper shoves you without hurting you
        let mut w = plaza();
        let s = first(&w, EnemyKind::FloorSweeper);
        let hp = w.player.hp;
        w.player.x = w.enemies[s].x - 10.0;
        w.player.y = w.enemies[s].y + w.enemies[s].h - w.player.h;
        w.player.vy = 0.0;
        w.player.invuln = 0;
        assert!(w.plaza_contact(&mut Vec::new(), s));
        assert!(w.player.vx < 0.0);
        assert_eq!(w.player.hp, hp);
    }

    #[test]
    fn runaway_carts_clang_tip_over_on_a_flip_and_a_rolling_cart_bowls_critters() {
        let mut w = plaza();
        let k = first(&w, EnemyKind::RunawayCart);
        for (i, e) in w.enemies.iter_mut().enumerate() {
            if i != k {
                e.alive = false;
                e.respawn_timer = 1_000_000;
            }
        }
        // A stomp on a rolling cart only clangs
        let (ex, ey) = (w.enemies[k].x, w.enemies[k].y);
        w.player.x = ex + 2.0;
        w.player.y = ey - w.player.h + 4.0;
        w.player.vy = 5.0;
        assert!(w.plaza_contact(&mut Vec::new(), k));
        assert!(w.player.vy < 0.0);
        assert!(w.enemies[k].alive);
        // On a walkway, a flip tips it over
        let wc = (0..w.cols as i32).find(|&c| w.tile_at(c, G) == tile::WALK_R).unwrap();
        w.enemies[k].x = (wc + 2) as f32 * TS;
        w.enemies[k].y = G as f32 * TS - w.enemies[k].h;
        w.enemies[k].on_ground = true;
        w.enemies[k].state = 0;
        put(&mut w, (wc - 12) as f32, G);
        w.enemies[k].on_ground = true;
        flip(&mut w);
        assert_eq!(w.enemies[k].state, 1, "tipped over");
        // Bowled over by your cart
        let mut w = plaza();
        let s = first(&w, EnemyKind::FloorSweeper);
        for (i, e) in w.enemies.iter_mut().enumerate() {
            if i != s {
                e.alive = false;
                e.respawn_timer = 1_000_000;
            }
        }
        let e = &w.enemies[s];
        let (sx, sy) = (e.x, e.y + e.h);
        w.trolley = Some(Trolley { x: sx - 2.0, y: sy - CART_H - 0.5, vx: 3.0, on_ground: true, ..Default::default() });
        put(&mut w, sx / TS - 9.0, (sy / TS).round() as i32);
        w.trolley = Some(Trolley { x: w.enemies[s].x - 2.0, y: sy - CART_H - 0.5, vx: 3.0, on_ground: true, ..Default::default() });
        idle(&mut w, 1);
        assert!(!w.enemies[s].alive || w.enemies[s].hurt_timer > 0);
        assert_eq!(w.cart_knocks, 1);
    }

    /// Wakes the Marble Bust, with no critters around
    fn bust_fight() -> RealmWorld {
        let mut w = plaza();
        no_enemies(&mut w);
        if let Some(g) = w.guardian.as_mut() {
            g.active = true;
        }
        put(&mut w, (COURT_R - 3) as f32, G);
        idle(&mut w, 2);
        w
    }

    /// Waits until the bust rolls towards the gap on the left deck, near it,
    /// then flips; returns once it has splashed
    fn knock_it_in(w: &mut RealmWorld) {
        if w.esc_flipped {
            flip(w);
        }
        let hp = w.guardian.as_ref().unwrap().hp;
        for _ in 0..3000 {
            let g = w.guardian.as_ref().unwrap().clone();
            let near = HOLE_L as f32 * TS - (g.x + g.w) <= CATCH_DIST - 20.0;
            if g.state == BUST_ROLL && g.vx > 0.0 && near && g.x + g.w * 0.5 < HOLE_L as f32 * TS && !w.esc_flipped {
                flip(w);
            } else if g.state == BUST_ROLL && w.esc_flipped && g.polarity == 1 {
                flip(w);
            } else {
                idle(w, 1);
            }
            let g = w.guardian.as_ref().unwrap();
            if g.hp < hp || g.defeated {
                return;
            }
        }
        panic!("the bust never fell in");
    }

    #[test]
    fn stomping_the_bust_does_nothing_and_a_flip_at_the_wrong_time_only_grips() {
        let mut w = bust_fight();
        let hp = w.guardian.as_ref().unwrap().hp;
        let mut ev = Vec::new();
        w.damage_guardian(&mut ev, 2, None);
        assert_eq!(w.guardian.as_ref().unwrap().hp, hp, "solid marble");
        // Rolling away from the gap: a flip only makes it grip the rail
        if let Some(g) = w.guardian.as_mut() {
            g.x = LDECK_L as f32 * TS + 8.0;
            g.vx = -1.0;
        }
        flip(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().polarity, 1, "gripping");
        idle(&mut w, 200);
        let g = w.guardian.as_ref().unwrap();
        assert_eq!(g.state, BUST_ROLL, "still on its deck");
        assert_eq!(g.hp, hp);
    }

    #[test]
    fn the_marble_bust_is_beaten_by_three_splashes() {
        let mut w = bust_fight();
        let speed0 = ROLL[0];
        knock_it_in(&mut w);
        assert_eq!(w.guardian.as_ref().unwrap().hp, BUST_HP - 1);
        assert_eq!(w.bust_splashes, 1);
        assert!(ROLL[1] > speed0, "it rolls faster after a splash");
        // It climbs back out and onto a deck
        for _ in 0..1200 {
            idle(&mut w, 1);
            if w.guardian.as_ref().unwrap().state == BUST_ROLL {
                break;
            }
        }
        assert_eq!(w.guardian.as_ref().unwrap().state, BUST_ROLL, "back on the deck");
        knock_it_in(&mut w);
        for _ in 0..1200 {
            idle(&mut w, 1);
            if w.guardian.as_ref().unwrap().state == BUST_ROLL {
                break;
            }
        }
        knock_it_in(&mut w);
        let g = w.guardian.as_ref().unwrap();
        assert!(g.defeated);
        assert!(w.portal_open);
        assert_eq!(w.bust_splashes, 3);
        assert_eq!(w.bust_skyhigh, 1, "you never set foot on the court floor");
    }

    #[test]
    fn fury_rematch_bust_flips_the_escalators_itself() {
        let mut w = bust_fight();
        for _ in 0..3 {
            knock_it_in(&mut w);
            for _ in 0..1200 {
                idle(&mut w, 1);
                let g = w.guardian.as_ref().unwrap();
                if g.defeated || g.state == BUST_ROLL {
                    break;
                }
            }
        }
        assert!(w.guardian.as_ref().unwrap().defeated);
        assert!(w.gong_x > 0.0, "the rematch gong has a spot");
        // Ring the gong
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
        assert!(g.active && !g.defeated);
        assert!(g.max_hp > BUST_HP);
        let mine = w.plaza_flips;
        put(&mut w, RDECK_R as f32, DECK);
        let mut flips = 0;
        let mut last = w.esc_flipped;
        for _ in 0..(BUST_FURY_FLIP as usize * 2 + 20) {
            idle(&mut w, 1);
            if w.esc_flipped != last {
                flips += 1;
                last = w.esc_flipped;
            }
        }
        assert!(flips >= 2, "the bust flipped them itself");
        assert_eq!(w.plaza_flips, mine, "none of those were yours");
    }

    #[test]
    fn flip_and_cart_are_not_saved_and_reset_on_travel_and_respawn() {
        let mut w = plaza();
        no_enemies(&mut w);
        put(&mut w, 12.5, G);
        flip(&mut w);
        drop_cart(&mut w);
        assert!(w.esc_flipped && w.trolley.is_some());
        let save = w.to_save_string();
        let mut w2 = build_realm_world(PLAZA_LEVEL);
        assert!(w2.apply_save(&save));
        assert!(!w2.esc_flipped && w2.trolley.is_none());
        assert_eq!(w2.plaza_flips, 1);
        assert_eq!(w2.cart_drops, 1);
        assert!(w.teleport_to_shrine(0));
        assert!(!w.esc_flipped && w.trolley.is_none());
        flip(&mut w);
        w.player.hp = 1;
        w.player.invuln = 0;
        let mut ev = Vec::new();
        w.hurt_player(&mut ev, w.player.x + 50.0);
        idle(&mut w, 400);
        assert!(!w.esc_flipped);
    }

    #[test]
    fn old_saves_without_plaza_keys_load() {
        let mut w = plaza();
        w.plaza_flips = 7;
        let save = w.to_save_string();
        let stripped: String = save
            .split('\n')
            .filter(|l| !l.starts_with("plaza="))
            .collect::<Vec<_>>()
            .join("\n");
        let mut w2 = build_realm_world(PLAZA_LEVEL);
        assert!(w2.apply_save(&stripped));
        assert_eq!(w2.plaza_flips, 0);
        assert!(!w2.hidden_store_found);
        let mut w3 = build_realm_world(PLAZA_LEVEL);
        assert!(w3.apply_save(&save));
        assert_eq!(w3.plaza_flips, 7);
    }

    #[test]
    fn the_hidden_store_is_found_behind_its_shutter() {
        let mut w = plaza();
        no_enemies(&mut w);
        let (c0, r0, sw, sh) = STORE;
        assert!(w.npcs.iter().any(|n| {
            let c = (n.x / TS).floor() as i32;
            (c0..c0 + sw).contains(&c)
        }));
        put(&mut w, (c0 + 5) as f32, r0 + sh);
        assert!(w.hidden_store_found);
        assert!(w.to_step_json(&[], 760.0, 360.0).contains("\"hiddenStoreFound\":true"));
    }

    #[test]
    fn pe_debug_sets_the_escalators() {
        let mut w = plaza();
        w.esc_flipped = true;
        w.plaza_reset();
        assert!(!w.esc_flipped);
        assert!(w.to_step_json(&[], 760.0, 360.0).contains("\"escalatorsFlipped\":false"));
        let h = crate::pe_create(PLAZA_LEVEL as u32);
        assert_eq!(crate::pe_debug(h, 23, 1), 1);
        assert_eq!(crate::pe_debug(h, 23, 0), 1);
        assert_eq!(crate::pe_debug(h, 23, 2), 0);
        crate::pe_destroy(h);
        let h = crate::pe_create(0);
        assert_eq!(crate::pe_debug(h, 23, 1), 0, "only in the plaza");
        crate::pe_destroy(h);
    }
}
