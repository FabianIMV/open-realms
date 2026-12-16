// ============================================================================
// R-29 BOUNCE FAIR (384 x 90): a funfair of inflatables at dusk. Bunting
// Lane (the village, with a duck pond and a hatch to the works below), the
// Bounce Castle Keep, the Great Slide with its balloon lift, the Balloon
// Arches high above the Ball Pit Lagoon, the Air Pump Works under the fair
// (with the hidden prize booth), the Midway and the Big Top, where Grand
// Puff bounces. Then the exit.
//  - X pumps air into the inflatable in front of you (or under your feet),
//    Y lets it out: flat (a skin) → puffy (a soft block) → taut (bouncy).
//  - Balloon platforms rise when taut and sink when flat.
// ============================================================================

use super::Gen;
use crate::sim::fair::{BOARD_H, G, PRIZE, PUFF_HOME_C, PUFF_HP, PUFF_SIZE, WORKS};
use crate::types::*;

const COLS: usize = 384;
const ROWS: usize = 90;
/// Tops of the castle deck, the slide tower and the arches
const DECK: i32 = 56;
const TOWER: i32 = 44;
const ARCH: i32 = 34;
const ARCH_HI: i32 = 25;

/// A slab (deck, ledge, roof) with a boardwalk top
fn slab(g: &mut Gen, c: i32, top: i32, w: i32, h: i32) {
    g.rect(c, top, w, h, tile::FAIR_WALL);
    g.rect(c, top, w, 1, tile::FAIR_FLOOR);
}

