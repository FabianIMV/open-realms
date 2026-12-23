// ============================================================================
// R-39 YARNWICK (350 x 80): knitted hills under an open sky, one tall tower
// and the cellars under it.
//
//              roof                LOOM TOWER (four floors)
//   Village ~~ [loaf]  ~~perch~~  |  |  |  |   shaft  ~~~  KING'S LAWN  ~~ [bun]  portal
//   ------------------------------+--+--+--+---|  |--------\_________/---------------------
//                                 KNOT CELLARS ~~~ |  shrine | vault
//
// Dye pools are twelve tiles wide: a bridge of five stitches and a jump. Pegs
// hang where a scarf is the only way up. The tower is optional: its door
// opens with a thread knob and the ground floor leads on to the east.
// ============================================================================

use super::beyond::*;
use super::Gen;
use crate::sim::yarn::{ARENA_L, ARENA_R, G, TANGLE_W};
use crate::types::*;

const COLS: usize = 350;
const ROWS: usize = 80;
/// The hills, the cellars, and the upper floors of the tower
const HILL: i32 = 50;
const CELLAR: i32 = 66;
const LOFT1: i32 = 40;
const LOFT2: i32 = 30;
const LOFT3: i32 = 20;

fn peg(g: &mut Gen, c: i32, r: i32) {
    g.set(c, r, tile::PEG);
}

fn hills(g: &mut Gen) {
    // A cliff at each end of the world
    block(g, 1, 20, 8, HILL);
    block(g, 344, 20, 348, HILL);
    g.rect(31, HILL, 4, 3, tile::WATER);
    // The spool shelf over the village: the first scarf
    peg(g, 75, 40);
    shelf(g, 76, 81, 42);
    sea(g, 84, 95, HILL, 3);
    // The loaf: up with a scarf, through a loose-knit wall
    block(g, 108, 41, 121, HILL);
    g.rect(108, 32, 14, 5, WALL);
    g.rect(108, 32, 14, 1, TOP);
    peg(g, 106, 38);
    g.rect(113, 37, 2, 4, tile::LOOSE);
    // Its far side, and from there up to the roof
    peg(g, 123, 38);
    shelf(g, 125, 128, 41);
    peg(g, 125, 29);
    // A perch over the second pool: knit, then hang the scarf over the dye
    sea(g, 131, 142, HILL, 3);
    peg(g, 135, 39);
    shelf(g, 136, 139, 41);
    // East of the tower
    sea(g, 209, 220, HILL, 3);
    g.rect(280, HILL, 4, 3, tile::WATER);
    // Past the lawn, the last hem: one more pool and a bun to climb over,
    // with a peg on each side and a loose-knit pantry in its belly
    sea(g, 288, 299, HILL, 3);
    block(g, 305, 41, 318, HILL);
    peg(g, 303, 38);
    peg(g, 320, 38);
    g.rect(305, 46, 11, 4, tile::AIR);
    g.rect(305, 46, 2, 4, tile::LOOSE);
    // King Tangle's lawn, three rows down
    g.rect(ARENA_L, HILL, ARENA_R - ARENA_L + 1, G - HILL, tile::AIR);
    g.rect(ARENA_L, G, ARENA_R - ARENA_L + 1, 1, TOP);
}

fn loom_tower(g: &mut Gen) {
    block(g, 146, 8, 181, HILL);
    room(g, 149, 42, 178, HILL);
    room(g, 149, 32, 178, LOFT1);
    room(g, 149, 22, 178, LOFT2);
    room(g, 149, 11, 178, LOFT3);
    // The way up goes left, right and left again
    for (c0, floor, c) in [(150, LOFT1, 152), (174, LOFT2, 176), (150, LOFT3, 152)] {
        g.rect(c0, floor, 4, 2, tile::AIR);
        peg(g, c, floor - 2);
    }
    // Doors: west with a thread knob over your head, east open
    lock(g, 145, 45, (146, 47, 148, 49));
    g.rect(179, 47, 3, 3, tile::AIR);
    // Pins on the first loft, a loose-knit wall on the second
    g.rect(161, LOFT1, 7, 1, tile::AIR);
    g.rect(161, LOFT1 + 1, 7, 1, tile::SPIKES);
    g.rect(160, LOFT1 + 2, 9, 1, WALL);
    g.rect(163, 22, 2, 8, tile::LOOSE);
    // The balcony
    g.rect(179, 17, 3, 3, tile::AIR);
    shelf(g, 179, 186, LOFT3);
}

