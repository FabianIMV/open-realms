// ============================================================================
// 3.32: the little houses of Root Village (R-1); 3.33: one in every realm.
// Press ▲ at a door to walk in; inside, X and Y change what stands on each
// spot and the pattern book changes the wallpaper and the floor. The rooms
// are sealed pockets of bedrock in extra rows under the map, so no tool can
// reach or break them.
//
// A realm gets its house(s) just by placing `DecorKind::HouseA` or
// `DecorKind::HouseB` decor: the first `houses_in(level)` of them that its
// generator places (in order) get a door and a room. See AGENTS.md.
// ============================================================================

use crate::types::*;
use std::collections::HashMap;

/// Size of a room's shell in cells (walls, ceiling and floor included)
pub const ROOM_W: i32 = 22;
pub const ROOM_H: i32 = 11;
/// Rows added under a realm with houses for their rooms
pub const EXTRA_ROWS: usize = 16;
/// The shells start this many rows under the realm you play in
pub const ROOM_TOP: i32 = 2;
/// First column of the first shell, and the gap to the next one (far apart,
/// so the camera never shows two rooms)
pub const ROOM_COL0: i32 = 20;
pub const ROOM_STEP: i32 = 60;
/// At most this many houses in one realm
pub const MAX_HOUSES: usize = 4;

/// How many houses each realm opens: (realm index, houses). Realms that
/// aren't listed (R-2 to R-24 and any new realm) open one.
pub const HOUSES: &[(usize, usize)] = &[(0, 2)];

pub fn houses_in(level: usize) -> usize {
    HOUSES.iter().find(|h| h.0 == level).map(|h| h.1).unwrap_or(1).min(MAX_HOUSES)
}

/// First column of room `i`'s shell
pub fn room_col(i: usize) -> i32 {
    ROOM_COL0 + ROOM_STEP * i as i32
}

/// The name of house `i` of a realm (shown in the hints)
pub fn house_name(level: usize, i: usize) -> &'static str {
    const NAMES: [&str; 41] = [
        "YOUR HOUSE",
        "INKWELL COTTAGE",
        "LODESTONE COTTAGE",
        "THUNDER COTTAGE",
        "CLOCKMAKER'S COTTAGE",
        "SONGBIRD COTTAGE",
        "FROST COTTAGE",
        "FORGE COTTAGE",
        "LOOKING-GLASS COTTAGE",
        "SOAPSUD COTTAGE",
        "LANTERN COTTAGE",
        "THIMBLE COTTAGE",
        "STARGAZER COTTAGE",
        "ORIGAMI COTTAGE",
        "OASIS COTTAGE",
        "DAYDREAM COTTAGE",
        "FAIRGROUND COTTAGE",
        "STATION COTTAGE",
        "HARBOR COTTAGE",
        "ORCHARD COTTAGE",
        "GINGERBREAD COTTAGE",
        "BAMBOO TEAHOUSE",
        "CARETAKER'S COTTAGE",
        "SANDSTONE COTTAGE",
        "PINWHEEL COTTAGE",
        "BREAK ROOM CUBICLE",
        "SAVE POINT SHACK",
        "KIOSK LOFT",
        "PUFFY TENT",
        "ARCADE ATTIC",
        "MILLER'S LOFT",
        "DRESSING ROOM",
        "BOILER BUNK",
        "ACACIA HUT",
        "APIARY LOFT",
        "REEF SHACK",
        "BELFRY NOOK",
        "CELLAR STUDY",
        "KNITTED NOOK",
        "SORTING ATTIC",
        "FERN HUT",
    ];
    match (level, i) {
        (0, 1) => "GUEST COTTAGE",
        (l, 0) if l < NAMES.len() => NAMES[l],
        _ => "COTTAGE",
    }
}

