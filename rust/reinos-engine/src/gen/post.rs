// ============================================================================
// R-40 POSTMARK STATION (350 x 96): a sorting office five floors tall. The way
// goes up in a zigzag, from the yard to the roof. Behind its back door there
// is a second, smaller building to explore: the Dead Letter Depot.
//
//                 ROOF ........ GRAND FRANKER ........ portal
//          |  ^  LOST LETTERS  <--------------  ^  |
//          |  ^  PIGEON POST   -------------->  ^  |
//          |  ^  LETTER LOFT   <--------------  ^  |
//   Yard   =  SORTING HALL     -------------->  ^  =  yard ~~ [DEPOT] ~~
//
// Glue vats are twelve tiles wide: no jump clears them, a stamp does. There is
// a parcel on each side of everything you cross by mail, so there is always a
// way back.
// ============================================================================

use super::beyond::*;
use super::Gen;
use crate::sim::post::{ARENA_L, ARENA_R, FRANKER_H, FRANKER_W, G};
use crate::types::*;

const COLS: usize = 350;
const ROWS: usize = 96;
const YARD: i32 = 84;
const LOFT: i32 = 68;
const PIGEONS: i32 = 52;
const LOST: i32 = 36;
/// Inside the building
const L: i32 = 83;
const R: i32 = 187;
/// The roof of the depot
const DEPOT: i32 = 52;

fn parcel(g: &mut Gen, c: i32, foot: i32) {
    let (x, y) = (super::tc(c), foot as f32 * TS);
    g.w.parcels.push(Parcel { x, y, vy: 0.0, home_x: x, home_y: y, lost: 0, away: 0 });
}

/// A glue vat with a parcel on each side, and room to stand before it
fn vat(g: &mut Gen, c0: i32, c1: i32, floor: i32) {
    sea(g, c0, c1, floor, 2);
    parcel(g, c0 - 3, floor);
    parcel(g, c1 + 3, floor);
}

/// The mail chute from `floor` up to the next one: two planks, each with a
/// parcel to trade places with (not one over the other, or the lower one
/// would catch the stamps meant for the upper one)
fn chute(g: &mut Gen, c: i32, floor: i32) {
    plank(g, c - 3, c + 3, floor - 8);
    parcel(g, c - 1, floor - 8);
    g.rect(c - 2, floor - 16, 5, 3, tile::AIR);
    plank(g, c - 2, c + 2, floor - 16);
    parcel(g, c + 1, floor - 16);
}

/// A wall across the floor with a mail slot at the height of your hands
fn slot_wall(g: &mut Gen, c: i32, floor: i32) {
    g.rect(c, floor - 13, 2, 13, WALL);
    g.rect(c, floor - 1, 2, 1, tile::SLOT);
}

fn building(g: &mut Gen) {
    block(g, 80, G, 190, YARD - 1);
    room(g, L, 71, R, YARD);
    room(g, L, 55, R, LOFT);
    room(g, L, 39, R, PIGEONS);
    room(g, L, 23, R, LOST);
    // The front door and the back one
    g.rect(80, 80, 3, 4, tile::AIR);
    g.rect(188, 80, 3, 4, tile::AIR);
}

fn sorting_hall(g: &mut Gen) {
    vat(g, 92, 103, YARD);
    // A parcel on a plank: stamp it from below
    plank(g, 112, 117, 76);
    parcel(g, 114, 76);
    // The slot wall. Its gate opens with the scale on the other side: stand on
    // it and trade places with the parcel you left outside
    slot_wall(g, 132, YARD);
    parcel(g, 137, YARD);
    parcel(g, 128, YARD);
    lock(g, 141, YARD, (132, 80, 133, 82));
    // A high shelf only a critter or a parcel gets you to
    shelf(g, 152, 156, 77);
    plank(g, 157, 159, 77);
    parcel(g, 158, 77);
    chute(g, 182, YARD);
}

fn letter_loft(g: &mut Gen) {
    vat(g, 150, 161, LOFT);
    // The filing cabinet: a plank on each side
    block(g, 130, 60, 136, LOFT);
    plank(g, 137, 140, 60);
    parcel(g, 139, 60);
    plank(g, 126, 129, 60);
    parcel(g, 127, 60);
    // The scale under a parcel
    plank(g, 116, 120, 60);
    parcel(g, 118, 60);
    lock(g, 118, LOFT, (110, 55, 111, 67));
    chute(g, 97, LOFT);
    // The registered mail: a tiny room behind a slot
    slot_wall(g, 87, LOFT);
    parcel(g, 84, LOFT);
    parcel(g, 90, LOFT);
}