fn knot_cellars(g: &mut Gen) {
    room(g, 150, 58, 232, CELLAR);
    // The shaft: two scarves back up to the hills
    g.rect(190, HILL, 5, 8, tile::AIR);
    plank(g, 190, 191, HILL);
    shelf(g, 192, 194, 58);
    peg(g, 190, 55);
    peg(g, 193, 47);
    // West: a loose wall, a pool, and a pocket behind another loose wall
    g.rect(184, 58, 2, 8, tile::LOOSE);
    sea(g, 166, 177, CELLAR, 3);
    g.rect(141, 62, 7, 4, tile::AIR);
    shelf(g, 141, 149, CELLAR);
    g.rect(148, 62, 2, 4, tile::LOOSE);
    // East: the button vault, with its thread knob on a beam
    g.rect(210, 58, 1, 3, WALL);
    lock(g, 210, 61, (213, 58, 214, 65));
    peg(g, 225, 59);
    shelf(g, 227, 232, 61);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Yarn, COLS, ROWS, 3_939_393);
    g.w.hint = "Yarnwick • X knits a bridge (▲ + X throws a scarf up to a peg), Y pulls threads".to_string();

    ground(&mut g, HILL);
    hills(&mut g);
    loom_tower(&mut g);
    knot_cellars(&mut g);

    g.secret(115, 37, 7, 4);
    g.secret(108, 28, 14, 4);
    g.secret(154, 11, 25, 9);
    g.secret(141, 62, 7, 4);
    g.secret(215, 58, 18, 8);
    g.secret(307, 46, 9, 4);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(41, HILL, "YARNWICK", TOP);
    g.shrine(335, HILL, "LAST STITCH", TOP);
    g.shrine(100, HILL, "DYE POOLS", TOP);
    g.shrine(165, HILL, "LOOM TOWER", TOP);
    g.shrine(228, HILL, "KING'S LAWN", TOP);
    g.shrine(201, CELLAR, "KNOT CELLARS", TOP);
    g.portal_at_shrine(1);

    g.brawl(
        "PINCUSHION BRAWL",
        20,
        HILL,
        &[EnemyKind::ButtonBug, EnemyKind::SockSnake, EnemyKind::WoolMoth, EnemyKind::PinHog],
    );
    guardian(&mut g, GuardianKind::KingTangle, "KING TANGLE", (ARENA_L + ARENA_R) / 2, G, TANGLE_W, TANGLE_W);

    // ------------------------------------------------------------------
    // 6 golden needles (goals)
    // ------------------------------------------------------------------
    g.fragment(78, 41, "On the spool shelf over the village: throw a scarf (▲ + X) up to the peg");
    g.fragment(118, 40, "Inside the great loaf, behind a loose-knit wall");
    g.fragment(138, 40, "On the perch over the second dye pool");
    g.fragment(168, 19, "At the very top of the Loom Tower");
    g.fragment(153, 65, "Across the dye pool of the Knot Cellars");
    g.fragment(222, 65, "In the button vault of the Knot Cellars");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "GRANNY PURL",
        48,
        HILL,
        &[
            "Welcome to Yarnwick, dear! Everything here is knitted, even the hills. Take these needles, you'll need them.",
            "X knits a bridge of five stitches straight ahead. Start from firm ground: you can't knit from a bridge.",
            "See a wooden peg overhead? Hold ▲ and press X: a scarf goes up to it, and you climb it.",
            "Y throws a thread and pulls. Loose-knit walls come apart, and thread knobs open their doors for good.",
            "King Tangle rolls and rolls. When its loose end comes out, give it a good pull (Y)!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "BOBBIN",
        55,
        HILL,
        &["Buttons, ribbons and warm socks! ▲ to buy."],
        &SHOP,
    );
    g.npc(
        NpcKind::Kid,
        "LITTLE TASSEL",
        70,
        HILL,
        &[
            "Hold ▲ and press Y: the thread goes up! I got my kite down like that.",
            "Only fifteen stitches hold at once. Knit a new bridge and the oldest one comes undone!",
            "The tower's door has a knob up high. Stand under it and pull!",
            "You can hang a scarf from a bridge, too. I saw Granny do it over the dye!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE LOST MITTEN",
        230,
        60,
        "LITTLE TASSEL: I lost my red mitten in the button vault, down in the Knot Cellars. My hand is cold!",
        "LITTLE TASSEL: The vault opens with a thread knob: stand under it and pull with ▲ + Y. Then look up!",
        "LITTLE TASSEL: My mitten! Now they're two again. Thank you, thank you!",
    );

    g.decor(DecorKind::Sign, 81, HILL);
    g.decor(DecorKind::HouseA, 63, HILL);
    g.decor(DecorKind::SpoolTower, 37, HILL);
    g.decor(DecorKind::KnitTree, 13, HILL);
    g.decor(DecorKind::ButtonFlower, 66, HILL);
    g.decor(DecorKind::KnitTree, 104, HILL);
    g.decor(DecorKind::ButtonFlower, 118, 32);
    g.decor(DecorKind::SpoolTower, 129, HILL);
    g.decor(DecorKind::SpoolTower, 172, HILL);
    g.decor(DecorKind::ButtonFlower, 156, LOFT3);
    g.decor(DecorKind::SpoolTower, 170, LOFT2);
    g.decor(DecorKind::KnitTree, 186, HILL);
    g.decor(DecorKind::ButtonFlower, 205, HILL);
    g.decor(DecorKind::KnitTree, 223, HILL);
    g.decor(DecorKind::SpoolTower, 180, CELLAR);
    g.decor(DecorKind::ButtonFlower, 218, CELLAR);
    g.decor(DecorKind::KnitTree, 277, HILL);
    g.decor(DecorKind::ButtonFlower, 310, 41);
    g.decor(DecorKind::SpoolTower, 324, HILL);
    g.decor(DecorKind::KnitTree, 341, HILL);

    // Off the balcony, all the way down to the hills
    g.trial(
        "THREAD DROP",
        183,
        LOFT3,
        &[(188, 18), (190, 22), (192, 28), (194, 35), (196, 42)],
        20,
    );
    g.trial(
        "CELLAR STITCH",
        196,
        CELLAR,
        &[(189, 63), (181, 64), (176, 63), (170, 64), (164, 63), (157, 64)],
        30,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 110, 31, 0);
    g.pickup(PickupKind::Relic, 157, 29, 0);
    g.pickup(PickupKind::Relic, 176, 19, 0);
    g.pickup(PickupKind::Relic, 143, 65, 0);
    g.pickup(PickupKind::Relic, 231, 65, 0);
    g.pickup(PickupKind::Relic, 309, 49, 0);

    g.chest(80, 42, ChestLoot::Orbs(15), false);
    g.chest(127, 41, ChestLoot::Orbs(20), false);
    g.chest(172, LOFT1, ChestLoot::Orbs(20), false);
    g.chest(158, LOFT2, ChestLoot::Orbs(25), false);
    g.chest(162, LOFT3, ChestLoot::HeartContainer, false);
    g.chest(160, CELLAR, ChestLoot::Orbs(25), false);
    g.chest(234, HILL, ChestLoot::Orbs(20), false);
    g.chest(145, CELLAR, ChestLoot::Orbs(30), true);
    g.chest(217, CELLAR, ChestLoot::Orbs(30), true);
    g.chest(313, HILL, ChestLoot::Orbs(30), false);

    g.orbs(86, 48, 8, 1, 0);
    g.orbs(106, 40, 8, 0, 1);
    g.orbs(133, 48, 8, 1, 0);
    g.orbs(152, 41, 7, 0, 1);
    g.orbs(162, 37, 5, 1, 0);
    g.orbs(155, 19, 6, 1, 0);
    g.orbs(211, 48, 8, 1, 0);
    g.orbs(168, 64, 8, 1, 0);
    g.orbs(203, 65, 6, 1, 0);
    g.orbs(184, 49, 5, 1, 0);
    g.orbs(290, 48, 8, 1, 0);
    g.orbs(307, 40, 8, 1, 0);

    for (c, r) in [(116, 31), (137, 37), (176, 31), (157, 17), (190, 60), (229, 64), (312, 38)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(103, 48), (129, 40), (170, 38), (207, 48), (187, 65), (276, 48), (328, 48)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(82, 48), (144, 48), (220, 65), (286, 48)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(29, HILL, 1);
    g.fishing_spot(278, HILL, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (none on the lawn: its fight is a duel)
    // ------------------------------------------------------------------
    for (c, r) in [(116, 32), (200, HILL), (168, LOFT2), (222, CELLAR), (315, 41)] {
        g.enemy(EnemyKind::PinHog, c, r, -1.0);
    }
    for (c, r) in [(127, HILL), (156, LOFT1), (174, HILL), (206, CELLAR), (156, CELLAR), (328, HILL)] {
        g.enemy(EnemyKind::ButtonBug, c, r, -1.0);
    }
    for (c, r) in [(90, 45), (137, 45), (165, 36), (215, 45), (172, 62), (294, 45)] {
        g.enemy(EnemyKind::WoolMoth, c, r, -1.0);
    }
    for (c, r) in [(111, 41), (188, HILL), (172, LOFT3), (180, CELLAR)] {
        g.enemy(EnemyKind::SockSnake, c, r, -1.0);
    }

    g.finish(0)
}