/// The starter wallpaper and floor of a realm's rooms (before you change
/// them): (wallpaper, floor), indexes into `WALLPAPERS` and `FLOORS`. The
/// pattern book still offers only what is unlocked.
pub fn starter_look(level: usize) -> (u8, u8) {
    const LOOK: [(u8, u8); 41] = [
        (0, 0), // R-1 Root Village (unchanged)
        (0, 1), // R-2 ink: cream stripes, checker tiles
        (2, 1), // R-3 magnet: sky dots, checker tiles
        (2, 0), // R-4 storm: sky dots, oak
        (5, 0), // R-5 clockworks: royal gold, oak
        (3, 1), // R-6 symphony: rose damask, checker (piano keys)
        (2, 3), // R-7 glacier: sky dots, marble
        (0, 3), // R-8 forge: cream stripes, marble
        (3, 3), // R-9 mirror palace: rose damask, marble
        (2, 1), // R-10 bubble lagoon: sky dots, checker tiles
        (1, 0), // R-11 lantern woods: meadow leaves, oak
        (1, 2), // R-12 garden: meadow leaves, woven straw
        (4, 3), // R-13 observatory: starry night, marble
        (0, 0), // R-14 paper workshop: cream stripes, oak
        (0, 2), // R-15 dunes: cream stripes, woven straw
        (4, 0), // R-16 dreams: starry night, oak
        (4, 1), // R-17 fireworks fair: starry night, checker tiles
        (0, 0), // R-18 railway: cream stripes, oak
        (2, 2), // R-19 harbor: sky dots, woven straw
        (1, 0), // R-20 season grove: meadow leaves, oak
        (3, 0), // R-21 snow globe: rose damask, oak
        (1, 2), // R-22 bamboo: meadow leaves, woven straw
        (3, 1), // R-23 manor: rose damask, checker tiles
        (5, 2), // R-24 temple: royal gold, woven straw
        (2, 1), // R-25 reverie: sky dots, checker tiles
        (0, 2), // R-26 halls: cream stripes, woven straw
        (4, 1), // R-27 cartridge: starry night, checker tiles
        (3, 3), // R-28 plaza: rose damask, marble
        (2, 1), // R-29 fair: sky dots, checker tiles
        (4, 1), // R-30 flipper: starry night, checker tiles
        (0, 0), // R-31 highlands: the Root Village look
        (3, 3), // R-32 theater: rose damask, marble
        (0, 1), // R-33 foundry: cream stripes, checker tiles
        (0, 0), // R-34 savanna: the Root Village look
        (5, 2), // R-35 apiary: royal gold, woven straw
        (2, 3), // R-36 caldera: sky dots, marble
        (3, 3), // R-37 citadel: rose damask, marble
        (4, 1), // R-38 alchemy: starry night, checker tiles
        (3, 2), // R-39 yarn: rose damask, woven straw
        (0, 0), // R-40 post: cream stripes, oak
        (1, 2), // R-41 fossil: meadow leaves, woven straw
    ];
    LOOK.get(level).copied().unwrap_or((0, 0))
}

/// The save key of house `i` of a realm. R-1 keeps `homea` and `homeb`
/// (3.32); the others are `home<realm number>` (`home2` for R-2…), with a
/// letter from the second house on (`home25b`).
pub fn save_key(level: usize, i: usize) -> String {
    let letter = (b'a' + i as u8) as char;
    if level == 0 {
        format!("home{}", letter)
    } else if i == 0 {
        format!("home{}", level + 1)
    } else {
        format!("home{}{}", level + 1, letter)
    }
}
/// Spots inside, counted in cells from the left wall (0 = first free cell)
pub const EXIT_I: i32 = 1;
pub const FLOOR_I: [i32; HOME_FLOOR_SLOTS] = [4, 8, 12, 16];
pub const WALL_I: [i32; HOME_WALL_SLOTS] = [6, 10, 14];
pub const BOOK_I: i32 = 18;
/// Height of the wall spots' centers over the floor (pixels)
pub const WALL_UP: f32 = 150.0;
pub const SPOT_BOOK: i8 = 7;
pub const SPOT_EXIT: i8 = 8;

/// How a piece of furniture, a wallpaper or a floor is unlocked
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlock {
    Free,
    /// Bought with orbs from the Barter Owl's catalog
    Buy(i32),
    Guardians(i32),
    Fish(i32),
    Chests(i32),
    Achievements(i32),
}

impl Unlock {
    /// What you have to do to unlock it (shown in the hints)
    pub fn rule(self) -> &'static str {
        match self {
            Unlock::Guardians(1) => "beat a guardian",
            Unlock::Guardians(2) => "beat 2 guardians",
            Unlock::Guardians(3) => "beat 3 guardians",
            Unlock::Guardians(4) => "beat 4 guardians",
            Unlock::Guardians(5) => "beat 5 guardians",
            Unlock::Guardians(_) => "beat 8 guardians",
            Unlock::Fish(3) => "catch 3 fish",
            Unlock::Fish(_) => "catch 5 fish",
            Unlock::Chests(_) => "open 5 chests",
            Unlock::Achievements(5) => "earn 5 achievements",
            Unlock::Achievements(_) => "earn 10 achievements",
            Unlock::Buy(_) => "buy it from the Barter Owl",
            Unlock::Free => "",
        }
    }
}

pub struct Furniture {
    /// Saved id: never change or reuse it
    pub id: u8,
    pub name: &'static str,
    /// Hangs on a wall spot (otherwise it stands on a floor spot)
    pub wall: bool,
    pub unlock: Unlock,
}

