// ============================================================================
// R-28 DUSK PLAZA (380 x 90): an empty shopping mall at sunset. The Food
// Court (the village, with a kiosk behind its first shutter), the Atrium
// with its grand escalators, mezzanine and gallery, the Skylight Gardens on
// the roof (and the wishing fountain up there), the Parking Deck, the Closed
// Wing with the hidden store, the Service Corridors and the Fountain Court
// where the Marble Bust rolls over the dry fountain. Then the exit.
//  - X flips every escalator and moving walkway at once.
//  - Y drops your shopping cart (Y again calls it back). A cart that rolls
//    or drops onto a cart plate fast enough raises the plate's shutter.
// ============================================================================

use super::Gen;
use crate::sim::plaza::{
    BUST_HOME_C, BUST_HP, BUST_SIZE, COURT_L, COURT_R, DECK, G, HOLE_L, HOLE_R, LDECK_L, LE_FOOT, RDECK_R, RE_FOOT,
    STORE,
};
use crate::types::*;

const COLS: usize = 380;
const ROWS: usize = 90;
/// Tops of the Atrium's mezzanine and gallery, the roof and the Parking Deck
const MEZZ: i32 = 64;
const GALLERY: i32 = 54;
const ROOF: i32 = 41;
const PDECK: i32 = 64;

/// An escalator of `n` steps: the lowest one at (c, r), each next one a
/// column further (`dir` 1 right, -1 left) and a row higher
fn escalator(g: &mut Gen, c: i32, r: i32, n: i32, dir: i32, t: u8) {
    for k in 0..n {
        g.set(c + dir * k, r - k, t);
    }
}

/// A slab (deck, mezzanine, roof) with a marble top
fn slab(g: &mut Gen, c: i32, top: i32, w: i32, h: i32) {
    g.rect(c, top, w, h, tile::PLAZA_WALL);
    g.rect(c, top, w, 1, tile::PLAZA_FLOOR);
}