fn balloon(g: &mut Gen, c: i32, low_y: f32, high_y: f32, stage: u8) {
    let y = if stage == 2 { high_y } else { low_y };
    g.w.balloons.push(Balloon {
        x: c as f32 * TS,
        y,
        low_y,
        high_y,
        start_y: y,
        stage,
        start_stage: stage,
        wobble: 0,
    });
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Fair, COLS, ROWS, 2_929_292);
    g.w.hint = "Bunting Lane • X pumps air into inflatables • Y lets it out".to_string();

    let w = COLS as i32 - 2;
    g.rect(1, G, w, 1, tile::FAIR_FLOOR);
    g.rect(1, G + 1, w, ROWS as i32 - G - 2, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Bunting Lane (the village): the duck pond (a grotto under it), a
    //    puffy wall across the lane (let its air out), the hatch down to the
    //    works (a tube lid) and a bounce dome under a ledge
    // ------------------------------------------------------------------
    g.rect(36, G, 7, 2, tile::WATER);
    g.rect(37, G + 2, 5, 2, tile::AIR);
    g.secret(37, G + 2, 5, 2);
    g.rect(47, 70, 2, 4, tile::PUFF_SOFT);
    g.rect(51, G + 1, 2, 6, tile::AIR);
    g.rect(51, G, 2, 1, tile::TUBE_SOFT);
    g.rect(51, G + 1, 1, WORKS - G - 1, tile::VINE);
    g.rect(55, G - 1, 2, 1, tile::DOME_FLAT);
    slab(&mut g, 57, 64, 4, 2);

    // ------------------------------------------------------------------
    // 2. The Bounce Castle Keep: a hall with a dome and puffy steps up to
    //    the deck (through a hole in it), towers and a dome on the deck
    // ------------------------------------------------------------------
    slab(&mut g, 70, DECK, 45, 2);
    g.rect(70, DECK + 2, 2, 13, tile::FAIR_WALL);
    g.rect(113, DECK + 2, 2, 13, tile::FAIR_WALL);
    g.rect(94, DECK, 3, 2, tile::AIR);
    slab(&mut g, 70, 48, 4, 8);
    slab(&mut g, 111, 48, 4, 8);
    g.rect(78, G - 1, 3, 1, tile::DOME_FLAT);
    g.rect(83, 65, 7, 1, tile::FAIR_FLOOR);
    g.rect(91, 63, 2, 2, tile::PUFF_FLAT);
    g.rect(94, 61, 2, 2, tile::PUFF_FLAT);
    g.rect(106, DECK - 1, 2, 1, tile::DOME_FLAT);

    // ------------------------------------------------------------------
    // 3. The Great Slide: a balloon lift up the side of the slide tower
    //    (a doorway through it at the bottom) and the slide down to the
    //    lagoon, with a hall under it
    // ------------------------------------------------------------------
    slab(&mut g, 135, TOWER, 4, G - TOWER);
    g.rect(135, 71, 4, 3, tile::AIR);
    for k in 0..=24 {
        let top = TOWER + 1 + k;
        g.rect(139 + k, top, 1, 70 - top, tile::FAIR_WALL);
        g.set(139 + k, top, tile::FAIR_FLOOR);
    }
    balloon(&mut g, 132, G as f32 * TS - BOARD_H, TOWER as f32 * TS, 0);

    // ------------------------------------------------------------------
    // 4. The Balloon Arches, high over the slide and the lagoon: a balloon
    //    from the top of the tower, arches, a tube bridge and a dome up to
    //    the highest arch
    // ------------------------------------------------------------------
    balloon(&mut g, 139, TOWER as f32 * TS, (ARCH + 2) as f32 * TS, 1);
    g.rect(142, ARCH + 2, 9, 1, tile::FAIR_FLOOR);
    g.rect(154, ARCH, 7, 1, tile::FAIR_FLOOR);
    g.rect(164, ARCH, 8, 1, tile::FAIR_FLOOR);
    g.rect(172, ARCH, 11, 1, tile::TUBE_FLAT);
    g.rect(183, ARCH, 8, 1, tile::FAIR_FLOOR);
    g.rect(186, ARCH - 1, 2, 1, tile::DOME_FLAT);
    g.rect(189, ARCH_HI, 8, 1, tile::FAIR_FLOOR);

    // ------------------------------------------------------------------
    // 5. The Ball Pit Lagoon (and a hidden den under it)
    // ------------------------------------------------------------------
    g.rect(174, G, 34, 10, tile::BALL_PIT);
    g.rect(196, G + 11, 7, 3, tile::AIR);
    g.rect(198, G + 10, 2, 1, tile::BALL_PIT);
    g.secret(196, G + 11, 7, 3);

    // ------------------------------------------------------------------
    // 6. The Air Pump Works under the fair: a hall from the hatch in
    //    Bunting Lane to the vine up under the slide. Two pits a tube can
    //    fill, two tubes across the hall, and behind a cracked wall the
    //    hidden prize booth
    // ------------------------------------------------------------------
    g.rect(51, WORKS - 4, 96, 4, tile::AIR);
    g.rect(51, WORKS, 96, 1, tile::FAIR_FLOOR);
    for c0 in [70, 112] {
        g.rect(c0, WORKS, 9, 2, tile::AIR);
        g.rect(c0, WORKS + 2, 9, 1, tile::SPIKES);
        g.rect(c0, WORKS, 9, 1, tile::TUBE_FLAT);
    }
    g.rect(96, WORKS - 4, 2, 4, tile::TUBE_SOFT);
    g.rect(128, WORKS - 4, 2, 4, tile::TUBE_SOFT);
    g.rect(143, G + 1, 2, 6, tile::AIR);
    g.rect(143, G, 2, 1, tile::TUBE_SOFT);
    g.rect(143, G + 1, 1, WORKS - G - 1, tile::VINE);
    let (bc, br, bw, bh) = PRIZE;
    g.rect(bc - 1, br, 1, bh, tile::CRACKED);
    g.rect(bc, br, bw, bh, tile::AIR);
    g.rect(bc, br + bh, bw, 1, tile::FAIR_FLOOR);
    g.secret(bc, br, bw, bh);

    // ------------------------------------------------------------------
    // 7. The Midway: a duck pond, a tall pillar with a dome on each side,
    //    puffy steps up to the roof of a striped tent (a hall under it)
    // ------------------------------------------------------------------
    g.rect(228, G, 6, 2, tile::WATER);
    g.rect(242, 65, 2, 9, tile::FAIR_WALL);
    g.set(242, 65, tile::FAIR_FLOOR);
    g.set(243, 65, tile::FAIR_FLOOR);
    g.rect(238, G - 1, 2, 1, tile::DOME_FLAT);
    g.rect(246, G - 1, 2, 1, tile::DOME_FLAT);
    g.rect(250, 72, 2, 2, tile::PUFF_FLAT);
    g.rect(253, 70, 2, 2, tile::PUFF_FLAT);
    g.rect(255, 68, 2, 2, tile::PUFF_FLAT);
    slab(&mut g, 258, 62, 11, 8);

    // ------------------------------------------------------------------
    // 8. The Big Top: a striped roof on two walls, doorways at the floor
    // ------------------------------------------------------------------
    g.rect(299, 50, 63, 2, tile::FAIR_WALL);
    g.rect(300, 52, 1, 18, tile::FAIR_WALL);
    g.rect(360, 52, 1, 18, tile::FAIR_WALL);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(7, G, "BUNTING LANE", tile::FAIR_FLOOR);
    g.shrine(365, G, "FAIR EXIT", tile::FAIR_FLOOR);
    g.shrine(64, G, "KEEP GATE", tile::FAIR_FLOOR);
    g.shrine(126, G, "GREAT SLIDE", tile::FAIR_FLOOR);
    g.shrine(168, G, "BALL PIT", tile::FAIR_FLOOR);
    g.shrine(218, G, "MIDWAY", tile::FAIR_FLOOR);
    g.shrine(292, G, "BIG TOP", tile::FAIR_FLOOR);
    g.portal_at_shrine(1);
    // Combat Challenge: firm ground in 367..=381 with open air above
    g.brawl(
        "BOUNCE BRAWL",
        374,
        G,
        &[EnemyKind::BalloonHound, EnemyKind::JackCrate, EnemyKind::BouncyBall],
    );
    g.guardian(GuardianKind::GrandPuff, "GRAND PUFF, THE BOUNCE DRAGON", PUFF_HOME_C, G, PUFF_SIZE, PUFF_HP);

    // ------------------------------------------------------------------
    // 6 Prize Tickets (goals)
    // ------------------------------------------------------------------
    g.fragment(104, DECK - 1, "On the deck of the Bounce Castle");
    g.fragment(137, TOWER - 1, "On top of the Great Slide, up the balloon lift");
    g.fragment(193, ARCH_HI - 1, "On the highest of the Balloon Arches");
    g.fragment(190, G + 9, "At the bottom of the Ball Pit Lagoon");
    g.fragment(136, WORKS - 1, "Deep in the Air Pump Works, past the tubes");
    g.fragment(264, 61, "On the roof of the striped tent in the Midway");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shops and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "OLD BELLOWS",
        19,
        G,
        &[
            "Welcome to the Bounce Fair! Everything here runs on air, and you've got the pump.",
            "Press X to pump air into whatever you face, or stand on. Y lets the air out through the valve.",
            "Flat ones are just skins: you walk right through. Puffy ones are soft blocks. Taut ones bounce you sky-high!",
            "Pump a taut one again and it wobbles, then sighs back to puffy. No harm done.",
            "Balloon platforms rise when they're taut and sink when they're flat. A gentle ride up!",
            "Grand Puff bounces around the Big Top. Stomping it only bounces you. When it sits down, pump the valve on its tail!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "TOKEN TILLY",
        25,
        G,
        &["Step right up! Prizes for orbs, no tickets needed. ▲ to buy."],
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
        "LITTLE TOSS",
        31,
        G,
        &[
            "That puffy wall blocks the lane. Let its air out with Y!",
            "The domes on the floor? Pump them twice and BOING, you fly!",
            "There's a hatch in the lane with a tube for a lid. Let the air out and climb down to the Air Pump Works!",
            "They say there's a secret prize booth down there, behind a cracked wall...",
            "In the Ball Pit you sink slowly. Swim back up with A!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "PRIZE KEEPER",
        154,
        PRIZE.1 + PRIZE.3,
        &["Shh! You found the secret prize booth. The best prizes are kept down here. ▲ to buy."],
        &[(ShopKind::WideDrill, 60), (ShopKind::VeinSense, 50), (ShopKind::HeartContainer, 45)],
    );
    g.quest(
        2,
        "THE RING-TOSS HOOP",
        88,
        64,
        "LITTLE TOSS: I threw my lucky ring-toss hoop way too hard... It landed inside the Bounce Castle, up on a ledge! Can you get it?",
        "LITTLE TOSS: It's in the Bounce Castle hall. Pump the dome on the floor twice and bounce up to the ledge!",
        "LITTLE TOSS: My hoop! Now I can win the giant teddy. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 13, G);
    g.decor(DecorKind::BuntingPole, 10, G);
    g.decor(DecorKind::CandyTent, 22, G);
    g.decor(DecorKind::BalloonBunch, 28, G);
    g.decor(DecorKind::BuntingPole, 34, G);
    g.decor(DecorKind::PrizeStand, 45, G);
    g.decor(DecorKind::BuntingPole, 58, G);
    g.decor(DecorKind::BalloonBunch, 67, G);
    g.decor(DecorKind::BuntingPole, 76, G);
    g.decor(DecorKind::BalloonBunch, 100, DECK);
    g.decor(DecorKind::BuntingPole, 110, G);
    g.decor(DecorKind::CandyTent, 118, G);
    g.decor(DecorKind::BuntingPole, 130, G);
    g.decor(DecorKind::BalloonBunch, 150, ARCH + 2);
    g.decor(DecorKind::BalloonBunch, 196, ARCH_HI);
    g.decor(DecorKind::FerrisWheel, 212, G);
    g.decor(DecorKind::BuntingPole, 224, G);
    g.decor(DecorKind::PrizeStand, 234, G);
    g.decor(DecorKind::BuntingPole, 252, G);
    g.decor(DecorKind::CandyTent, 274, G);
    g.decor(DecorKind::BuntingPole, 282, G);
    g.decor(DecorKind::BalloonBunch, 288, G);
    g.decor(DecorKind::BuntingPole, 303, G);
    g.decor(DecorKind::BuntingPole, 357, G);
    g.decor(DecorKind::BalloonBunch, 370, G);
    g.decor(DecorKind::PrizeStand, 380, G);

    // 2 ring trials
    g.trial(
        "ARCH HOP",
        146,
        ARCH + 2,
        &[(149, 34), (152, 33), (156, 32), (160, 32), (164, 32), (168, 32)],
        15,
    );
    g.trial(
        "MIDWAY DASH",
        278,
        G,
        &[(281, 72), (284, 71), (287, 72), (290, 71), (294, 72)],
        12,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 112, 47, 0);
    g.pickup(PickupKind::Relic, 58, 63, 0);
    g.pickup(PickupKind::Relic, 204, G + 9, 0);
    g.pickup(PickupKind::Relic, 195, ARCH_HI - 1, 0);
    g.pickup(PickupKind::Relic, 105, WORKS - 1, 0);
    g.pickup(PickupKind::Relic, 242, 64, 0);

    g.chest(59, 64, ChestLoot::Orbs(25), false);
    g.chest(39, G + 4, ChestLoot::Orbs(30), true);
    g.chest(99, DECK, ChestLoot::Orbs(25), false);
    g.chest(90, G, ChestLoot::Orbs(20), false);
    g.chest(122, G, ChestLoot::Orbs(20), false);
    g.chest(140, WORKS, ChestLoot::Orbs(30), false);
    g.chest(151, PRIZE.1 + PRIZE.3, ChestLoot::Orbs(40), true);
    g.chest(191, ARCH_HI, ChestLoot::Orbs(30), false);
    g.chest(200, G + 14, ChestLoot::Orbs(35), true);
    g.chest(212, G, ChestLoot::Orbs(25), false);
    g.chest(266, 62, ChestLoot::HeartContainer, false);
    g.chest(284, G, ChestLoot::Orbs(30), false);

    g.orb_arc(8, 70, 6, 2.0);
    g.orbs(43, 71, 3, 1, 0);
    g.orbs(56, 68, 4, 0, -1);
    g.orbs(79, 70, 6, 0, -1);
    g.orbs(84, 64, 5, 1, 0);
    g.orbs(97, 52, 4, 0, 1);
    g.orbs(76, 55, 8, 1, 0);
    g.orbs(102, 72, 8, 1, 0);
    g.orbs(116, 72, 6, 1, 0);
    g.orbs(133, 60, 8, 0, -2);
    g.orbs(139, TOWER, 12, 2, 2);
    g.orbs(155, 33, 5, 1, 0);
    g.orbs(173, 32, 9, 1, 0);
    g.orb_arc(186, 30, 6, 2.0);
    g.orbs(178, 77, 8, 2, 0);
    g.orbs(56, 83, 10, 1, 0);
    g.orbs(80, 83, 12, 1, 0);
    g.orbs(100, 83, 10, 1, 0);
    g.orbs(130, 83, 8, 1, 0);
    g.orbs(146, 72, 10, 1, 0);
    g.orbs(210, 73, 5, 1, 0);
    g.orbs(236, 70, 4, 0, -1);
    g.orbs(250, 70, 6, 1, -1);
    g.orbs(260, 60, 7, 1, 0);
    g.orbs(260, 72, 8, 1, 0);
    g.orbs(304, 72, 8, 1, 0);
    g.orbs(340, 72, 8, 1, 0);
    g.orb_arc(361, 72, 8, 2.0);

    for (c, r) in [(24, 70), (88, 60), (161, 31), (184, 82), (232, 72), (296, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(16, 72), (108, 72), (137, 72), (180, 72), (246, 60), (296, 70)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(33, 73), (124, 73), (286, 73)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(34, G, 1);
    g.fishing_spot(226, G, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for (c, r) in [(86, G), (103, DECK), (118, G), (214, G), (276, G)] {
        g.enemy(EnemyKind::BalloonHound, c, r, -1.0);
    }
    for (c, r) in [(130, G), (236, G), (272, G), (288, G), (100, WORKS)] {
        g.enemy(EnemyKind::JackCrate, c, r, -1.0);
    }
    for (c, r) in [(69, 70), (241, G), (244, G), (257, 69)] {
        g.enemy(EnemyKind::StreamerSnake, c, r, 1.0);
    }
    for (c, r) in [(108, G), (152, G), (280, G), (88, WORKS)] {
        g.enemy(EnemyKind::BouncyBall, c, r, 1.0);
    }

    g.finish(0)
}