pub struct Pattern {
    pub name: &'static str,
    pub unlock: Unlock,
}

/// The 16 pieces of furniture. The order inside each kind is the order X
/// cycles through them; ids are saved.
pub const CATALOG: [Furniture; 16] = [
    Furniture { id: 1, name: "BED", wall: false, unlock: Unlock::Free },
    Furniture { id: 2, name: "RUG", wall: false, unlock: Unlock::Free },
    Furniture { id: 3, name: "TABLE", wall: false, unlock: Unlock::Free },
    Furniture { id: 4, name: "CHAIR", wall: false, unlock: Unlock::Free },
    Furniture { id: 5, name: "POTTED PLANT", wall: false, unlock: Unlock::Free },
    Furniture { id: 6, name: "BOOKSHELF", wall: false, unlock: Unlock::Chests(5) },
    Furniture { id: 7, name: "FLOOR LAMP", wall: false, unlock: Unlock::Buy(15) },
    Furniture { id: 8, name: "ARMCHAIR", wall: false, unlock: Unlock::Buy(25) },
    Furniture { id: 9, name: "STOVE", wall: false, unlock: Unlock::Buy(30) },
    Furniture { id: 10, name: "WARDROBE", wall: false, unlock: Unlock::Achievements(10) },
    Furniture { id: 11, name: "FISHBOWL", wall: false, unlock: Unlock::Fish(3) },
    Furniture { id: 12, name: "MUSIC BOX", wall: false, unlock: Unlock::Guardians(5) },
    Furniture { id: 13, name: "PAINTING", wall: true, unlock: Unlock::Free },
    Furniture { id: 14, name: "WALL CLOCK", wall: true, unlock: Unlock::Buy(20) },
    Furniture { id: 15, name: "BANNER", wall: true, unlock: Unlock::Guardians(3) },
    Furniture { id: 16, name: "TROPHY SHELF", wall: true, unlock: Unlock::Guardians(1) },
];

pub const WALLPAPERS: [Pattern; 6] = [
    Pattern { name: "CREAM STRIPES", unlock: Unlock::Free },
    Pattern { name: "MEADOW LEAVES", unlock: Unlock::Free },
    Pattern { name: "SKY DOTS", unlock: Unlock::Chests(5) },
    Pattern { name: "ROSE DAMASK", unlock: Unlock::Achievements(5) },
    Pattern { name: "STARRY NIGHT", unlock: Unlock::Guardians(2) },
    Pattern { name: "ROYAL GOLD", unlock: Unlock::Guardians(8) },
];

pub const FLOORS: [Pattern; 4] = [
    Pattern { name: "OAK PLANKS", unlock: Unlock::Free },
    Pattern { name: "CHECKER TILES", unlock: Unlock::Free },
    Pattern { name: "WOVEN STRAW", unlock: Unlock::Fish(5) },
    Pattern { name: "MARBLE", unlock: Unlock::Guardians(4) },
];

pub fn furniture(id: u8) -> Option<&'static Furniture> {
    CATALOG.iter().find(|f| f.id == id)
}

/// Whether something can go on a spot right now
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Avail {
    Yes,
    /// For sale and not bought yet: it shows as a preview with its price
    Preview(i32),
    Locked,
}

impl Default for Home {
    fn default() -> Self {
        Home {
            enabled: false,
            level: 0,
            base_rows: 0,
            rooms: Vec::new(),
            owned: 0,
            prog: [0; 4],
            inside: -1,
            at: -1,
            near: -1,
            doors: Vec::new(),
            origin: Vec::new(),
            seq: 0,
            sent_seq: 0,
        }
    }
}

impl Home {
    pub fn avail(&self, u: Unlock, owned: bool) -> Avail {
        let ok = |have: i32, need: i32| if have >= need { Avail::Yes } else { Avail::Locked };
        match u {
            Unlock::Free => Avail::Yes,
            Unlock::Buy(p) => {
                if owned {
                    Avail::Yes
                } else {
                    Avail::Preview(p)
                }
            }
            Unlock::Guardians(n) => ok(self.prog[0], n),
            Unlock::Fish(n) => ok(self.prog[1], n),
            Unlock::Chests(n) => ok(self.prog[2], n),
            Unlock::Achievements(n) => ok(self.prog[3], n),
        }
    }

    pub fn item_avail(&self, id: u8) -> Avail {
        match furniture(id) {
            Some(f) => self.avail(f.unlock, self.owned & (1 << f.id) != 0),
            None => Avail::Yes,
        }
    }

