// ============================================================================
// R-25 PASTEL REVERIE (380 x 90): a daydream under a pink and lilac sky.
// Lilac Village with its kiddie pool, the Stairway Field (steps up to
// nowhere and a hedge that's only there while you're awake), the Empty
// Playground and its slide tower, the Sunny Pools with the wishing well and
// the Nap Room under it, the Blinking Bridge over a ditch of spikes, the
// Hallway of Doors, the Dreaming Set's meadow and, past it, Daisy Hill.
//  - X blinks: DREAM tiles are solid only with your eyes closed, WAKE tiles
//    only with your eyes open.
//  - Y plants your memory door, takes you back to it, or folds it up.
// ============================================================================

use super::Gen;
use crate::sim::odd::{HOLE_END, HOLE_L, HOLE_R, HOLE_TOP, REVERIE_DOORS};
use crate::sim::reverie::{ARENA_FLOOR, ARENA_L, ARENA_R, SET_H, SET_W, SET_Y, WALK_L, WALK_R, WALK_ROW};
use crate::types::*;

const COLS: usize = 380;
const ROWS: usize = 90;
/// Ground of the whole realm
const G: i32 = 74;

/// Dream steps (2 wide) going up
fn steps(g: &mut Gen, cells: &[(i32, i32)]) {
    for &(c, r) in cells {
        g.rect(c, r, 2, 1, tile::DREAM_FAINT);
    }
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Reverie, COLS, ROWS, 2_525_252);
    g.w.hint = "Lilac Village • X blinks (hold it: dream deeper) • Y memory door • ▲ opens lone doors".to_string();

    let w = COLS as i32 - 2;
    // Ground: grass, earth and stone
    g.rect(1, G, w, 1, tile::GRASS);
    g.rect(1, G + 1, w, 4, tile::DIRT);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Lilac Village: a checkered ledge and the kiddie pool
    // ------------------------------------------------------------------
    g.rect(38, 69, 5, 1, tile::CHECKER);
    g.rect(43, G, 6, 3, tile::WATER);

    // ------------------------------------------------------------------
    // 2. Stairway Field: dream steps up to a ledge with a lone door, and a
    //    hedge that is only there while you're awake
    // ------------------------------------------------------------------
    steps(&mut g, &[(62, 72), (64, 70), (66, 68), (68, 66), (70, 64), (72, 62)]);
    g.rect(74, 60, 6, 1, tile::CHECKER);
    g.secret(74, 57, 6, 3);
    g.rect(100, 58, 2, 16, tile::WAKE_SOLID);

    // ------------------------------------------------------------------
    // 3. Empty Playground: a checkered floor, the slide tower (dream steps
    //    up its side) and a room in its foot behind a waking wall
    // ------------------------------------------------------------------
    g.rect(109, G, 61, 1, tile::CHECKER);
    steps(&mut g, &[(120, 72), (122, 70), (124, 68), (126, 66), (128, 64), (130, 62), (132, 60)]);
    g.rect(134, 58, 6, 16, tile::CHECKER);
    g.rect(135, 70, 4, 4, tile::AIR);
    g.rect(134, 70, 1, 4, tile::WAKE_SOLID);
    g.secret(135, 70, 4, 4);

    // ------------------------------------------------------------------
    // 4. Sunny Pools and the wishing well, down to the Nap Room (dream steps
    //    climb back up)
    // ------------------------------------------------------------------
    g.rect(180, G, 8, 3, tile::WATER);
    g.rect(192, G, 8, 3, tile::WATER);
    g.rect(207, G, 10, 6, tile::AIR);
    g.rect(204, 80, 24, 6, tile::AIR);
    g.rect(204, 86, 24, 1, tile::CHECKER);
    steps(&mut g, &[(205, 84), (207, 82), (209, 80), (211, 78), (213, 76), (215, 74)]);
    g.secret(204, 80, 24, 6);

    // ------------------------------------------------------------------
    // 5. Blinking Bridge: a ditch of spikes, crossed on waking and dream
    //    slabs (blink in mid-air from one to the next)
    // ------------------------------------------------------------------
    g.rect(244, G, 28, 4, tile::AIR);
    g.rect(244, G + 4, 28, 1, tile::SPIKES);
    g.rect(244, G, 6, 1, tile::WAKE_SOLID);
    g.rect(251, G, 6, 1, tile::DREAM_FAINT);
    g.rect(258, G, 6, 1, tile::WAKE_SOLID);
    g.rect(265, G, 6, 1, tile::DREAM_FAINT);

    // ------------------------------------------------------------------
    // 6. Hallway of Doors: dream steps up to a waking balcony
    // ------------------------------------------------------------------
    g.rect(272, G, 31, 1, tile::CHECKER);
    steps(&mut g, &[(276, 72), (278, 70), (280, 68), (282, 66)]);
    g.rect(284, 64, 5, 1, tile::WAKE_SOLID);

    // ------------------------------------------------------------------
    // 7. The Dreaming Set's meadow: a checkered floor and a walkway of
    //    dreams over the Set, with dream steps up both sides
    // ------------------------------------------------------------------
    g.rect(ARENA_L, ARENA_FLOOR, ARENA_R - ARENA_L + 1, 1, tile::CHECKER);
    steps(&mut g, &[(306, 72), (308, 70), (310, 68), (312, 66)]);
    g.rect(WALK_L, WALK_ROW, WALK_R - WALK_L + 1, 1, tile::DREAM_FAINT);
    steps(&mut g, &[(335, 66), (337, 68), (339, 70), (341, 72)]);

    // ------------------------------------------------------------------
    // 8. Daisy Hill: dream steps up to a high checkered platform, and a pond
    // ------------------------------------------------------------------
    steps(&mut g, &[(355, 72), (357, 70), (359, 68), (361, 66), (363, 64)]);
    g.rect(365, 62, 5, 1, tile::CHECKER);
    g.secret(365, 59, 5, 3);
    g.rect(374, G, 4, 3, tile::WATER);

    g.compute_surface();

    // ------------------------------------------------------------------
    // 9. 3.54: what floats over the realm (after `compute_surface`: down on
    //    the ground nothing changes). A street hanging upside down over a
    //    road of clouds, a pool with nothing under it, a windowless block
    //    around the hole that keeps going and a meadow with two moons
    // ------------------------------------------------------------------
    g.rect(82, 33, 45, 2, tile::DIRT);
    g.rect(82, 35, 45, 1, tile::GRASS);
    g.rect(82, 41, 45, 1, tile::CLOUD);
    g.rect(172, 47, 25, 1, tile::CHECKER);
    g.rect(172, 40, 1, 7, tile::CHECKER);
    g.rect(196, 40, 6, 1, tile::CHECKER);
    g.rect(196, 41, 1, 6, tile::CHECKER);
    g.rect(173, 41, 23, 6, tile::WATER);
    g.rect(HOLE_L - 10, HOLE_TOP, 26, HOLE_END - HOLE_TOP, tile::CHECKER);
    g.rect(HOLE_L, HOLE_TOP, HOLE_R - HOLE_L + 1, HOLE_END - HOLE_TOP, tile::AIR);
    g.rect(296, 22, 38, 1, tile::GRASS);
    g.rect(299, 23, 32, 1, tile::DIRT);
    g.rect(305, 24, 20, 1, tile::DIRT);

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(7, G, "LILAC VILLAGE", tile::GRASS);
    g.shrine(352, G, "DAISY HILL", tile::GRASS);
    g.shrine(56, G, "STAIRWAY FIELD", tile::GRASS);
    g.shrine(112, G, "EMPTY PLAYGROUND", tile::CHECKER);
    g.shrine(174, G, "SUNNY POOLS", tile::GRASS);
    g.shrine(238, G, "BLINKING BRIDGE", tile::GRASS);
    g.shrine(299, G, "LAST CHANNEL", tile::CHECKER);
    g.portal_at_shrine(1);
    // Combat Challenge: firm ground in 359..=373 with open air above
    g.brawl(
        "DAISY HILL BRAWL",
        366,
        G,
        &[EnemyKind::PoolDucky, EnemyKind::FloatieTelly, EnemyKind::Doorling, EnemyKind::DaydreamMoth],
    );
    let set_c = (WALK_L + WALK_R + 1) / 2;
    g.guardian(GuardianKind::DreamingSet, "THE DREAMING SET", set_c, ARENA_FLOOR, SET_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = SET_H;
        gd.y = SET_Y;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Dream Marbles (goals)
    // ------------------------------------------------------------------
    g.fragment(77, 59, "At the top of the stairway to nowhere in the Stairway Field");
    g.fragment(137, 57, "On top of the slide tower in the Empty Playground");
    g.fragment(209, 85, "Asleep in the Nap Room under the wishing well");
    g.fragment(261, 71, "Over the Blinking Bridge");
    g.fragment(286, 63, "On the balcony of the Hallway of Doors");
    g.fragment(367, 61, "On the high platform of Daisy Hill");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "DAYKEEPER LULU",
        18,
        G,
        &[
            "Oh! A visitor in the Reverie. Nobody here is ever quite awake... or quite asleep.",
            "Here, take this sleep mask. X blinks: with your eyes closed the dream steps and the moths are real.",
            "Open your eyes and the waking things come back: hedges, balconies, the floating tellies and the duckies.",
            "Y plants a memory door where you stand. Press Y anywhere else and you step right back through it.",
            "The Dreaming Set hums in the far meadow. It only notices the waking world... so climb the dream over it, then open your eyes.",
            "One more thing. Keep X held and you dream of dreaming. If you see a door standing all alone, press ▲. It won't lead where it should.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "BALLOON SELLER MIMO",
        26,
        G,
        &["Balloons, cotton candy and maps of places you dreamed! ▲ to buy."],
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
        "LITTLE POM",
        32,
        G,
        &[
            "Close your eyes on the stairs in the field! They only hold you while you're dreaming.",
            "The hedge past the field is only there when you're awake. Blink and walk right through!",
            "Plant your door before you jump down the wishing well. Then Y takes you back up!",
            "On the Blinking Bridge you have to blink in the middle of a jump. Don't look down!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE BUNNY NIGHTLIGHT",
        224,
        85,
        "LITTLE POM: I left my bunny nightlight in the Nap Room, down the wishing well... Can you bring it back?",
        "LITTLE POM: The wishing well is past the Sunny Pools. Plant your memory door before you jump in!",
        "LITTLE POM: My bunny nightlight! Now the naps won't be scary. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 12, G);
    g.decor(DecorKind::GiantFlower, 15, G);
    g.decor(DecorKind::HouseB, 29, G);
    g.decor(DecorKind::GiantFlower, 35, G);
    g.decor(DecorKind::LoneDoor, 50, G);
    g.decor(DecorKind::LoneDoor, 79, 60);
    g.decor(DecorKind::GiantFlower, 88, G);
    g.decor(DecorKind::SwingSet, 150, G);
    g.decor(DecorKind::GiantFlower, 162, G);
    g.decor(DecorKind::GiantFlower, 208, G);
    g.decor(DecorKind::LoneDoor, 226, G);
    g.decor(DecorKind::LoneDoor, 274, G);
    g.decor(DecorKind::LoneDoor, 290, G);
    g.decor(DecorKind::GiantFlower, 347, G);
    g.decor(DecorKind::SwingSet, 360, G);

    // 3.54: the doors of the new places (▲ opens every lone door)
    for d in REVERIE_DOORS.iter().filter(|d| d.r < 47) {
        g.decor(DecorKind::LoneDoor, d.c, d.r);
    }
    g.decor(DecorKind::SwingSet, 312, 22);
    g.decor(DecorKind::GiantFlower, 322, 22);
    g.decor(DecorKind::GiantFlower, 328, 22);

    // 2 ring trials
    g.trial(
        "LILAC SPRINT",
        3,
        G,
        &[(8, 70), (13, 69), (18, 70), (23, 68), (28, 69), (33, 70)],
        20,
    );
    g.trial(
        "HALLWAY HOP",
        295,
        G,
        &[(291, 70), (287, 69), (283, 70), (279, 69), (275, 70), (273, 68)],
        16,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 75, 59, 0);
    g.pickup(PickupKind::Relic, 136, 72, 0);
    g.pickup(PickupKind::Relic, 226, 85, 0);
    g.pickup(PickupKind::Relic, 288, 63, 0);
    g.pickup(PickupKind::Relic, 369, 61, 0);

    g.chest(41, 69, ChestLoot::Orbs(15), false);
    g.chest(76, 60, ChestLoot::Orbs(20), false);
    g.chest(137, G, ChestLoot::Orbs(25), false);
    g.chest(206, 86, ChestLoot::HeartContainer, false);
    g.chest(231, G, ChestLoot::Orbs(20), false);
    g.chest(293, G, ChestLoot::Orbs(20), false);
    g.chest(345, G, ChestLoot::Orbs(25), false);
    g.chest(11, G, ChestLoot::Orbs(30), true);
    g.chest(160, G, ChestLoot::Orbs(30), true);

    g.orb_arc(38, 66, 4, 2.0);
    g.orbs(62, 71, 1, 0, 0);
    g.orbs(64, 69, 1, 0, 0);
    g.orbs(66, 67, 1, 0, 0);
    g.orbs(68, 65, 1, 0, 0);
    g.orbs(70, 63, 1, 0, 0);
    g.orbs(72, 61, 1, 0, 0);
    g.orbs(90, 71, 6, 1, 0);
    g.orbs(103, 71, 4, 1, 0);
    g.orbs(122, 69, 1, 0, 0);
    g.orbs(126, 65, 1, 0, 0);
    g.orbs(130, 61, 1, 0, 0);
    g.orbs(142, 71, 6, 1, 0);
    g.orb_arc(180, 71, 8, 2.0);
    g.orb_arc(192, 71, 8, 2.0);
    g.orbs(209, 79, 1, 0, 0);
    g.orbs(213, 75, 1, 0, 0);
    g.orbs(212, 84, 4, 1, 0);
    g.orbs(219, 84, 4, 1, 0);
    g.orb_arc(244, 71, 6, 2.0);
    g.orb_arc(251, 71, 6, 2.0);
    g.orb_arc(265, 71, 6, 2.0);
    g.orbs(277, 71, 1, 0, 0);
    g.orbs(281, 67, 1, 0, 0);
    g.orbs(306, 70, 5, 1, 0);
    g.orbs(316, 62, 16, 1, 0);
    g.orbs(357, 69, 1, 0, 0);
    g.orbs(363, 63, 1, 0, 0);

    for (c, r) in [(24, 72), (78, 58), (137, 56), (220, 84), (286, 62), (366, 60)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(14, 72), (60, 72), (118, 72), (178, 72), (241, 72), (304, 72)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(30, 72), (96, 72), (346, 72)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(41, G, 1);
    g.fishing_spot(178, G, 1);
    g.fishing_spot(378, G, -1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten; the first golden one is a ducky)
    // ------------------------------------------------------------------
    for (c, r) in [(84, G), (118, G), (152, G), (190, G), (232, G), (280, G)] {
        g.enemy(EnemyKind::PoolDucky, c, r, -1.0);
    }
    for (c, r) in [(92, 66), (146, 62), (186, 66), (228, 64), (292, 60)] {
        g.enemy(EnemyKind::FloatieTelly, c, r, -1.0);
    }
    for (c, r) in [(66, 62), (124, 60), (250, 66), (370, 58)] {
        g.enemy(EnemyKind::DaydreamMoth, c, r, -1.0);
    }
    for (c, r) in [(106, G), (202, G), (210, 86), (222, 86), (276, G)] {
        g.enemy(EnemyKind::Doorling, c, r, -1.0);
    }

    g.finish(0)
}
