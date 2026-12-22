// ============================================================================
// R-35 HONEYCOMB APIARY (352 x 124, new map in 3.49): one Great Hive, 76 rows
// tall, standing in a clover meadow. You climb it from the inside.
//  - The meadow to the west: the village, an old skep and the wax stump, where
//    you learn to climb with honey in a safe place.
//  - Inside: six-sided cells, one over the other. The Hive Door, the Wax Shaft,
//    the brood cell, the Nectar Terrace, the walkway to the west, the store to
//    the east and, at the top, the Royal Comb with the Royal Hornet and the
//    Amber Pond with the portal.
//  - Under it all, the Swarm Corridor crosses to the east meadow, where the
//    Comb Towers climb back to a balcony of the hive: a second way up.
//  - X fires a Honey Glob: coats WAX_WALL -> HONEY_WALL (sticky-climbable),
//    fills HIVE_VALVE -> HIVE_FULL (opens linked WAX_GATE for good), and
//    gums up critters and the Royal Hornet's wings.
//  - Y puffs the Smoker: calms nearby SWARM curtains into SWARM_CALM so you
//    can walk (or climb) right through, for four seconds.
// The wax of the hive can be coated and climbed anywhere; its comb rind can't.
// ============================================================================

use super::Gen;
use crate::sim::apiary::{ARENA_L, ARENA_R, G, HORNET_H, HORNET_W, LINK_VALVE};
use crate::types::*;

const COLS: usize = 352;
const ROWS: usize = 124;
/// The meadow round the hive
const M: i32 = 110;

/// A honey dish at (c, r) that opens the wax gate in c0..=c1 x r0..=r1
fn valve(g: &mut Gen, c: i32, r: i32, gate: (i32, i32, i32, i32)) {
    g.set(c, r, tile::HIVE_VALVE);
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::WAX_GATE);
    g.w.links.push(Link { c, r, c0, r0, c1, r1, kind: LINK_VALVE });
}

/// A six-sided cell carved in the wax: columns c0..=c1, from row r0 down to
/// the row over `floor`, with its four corners cut
fn cell(g: &mut Gen, c0: i32, c1: i32, r0: i32, floor: i32) {
    for r in r0..floor {
        let cut = (2 - (r - r0).min(floor - 1 - r)).max(0);
        g.rect(c0 + cut, r, c1 - c0 + 1 - cut * 2, 1, tile::AIR);
    }
}

/// A comb of soft wax hanging from the ceiling into a cell, low enough to jump
/// to: where the climb to a shaft starts
fn hang(g: &mut Gen, c: i32, r0: i32, r1: i32) {
    g.rect(c, r0, 1, r1 - r0 + 1, tile::WAX_WALL);
}

/// A tower of the east meadow: wax with a comb cap
fn tower(g: &mut Gen, c: i32, top: i32) {
    g.rect(c, top, 3, 1, tile::COMB_FLOOR);
    g.rect(c, top + 1, 3, M - top - 1, tile::WAX_WALL);
}