    /// Bits of the spots that hold a preview (for sale, not bought yet)
    pub fn ghosts(&self, room: usize) -> u32 {
        let r = &self.rooms[room];
        let mut bits = 0;
        for (k, &id) in r.floor.iter().chain(r.wall.iter()).enumerate() {
            if id != 0 && self.item_avail(id) != Avail::Yes {
                bits |= 1 << k;
            }
        }
        bits
    }

    /// The layout as saved: previews you didn't buy are left out
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for i in 0..self.rooms.len() {
            let key = save_key(self.level, i);
            let r = &self.rooms[i];
            let mut parts: Vec<String> = Vec::with_capacity(9);
            for &id in r.floor.iter().chain(r.wall.iter()) {
                let keep = id != 0 && matches!(self.item_avail(id), Avail::Yes | Avail::Locked);
                parts.push(if keep { id.to_string() } else { "0".to_string() });
            }
            parts.push(r.paper.to_string());
            parts.push(r.flooring.to_string());
            out.push_str(&key);
            out.push('=');
            out.push_str(&parts.join("."));
            out.push('\n');
        }
        out.push_str("homeown=");
        out.push_str(&self.owned.to_string());
        out.push('\n');
        out
    }

    /// Reads the layout (`homea`, `homeb` in R-1, `home<n>` in the other
    /// realms, `homeown`) and the client's progress (`homeprog`) from a save.
    /// Keys of other realms are ignored. Every key is optional. Returns true
    /// if the layout changed.
    pub fn apply(&mut self, map: &HashMap<&str, &str>) -> bool {
        if let Some(v) = map.get("homeprog") {
            let f: Vec<i32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if f.len() == 4 {
                for (p, x) in self.prog.iter_mut().zip(f) {
                    *p = x.max(0);
                }
            }
        }
        let mut changed = false;
        if let Some(v) = map.get("homeown") {
            if let Ok(n) = v.trim().parse::<u32>() {
                let valid = CATALOG.iter().fold(0u32, |m, f| m | (1 << f.id));
                self.owned = n & valid;
                changed = true;
            }
        }
        for i in 0..self.rooms.len() {
            let key = save_key(self.level, i);
            let Some(v) = map.get(key.as_str()) else {
                continue;
            };
            let f: Vec<u8> = v.split('.').map(|x| x.trim().parse().unwrap_or(0)).collect();
            if f.len() != HOME_FLOOR_SLOTS + HOME_WALL_SLOTS + 2 {
                continue;
            }
            let fits = |id: u8, wall: bool| furniture(id).is_some_and(|x| x.wall == wall);
            let r = &mut self.rooms[i];
            for k in 0..HOME_FLOOR_SLOTS {
                r.floor[k] = if fits(f[k], false) { f[k] } else { 0 };
            }
            for k in 0..HOME_WALL_SLOTS {
                let id = f[HOME_FLOOR_SLOTS + k];
                r.wall[k] = if fits(id, true) { id } else { 0 };
            }
            let p = f[HOME_FLOOR_SLOTS + HOME_WALL_SLOTS];
            let fl = f[HOME_FLOOR_SLOTS + HOME_WALL_SLOTS + 1];
            r.paper = if (p as usize) < WALLPAPERS.len() { p } else { 0 };
            r.flooring = if (fl as usize) < FLOORS.len() { fl } else { 0 };
            changed = true;
        }
        if changed {
            self.seq = self.seq.wrapping_add(1);
        }
        changed
    }
}

impl RealmWorld {
    /// Adds the rooms of the realm's houses under its map (after everything
    /// else is generated, so nothing in the realm moves). The first
    /// `houses_in(level)` HouseA/HouseB decors the generator placed get a
    /// door; a realm without house decor gets no rooms.
    pub fn add_home_rooms(&mut self) {
        let level = self.level_index;
        let mut doors: Vec<(f32, f32)> = self
            .decor
            .iter()
            .filter(|d| matches!(d.kind, DecorKind::HouseA | DecorKind::HouseB))
            .take(houses_in(level))
            .map(|d| (d.x, d.y))
            .collect();
        // Every room has to fit inside the map's columns
        while doors.last().is_some() && room_col(doors.len() - 1) + ROOM_W + 1 > self.cols as i32 {
            doors.pop();
        }
        if doors.is_empty() {
            return;
        }
        let base = self.rows;
        let rows = base + EXTRA_ROWS;
        self.tiles.resize(self.cols * rows, tile::BEDROCK);
        self.paint.resize(self.cols * rows, paint::NONE);
        self.tile_damage.resize(self.cols * rows, 0);
        self.rows = rows;
        let (paper, flooring) = starter_look(level);
        let n = doors.len();
        let mut h = Home {
            enabled: true,
            level,
            base_rows: base,
            rooms: vec![HomeRoom { paper, flooring, ..HomeRoom::default() }; n],
            doors,
            ..Home::default()
        };
        for i in 0..n {
            let (oc, or) = (room_col(i), base as i32 + ROOM_TOP);
            h.origin.push((oc, or));
            for r in (or + 1)..(or + ROOM_H - 1) {
                for c in (oc + 1)..(oc + ROOM_W - 1) {
                    self.tiles[r as usize * self.cols + c as usize] = tile::AIR;
                }
            }
        }
        self.home = h;
    }

