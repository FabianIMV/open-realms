// ============================================================================
// R-30 FLIPPER HEIGHTS (360 x 112): a towering pinball cabinet at night. The
// Coin Slot (the village, with a coolant pool and a hatch down to the
// works), the Bumper Garden (pop bumpers, slingshots, the T-O-P lanes and a
// bank of drop targets), the Tilt Mechanism under them (gears, springs, a
// coolant pool, a bank that opens the way, a plunger back up and the hidden
// bonus lane), then the tower: the zigzag Flipper Shaft, the Rail Ramps, the
// Drop Target Gallery, the Jackpot Spire with its plunger and the W-I-N
// lanes, and at the very top the Backglass Arena, where the Jackpot Warden
// keeps score. Then the exit.
//  - X swings the left flippers, Y the right ones.
// ============================================================================

use super::{tc, Gen};
use crate::sim::flipper::{ARENA, ARENA_FLIP_D, ARENA_L, ARENA_R, BALL_R, BONUS, FLIP_LEN, G, MECH, REST, WARDEN_C, WARDEN_FOOT, WARDEN_H, WARDEN_HP, WARDEN_W};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 112;
/// The Flipper Shaft: its walls (west wall, east wall) and the row its east
/// wall starts at
pub const SHAFT_W: i32 = 120;
pub const SHAFT_E: i32 = 134;
pub const SHAFT_TOP: i32 = 56;
/// The rail ramps: the first ledge (over the top of the shaft) and where
/// the next six start
pub const RAMP_TOP: i32 = 52;
pub const RAMP_C: i32 = 143;
/// The Target Gallery's floor, its gate and the spire's ledge
pub const GALLERY: i32 = 40;
pub const LEDGE: i32 = 22;
/// The column of the gallery's bank of targets (hung from the deck)
pub const BANK_C: i32 = 198;
/// The slab over the ramps hall (its top row)
pub const DECK: i32 = 25;
/// The tower's east wall
pub const TOWER_E: i32 = 234;

/// A slab with a neon top
fn slab(g: &mut Gen, c: i32, top: i32, w: i32, h: i32) {
    g.rect(c, top, w, h, tile::FLIP_WALL);
    g.rect(c, top, w, 1, tile::FLIP_FLOOR);
}

/// A flipper pivoting at (x, y)
fn flipper(g: &mut Gen, x: f32, y: f32, side: i8) {
    g.w.flippers.push(Flipper {
        x,
        y,
        side,
        len: FLIP_LEN,
        angle: REST,
        up_timer: 0,
        rising: false,
    });
}

/// A flipper standing on the floor: its pivot on the left edge of column `c`
/// and its tip just touching the floor
fn ground_flipper(g: &mut Gen, c: i32, floor: i32, side: i8) {
    let drop = FLIP_LEN * REST.cos() * REST.tan();
    flipper(g, c as f32 * TS, floor as f32 * TS - drop, side);
}

fn ball(g: &mut Gen, x: f32, y: f32, fury_only: bool) {
    g.w.steel_balls.push(SteelBall {
        x,
        y,
        vx: 0.0,
        vy: 0.0,
        home_x: x,
        home_y: y,
        respawn: if fury_only { 1 } else { 0 },
        idle: 0,
        fury_only,
    });
}

fn bumper(g: &mut Gen, c: i32, r: i32) {
    g.w.bumpers.push(Bumper { x: tc(c), y: r as f32 * TS + TS * 0.5, r: 20.0, flash: 0 });
}

/// A slingshot standing on the floor at column `c` (two tiles wide)
fn sling(g: &mut Gen, c: i32, floor: i32, side: i8) {
    g.w.slings.push(Sling { x: c as f32 * TS + 6.0, y: floor as f32 * TS - 30.0, w: 52.0, h: 30.0, side, flash: 0 });
}

fn lane(g: &mut Gen, c: i32, floor: i32, group: u8, letter: char) {
    g.w.lanes.push(Lane { x: tc(c), y: floor as f32 * TS, group, letter: letter as u8, lit: false });
}

