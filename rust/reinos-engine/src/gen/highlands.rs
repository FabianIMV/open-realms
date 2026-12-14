// ============================================================================
// R-25 WINDMILL HIGHLANDS (360 x 90): green hills under a sky full of wind.
// Meadowfold Village sits in a hollow with a pond and a warm-air vent under
// the hayloft; the Windy Slope climbs to the plateau. Then the Millrace Gap
// (a sail-bridge of the east wind), Mill Ridge, the Twin Mills (a west-wind
// bridge, a little island with a vent and an east-wind bridge), Eagle Crag,
// the deep Gusty Vale (only the warm air of its vents gets you out),
// Shepherd's Rise with its hayloft, the River Gorge (a west-wind bridge),
// Kite Hill, where the Tempest Kite rests, and the Highland Hamlet.
//  - Y turns the wind: calm it, or make it blow the way you face.
//  - X opens the pinwheel glider: slow falls, wind drift and updrafts.
//  - Sail-bridges come down while the wind blows their way.
// ============================================================================

use super::Gen;
use crate::sim::highlands::{ARENA_FLOOR, KITE_H, KITE_W};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;
/// Ground of Meadowfold Village (and of the Gusty Vale), and the plateau
const G: i32 = 74;
const H: i32 = 66;

/// A gap in the plateau with a folded sail-bridge on top and spikes below
fn gap(g: &mut Gen, c0: i32, c1: i32, sail: u8) {
    let w = c1 - c0 + 1;
    g.rect(c0, H, w, 1, sail);
    g.rect(c0, H + 1, w, G - H - 1, tile::AIR);
    g.rect(c0, G, w, 1, tile::SPIKES);
}