    /// The rows of the realm you play in (without the rooms)
    pub fn play_rows(&self) -> usize {
        if self.home.enabled {
            self.home.base_rows
        } else {
            self.rows
        }
    }

    /// x of a spot inside a room (`i` = cells from the left wall)
    pub fn home_x(&self, room: usize, i: i32) -> f32 {
        (self.home.origin[room].0 + 1 + i) as f32 * TS + TS * 0.5
    }

    /// y of a room's floor (where you stand)
    pub fn home_floor_y(&self, room: usize) -> f32 {
        (self.home.origin[room].1 + ROOM_H - 1) as f32 * TS
    }

    /// The room a point is in (-1 = none)
    pub fn home_room_at(&self, x: f32, y: f32) -> i8 {
        if !self.home.enabled {
            return -1;
        }
        for (i, &(oc, or)) in self.home.origin.iter().enumerate() {
            let (x0, y0) = (oc as f32 * TS, or as f32 * TS);
            if x >= x0 && x < x0 + ROOM_W as f32 * TS && y >= y0 && y < y0 + ROOM_H as f32 * TS {
                return i as i8;
            }
        }
        -1
    }

    /// No tool may change a cell of a room's shell or what's inside (nor
    /// the bedrock around the rooms, under the realm's map)
    pub fn home_protects(&self, c: i32, r: i32) -> bool {
        self.home.enabled
            && (r >= self.home.base_rows as i32
                || self.home.origin.iter().any(|&(oc, or)| {
                    c >= oc && c < oc + ROOM_W && r >= or && r < or + ROOM_H
                }))
    }

    /// The camera inside a room: the room fills the screen (centered when
    /// the screen is bigger than the room)
    pub fn home_camera(&self, view_w: f32, view_h: f32) -> Option<(f32, f32)> {
        if self.home.inside < 0 {
            return None;
        }
        let (oc, or) = self.home.origin[self.home.inside as usize];
        let (x0, y0) = (oc as f32 * TS, or as f32 * TS);
        let (rw, rh) = (ROOM_W as f32 * TS, ROOM_H as f32 * TS);
        let tx = if view_w >= rw {
            x0 + (rw - view_w) * 0.5
        } else {
            (self.pcx() + self.player.facing * 32.0 - view_w * 0.5).clamp(x0, x0 + rw - view_w)
        };
        // The floor sits above the hint box at the bottom of the screen
        let ty = if view_h >= rh {
            y0 + rh - view_h + 28.0
        } else {
            (self.pcy() - view_h * 0.55).clamp(y0, y0 + rh - view_h)
        };
        Some((tx, ty))
    }

    /// The spot you stand at inside a room (-1 = none)
    fn home_spot(&self, room: usize) -> i8 {
        let px = self.pcx();
        let near = |i: i32| (px - self.home_x(room, i)).abs() < 18.0;
        if near(EXIT_I) {
            return SPOT_EXIT;
        }
        if near(BOOK_I) {
            return SPOT_BOOK;
        }
        for (k, &i) in FLOOR_I.iter().enumerate() {
            if near(i) {
                return k as i8;
            }
        }
        for (k, &i) in WALL_I.iter().enumerate() {
            if near(i) {
                return (HOME_FLOOR_SLOTS + k) as i8;
            }
        }
        -1
    }