/// Raised ground of the meadow
fn knoll(g: &mut Gen, c0: i32, c1: i32, top: i32) {
    g.rect(c0, top, c1 - c0 + 1, 1, tile::COMB_FLOOR);
    g.rect(c0, top + 1, c1 - c0 + 1, M - top, tile::WAX_WALL);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Apiary, COLS, ROWS, 3_535_353);
    g.w.hint = "Clover Apiary • X shoots Honey (coats wax walls & fills valves), Y puffs the Smoker".to_string();

    let w = COLS as i32 - 2;
    g.rect(1, M, w, 1, tile::COMB_FLOOR);
    g.rect(1, M + 1, w, 4, tile::WAX_WALL);
    g.rect(1, M + 5, w, ROWS as i32 - M - 6, tile::STONE);

    // ------------------------------------------------------------------
    // 1. The meadow: knolls, the old skep and the village
    // ------------------------------------------------------------------
    // An old skep with a room inside, behind bees that never left
    knoll(&mut g, 4, 20, 98);
    g.rect(1, 102, 3, 8, tile::COMB_FLOOR);
    g.rect(6, 104, 13, 6, tile::AIR);
    g.rect(19, 106, 2, 4, tile::SWARM);
    g.rect(6, 104, 2, 2, tile::WAX_WALL);
    g.rect(17, 104, 2, 2, tile::WAX_WALL);
    knoll(&mut g, 24, 28, 107);
    knoll(&mut g, 29, 36, 104);
    knoll(&mut g, 37, 41, 107);
    g.rect(46, M, 5, 3, tile::WATER);
    // The wax stump: coat it, climb it. A pillar hangs over it and leads to
    // the lookout
    g.rect(101, 102, 6, 1, tile::COMB_FLOOR);
    g.rect(101, 103, 6, 7, tile::WAX_WALL);
    g.rect(104, 90, 2, 8, tile::WAX_WALL);
    g.rect(95, 90, 9, 1, tile::PLANK);
    g.secret(95, 87, 9, 3);

    // ------------------------------------------------------------------
    // 2. The Great Hive: wax inside, with a rind of comb and a round crown
    // ------------------------------------------------------------------
    for r in 34..M {
        // (the rind follows the shape of a skep)
        let cut = match r {
            0..=37 => 200,
            38..=43 => 8,
            44..=51 => 4,
            52..=61 => 2,
            _ => 0,
        };
        if cut < 200 {
            g.rect(118 + cut, r, 121 - cut * 2, 1, tile::COMB_FLOOR);
            g.rect(120 + cut, r, 117 - cut * 2, 1, tile::WAX_WALL);
        }
    }
    g.rect(118, M - 6, 6, 1, tile::COMB_FLOOR);

    // 2a. The Hive Door. The dish on its east wall (▲ + X) opens the way to the corridor
    cell(&mut g, 122, 146, 100, M);
    g.rect(118, M - 4, 6, 4, tile::AIR);
    g.rect(147, M - 4, 91, 4, tile::AIR);
    g.rect(234, M - 4, 5, 4, tile::AIR);
    valve(&mut g, 147, 103, (147, M - 4, 148, M - 1));
    // The Wax Shaft, right over the cell. Half way up, a hole in its west wall
    g.rect(133, 88, 5, 12, tile::AIR);
    g.rect(133, 88, 5, 1, tile::PLANK);
    hang(&mut g, 132, 98, 106);
    cell(&mut g, 122, 132, 91, 97);
    g.rect(131, 93, 2, 4, tile::AIR);
    g.secret(122, 91, 9, 6);

    // 2b. The brood cell: the first bee curtain, on level ground
    cell(&mut g, 126, 150, 78, 88);
    g.rect(149, 84, 10, 4, tile::AIR);
    g.rect(153, 84, 2, 4, tile::SWARM);

    // 2c. The Nectar Terrace. The dish on its west wall opens a sealed pocket;
    //     over it, a shaft full of bees: smoke first, then climb
    cell(&mut g, 157, 181, 77, 88);
    g.rect(181, 84, 5, 4, tile::AIR);
    cell(&mut g, 184, 198, 81, 88);
    valve(&mut g, 156, 82, (182, 84, 183, 87));
    g.secret(184, 81, 15, 7);
    g.rect(171, 62, 5, 15, tile::AIR);
    g.rect(171, 67, 5, 6, tile::SWARM);
    g.rect(171, 62, 5, 1, tile::PLANK);
    hang(&mut g, 176, 75, 84);

    // 2d. The middle cell, where the ways part
    cell(&mut g, 162, 187, 52, 62);
    // West: the walkway, with bees over a drop to the brood cell
    g.rect(154, 58, 10, 4, tile::AIR);
    g.rect(158, 58, 2, 4, tile::SWARM);
    cell(&mut g, 128, 155, 53, 62);
    g.rect(139, 62, 4, 16, tile::AIR);
    g.rect(139, 62, 4, 1, tile::PLANK);
    hang(&mut g, 143, 76, 84);
    // East: the store and the balcony
    g.rect(186, 58, 9, 4, tile::AIR);
    cell(&mut g, 193, 218, 55, 66);
    g.rect(193, 58, 2, 4, tile::AIR);
    g.rect(193, 62, 3, 4, tile::WAX_WALL);
    g.rect(196, 64, 2, 2, tile::WAX_WALL);
    g.rect(217, 62, 24, 4, tile::AIR);
    g.rect(224, 62, 2, 4, tile::SWARM);
    g.rect(231, 62, 2, 4, tile::SWARM);
    g.rect(239, 66, 5, 1, tile::COMB_FLOOR);

    // 2e. The last shaft, up to the crown: soft wax first on the east wall and
    //     then on the west one, with a perch between them and bees over it
    g.rect(178, G, 6, 14, tile::AIR);
    g.rect(178, G, 6, 1, tile::PLANK);
    g.rect(177, 45, 1, 7, tile::COMB_FLOOR);
    g.rect(184, G + 1, 1, 6, tile::COMB_FLOOR);
    g.rect(181, 46, 3, 1, tile::PLANK);
    g.rect(178, 41, 6, 4, tile::SWARM);
    hang(&mut g, 184, 50, 58);

    // 2f. The Royal Comb and the Amber Pond, on top of everything
    g.rect(ARENA_L - 4, G - 8, 2, 8, tile::COMB_FLOOR);
    g.rect(202, G, 6, 3, tile::WATER);
    g.rect(209, G - 3, 3, 3, tile::COMB_FLOOR);

    // ------------------------------------------------------------------
    // 3. The Swarm Corridor under the hive: two curtains, and a cell overhead
    //    whose dish hides behind the second one
    // ------------------------------------------------------------------
    g.rect(171, M - 4, 2, 4, tile::SWARM);
    g.rect(188, M - 4, 2, 4, tile::SWARM);
    cell(&mut g, 194, 210, 96, 104);
    g.rect(194, 104, 17, 2, tile::COMB_FLOOR);
    g.rect(201, 104, 3, 2, tile::AIR);
    hang(&mut g, 204, 104, 106);
    g.rect(189, 105, 3, 1, tile::SWARM);
    valve(&mut g, 190, 104, (201, 104, 203, 105));
    g.secret(194, 96, 17, 8);

    // ------------------------------------------------------------------
    // 4. The east meadow: the Comb Towers, back up to the balcony, and the pond
    // ------------------------------------------------------------------
    tower(&mut g, 276, 99);
    tower(&mut g, 266, 87);
    g.rect(266, 100, 3, 10, tile::COMB_FLOOR);
    g.rect(260, 85, 3, 1, tile::PLANK);
    tower(&mut g, 254, 74);
    g.rect(254, 88, 3, 22, tile::COMB_FLOOR);
    // (the two taller ones stand on arches: the meadow goes on under them)
    g.rect(266, M - 4, 3, 4, tile::AIR);
    g.rect(254, M - 4, 3, 4, tile::AIR);
    // A comb hanging from nowhere, between the last tower and the balcony
    g.rect(248, 63, 2, 13, tile::WAX_WALL);
    knoll(&mut g, 300, 306, 107);
    g.rect(332, M, 7, 3, tile::WATER);

    g.frame();
    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(84, M, "CLOVER APIARY", tile::COMB_FLOOR);
    g.shrine(192, G, "AMBER POND", tile::COMB_FLOOR);
    g.shrine(128, M, "WAX SHAFT", tile::COMB_FLOOR);
    g.shrine(180, M, "SWARM CORRIDOR", tile::COMB_FLOOR);
    g.shrine(166, 88, "NECTAR TERRACE", tile::COMB_FLOOR);
    g.shrine(284, M, "COMB TOWERS", tile::COMB_FLOOR);
    g.portal_at_shrine(1);
    g.brawl(
        "CLOVER BRAWL",
        318,
        M,
        &[EnemyKind::DroneBee, EnemyKind::PollenMite, EnemyKind::WaspGuard, EnemyKind::WaxGrub],
    );
    g.guardian(GuardianKind::RoyalHornet, "ROYAL HORNET", (ARENA_L + ARENA_R) / 2, G, HORNET_W, 14);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = HORNET_H;
        gd.y = (G as f32 - 7.0) * TS;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Golden Combs (goals)
    // ------------------------------------------------------------------
    g.fragment(97, 89, "On the wax lookout above Clover Apiary");
    g.fragment(152, 108, "Past the wax gate beneath the Wax Shaft");
    g.fragment(184, 108, "Between the two bee swarms in the Swarm Corridor");
    g.fragment(191, 86, "Inside the sealed pocket of the Nectar Terrace");
    g.fragment(146, 60, "Past the swarm curtain on the upper Nectar walkway");
    g.fragment(255, 72, "Atop the twin Comb Towers");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "KEEPER CLOVER",
        91,
        M,
        &[
            "Welcome to Honeycomb Apiary! Take this honey flask and smoker — the hive lives by both.",
            "X shoots a Honey Glob. Splash it on smooth beeswax walls to make them sticky so you can cling and climb!",
            "Honey also fills the hive dishes and unseals their amber wax gates for good.",
            "Y puffs gentle smoke that calms buzzing bee curtains so you can walk right through.",
            "The Royal Hornet nests on the crown of the Great Hive. Gum its wings with Honey (X) and it drops drowsy onto the floor!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "MEAD",
        76,
        M,
        &["Fresh honeycomb, propolis and sweet nectar! ▲ to buy."],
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
        68,
        M,
        &[
            "Coat a wax wall with X, hop onto its side and jump straight up!",
            "Bees hate hurry, love warm smoke. Puff Y right before a buzzing curtain!",
            "Honey slows grumpy wasp guards right down!",
            "Two honey globs on the Royal Hornet gum up its wings — then stomp!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE ROYAL JELLY",
        136,
        60,
        "LITTLE PIP: I left my jar of Royal Jelly past the swarm on the Nectar walkway! Could you fetch it?",
        "LITTLE PIP: Climb the Nectar Terrace, puff the smoker (Y) at the bee curtain, and grab the jar!",
        "LITTLE PIP: My Royal Jelly! You smell like clover and victory. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 80, M);
    g.decor(DecorKind::HouseA, 58, M);
    g.decor(DecorKind::GiantHive, 95, M);
    g.decor(DecorKind::CloverPatch, 88, M);
    g.decor(DecorKind::HoneyPot, 75, M);
    g.decor(DecorKind::CloverPatch, 108, M);
    g.decor(DecorKind::CloverPatch, 53, M);
    g.decor(DecorKind::GiantHive, 32, 104);
    g.decor(DecorKind::CloverPatch, 12, 98);
    g.decor(DecorKind::HoneyPot, 134, M);
    g.decor(DecorKind::HoneyPot, 178, 88);
    g.decor(DecorKind::CloverPatch, 168, 62);
    g.decor(DecorKind::HoneyPot, 214, 66);
    g.decor(DecorKind::HoneyPot, 198, G);
    g.decor(DecorKind::GiantHive, 250, M);
    g.decor(DecorKind::CloverPatch, 272, M);
    g.decor(DecorKind::CloverPatch, 290, M);
    g.decor(DecorKind::GiantHive, 344, M);

    // 2 ring trials: over the knolls to the skep, and down from the crown
    g.trial(
        "CLOVER SPRINT",
        54,
        M,
        &[(44, 106), (39, 105), (33, 101), (26, 104), (22, 106), (13, 107)],
        20,
    );
    g.trial(
        "COMB GLIDE",
        216,
        G,
        &[(225, 36), (233, 42), (240, 55), (250, 60), (261, 80), (272, 92)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 9, 108, 0);
    g.pickup(PickupKind::Relic, 124, 95, 0);
    g.pickup(PickupKind::Relic, 196, 102, 0);
    g.pickup(PickupKind::Relic, 210, G - 4, 0);
    g.pickup(PickupKind::Relic, 249, 62, 0);

    g.chest(70, M, ChestLoot::Orbs(15), false);
    g.chest(147, 88, ChestLoot::Orbs(20), false);
    g.chest(176, M, ChestLoot::Orbs(20), false);
    g.chest(173, 88, ChestLoot::Orbs(25), false);
    g.chest(205, 66, ChestLoot::Orbs(25), false);
    g.chest(133, 62, ChestLoot::HeartContainer, false);
    g.chest(346, M, ChestLoot::Orbs(25), false);
    g.chest(127, 97, ChestLoot::Orbs(30), true);
    g.chest(207, 104, ChestLoot::Orbs(30), true);

    // Orbs show the way
    g.orbs(97, 88, 5, 1, 0);
    g.orbs(135, 90, 4, 0, 2);
    g.orbs(155, 86, 3, 1, 0);
    g.orbs(171, 64, 5, 0, 2);
    g.orbs(155, 60, 6, 1, 0);
    g.orbs(141, 65, 5, 0, 2);
    g.orbs(188, 60, 4, 1, 0);
    g.orbs(219, 64, 7, 1, 0);
    g.orbs(181, 40, 5, 0, 2);
    g.orbs(163, 108, 6, 1, 0);
    g.orbs(214, 108, 8, 1, 0);
    g.orbs(260, 84, 3, 1, 0);
    g.orbs(30, 103, 5, 1, 0);
    g.orb_arc(ARENA_L + 4, 36, 8, 2.0);
    g.orb_arc(ARENA_R - 12, 36, 8, 2.0);
    g.orbs(322, 109, 6, 1, 0);

    for (c, r) in [(48, 112), (147, 82), (178, 54), (200, 57), (267, 85), (335, 112)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(112, 109), (141, 109), (160, 87), (166, 61), (212, 65), (294, 109)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(78, 109), (170, 61), (296, 109)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(44, M, 1);
    g.fishing_spot(330, M, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies
    // ------------------------------------------------------------------
    for (c, r) in [(112, 98), (138, 82), (174, 56), (244, 80), (310, 102)] {
        g.enemy(EnemyKind::DroneBee, c, r, -1.0);
    }
    for (c, r) in [(35, 104), (138, M), (180, 88), (202, 66), (262, M)] {
        g.enemy(EnemyKind::WaxGrub, c, r, -1.0);
    }
    for (c, r) in [(142, 88), (150, 62), (222, M), (292, M)] {
        g.enemy(EnemyKind::PollenMite, c, r, -1.0);
    }
    for (c, r) in [(163, 106), (207, 60), (271, 82), (226, 34)] {
        g.enemy(EnemyKind::WaspGuard, c, r, -1.0);
    }

    g.finish(0)
}