/// A grassy step `w` wide with its top on row `top`, down to row `base`
fn step(g: &mut Gen, c0: i32, w: i32, top: i32, base: i32) {
    g.rect(c0, top, w, 1, tile::GRASS);
    g.rect(c0, top + 1, w, base - top, tile::DIRT);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Highlands, COLS, ROWS, 2_525_252);
    g.w.hint = "Meadowfold Village • Y turns the wind • X opens the glider".to_string();

    let w = COLS as i32 - 2;
    // Ground: grass, earth and stone
    g.rect(1, G, w, 1, tile::GRASS);
    g.rect(1, G + 1, w, 4, tile::DIRT);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    // The plateau, from the top of the Windy Slope to the end of the world
    g.rect(60, H, COLS as i32 - 61, 1, tile::GRASS);
    g.rect(60, H + 1, COLS as i32 - 61, G - H - 1, tile::DIRT);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Meadowfold Village: the pond, a vent under the hayloft and the
    //    Windy Slope up to the plateau
    // ------------------------------------------------------------------
    g.rect(38, G, 5, 3, tile::WATER);
    g.rect(44, G, 2, 1, tile::UPDRAFT);
    g.rect(46, 65, 5, 1, tile::PLANK);
    g.secret(46, 62, 5, 3);
    step(&mut g, 51, 3, 72, G - 1);
    step(&mut g, 54, 3, 70, G - 1);
    step(&mut g, 57, 3, 68, G - 1);

    // ------------------------------------------------------------------
    // 2. Millrace Gap: a sail-bridge of the east wind
    // ------------------------------------------------------------------
    gap(&mut g, 70, 83, tile::SAIL_EAST_UP);

    // ------------------------------------------------------------------
    // 3. Twin Mills: a west-wind bridge, an island with a vent and a perch,
    //    and an east-wind bridge
    // ------------------------------------------------------------------
    gap(&mut g, 96, 108, tile::SAIL_WEST_UP);
    g.rect(110, H, 2, 1, tile::UPDRAFT);
    g.rect(112, 57, 3, 1, tile::PLANK);
    gap(&mut g, 115, 127, tile::SAIL_EAST_UP);

    // ------------------------------------------------------------------
    // 4. Eagle Crag: steps up to a rocky top, a vent and the eyrie
    // ------------------------------------------------------------------
    step(&mut g, 128, 3, 64, H - 1);
    step(&mut g, 131, 3, 62, H - 1);
    step(&mut g, 134, 8, 60, H - 1);
    g.rect(134, 60, 2, 1, tile::UPDRAFT);
    g.rect(136, 51, 4, 1, tile::ROCK);
    g.secret(136, 48, 4, 3);

    // ------------------------------------------------------------------
    // 5. Gusty Vale: deep and windy; a lone pillar, and a vent on the far
    //    side that lifts you back up to the plateau
    // ------------------------------------------------------------------
    g.rect(142, H, 24, G - H, tile::AIR);
    g.rect(152, 65, 2, G - 65, tile::ROCK);
    g.rect(150, G, 2, 1, tile::UPDRAFT);
    g.secret(152, 62, 2, 3);
    g.rect(164, G, 2, 1, tile::UPDRAFT);

    // ------------------------------------------------------------------
    // 6. Shepherd's Rise: a vent beside the hayloft
    // ------------------------------------------------------------------
    g.rect(186, H, 2, 1, tile::UPDRAFT);
    g.rect(188, 57, 4, 1, tile::PLANK);
    g.secret(188, 54, 4, 3);

    // ------------------------------------------------------------------
    // 7. River Gorge: a sail-bridge of the west wind
    // ------------------------------------------------------------------
    gap(&mut g, 216, 229, tile::SAIL_WEST_UP);

    // ------------------------------------------------------------------
    // 8. Highland Hamlet: the bell tower (a vent at its foot) and a pond
    // ------------------------------------------------------------------
    g.rect(322, H, 2, 1, tile::UPDRAFT);
    g.rect(324, 57, 2, H - 57, tile::ROCK);
    g.secret(324, 54, 2, 3);
    g.rect(349, H, 6, 3, tile::WATER);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(7, G, "MEADOWFOLD VILLAGE", tile::GRASS);
    g.shrine(306, H, "HIGHLAND HAMLET", tile::GRASS);
    g.shrine(63, H, "WINDY SLOPE", tile::GRASS);
    g.shrine(89, H, "MILL RIDGE", tile::GRASS);
    g.shrine(139, 60, "EAGLE CRAG", tile::GRASS);
    g.shrine(170, H, "SHEPHERD'S RISE", tile::GRASS);
    g.shrine(234, H, "KITE HILL", tile::GRASS);
    g.portal_at_shrine(1);
    // Combat Challenge: firm ground in 333..=347 with open air above
    g.brawl(
        "HAMLET BRAWL",
        340,
        H,
        &[EnemyKind::Kestrel, EnemyKind::WoollyRam, EnemyKind::Tumbleweed, EnemyKind::Bat],
    );
    g.guardian(GuardianKind::TempestKite, "TEMPEST KITE", 267, ARENA_FLOOR, KITE_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = KITE_H;
        gd.y = ARENA_FLOOR as f32 * TS - KITE_H;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Wind Chimes (goals)
    // ------------------------------------------------------------------
    g.fragment(47, 64, "In the village hayloft, where the warm air of the vent reaches");
    g.fragment(113, 56, "On the perch above the island of the Twin Mills");
    g.fragment(137, 50, "In the eyrie high above Eagle Crag");
    g.fragment(153, 64, "On top of the lone pillar of the Gusty Vale");
    g.fragment(189, 56, "In the hayloft of Shepherd's Rise");
    g.fragment(324, 56, "On top of the bell tower of the Highland Hamlet");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "SHEPHERD MAREN",
        18,
        G,
        &[
            "Welcome to the Highlands, traveler! Up here the wind decides everything... and now you can decide the wind.",
            "Y turns it: if it's blowing, Y calms it. If the air is calm, Y makes it blow the way you're facing.",
            "The windmills lower the sail-bridges: the west-wind sails come down while it blows west, the east-wind sails while it blows east.",
            "X opens this pinwheel glider. You fall slowly, the wind carries you, and over a warm vent the air lifts you right up!",
            "The Tempest Kite rests on Kite Hill. It only flies while the wind blows... so calm the wind and down it comes.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "WEAVER TOBIN",
        26,
        G,
        &["Wool scarves, honey and maps of the hills! ▲ to buy."],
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
        "LITTLE PIP",
        32,
        G,
        &[
            "Open the glider (X) standing on the vent by the pond. Whoosh, up to the hayloft!",
            "The rams charge with their heads down. Blow the wind in their faces and they get all dizzy!",
            "Tumbleweeds go wherever the wind goes. Even off a cliff!",
            "With the wind at your back the glider flies really far. Against it, not so much.",
        ],
        &[],
    );
    g.quest(
        2,
        "THE BELLWETHER'S BELL",
        158,
        73,
        "LITTLE PIP: The wind blew the bell off our bellwether's collar, all the way to the Gusty Vale! Can you find it?",
        "LITTLE PIP: The Gusty Vale is past Eagle Crag. It's deep, but its vents blow you back out with the glider!",
        "LITTLE PIP: Our bellwether's bell! Now the flock can find their way home. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 12, G);
    g.decor(DecorKind::Windmill, 22, G);
    g.decor(DecorKind::HouseB, 29, G);
    g.decor(DecorKind::HayBale, 35, G);
    g.decor(DecorKind::Fence, 49, G);
    g.decor(DecorKind::Windmill, 67, H);
    g.decor(DecorKind::Scarecrow, 92, H);
    g.decor(DecorKind::Windmill, 109, H);
    g.decor(DecorKind::Windmill, 114, H);
    g.decor(DecorKind::Birdhouse, 145, G);
    g.decor(DecorKind::HayBale, 176, H);
    g.decor(DecorKind::Fence, 204, H);
    g.decor(DecorKind::Windmill, 231, H);
    g.decor(DecorKind::Scarecrow, 240, H);
    g.decor(DecorKind::HouseA, 312, H);
    g.decor(DecorKind::Windmill, 317, H);
    g.decor(DecorKind::HouseB, 330, H);
    g.decor(DecorKind::HayBale, 357, H);

    // 2 ring trials
    g.trial(
        "MEADOW SPRINT",
        3,
        G,
        &[(8, 70), (13, 69), (18, 70), (23, 68), (28, 69), (33, 70)],
        20,
    );
    g.trial(
        "RIDGE RUN",
        195,
        H,
        &[(198, 62), (201, 61), (204, 62), (207, 61), (210, 62), (213, 61)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 49, 64, 0);
    g.pickup(PickupKind::Relic, 139, 50, 0);
    g.pickup(PickupKind::Relic, 160, 73, 0);
    g.pickup(PickupKind::Relic, 191, 56, 0);
    g.pickup(PickupKind::Relic, 325, 56, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(62, H, ChestLoot::Orbs(20), false);
    g.chest(113, H, ChestLoot::Orbs(20), false);
    g.chest(132, 62, ChestLoot::Orbs(25), false);
    g.chest(157, G, ChestLoot::Orbs(25), false);
    g.chest(200, H, ChestLoot::HeartContainer, false);
    g.chest(296, H, ChestLoot::Orbs(25), false);
    g.chest(318, H, ChestLoot::Orbs(20), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(240, H, ChestLoot::Orbs(30), true);

    g.orb_arc(38, 72, 5, 2.0);
    g.orbs(44, 70, 1, 0, -2);
    g.orbs(44, 66, 1, 0, 0);
    g.orbs(52, 71, 1, 0, 0);
    g.orbs(55, 69, 1, 0, 0);
    g.orbs(58, 67, 1, 0, 0);
    g.orbs(66, 64, 3, 1, 0);
    g.orb_arc(70, 64, 14, 2.0);
    g.orbs(85, 64, 3, 1, 0);
    g.orb_arc(96, 64, 13, 2.0);
    g.orbs(110, 62, 1, 0, 0);
    g.orbs(110, 59, 1, 0, 0);
    g.orb_arc(115, 64, 13, 2.0);
    g.orbs(129, 62, 1, 0, 0);
    g.orbs(132, 60, 1, 0, 0);
    g.orbs(134, 55, 1, 0, 0);
    g.orbs(144, 72, 5, 1, 0);
    g.orbs(150, 69, 1, 0, 0);
    g.orbs(150, 66, 1, 0, 0);
    g.orbs(164, 70, 1, 0, 0);
    g.orbs(164, 67, 1, 0, 0);
    g.orbs(173, 64, 10, 1, 0);
    g.orbs(186, 62, 1, 0, 0);
    g.orbs(186, 59, 1, 0, 0);
    g.orb_arc(216, 64, 14, 2.0);
    g.orbs(236, 64, 6, 1, 0);
    g.orbs(292, 64, 6, 1, 0);
    g.orbs(322, 62, 1, 0, 0);
    g.orbs(322, 59, 1, 0, 0);
    g.orbs(332, 63, 12, 1, 0);

    for (c, r) in [(24, 72), (88, 63), (148, 72), (194, 64), (280, 64), (338, 63)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(14, 72), (65, 64), (93, 64), (130, 61), (178, 64), (302, 64)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(30, 72), (86, 64), (320, 64)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(36, G, 1);
    g.fishing_spot(347, H, 1);
    g.fishing_spot(356, H, -1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for (c, r) in [(94, H), (146, G), (160, G), (181, H), (206, H), (296, H), (330, H)] {
        g.enemy(EnemyKind::Tumbleweed, c, r, -1.0);
    }
    for (c, r) in [(76, 58), (102, 58), (121, 58), (156, 64), (197, 56), (223, 58), (316, 58)] {
        g.enemy(EnemyKind::Kestrel, c, r, -1.0);
    }
    for (c, r) in [(178, H), (198, H), (192, H), (212, H), (314, H), (327, H)] {
        g.enemy(EnemyKind::WoollyRam, c, r, -1.0);
    }

    let mut world = g.finish(0);
    world.rescan_sails();
    world
}