    /// Doors, spots and decorating. Returns (inside a house, ▲ was used).
    pub(super) fn update_home(
        &mut self,
        events: &mut Vec<RealmEvent>,
        fire_pressed: bool,
        spin_pressed: bool,
        up_pressed: bool,
    ) -> (bool, bool) {
        if !self.home.enabled {
            return (false, false);
        }
        let room = self.home_room_at(self.pcx(), self.pcy());
        self.home.inside = room;
        if room < 0 {
            self.home.at = -1;
            // Outdoors: the doors of the houses
            let foot = self.player.y + self.player.h;
            let mut near = -1;
            for (i, &(dx, dy)) in self.home.doors.iter().enumerate() {
                if dx > 0.0 && (self.pcx() - dx).abs() < 20.0 && (foot - dy).abs() < 24.0 {
                    near = i as i8;
                }
            }
            if near != self.home.near {
                self.home.near = near;
                if near >= 0 {
                    let name = house_name(self.home.level, near as usize);
                    if name == "YOUR HOUSE" {
                        self.show_hint("▲ ENTER YOUR HOUSE", 150);
                    } else {
                        self.show_hint(&format!("▲ ENTER THE {}", name), 150);
                    }
                }
            }
            if near >= 0 && up_pressed && !self.player.climbing {
                self.home_enter(events, near as usize);
                return (true, true);
            }
            return (false, false);
        }
        self.home.near = -1;
        let room = room as usize;
        let spot = self.home_spot(room);
        if spot != self.home.at {
            self.home.at = spot;
            if spot >= 0 {
                self.home_spot_hint(room, spot, None);
            }
        }
        let mut used_up = false;
        if up_pressed {
            used_up = true;
            if spot == SPOT_EXIT {
                self.home_exit(events, room);
                return (false, true);
            }
            if spot >= 0 && spot < SPOT_BOOK {
                self.home_buy(events, room, spot as usize);
            }
        }
        if fire_pressed || spin_pressed {
            let dir = if fire_pressed { 1 } else { -1 };
            match spot {
                SPOT_BOOK => self.home_pattern(events, room, fire_pressed),
                s if s >= 0 && s < SPOT_BOOK => self.home_cycle(events, room, s as usize, dir),
                _ => {}
            }
        }
        (true, used_up)
    }

