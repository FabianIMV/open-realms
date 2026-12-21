// ============================================================================
// R-35 HONEYCOMB APIARY (360 x 90): sunlit golden hives and clover meadows.
// The Clover Apiary, the Wax Shaft (coat smooth beeswax walls with honey to
// cling and climb), the Swarm Corridor (calm the buzzing curtains with the
// smoker), the Nectar Valves (fill honey dishes to unseal wax gates), the
// Comb Towers, the Royal Hornet's comb arena, and Amber Pond.
//  - X fires a Honey Glob: coats WAX_WALL -> HONEY_WALL (sticky-climbable),
//    fills HIVE_VALVE -> HIVE_FULL (opens linked WAX_GATE for good), and
//    gums up critters and the Royal Hornet's wings.
//  - Y puffs the Smoker: calms nearby SWARM curtains into SWARM_CALM so you
//    can walk right through.
// ============================================================================

use super::Gen;
use crate::sim::apiary::{G, HORNET_H, HORNET_W, LINK_VALVE};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;

/// A honey dish at (c, r) that opens the wax gate in c0..=c1 x r0..=r1
fn valve(g: &mut Gen, c: i32, r: i32, gate: (i32, i32, i32, i32)) {
    g.set(c, r, tile::HIVE_VALVE);
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::WAX_GATE);
    g.w.links.push(Link {
        c,
        r,
        c0,
        r0,
        c1,
        r1,
        kind: LINK_VALVE,
    });
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Apiary, COLS, ROWS, 3_535_353);
    g.w.hint = "Clover Apiary • X shoots Honey (coats wax walls & fills valves), Y puffs the Smoker".to_string();

    let w = COLS as i32 - 2;
    g.rect(1, G, w, 1, tile::COMB_FLOOR);
    g.rect(1, G + 1, w, 4, tile::WAX_WALL);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Clover Apiary: nectar pond and a little wax lookout
    // ------------------------------------------------------------------
    g.rect(40, G, 4, 3, tile::WATER);
    g.rect(46, 70, 2, 4, tile::WAX_WALL);
    g.rect(48, 69, 5, 1, tile::COMB_FLOOR);
    g.secret(48, 66, 5, 3);

    // ------------------------------------------------------------------
    // 2. Wax Shaft: smooth beeswax chimney you coat with Honey (X) to climb
    // ------------------------------------------------------------------
    g.rect(64, 62, 2, 12, tile::WAX_WALL);
    g.rect(72, 62, 2, 12, tile::WAX_WALL);
    g.rect(66, 62, 6, 1, tile::PLANK);
    g.rect(74, 64, 10, 1, tile::COMB_FLOOR);
    g.rect(74, 65, 10, 9, tile::WAX_WALL);
    // Passage under the terrace closed by a wax gate opened from the dish
    g.rect(74, 70, 10, 4, tile::AIR);
    valve(&mut g, 69, 61, (75, 70, 76, 73));

    // ------------------------------------------------------------------
    // 3. Swarm Corridor: buzzing bee curtains calmed with Smoker (Y)
    // ------------------------------------------------------------------
    g.rect(104, 66, 28, 2, tile::WAX_WALL);
    g.rect(110, 68, 2, 6, tile::SWARM);
    g.rect(122, 68, 2, 6, tile::SWARM);
    g.secret(114, 68, 6, 6);

    // ------------------------------------------------------------------
    // 4. Nectar Terrace: wax wall climb + honey dish + swarm pocket
    // ------------------------------------------------------------------
    g.rect(152, 66, 2, 8, tile::WAX_WALL);
    g.rect(154, 66, 24, 1, tile::COMB_FLOOR);
    g.rect(154, 67, 24, 7, tile::WAX_WALL);
    // Secret room carved into the terrace behind a wax gate
    g.rect(164, 69, 14, 5, tile::AIR);
    valve(&mut g, 159, 65, (176, 69, 177, 73));
    g.secret(167, 69, 6, 4);
    // Upper walkway with a swarm curtain
    g.rect(182, 68, 16, 1, tile::PLANK);
    g.rect(189, 63, 2, 5, tile::SWARM);

    // ------------------------------------------------------------------
    // 5. Comb Towers: twin wax shafts over a honey chasm
    // ------------------------------------------------------------------
    g.rect(212, G, 26, 5, tile::AIR);
    g.rect(212, G + 5, 26, 1, tile::SPIKES);
    g.rect(216, 64, 2, 10, tile::WAX_WALL);
    g.rect(224, 62, 2, 12, tile::WAX_WALL);
    g.rect(232, 64, 2, 10, tile::WAX_WALL);
    g.rect(218, 66, 6, 1, tile::PLANK);
    g.rect(226, 64, 6, 1, tile::PLANK);
    g.secret(226, 60, 6, 4);

    // ------------------------------------------------------------------
    // 6. Royal Comb (Guardian Arena, cols 252..=298): clear floor with
    //    side wax pillars you can coat to reach high honey shots
    // ------------------------------------------------------------------
    g.rect(254, 66, 2, 8, tile::WAX_WALL);
    g.rect(294, 66, 2, 8, tile::WAX_WALL);

    // ------------------------------------------------------------------
    // 7. Amber Pond
    // ------------------------------------------------------------------
    g.rect(330, G, 5, 3, tile::WATER);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(6, G, "CLOVER APIARY", tile::COMB_FLOOR);
    g.shrine(315, G, "AMBER POND", tile::COMB_FLOOR);
    g.shrine(58, G, "WAX SHAFT", tile::COMB_FLOOR);
    g.shrine(96, G, "SWARM CORRIDOR", tile::COMB_FLOOR);
    g.shrine(145, G, "NECTAR TERRACE", tile::COMB_FLOOR);
    g.shrine(205, G, "COMB TOWERS", tile::COMB_FLOOR);
    g.portal_at_shrine(1);

    g.brawl(
        "CLOVER BRAWL",
        346,
        G,
        &[EnemyKind::DroneBee, EnemyKind::PollenMite, EnemyKind::WaspGuard, EnemyKind::WaxGrub],
    );
    g.guardian(GuardianKind::RoyalHornet, "ROYAL HORNET", 275, G, HORNET_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = HORNET_H;
        gd.y = (G as f32 - 5.0) * TS;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Golden Combs (goals)
    // ------------------------------------------------------------------
    g.fragment(50, 68, "On the wax lookout above Clover Apiary");
    g.fragment(80, 72, "Past the wax gate beneath the Wax Shaft");
    g.fragment(117, 72, "Between the two bee swarms in the Swarm Corridor");
    g.fragment(170, 72, "Inside the sealed pocket of the Nectar Terrace");
    g.fragment(194, 67, "Past the swarm curtain on the upper Nectar walkway");
    g.fragment(229, 63, "Atop the twin Comb Towers");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "KEEPER CLOVER",
        18,
        G,
        &[
            "Welcome to Honeycomb Apiary! Take this honey flask and smoker — the hive lives by both.",
            "X shoots a Honey Glob. Splash it on smooth beeswax walls to make them sticky so you can cling and climb!",
            "Honey also fills the hive dishes and unseals their amber wax gates for good.",
            "Y puffs gentle smoke that calms buzzing bee curtains so you can walk right through.",
            "The Royal Hornet guards the east comb. Gum its wings with Honey (X) and it drops drowsy onto the floor!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "MEAD",
        26,
        G,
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
        33,
        G,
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
        195,
        67,
        "LITTLE PIP: I left my jar of Royal Jelly past the swarm on the Nectar walkway! Could you fetch it?",
        "LITTLE PIP: Climb the Nectar Terrace, puff the smoker (Y) at the bee curtain, and grab the jar!",
        "LITTLE PIP: My Royal Jelly! You smell like clover and victory. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 12, G);
    g.decor(DecorKind::GiantHive, 22, G);
    g.decor(DecorKind::CloverPatch, 37, G);
    g.decor(DecorKind::HoneyPot, 54, G);
    g.decor(DecorKind::GiantHive, 88, G);
    g.decor(DecorKind::CloverPatch, 102, G);
    g.decor(DecorKind::HoneyPot, 138, G);
    g.decor(DecorKind::GiantHive, 180, G);
    g.decor(DecorKind::CloverPatch, 209, G);
    g.decor(DecorKind::HoneyPot, 245, G);
    g.decor(DecorKind::GiantHive, 306, G);
    g.decor(DecorKind::CloverPatch, 323, G);
    g.decor(DecorKind::HoneyPot, 338, G);
    g.decor(DecorKind::GiantHive, 355, G);

    // 2 ring trials
    g.trial(
        "CLOVER SPRINT",
        3,
        G,
        &[(8, 71), (13, 70), (18, 71), (23, 69), (28, 70), (33, 71)],
        20,
    );
    g.trial(
        "COMB GLIDE",
        239,
        G,
        &[(241, 72), (243, 70), (245, 69), (247, 70), (249, 72), (251, 73)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 51, 68, 0);
    g.pickup(PickupKind::Relic, 79, 63, 0);
    g.pickup(PickupKind::Relic, 169, 72, 0);
    g.pickup(PickupKind::Relic, 228, 63, 0);
    g.pickup(PickupKind::Relic, 352, 73, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(82, 64, ChestLoot::Orbs(20), false);
    g.chest(101, G, ChestLoot::Orbs(20), false);
    g.chest(157, 66, ChestLoot::Orbs(25), false);
    g.chest(201, G, ChestLoot::Orbs(25), false);
    g.chest(243, G, ChestLoot::HeartContainer, false);
    g.chest(311, G, ChestLoot::Orbs(25), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(172, 74, ChestLoot::Orbs(30), true);

    g.orbs(48, 68, 4, 1, 0);
    g.orbs(66, 61, 5, 1, 0);
    g.orbs(75, 63, 6, 1, 0);
    g.orbs(113, 72, 6, 1, 0);
    g.orbs(156, 65, 8, 1, 0);
    g.orbs(184, 67, 5, 1, 0);
    g.orbs(219, 65, 4, 1, 0);
    g.orbs(227, 63, 4, 1, 0);
    g.orb_arc(260, 72, 8, 2.0);
    g.orb_arc(280, 72, 8, 2.0);
    g.orbs(318, 73, 10, 1, 0);

    for (c, r) in [(24, 72), (68, 60), (118, 71), (171, 64), (221, 64), (326, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(53, 72), (91, 72), (135, 72), (148, 72), (203, 72), (318, 72)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(45, 72), (136, 72), (309, 72)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(38, G, 1);
    g.fishing_spot(328, G, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies
    // ------------------------------------------------------------------
    for (c, r) in [(62, 65), (106, 62), (160, 60), (220, 60), (308, 65)] {
        g.enemy(EnemyKind::DroneBee, c, r, -1.0);
    }
    for (c, r) in [(78, 64), (116, G), (162, 66), (242, G), (321, G)] {
        g.enemy(EnemyKind::WaxGrub, c, r, -1.0);
    }
    for (c, r) in [(89, G), (137, G), (199, G), (310, G)] {
        g.enemy(EnemyKind::PollenMite, c, r, -1.0);
    }
    for (c, r) in [(94, 65), (178, 62), (236, 62), (340, 64)] {
        g.enemy(EnemyKind::WaspGuard, c, r, -1.0);
    }

    g.finish(0)
}