/// A rolled-down shutter in column `c` (rows r0..r0+h) and the cart plate
/// at (pc..pc+pw, pr) that raises it
fn shutter(g: &mut Gen, c: i32, r0: i32, h: i32, pc: i32, pr: i32, pw: i32) {
    g.rect(c, r0, 1, h, tile::SHUTTER);
    g.rect(pc, pr, pw, 1, tile::CART_PLATE);
    g.w.shutter_links.push([pc, pr, c, r0]);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Plaza, COLS, ROWS, 2_828_282);
    g.w.hint = "Food Court • X flips the escalators • Y drops your shopping cart".to_string();

    let w = COLS as i32 - 2;
    g.rect(1, G, w, 1, tile::PLAZA_FLOOR);
    g.rect(1, G + 1, w, ROWS as i32 - G - 2, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. The Food Court (the village). A walkway runs away from the
    //    kiosk's cart plate: flip it and send your cart along
    // ------------------------------------------------------------------
    g.rect(38, G, 8, 1, tile::WALK_L);
    g.set(47, G - 1, tile::PLAZA_WALL);
    g.rect(48, G - 2, 1, 2, tile::PLAZA_WALL);
    g.rect(49, 70, 6, 1, tile::PLAZA_WALL);
    g.rect(54, 71, 1, 3, tile::PLAZA_WALL);
    shutter(&mut g, 49, 71, 3, 46, G, 1);
    g.rect(55, G - 2, 1, 2, tile::PLAZA_WALL);
    g.set(56, G - 1, tile::PLAZA_WALL);

    // ------------------------------------------------------------------
    // 2. The Atrium: escalator A up to the mezzanine, C on to the gallery
    //    (it runs down until you flip), E up to the roof, and B back down
    //    to the floor by the cart plate of the second shutter. A fountain
    //    to fish in, with a grotto under it
    // ------------------------------------------------------------------
    escalator(&mut g, 66, 72, 8, 1, tile::ESC_UR);
    slab(&mut g, 74, MEZZ, 27, 2);
    g.rect(80, G, 6, 2, tile::WATER);
    g.rect(86, G + 1, 4, 2, tile::AIR);
    g.secret(86, G + 1, 4, 2);
    escalator(&mut g, 86, 62, 8, 1, tile::ESC_DR);
    slab(&mut g, 94, GALLERY, 21, 2);
    escalator(&mut g, 100, 52, 11, 1, tile::ESC_DR);
    escalator(&mut g, 108, 72, 8, -1, tile::ESC_UL);
    g.rect(118, 43, 1, 27, tile::PLAZA_WALL);
    shutter(&mut g, 118, 70, 4, 109, G, 3);

    // ------------------------------------------------------------------
    // 3. The Skylight Gardens on the roof, with the wishing fountain: drop
    //    your cart in from the rim and it sinks onto the plate at the
    //    bottom (the Closed Wing's shutter)
    // ------------------------------------------------------------------
    slab(&mut g, 111, ROOF, 121, 2);
    for c0 in [124, 172, 206] {
        g.rect(c0, ROOF, 6, 2, tile::GLASS);
    }
    g.rect(232, 28, 1, ROOF - 28 + 2, tile::PLAZA_WALL);
    g.rect(150, ROOF - 2, 1, 2, tile::PLAZA_WALL);
    g.rect(157, ROOF - 2, 1, 2, tile::PLAZA_WALL);
    g.rect(151, ROOF - 2, 6, 2, tile::WATER);
    g.secret(226, ROOF - 3, 5, 3);

    // ------------------------------------------------------------------
    // 4. The Parking Deck: escalator D up to the deck, a walkway on it that
    //    runs away from the plate of the third shutter
    // ------------------------------------------------------------------
    escalator(&mut g, 140, 72, 8, 1, tile::ESC_UR);
    slab(&mut g, 148, PDECK, 39, 2);
    g.rect(160, PDECK, 14, 1, tile::WALK_L);
    g.rect(190, 43, 1, 27, tile::PLAZA_WALL);
    shutter(&mut g, 190, 70, 4, 174, PDECK, 2);

    // ------------------------------------------------------------------
    // 5. The Closed Wing: escalator F over its roof and G back down. Its
    //    shutter opens from the wishing fountain on the roof
    // ------------------------------------------------------------------
    escalator(&mut g, 193, 72, 8, 1, tile::ESC_UR);
    let (sc, sr, sw, sh) = STORE;
    slab(&mut g, sc - 1, sr - 2, sw + 2, 2);
    g.rect(sc - 1, sr, 1, sh, tile::PLAZA_WALL);
    g.rect(sc + sw, sr, 1, 4, tile::PLAZA_WALL);
    shutter(&mut g, sc + sw, sr + 4, sh - 4, 151, ROOF, 6);
    g.secret(sc, sr, sw, sh);
    escalator(&mut g, 236, 72, 8, -1, tile::ESC_DL);

    // ------------------------------------------------------------------
    // 6. The Service Corridors: low halls with walkways, one against you
    // ------------------------------------------------------------------
    g.rect(244, 43, 54, 24, tile::PLAZA_WALL);
    g.rect(250, G, 8, 1, tile::WALK_R);
    g.rect(266, G, 12, 1, tile::WALK_L);
    g.rect(283, G, 7, 1, tile::WALK_R);

    // ------------------------------------------------------------------
    // 7. The Fountain Court: two moving decks over the dry fountain with a
    //    broken gap between them, an escalator up to each one
    // ------------------------------------------------------------------
    g.rect(COURT_L - 1, 43, COURT_R - COURT_L + 3, 8, tile::PLAZA_WALL);
    g.rect(COURT_L - 1, 51, 1, 16, tile::PLAZA_WALL);
    g.rect(COURT_R + 1, 51, 1, 16, tile::PLAZA_WALL);
    g.rect(HOLE_L, G, HOLE_R - HOLE_L + 1, 2, tile::WATER);
    escalator(&mut g, LE_FOOT, 72, 8, 1, tile::ESC_UR);
    g.rect(LDECK_L, DECK, 3, 1, tile::PLAZA_FLOOR);
    g.rect(LDECK_L + 3, DECK, HOLE_L - LDECK_L - 3, 1, tile::WALK_L);
    g.rect(HOLE_R + 1, DECK, RDECK_R - HOLE_R - 3, 1, tile::WALK_R);
    g.rect(RDECK_R - 2, DECK, 3, 1, tile::PLAZA_FLOOR);
    escalator(&mut g, RE_FOOT, 72, 8, -1, tile::ESC_UL);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(7, G, "FOOD COURT", tile::PLAZA_FLOOR);
    g.shrine(362, G, "PLAZA EXIT", tile::PLAZA_FLOOR);
    g.shrine(60, G, "ATRIUM", tile::PLAZA_FLOOR);
    g.shrine(124, G, "PARKING DECK", tile::PLAZA_FLOOR);
    g.shrine(240, G, "SERVICE CORRIDORS", tile::PLAZA_FLOOR);
    g.shrine(292, G, "FOUNTAIN COURT", tile::PLAZA_FLOOR);
    g.portal_at_shrine(1);
    // Combat Challenge: firm ground in 364..=378 with open air above
    g.brawl(
        "CLEARANCE BRAWL",
        371,
        G,
        &[EnemyKind::FloorSweeper, EnemyKind::Mannequin, EnemyKind::RunawayCart],
    );
    g.guardian(GuardianKind::MarbleBust, "THE MARBLE BUST", BUST_HOME_C, DECK, BUST_SIZE, BUST_HP);

    // ------------------------------------------------------------------
    // 6 Shopping Bags (goals)
    // ------------------------------------------------------------------
    g.fragment(52, G - 1, "In the kiosk behind the Food Court's shutter");
    g.fragment(97, GALLERY - 1, "On the Atrium's gallery, up the escalator that runs down");
    g.fragment(140, ROOF - 1, "In the Skylight Gardens, up on the roof");
    g.fragment(182, PDECK - 1, "At the far end of the Parking Deck");
    g.fragment(214, G - 1, "In the hidden store of the Closed Wing");
    g.fragment(272, G - 1, "On the walkway that runs against you in the Service Corridors");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shops and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "MALL WALKER MAVIS",
        19,
        G,
        &[
            "Oh! A customer! Nobody has come shopping here in years. The music never stopped, though.",
            "Press X and every escalator and walkway in the plaza runs the other way. All of them at once!",
            "You can't jump on an escalator that runs down. If it's going the wrong way, flip it.",
            "Press Y for a shopping cart. Push it, ride it, let the escalators carry it. Y again calls it back.",
            "The shutters only go up when a cart rolls onto their plate fast. Pushing it by hand is too slow.",
            "The Marble Bust rolls over the old fountain. Stomp marble? Ha! Flip the decks and give it a bath!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "VENDOR LUMA",
        25,
        G,
        &["Everything must go! Closing down sale since forever. ▲ to buy."],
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
        "LITTLE PRETZEL",
        31,
        G,
        &[
            "See the walkway by the kiosk? It runs away from the plate. Flip it and send a cart down it!",
            "Up on the roof there's a wishing fountain. Stand on its rim and drop a cart right in!",
            "The escalator up to the gallery always runs down. Flipping it makes the first one run down too.",
            "Watch out for the gulls! They swoop down and snatch your orbs.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "THE LAST CLERK",
        220,
        G,
        &["You found the store behind the shutters! I've been keeping the good stock back here. ▲ to buy."],
        &[(ShopKind::WideDrill, 60), (ShopKind::VeinSense, 50), (ShopKind::HeartContainer, 45)],
    );
    g.quest(
        2,
        "THE ARCADE TOKEN",
        170,
        G - 1,
        "LITTLE PRETZEL: I lost my last arcade token in the Parking Deck, under the deck... Can you find it? The claw machine still works!",
        "LITTLE PRETZEL: It's in the Parking Deck, past the second shutter. A cart riding escalator B down opens it!",
        "LITTLE PRETZEL: My token! One more go at the claw machine. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 13, G);
    g.decor(DecorKind::NeonSign, 22, G);
    g.decor(DecorKind::MallBench, 28, G);
    g.decor(DecorKind::PottedPalm, 35, G);
    g.decor(DecorKind::DryFountain, 58, G);
    g.decor(DecorKind::PlinthBust, 64, G);
    g.decor(DecorKind::PottedPalm, 77, G);
    g.decor(DecorKind::NeonSign, 78, MEZZ);
    g.decor(DecorKind::MallBench, 82, MEZZ);
    g.decor(DecorKind::PottedPalm, 96, MEZZ);
    g.decor(DecorKind::PlinthBust, 112, GALLERY);
    g.decor(DecorKind::PottedPalm, 114, G);
    g.decor(DecorKind::NeonSign, 130, G);
    g.decor(DecorKind::PottedPalm, 118, ROOF);
    g.decor(DecorKind::PlinthBust, 134, ROOF);
    g.decor(DecorKind::PottedPalm, 146, ROOF);
    g.decor(DecorKind::PottedPalm, 161, ROOF);
    g.decor(DecorKind::MallBench, 166, ROOF);
    g.decor(DecorKind::PottedPalm, 194, ROOF);
    g.decor(DecorKind::PlinthBust, 216, ROOF);
    g.decor(DecorKind::NeonSign, 156, PDECK);
    g.decor(DecorKind::MallBench, 184, G);
    g.decor(DecorKind::PlinthBust, 206, G);
    g.decor(DecorKind::NeonSign, 224, G);
    g.decor(DecorKind::PottedPalm, 247, G);
    g.decor(DecorKind::NeonSign, 262, G);
    g.decor(DecorKind::MallBench, 280, G);
    g.decor(DecorKind::PlinthBust, 300, G);
    g.decor(DecorKind::DryFountain, 328, DECK);
    g.decor(DecorKind::PlinthBust, 355, G);
    g.decor(DecorKind::NeonSign, 366, G);
    g.decor(DecorKind::PottedPalm, 377, G);

    // 2 ring trials
    g.trial(
        "ESCALATOR SPRINT",
        129,
        G,
        &[(131, 71), (133, 70), (135, 71), (137, 70), (138, 71)],
        15,
    );
    g.trial(
        "ROOFTOP RUN",
        170,
        ROOF,
        &[(172, 38), (175, 37), (178, 38), (181, 37), (184, 38), (187, 38)],
        15,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 53, G - 1, 0);
    g.pickup(PickupKind::Relic, 88, G + 2, 0);
    g.pickup(PickupKind::Relic, 200, ROOF - 1, 0);
    g.pickup(PickupKind::Relic, 162, G - 1, 0);
    g.pickup(PickupKind::Relic, 222, G - 1, 0);
    g.pickup(PickupKind::Relic, 262, G - 1, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(50, G, ChestLoot::Orbs(30), false);
    g.chest(99, GALLERY, ChestLoot::Orbs(25), false);
    g.chest(132, G, ChestLoot::Orbs(20), false);
    g.chest(164, ROOF, ChestLoot::HeartContainer, false);
    g.chest(180, PDECK, ChestLoot::Orbs(25), false);
    g.chest(210, G, ChestLoot::Orbs(30), false);
    g.chest(257, G, ChestLoot::Orbs(20), false);
    g.chest(301, G, ChestLoot::Orbs(25), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(228, ROOF, ChestLoot::Orbs(40), true);

    g.orb_arc(8, 70, 6, 2.0);
    g.orbs(39, 73, 7, 1, 0);
    g.orbs(67, 71, 6, 1, -1);
    g.orbs(76, 63, 8, 1, 0);
    g.orbs(87, 61, 6, 1, -1);
    g.orbs(95, 53, 4, 1, 0);
    g.orbs(101, 51, 8, 1, -1);
    g.orbs(112, 73, 5, 1, 0);
    g.orbs(120, 40, 4, 1, 0);
    g.orb_arc(141, 40, 8, 2.0);
    g.orbs(176, 40, 10, 1, 0);
    g.orbs(141, 71, 6, 1, -1);
    g.orbs(150, 63, 8, 1, 0);
    g.orbs(160, 72, 10, 1, 0);
    g.orbs(194, 71, 6, 1, -1);
    g.orbs(203, 63, 10, 1, 0);
    g.orbs(203, 73, 6, 1, 0);
    g.orbs(250, 73, 7, 1, 0);
    g.orbs(266, 73, 10, 1, 0);
    g.orbs(283, 73, 6, 1, 0);
    g.orbs(303, 71, 6, 1, -1);
    g.orbs(312, 62, 4, 1, 0);
    g.orbs(334, 62, 6, 1, 0);
    g.orb_arc(359, 72, 8, 2.0);

    for (c, r) in [(24, 70), (92, 72), (152, 63), (186, 39), (234, 72), (345, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(16, 72), (104, 72), (136, 39), (198, 72), (246, 72), (296, 72)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(33, 73), (126, 73), (288, 73)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(78, G, 1);
    g.fishing_spot(150, ROOF - 2, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for (c, r) in [(36, 66), (58, 65), (135, 36), (205, 36)] {
        g.enemy(EnemyKind::CourtGull, c, r, -1.0);
    }
    for c in [70, 114, 254, 286] {
        g.enemy(EnemyKind::FloorSweeper, c, G, 1.0);
    }
    for (c, r) in [(128, G), (152, G), (166, G), (180, G), (90, MEZZ)] {
        g.enemy(EnemyKind::RunawayCart, c, r, -1.0);
    }
    for c in [208, 224, 260, 276] {
        g.enemy(EnemyKind::Mannequin, c, G, -1.0);
    }

    g.finish(0)
}