    /// Walks in through the door of house `i`
    pub fn home_enter(&mut self, events: &mut Vec<RealmEvent>, i: usize) {
        let fighting = self.guardian.as_ref().is_some_and(|g| g.active && !g.defeated)
            || self.active_brawl.is_some()
            || self.fury;
        if fighting {
            self.show_hint("You can't go home in the middle of a fight!", 180);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        // 3.33: not as a giant or tiny (R-12), upside down (R-13), in a
        // bubble (R-10), in the mine cart (R-18), as a ghost (R-23) or with
        // your eyes closed (R-25)
        let changed = self.size_state != 0
            || self.eyes_closed
            || self.grav_inv
            || self.riding.is_some()
            || self.float_timer > 0
            || self.cart_on
            || self.ghost_timer > 0
            || self.possess_idx >= 0;
        if changed {
            self.show_hint("You can't go in like this: go back to normal first", 180);
            events.push(RealmEvent::Sfx("goal_locked"));
            return;
        }
        self.fail_trial();
        self.fishing = None;
        let x = self.home_x(i, EXIT_I);
        let y = self.home_floor_y(i);
        let p = &mut self.player;
        p.x = x - p.w * 0.5;
        p.y = y - p.h;
        p.vx = 0.0;
        p.vy = 0.0;
        p.facing = 1.0;
        p.climbing = false;
        p.slamming = false;
        p.dash_timer = 0;
        p.drill_up = 0;
        p.hooked = false;
        p.stuck = StuckState::None;
        p.last_safe_x = p.x;
        p.last_safe_y = p.y;
        self.home.inside = i as i8;
        self.home.at = SPOT_EXIT;
        self.home.near = -1;
        self.return_hold = 0;
        let name = house_name(self.home.level, i);
        self.show_hint(
            &format!("{} • stand on a spot: X and Y change what goes there • ▲ at the door goes out", name),
            300,
        );
        self.fx(fxk::SPARKLE, x, y - 20.0, fxc::YELLOW, 14);
        events.extend([RealmEvent::Sfx("gate_open"), RealmEvent::Haptic("light")]);
    }

    /// Goes back out in front of house `i`. Previews you didn't buy go
    /// back to the Barter Owl.
    pub fn home_exit(&mut self, events: &mut Vec<RealmEvent>, i: usize) {
        let ghosts = self.home.ghosts(i);
        if ghosts != 0 {
            let r = &mut self.home.rooms[i];
            for k in 0..HOME_FLOOR_SLOTS + HOME_WALL_SLOTS {
                if ghosts & (1 << k) != 0 {
                    if k < HOME_FLOOR_SLOTS {
                        r.floor[k] = 0;
                    } else {
                        r.wall[k - HOME_FLOOR_SLOTS] = 0;
                    }
                }
            }
            self.home.seq = self.home.seq.wrapping_add(1);
        }
        let (dx, dy) = self.home.doors[i];
        let p = &mut self.player;
        p.x = dx - p.w * 0.5;
        p.y = dy - p.h;
        p.vx = 0.0;
        p.vy = 0.0;
        p.last_safe_x = p.x;
        p.last_safe_y = p.y;
        self.home.inside = -1;
        self.home.at = -1;
        // Standing at the door again: no need to repeat its hint
        self.home.near = i as i8;
        self.camera_x = self.pcx() - 320.0;
        self.camera_y = self.pcy() - 190.0;
        if self.home.level == 0 {
            self.show_hint("Back in Root Village", 150);
        } else {
            self.show_hint("Back outside", 150);
        }
        events.extend([RealmEvent::Sfx("gate_open"), RealmEvent::Haptic("light")]);
    }

    fn slot_get(&self, room: usize, k: usize) -> u8 {
        let r = &self.home.rooms[room];
        if k < HOME_FLOOR_SLOTS {
            r.floor[k]
        } else {
            r.wall[k - HOME_FLOOR_SLOTS]
        }
    }

    fn slot_set(&mut self, room: usize, k: usize, id: u8) {
        let r = &mut self.home.rooms[room];
        if k < HOME_FLOOR_SLOTS {
            r.floor[k] = id;
        } else {
            r.wall[k - HOME_FLOOR_SLOTS] = id;
        }
        self.home.seq = self.home.seq.wrapping_add(1);
    }

    /// Where the thing on spot `k` stands (for sparkles)
    fn slot_pos(&self, room: usize, k: usize) -> (f32, f32) {
        let fy = self.home_floor_y(room);
        if k < HOME_FLOOR_SLOTS {
            (self.home_x(room, FLOOR_I[k]), fy - 20.0)
        } else {
            (self.home_x(room, WALL_I[k - HOME_FLOOR_SLOTS]), fy - WALL_UP)
        }
    }

    fn home_spot_hint(&mut self, room: usize, spot: i8, locked: Option<(usize, &'static str, &'static str)>) {
        match spot {
            SPOT_EXIT => self.show_hint("DOOR • ▲ goes back outside", 150),
            SPOT_BOOK => {
                self.show_hint("PATTERN BOOK • X changes the wallpaper, Y the floor", 200)
            }
            s if s >= 0 => {
                let k = s as usize;
                let label = if k < HOME_FLOOR_SLOTS { "FLOOR SPOT" } else { "WALL SPOT" };
                let id = self.slot_get(room, k);
                let name = furniture(id).map(|f| f.name).unwrap_or("EMPTY");
                let msg = match (self.home.item_avail(id), locked) {
                    (Avail::Preview(price), _) if id != 0 => format!(
                        "{}: {} for {} ● • ▲ buys it from the Barter Owl",
                        label, name, price
                    ),
                    (_, Some((n, next, rule))) => format!(
                        "{}: {} • {} locked, next: {} ({})",
                        label, name, n, next, rule
                    ),
                    _ => format!("{}: {} • X next, Y back", label, name),
                };
                self.show_hint(&msg, 240);
            }
            _ => {}
        }
    }

    /// X (dir 1) or Y (dir -1) on a floor or wall spot: the next thing that
    /// can go there. Locked things are skipped; things for sale show as a
    /// preview with their price.
    fn home_cycle(&mut self, events: &mut Vec<RealmEvent>, room: usize, k: usize, dir: i32) {
        let wall = k >= HOME_FLOOR_SLOTS;
        let mut list: Vec<u8> = vec![0];
        let mut locked = 0;
        let mut next: Option<&'static Furniture> = None;
        for f in CATALOG.iter().filter(|f| f.wall == wall) {
            if self.home.item_avail(f.id) == Avail::Locked {
                locked += 1;
                if next.is_none() {
                    next = Some(f);
                }
            } else {
                list.push(f.id);
            }
        }
        let cur = self.slot_get(room, k);
        let idx = list.iter().position(|&x| x == cur).unwrap_or(0) as i32;
        let id = list[(idx + dir).rem_euclid(list.len() as i32) as usize];
        self.slot_set(room, k, id);
        let (x, y) = self.slot_pos(room, k);
        let preview = self.home.item_avail(id) != Avail::Yes;
        self.fx(fxk::SPARKLE, x, y, if preview { fxc::SKY } else { fxc::YELLOW }, 10);
        self.fx(fxk::DUST, x, y + 14.0, fxc::CREAM, 4);
        events.extend([RealmEvent::Sfx("switch_toggle"), RealmEvent::Haptic("tick")]);
        let lock = next.map(|f| (locked, f.name, f.unlock.rule()));
        self.home_spot_hint(room, k as i8, lock);
    }

    /// The pattern book: X the next wallpaper, Y the next floor
    fn home_pattern(&mut self, events: &mut Vec<RealmEvent>, room: usize, paper: bool) {
        let list: &[Pattern] = if paper { &WALLPAPERS } else { &FLOORS };
        let cur = if paper { self.home.rooms[room].paper } else { self.home.rooms[room].flooring } as usize;
        let mut pick = cur;
        for step in 1..=list.len() {
            let i = (cur + step) % list.len();
            if self.home.avail(list[i].unlock, false) == Avail::Yes {
                pick = i;
                break;
            }
        }
        if paper {
            self.home.rooms[room].paper = pick as u8;
        } else {
            self.home.rooms[room].flooring = pick as u8;
        }
        self.home.seq = self.home.seq.wrapping_add(1);
        let label = if paper { "WALLPAPER" } else { "FLOOR" };
        let name = list[pick].name;
        let locked: Vec<&Pattern> = list.iter().filter(|p| self.home.avail(p.unlock, false) == Avail::Locked).collect();
        let msg = match locked.first() {
            Some(p) => format!("{}: {} • {} locked, next: {} ({})", label, name, locked.len(), p.name, p.unlock.rule()),
            None => format!("{}: {} • X next, Y back", label, name),
        };
        self.show_hint(&msg, 240);
        let x = self.home_x(room, BOOK_I);
        let y = self.home_floor_y(room) - 40.0;
        self.fx(fxk::SPARKLE, x, y, fxc::PINK, 12);
        events.extend([RealmEvent::Sfx("paint"), RealmEvent::Haptic("tick")]);
    }

    /// ▲ on a spot with a preview: buys it from the Barter Owl's catalog
    fn home_buy(&mut self, events: &mut Vec<RealmEvent>, room: usize, k: usize) {
        let id = self.slot_get(room, k);
        let Avail::Preview(price) = self.home.item_avail(id) else {
            return;
        };
        let (x, y) = self.slot_pos(room, k);
        if self.orbs < price {
            let missing = price - self.orbs;
            self.text(x, y - 30.0, &format!("NEED {} ●", missing), fxc::RED);
            events.extend([RealmEvent::Sfx("goal_locked"), RealmEvent::Haptic("warning")]);
            return;
        }
        self.orbs -= price;
        self.score += 200;
        self.home.owned |= 1 << id;
        self.home.seq = self.home.seq.wrapping_add(1);
        let name = furniture(id).map(|f| f.name).unwrap_or("");
        self.show_hint(&format!("{} is yours! The Barter Owl delivered it", name), 240);
        self.fx(fxk::SPARKLE, x, y, fxc::GOLD, 22);
        self.text(x, y - 30.0, "THANKS!", fxc::GOLD);
        events.extend([RealmEvent::Sfx("buy"), RealmEvent::Haptic("success")]);
    }

    /// After loading a save: you may have saved inside a house
    pub fn home_after_load(&mut self) {
        if !self.home.enabled {
            return;
        }
        self.home.inside = self.home_room_at(self.pcx(), self.pcy());
        self.home.at = -1;
        self.home.near = -1;
    }

    /// pe_debug 19, in any realm with houses: `arg & 0xff` is the house to
    /// walk into (0 the first; in R-1 0 is your house and 1 the guest
    /// cottage); a number past the last house (R-1: 2, elsewhere 1, or 0xff
    /// anywhere) goes back outside. With `arg >> 16` = id + 1 it places
    /// furniture id on spot `(arg >> 8) & 0xff` of that house instead (0..3
    /// floor, 4..6 wall, 7 wallpaper, 8 floor), and marks it as owned.
    pub fn home_debug(&mut self, arg: u32) -> u32 {
        if !self.home.enabled {
            return 0;
        }
        let n = self.home.rooms.len();
        let house = (arg & 0xff) as usize;
        let item = arg >> 16;
        if item > 0 {
            if house >= n {
                return 0;
            }
            let id = (item - 1) as u8;
            let k = ((arg >> 8) & 0xff) as usize;
            match k {
                7 if (id as usize) < WALLPAPERS.len() => self.home.rooms[house].paper = id,
                8 if (id as usize) < FLOORS.len() => self.home.rooms[house].flooring = id,
                k if k < HOME_FLOOR_SLOTS + HOME_WALL_SLOTS => {
                    let wall = k >= HOME_FLOOR_SLOTS;
                    if id != 0 && !furniture(id).is_some_and(|f| f.wall == wall) {
                        return 0;
                    }
                    if id != 0 {
                        self.home.owned |= 1 << id;
                    }
                    self.slot_set(house, k, id);
                }
                _ => return 0,
            }
            self.home.seq = self.home.seq.wrapping_add(1);
            return 1;
        }
        let mut ev = Vec::new();
        if self.home.inside >= 0 {
            let cur = self.home.inside as usize;
            self.home_exit(&mut ev, cur);
        }
        if house < n {
            self.home_enter(&mut ev, house);
            (self.home.inside == house as i8) as u32
        } else {
            1
        }
    }
}