fn pigeon_post(g: &mut Gen) {
    sea(g, 110, 121, PIGEONS, 2);
    sea(g, 126, 137, PIGEONS, 2);
    parcel(g, 108, PIGEONS);
    parcel(g, 124, PIGEONS);
    parcel(g, 139, PIGEONS);
    // The pigeon loft over the island
    plank(g, 122, 126, 44);
    parcel(g, 125, 44);
    slot_wall(g, 148, PIGEONS);
    parcel(g, 145, PIGEONS);
    parcel(g, 153, PIGEONS);
    shelf(g, 160, 166, 46);
    plank(g, 167, 169, 46);
    parcel(g, 168, 46);
    chute(g, 182, PIGEONS);
}

fn lost_letters(g: &mut Gen) {
    // Far apart: stand on the scale and call for the parcel across the room
    parcel(g, 165, LOST);
    lock(g, 152, LOST, (143, 23, 144, 35));
    vat(g, 120, 131, LOST);
    shelf(g, 106, 111, 30);
    chute(g, 97, LOST);
}

/// The Dead Letter Depot (optional) and the yard around it
fn depot(g: &mut Gen) {
    vat(g, 220, 231, YARD);
    block(g, 240, DEPOT, 300, YARD - 1);
    room(g, 243, 71, 297, YARD);
    room(g, 243, 55, 297, LOFT);
    g.rect(240, 80, 3, 4, tile::AIR);
    g.rect(298, 80, 3, 4, tile::AIR);
    // Ground floor: the scale is on this side, and its parcel up on a plank
    slot_wall(g, 264, YARD);
    plank(g, 249, 253, 76);
    parcel(g, 251, 76);
    lock(g, 256, YARD, (264, 80, 265, 82));
    vat(g, 272, 283, YARD);
    chute(g, 292, YARD);
    // Upstairs: a high shelf, one more vat, and the way to the roof
    shelf(g, 274, 278, 61);
    plank(g, 279, 281, 61);
    parcel(g, 280, 61);
    vat(g, 256, 267, LOFT);
    chute(g, 246, LOFT);
    // The far yard
    vat(g, 310, 321, YARD);
    plank(g, 330, 334, 76);
    parcel(g, 332, 76);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Post, COLS, ROWS, 4_040_404);
    g.w.hint = "Postmark Station • X throws a stamp (▲ + X upwards), Y trades places with what wears it".to_string();

    ground(&mut g, YARD);
    block(&mut g, 1, 60, 5, YARD);
    block(&mut g, 344, 60, 348, YARD);
    g.rect(26, YARD, 4, 3, tile::WATER);
    g.rect(200, YARD, 4, 3, tile::WATER);
    building(&mut g);
    sorting_hall(&mut g);
    letter_loft(&mut g);
    pigeon_post(&mut g);
    lost_letters(&mut g);
    depot(&mut g);
    // The roof: three parcels for the fight
    parcel(&mut g, 133, G);
    parcel(&mut g, 145, G);
    parcel(&mut g, 157, G);

    g.secret(83, 55, 4, 13);
    g.secret(112, 72, 6, 4);
    g.secret(122, 40, 5, 4);
    g.secret(83, 16, 5, 4);
    g.secret(192, 78, 8, 6);
    g.secret(273, 57, 7, 4);
    g.secret(241, 48, 59, 4);
    g.secret(335, 78, 9, 6);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(37, YARD, "POSTMARK YARD", TOP);
    g.shrine(180, G, "NIGHT MAIL", TOP);
    g.shrine(122, YARD, "SORTING HALL", TOP);
    g.shrine(170, LOFT, "LETTER LOFT", TOP);
    g.shrine(104, PIGEONS, "PIGEON POST", TOP);
    g.shrine(173, LOST, "LOST LETTERS", TOP);
    g.shrine(212, YARD, "DEAD LETTER DEPOT", TOP);
    g.portal_at_shrine(1);

    g.brawl(
        "PARCEL PANIC",
        15,
        YARD,
        &[EnemyKind::BoxHopper, EnemyKind::TubeMouse, EnemyKind::LetterOwl, EnemyKind::StampRoller],
    );
    guardian(&mut g, GuardianKind::GrandFranker, "GRAND FRANKER", (ARENA_L + ARENA_R) / 2, G - 8, FRANKER_W, FRANKER_H);

    // ------------------------------------------------------------------
    // 6 golden letters (goals)
    // ------------------------------------------------------------------
    g.fragment(154, 76, "On the high shelf of the Sorting Hall: trade places with the parcel beside it");
    g.fragment(133, 59, "On top of the filing cabinet of the Letter Loft");
    g.fragment(84, 66, "In the registered mail room of the Letter Loft, behind a slot");
    g.fragment(123, 43, "In the pigeon loft over the glue island");
    g.fragment(108, 29, "On the last shelf of the Lost Letters");
    g.fragment(172, 18, "On the roof of the station");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "POSTMASTER QUILL",
        44,
        YARD,
        &[
            "Welcome to Postmark Station, five floors of undelivered mail! You're our new courier. Here are your stamps.",
            "X throws a stamp straight ahead, and ▲ + X throws it up. It sticks to the first parcel or critter it meets.",
            "Then press Y, and you trade places with it! The stamp stays on, so Y again takes you back.",
            "Stamps fly through mail slots and planks. You don't, but your parcel's place is waiting for you there.",
            "Scales only weigh parcels. Stand on one and trade places: the parcel lands right on it!",
            "The Grand Franker presses whatever is under it. Make sure that's a stamped parcel, and not you!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "GUM ARABIC",
        51,
        YARD,
        &["Envelopes, string and sealing wax! ▲ to buy."],
        &SHOP,
    );
    g.npc(
        NpcKind::Kid,
        "LITTLE DISPATCH",
        68,
        YARD,
        &[
            "I stamped a letter owl once and pressed Y. I was flying! For about a second.",
            "If a parcel stays away too long, the station puts it back on its shelf. Very tidy!",
            "Trade places in mid-air and the parcel falls. If there's a critter under it... splat!",
            "Don't step in the glue. Ask me how I know.",
        ],
        &[],
    );
    g.quest(
        2,
        "GRANDPA'S POSTCARD",
        164,
        45,
        "LITTLE DISPATCH: Grandpa sent me a postcard years ago, and it's still up there in the Pigeon Post! Can you get it?",
        "LITTLE DISPATCH: It's past the second slot wall of the Pigeon Post, on a shelf. Follow the stamps!",
        "LITTLE DISPATCH: \"Wish you were here\"... It took nine years, but it got here! Thank you!",
    );

    g.decor(DecorKind::Sign, 75, YARD);
    g.decor(DecorKind::HouseA, 60, YARD);
    g.decor(DecorKind::MailPost, 33, YARD);
    g.decor(DecorKind::ParcelPile, 72, YARD);
    g.decor(DecorKind::PigeonPerch, 9, YARD);
    g.decor(DecorKind::ParcelPile, 109, YARD);
    g.decor(DecorKind::MailPost, 126, YARD);
    g.decor(DecorKind::ParcelPile, 163, YARD);
    g.decor(DecorKind::MailPost, 175, LOFT);
    g.decor(DecorKind::ParcelPile, 145, LOFT);
    g.decor(DecorKind::ParcelPile, 105, LOFT);
    g.decor(DecorKind::PigeonPerch, 101, PIGEONS);
    g.decor(DecorKind::PigeonPerch, 143, PIGEONS);
    g.decor(DecorKind::ParcelPile, 168, PIGEONS);
    g.decor(DecorKind::MailPost, 160, LOST);
    g.decor(DecorKind::ParcelPile, 114, LOST);
    g.decor(DecorKind::PigeonPerch, 104, G);
    g.decor(DecorKind::MailPost, 185, G);
    g.decor(DecorKind::ParcelPile, 196, YARD);
    g.decor(DecorKind::MailPost, 216, YARD);
    g.decor(DecorKind::PigeonPerch, 236, YARD);
    g.decor(DecorKind::ParcelPile, 246, YARD);
    g.decor(DecorKind::MailPost, 287, YARD);
    g.decor(DecorKind::ParcelPile, 284, LOFT);
    g.decor(DecorKind::MailPost, 271, LOFT);
    g.decor(DecorKind::PigeonPerch, 262, DEPOT);
    g.decor(DecorKind::ParcelPile, 285, DEPOT);
    g.decor(DecorKind::PigeonPerch, 305, YARD);
    g.decor(DecorKind::MailPost, 327, YARD);
    g.decor(DecorKind::ParcelPile, 338, YARD);

    g.trial(
        "EXPRESS DELIVERY",
        144,
        YARD,
        &[(148, 81), (154, 82), (160, 80), (166, 82), (172, 81), (178, 82)],
        18,
    );
    // Off the roof, down to the back yard
    g.trial(
        "AIR MAIL",
        188,
        G,
        &[(193, 19), (196, 27), (198, 38), (199, 50), (200, 62)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 113, 74, 0);
    g.pickup(PickupKind::Relic, 85, 63, 0);
    g.pickup(PickupKind::Relic, 162, 45, 0);
    g.pickup(PickupKind::Relic, 110, 29, 0);
    g.pickup(PickupKind::Relic, 84, 18, 0);
    g.pickup(PickupKind::Relic, 275, 60, 0);
    g.pickup(PickupKind::Relic, 342, 83, 0);

    g.chest(116, 76, ChestLoot::Orbs(15), false);
    g.chest(152, 77, ChestLoot::Orbs(20), false);
    g.chest(131, 60, ChestLoot::Orbs(20), false);
    g.chest(102, LOFT, ChestLoot::Orbs(25), false);
    g.chest(156, PIGEONS, ChestLoot::Orbs(25), false);
    g.chest(136, LOST, ChestLoot::HeartContainer, false);
    g.chest(114, G, ChestLoot::Orbs(25), false);
    g.chest(86, G, ChestLoot::Orbs(30), true);
    g.chest(198, YARD, ChestLoot::Orbs(30), true);
    g.chest(277, 61, ChestLoot::Orbs(25), false);
    g.chest(296, DEPOT, ChestLoot::Orbs(35), false);
    g.chest(334, 76, ChestLoot::Orbs(20), false);

    g.orbs(94, 81, 8, 1, 0);
    g.orbs(145, 83, 6, 1, 0);
    g.orbs(182, 83, 6, 0, -1);
    g.orbs(152, 65, 8, 1, 0);
    g.orbs(120, 67, 5, 1, 0);
    g.orbs(112, 49, 8, 1, 0);
    g.orbs(128, 49, 8, 1, 0);
    g.orbs(170, 51, 6, 1, 0);
    g.orbs(122, 33, 8, 1, 0);
    g.orbs(116, 19, 8, 1, 0);
    g.orbs(222, 81, 8, 1, 0);
    g.orbs(274, 81, 8, 1, 0);
    g.orbs(258, 65, 8, 1, 0);
    g.orbs(270, 51, 10, 1, 0);
    g.orbs(312, 81, 8, 1, 0);

    for (c, r) in [(133, 57), (96, 58), (96, 26), (124, 42), (183, 42), (108, 28), (290, 58), (252, 49)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(106, 81), (166, 66), (107, 66), (141, 50), (148, 34), (120, 18), (237, 82), (289, 66), (325, 82)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(78, 82), (178, 66), (102, 34), (214, 82)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(24, YARD, 1);
    g.fishing_spot(205, YARD, -1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (none on the roof: its fight is a duel)
    // ------------------------------------------------------------------
    for (c, r) in [(150, YARD), (145, LOFT), (142, PIGEONS), (136, LOST), (194, YARD), (290, YARD), (278, DEPOT)] {
        g.enemy(EnemyKind::BoxHopper, c, r, -1.0);
    }
    for (c, r) in [(98, 78), (156, 62), (116, 46), (132, 46), (126, 30), (226, 78), (262, 62), (315, 78)] {
        g.enemy(EnemyKind::LetterOwl, c, r, -1.0);
    }
    for (c, r) in [(168, YARD), (123, LOFT), (172, PIGEONS), (113, LOST), (260, YARD), (328, YARD)] {
        g.enemy(EnemyKind::StampRoller, c, r, -1.0);
    }
    for (c, r) in [(110, YARD), (106, LOFT), (164, PIGEONS), (158, LOST), (286, LOFT), (252, DEPOT)] {
        g.enemy(EnemyKind::TubeMouse, c, r, -1.0);
    }

    g.finish(0)
}