/// A lit gate across the cells of a rectangle (its index is returned)
fn gate(g: &mut Gen, c: i32, r: i32, w: i32, h: i32) -> i32 {
    let mut cells = Vec::new();
    for rr in r..r + h {
        for cc in c..c + w {
            g.set(cc, rr, tile::FLIP_GATE);
            cells.push((cc, rr));
        }
    }
    g.w.flip_gates.push(cells);
    g.w.flip_gates.len() as i32 - 1
}

fn bank(g: &mut Gen, cells: &[(i32, i32)], gate: i32) {
    for &(c, r) in cells {
        g.set(c, r, tile::DROP_TARGET);
    }
    g.w.target_banks.push(TargetBank { cells: cells.to_vec(), gate });
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Flipper, COLS, ROWS, 3_030_303);
    g.w.hint = "The Coin Slot • X swings the left flippers • Y the right ones".to_string();

    let w = COLS as i32 - 2;
    g.rect(1, G, w, 1, tile::FLIP_FLOOR);
    g.rect(1, G + 1, w, ROWS as i32 - G - 2, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. The Coin Slot (the village): a coolant pool, the hatch down to
    //    the Tilt Mechanism and a practice flipper up to a ledge
    // ------------------------------------------------------------------
    g.rect(36, G, 7, 2, tile::WATER);
    g.rect(37, G + 2, 5, 2, tile::AIR);
    g.secret(37, G + 2, 5, 2);
    g.rect(46, G, 2, MECH - 4 - G, tile::AIR);
    g.rect(46, G, 1, MECH - G, tile::VINE);
    ground_flipper(&mut g, 52, G, -1);
    slab(&mut g, 57, G - 6, 6, 2);

    // ------------------------------------------------------------------
    // 2. The Bumper Garden: bumpers, two slingshots, a shelf with the
    //    T-O-P lanes (a flipper up to it), a bank of drop targets on the
    //    floor and the gate into the tower
    // ------------------------------------------------------------------
    for (c, r) in [(76, G - 4), (82, G - 4), (79, G - 7), (104, G - 12), (110, G - 12)] {
        bumper(&mut g, c, r);
    }
    sling(&mut g, 70, G, 1);
    sling(&mut g, 92, G, 1);
    ground_flipper(&mut g, 87, G, -1);
    slab(&mut g, 96, G - 7, 18, 2);
    for c in [97, 101, 105, 109] {
        g.rect(c, G - 9, 1, 2, tile::FLIP_WALL);
    }
    lane(&mut g, 99, G - 7, 0, 'T');
    lane(&mut g, 103, G - 7, 0, 'O');
    lane(&mut g, 107, G - 7, 0, 'P');
    bank(&mut g, &[(110, G - 1), (112, G - 1), (114, G - 1)], -1);
    // The tower's west wall, with the garden gate at its foot
    g.rect(SHAFT_W, 3, 2, G - 5 - 3, tile::FLIP_WALL);
    let gate_top = gate(&mut g, SHAFT_W, G - 5, 2, 5);

    // ------------------------------------------------------------------
    // 3. The Tilt Mechanism under the garden: the hatch comes down at its
    //    west end; the hidden bonus lane behind a cracked wall, a coolant
    //    pool, a bank of drop targets on the floor that opens a gate, and a
    //    plunger up a shaft back into the garden
    // ------------------------------------------------------------------
    g.rect(39, MECH - 4, 80, 4, tile::AIR);
    g.rect(39, MECH, 80, 1, tile::FLIP_FLOOR);
    let (bc, br, bw, bh) = BONUS;
    g.rect(bc + bw, br, 1, bh, tile::CRACKED);
    g.rect(bc, br, bw, bh, tile::AIR);
    g.rect(bc, br + bh, bw, 1, tile::FLIP_FLOOR);
    g.secret(bc, br, bw, bh);
    lane(&mut g, bc + bw - 2, MECH, 255, 'B');
    g.rect(70, MECH, 6, 2, tile::WATER);
    ground_flipper(&mut g, 78, MECH, -1);
    bank(&mut g, &[(86, MECH - 1), (88, MECH - 1), (90, MECH - 1)], 1);
    let _ = gate(&mut g, 94, MECH - 4, 2, 4);
    g.rect(116, MECH - 15, 3, 11, tile::AIR);
    g.rect(116, G, 3, 1, tile::AIR);
    g.w.plungers.push(Plunger { x: 117.5 * TS, y: MECH as f32 * TS, charge: 0 });

    // ------------------------------------------------------------------
    // 4. The Flipper Shaft: flippers on alternate walls all the way up
    // ------------------------------------------------------------------
    g.rect(SHAFT_E, SHAFT_TOP, 2, G - 7 - SHAFT_TOP + 1, tile::FLIP_WALL);
    let (xl, xr) = ((SHAFT_W + 2) as f32 * TS, SHAFT_E as f32 * TS);
    let y0 = G as f32 * TS - FLIP_LEN * REST.cos() * REST.tan();
    for k in 0..7 {
        let y = y0 - k as f32 * 6.0 * TS;
        if k % 2 == 0 {
            flipper(&mut g, xl, y, -1);
        } else {
            flipper(&mut g, xr, y, 1);
        }
    }

    // ------------------------------------------------------------------
    // 5. The Rail Ramps: rail ledges climbing east from the top of the
    //    shaft to the Target Gallery, under the deck slab
    // ------------------------------------------------------------------
    for k in 0..7 {
        let (c, w) = if k == 0 { (128, 14) } else { (RAMP_C + (k - 1) * 7, 6) };
        let top = RAMP_TOP - 2 * k;
        // Rails are jump-through: the first one, over the top of the shaft,
        // has no girder under it, so the flippers throw you up through it
        g.rect(c, top, w, 1, tile::FLIP_RAIL);
        if k > 0 {
            g.rect(c, top + 1, w, 1, tile::FLIP_WALL);
        }
    }
    bumper(&mut g, 149, 44);
    bumper(&mut g, 170, 38);
    slab(&mut g, SHAFT_W, DECK, 216 - SHAFT_W, 2);

    // ------------------------------------------------------------------
    // 6. The Target Gallery: a flipper with a steel ball, a bank of three
    //    targets up on a post and the gate to the Jackpot Spire
    // ------------------------------------------------------------------
    slab(&mut g, 186, GALLERY, TOWER_E - 186, 2);
    ground_flipper(&mut g, 192, GALLERY, -1);
    g.set(196, GALLERY - 1, tile::FLIP_WALL);
    ball(&mut g, 192.0 * TS + 30.0, GALLERY as f32 * TS - 90.0, false);
    g.rect(BANK_C, DECK + 2, 1, 2, tile::FLIP_WALL);
    bank(&mut g, &[(BANK_C, DECK + 6), (BANK_C, DECK + 5), (BANK_C, DECK + 4)], 2);
    g.rect(214, DECK + 2, 2, GALLERY - 5 - DECK - 2, tile::FLIP_WALL);
    let _ = gate(&mut g, 214, GALLERY - 5, 2, 5);

    // ------------------------------------------------------------------
    // 7. The Jackpot Spire: a plunger lane up the east side to the ledge
    //    with the W-I-N lanes, and the gate into the Backglass Arena
    // ------------------------------------------------------------------
    slab(&mut g, 216, LEDGE, 15, 1);
    // (a crawl gap under it, at the floor, leads to the plunger)
    g.rect(229, LEDGE + 1, 1, GALLERY - LEDGE - 2, tile::FLIP_WALL);
    g.w.plungers.push(Plunger { x: 232.0 * TS, y: GALLERY as f32 * TS, charge: 0 });
    for c in [221, 225] {
        g.rect(c, LEDGE - 2, 1, 2, tile::FLIP_WALL);
    }
    lane(&mut g, 227, LEDGE, 3, 'W');
    lane(&mut g, 223, LEDGE, 3, 'I');
    lane(&mut g, 219, LEDGE, 3, 'N');
    g.rect(TOWER_E, 3, 2, LEDGE - 5 - 3, tile::FLIP_WALL);
    let _ = gate(&mut g, TOWER_E, LEDGE - 5, 2, 5);
    g.rect(TOWER_E, LEDGE, 2, G - LEDGE, tile::FLIP_WALL);

    // ------------------------------------------------------------------
    // 8. The Backglass Arena and the exit: the cabinet body below them,
    //    two flippers with their ball hoppers (and two more balls for the
    //    multiball of the fury)
    // ------------------------------------------------------------------
    g.rect(ARENA_L, ARENA, COLS as i32 - 1 - ARENA_L, 1, tile::FLIP_FLOOR);
    g.rect(ARENA_L, ARENA + 1, COLS as i32 - 1 - ARENA_L, G - ARENA, tile::FLIP_WALL);
    g.rect(ARENA_R + 1, 3, 2, 13, tile::FLIP_WALL);
    // Two flippers on the floor, either side of the Warden: each one shoots
    // its ball just past the middle of the Warden's chest
    let drop = FLIP_LEN * REST.cos() * REST.tan();
    let (xl, xr) = (tc(WARDEN_C) - ARENA_FLIP_D, tc(WARDEN_C) + ARENA_FLIP_D);
    flipper(&mut g, xl, ARENA as f32 * TS - drop, -1);
    flipper(&mut g, xr, ARENA as f32 * TS - drop, 1);
    let hy = ARENA as f32 * TS - 100.0;
    ball(&mut g, xl + 24.0, hy, false);
    ball(&mut g, xr - 24.0, hy, false);
    ball(&mut g, xl + 50.0, hy - 30.0, true);
    ball(&mut g, xr - 50.0, hy - 30.0, true);
    let _ = (gate_top, BALL_R);
    // The coin return: a hidden room in the cabinet behind a cracked wall
    g.rect(TOWER_E, G - 3, 2, 3, tile::CRACKED);
    g.rect(TOWER_E + 2, G - 3, 6, 3, tile::AIR);
    g.secret(TOWER_E + 2, G - 3, 6, 3);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(7, G, "COIN SLOT", tile::FLIP_FLOOR);
    g.shrine(330, ARENA, "HIGH SCORE EXIT", tile::FLIP_FLOOR);
    g.shrine(66, G, "BUMPER GARDEN", tile::FLIP_FLOOR);
    g.shrine(150, G, "TOWER BASE", tile::FLIP_FLOOR);
    g.shrine(187, GALLERY, "TARGET GALLERY", tile::FLIP_FLOOR);
    g.shrine(56, MECH, "TILT MECHANISM", tile::FLIP_FLOOR);
    g.shrine(240, ARENA, "BACKGLASS", tile::FLIP_FLOOR);
    g.portal_at_shrine(1);
    // Combat Challenge: firm ground in 341..=355 with open air above
    g.brawl("TILT BRAWL", 348, ARENA, &[EnemyKind::TiltGremlin, EnemyKind::PopBug, EnemyKind::RailRoller]);
    g.guardian(GuardianKind::JackpotWarden, "THE JACKPOT WARDEN", WARDEN_C, WARDEN_FOOT, WARDEN_H, WARDEN_HP);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.w = WARDEN_W;
        gd.h = WARDEN_H;
        gd.x = tc(WARDEN_C) - WARDEN_W * 0.5;
        gd.y = WARDEN_FOOT as f32 * TS - WARDEN_H;
        gd.home_x = gd.x;
        gd.home_y = gd.y;
        gd.vx = 0.0;
    }

    // ------------------------------------------------------------------
    // 6 High Score Tickets (goals)
    // ------------------------------------------------------------------
    g.fragment(111, G - 10, "On the lane shelf over the Bumper Garden");
    g.fragment(112, MECH - 1, "Deep in the Tilt Mechanism, past the gate");
    g.fragment(128, 72, "Halfway up the Flipper Shaft");
    g.fragment(182, RAMP_TOP - 13, "On the highest of the Rail Ramps");
    g.fragment(220, GALLERY - 1, "Inside the Jackpot Spire, past the gallery gate");
    g.fragment(170, DECK - 1, "On the neon deck over the Rail Ramps");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shops and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "GRANNY CLACK",
        19,
        G,
        &[
            "Welcome to Flipper Heights, dear! The whole tower is one big game, and you're the ball.",
            "X swings every LEFT flipper, Y every RIGHT one. Stand on one and flip: up you go!",
            "The nearer the tip you stand, the higher it throws you. Flip just as you land for a PERFECT FLIP!",
            "Bumpers pop you away and slingshots kick you sideways. Light every letter of a lane group to open its gate.",
            "Drop targets fall to a steel ball or a good stomp. Knock down a whole bank and something opens.",
            "The Jackpot Warden keeps score at the top. Only steel balls get through its shield: dim its three targets!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "PENNY WHEELS",
        25,
        G,
        &["Insert orbs, get prizes! No tokens needed. ▲ to buy."],
        &[
            (ShopKind::TreasureMap, 25),
            (ShopKind::BlockPack, 20),
            (ShopKind::DashTurbo, 70),
            (ShopKind::HeartContainer, 55),
            (ShopKind::OrbMagnet, 40),
        ],
    );
    g.npc(
        NpcKind::Kid,
        "LITTLE NUDGE",
        31,
        G,
        &[
            "Try the flipper by the hatch! Stand near its tip and press X.",
            "The T-O-P lanes are up on the shelf in the Bumper Garden. Light all three and the tower gate opens!",
            "The hatch goes down to the Tilt Mechanism. There's a plunger down there: hold ▼ on it, then let go!",
            "Grown-ups say there's a hidden bonus lane somewhere down there, behind a cracked wall...",
            "In the gallery, let the steel ball roll to the tip of the flipper, then flip it at the targets!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "HIGH SCORER",
        bc + 1,
        br + bh,
        &["Psst! You found the bonus lane. Only the best players get this far. ▲ to buy."],
        &[(ShopKind::WideDrill, 60), (ShopKind::VeinSense, 50), (ShopKind::HeartContainer, 45)],
    );
    g.quest(
        2,
        "THE LUCKY TOKEN",
        60,
        G - 7,
        "LITTLE NUDGE: My lucky token bounced off a flipper and landed up on the ledge by the hatch! Can you get it?",
        "LITTLE NUDGE: It's on the ledge past the hatch. Stand near the tip of that flipper and press X!",
        "LITTLE NUDGE: My lucky token! Now I'll get the high score for sure. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 13, G);
    g.decor(DecorKind::NeonArrow, 10, G);
    g.decor(DecorKind::ArcadeStool, 22, G);
    g.decor(DecorKind::Scoreboard, 28, G);
    g.decor(DecorKind::NeonArrow, 50, G);
    g.decor(DecorKind::ArcadeStool, 34, G);
    g.decor(DecorKind::NeonArrow, 64, G);
    g.decor(DecorKind::Scoreboard, 90, G);
    g.decor(DecorKind::NeonArrow, 117, G);
    g.decor(DecorKind::GearSpring, 52, MECH);
    g.decor(DecorKind::GearSpring, 66, MECH);
    g.decor(DecorKind::GearSpring, 100, MECH);
    g.decor(DecorKind::GearSpring, 108, MECH);
    g.decor(DecorKind::Scoreboard, 140, G);
    g.decor(DecorKind::NeonArrow, 165, G);
    g.decor(DecorKind::ArcadeStool, 200, G);
    g.decor(DecorKind::Scoreboard, 220, G);
    g.decor(DecorKind::NeonArrow, 150, DECK);
    g.decor(DecorKind::Scoreboard, 190, DECK);
    g.decor(DecorKind::NeonArrow, 208, GALLERY);
    g.decor(DecorKind::NeonArrow, 244, ARENA);
    g.decor(DecorKind::NeonArrow, 296, ARENA);
    g.decor(DecorKind::Scoreboard, 318, ARENA);
    g.decor(DecorKind::ArcadeStool, 338, ARENA);
    g.decor(DecorKind::NeonArrow, 356, ARENA);

    // 2 ring trials
    g.trial(
        "BUMPER HOP",
        74,
        G,
        &[(73, 91), (79, 92), (79, 86), (85, 89), (88, 92)],
        10,
    );
    g.trial(
        "RAMP RUSH",
        138,
        RAMP_TOP,
        &[(145, 49), (152, 47), (159, 45), (166, 43), (173, 41), (180, 39)],
        14,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 58, G - 7, 0);
    g.pickup(PickupKind::Relic, 99, G - 8, 0);
    g.pickup(PickupKind::Relic, 74, MECH - 1, 0);
    g.pickup(PickupKind::Relic, 131, 60, 0);
    g.pickup(PickupKind::Relic, 205, DECK - 1, 0);
    g.pickup(PickupKind::Relic, 226, GALLERY - 1, 0);

    g.chest(61, G - 6, ChestLoot::Orbs(25), false);
    g.chest(bc + 4, br + bh, ChestLoot::Orbs(40), true);
    g.chest(108, MECH, ChestLoot::Orbs(30), false);
    g.chest(59, G, ChestLoot::Orbs(20), false);
    g.chest(112, G - 7, ChestLoot::Orbs(25), false);
    g.chest(160, G, ChestLoot::Orbs(25), false);
    g.chest(210, G, ChestLoot::Orbs(25), false);
    g.chest(166, RAMP_TOP - 8, ChestLoot::Orbs(30), false);
    g.chest(206, GALLERY, ChestLoot::Orbs(25), false);
    g.chest(224, GALLERY, ChestLoot::Orbs(30), false);
    g.chest(140, DECK, ChestLoot::HeartContainer, false);
    g.chest(312, ARENA, ChestLoot::Orbs(30), false);
    g.chest(39, G + 4, ChestLoot::Orbs(30), true);
    g.chest(TOWER_E + 6, G, ChestLoot::Orbs(35), true);

    g.orb_arc(8, 92, 6, 2.0);
    g.orbs(43, 93, 3, 1, 0);
    g.orbs(54, 92, 4, 1, -1);
    g.orbs(72, 93, 10, 1, 0);
    g.orbs(98, 88, 14, 1, 0);
    g.orbs(124, 93, 8, 1, 0);
    g.orbs(127, 86, 5, 0, -3);
    g.orbs(140, 93, 10, 1, 0);
    g.orbs(170, 93, 12, 1, 0);
    g.orbs(200, 93, 12, 1, 0);
    g.orbs(134, RAMP_TOP - 2, 5, 1, 0);
    g.orbs(150, 48, 4, 1, 0);
    g.orbs(171, 41, 4, 1, 0);
    g.orbs(188, 38, 6, 1, 0);
    g.orbs(217, 36, 10, 1, 0);
    g.orbs(231, 30, 6, 0, -2);
    g.orbs(130, 22, 12, 2, 0);
    g.orbs(186, 22, 8, 2, 0);
    g.orbs(42, 105, 3, 1, 0);
    g.orbs(56, 105, 10, 1, 0);
    g.orbs(78, 104, 6, 1, 0);
    g.orbs(98, 105, 10, 1, 0);
    g.orb_arc(116, 100, 5, 2.0);
    g.orbs(242, 19, 8, 1, 0);
    g.orbs(288, 19, 8, 1, 0);
    g.orbs(304, 19, 10, 1, 0);
    g.orb_arc(320, 18, 8, 2.0);

    for (c, r) in [(24, 92), (85, 86), (128, 80), (178, 36), (222, 30), (300, 18)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(16, 94), (100, 94), (147, 94), (188, 94), (60, 104), (308, 20)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(33, 95), (124, 95), (154, RAMP_TOP - 5)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(34, G, 1);
    g.fishing_spot(68, MECH, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for (c, r) in [(45, G), (82, G), (100, MECH), (126, G), (204, GALLERY)] {
        g.enemy(EnemyKind::TiltGremlin, c, r, -1.0);
    }
    for (c, r) in [(78, G), (100, G), (170, G), (196, G), (226, GALLERY)] {
        g.enemy(EnemyKind::PopBug, c, r, -1.0);
    }
    for k in [1, 3, 5] {
        let c = RAMP_C + (k - 1) * 7 + 2;
        g.enemy(EnemyKind::RailRoller, c, RAMP_TOP - 2 * k, 1.0);
    }
    g.enemy(EnemyKind::RailRoller, 180, G, -1.0);
    for (c, r) in [(140, 80), (190, 84), (160, 18), (200, 34), (320, 16)] {
        g.enemy(EnemyKind::ScoreSprite, c, r, 1.0);
    }

    g.finish(0)
}
