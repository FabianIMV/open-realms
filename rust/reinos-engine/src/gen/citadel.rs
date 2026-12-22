// ============================================================================
// R-37 PRISM CITADEL (360 x 90): a twilight cathedral between two towers.
//
//      west tower            Trifoil Span            belfry   cathedral
//   (Chromatic Stair)  ~ glass bridge in the sky ~  (Prism   (Rose Nave on
//          |              ROSE COURTYARD (start)     Belfry)   the Glass
//   west close (brawl)       at its foot                       Cloister)   terraces
//
// The pilgrimage goes round: up the Chromatic Stair, over the courtyard on the
// Trifoil Span, down the Prism Belfry, through the Glass Cloister and up into
// the Rose Nave, where the Prism Gargoyle waits. East of it the terraces of the
// Twilight Cloister go down to the pond.
//  - X shifts the Chromatic Lens: Ruby (1) -> Emerald (2) -> Sapphire (3).
//    Only stained glass of the active lens color is solid; the other two turn
//    into glowing outlines you walk right through. Glass floors are trapdoors,
//    glass curtains are doors and steps of two colors need a shift in mid-jump.
//  - Y fires a Prism Ray of the current lens color: it flies through faint
//    glass and stops at solid glass. It lights PRISM_LOCK -> PRISM_LIT (opens
//    the linked CRYSTAL_GATE for good) and shatters the Prism Gargoyle's shield
//    when your lens matches its heart.
// ============================================================================

use super::Gen;
use crate::sim::citadel::{G, GARG_C, GARG_H, GARG_W, LINK_PRISM, NAVE};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;
const STONE: u8 = tile::CITADEL_STONE;
const RUBY: u8 = tile::RUBY_ON;
const EMERALD: u8 = tile::EMERALD_OFF;
const SAPPHIRE: u8 = tile::SAPPHIRE_OFF;

/// A prism pedestal at (c, r) that opens the crystal gate in c0..=c1 x r0..=r1
fn pedestal(g: &mut Gen, c: i32, r: i32, gate: (i32, i32, i32, i32)) {
    g.set(c, r, tile::PRISM_LOCK);
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::CRYSTAL_GATE);
    g.w.links.push(Link { c, r, c0, r0, c1, r1, kind: LINK_PRISM });
}

/// The west tower: four storeys around the lens, from the courtyard to the roof
fn chromatic_stair(g: &mut Gen) {
    g.rect(50, 24, 29, G - 24, STONE);
    // Storey 1: three steps, one shift between each two. A fall costs nothing
    g.rect(53, 64, 23, 10, tile::AIR);
    g.rect(76, 70, 3, 4, tile::AIR);
    g.rect(50, 70, 3, 4, tile::AIR);
    g.rect(64, 71, 4, 1, RUBY);
    g.rect(59, 68, 4, 1, EMERALD);
    g.rect(54, 65, 4, 1, SAPPHIRE);
    g.rect(53, 62, 5, 2, tile::AIR);
    // The crypt under it: its trapdoor is ruby, so a shift drops you in
    g.rect(53, 76, 23, 4, tile::AIR);
    g.rect(53, 80, 23, 1, STONE);
    g.rect(60, G, 3, 2, RUBY);
    g.rect(62, 77, 3, 3, STONE);

    // Storey 2: two routes that cross on the same sapphire pane. The easy one
    // goes on up to the left; the other needs two shifts in one jump
    g.rect(53, 52, 23, 10, tile::AIR);
    g.rect(66, 59, 4, 1, EMERALD);
    g.rect(61, 56, 4, 1, SAPPHIRE);
    g.rect(55, 53, 4, 1, RUBY);
    g.rect(67, 53, 3, 1, EMERALD);
    g.rect(72, 54, 4, 1, STONE);
    g.rect(54, 50, 6, 2, tile::AIR);

    // Storey 3: the ray flies through faint glass. The lock hangs up a chimney
    // behind a ruby pane, and its gate cuts the room in two
    g.rect(53, 40, 23, 10, tile::AIR);
    g.rect(66, 40, 2, 6, STONE);
    g.rect(61, 40, 1, 3, STONE);
    g.rect(63, 40, 1, 3, STONE);
    g.rect(61, 44, 3, 1, RUBY);
    pedestal(g, 62, 40, (66, 46, 67, 49));
    g.rect(72, 47, 4, 1, EMERALD);
    g.rect(68, 44, 3, 1, SAPPHIRE);
    g.rect(72, 41, 4, 1, RUBY);
    g.rect(71, 38, 5, 2, tile::AIR);

    // Storey 4: from the ruby pane the ruby curtain is solid too, so the shot
    // needs a jump, a shift and a ray, all in the air
    g.rect(53, 26, 23, 12, tile::AIR);
    g.rect(62, 35, 5, 1, RUBY);
    g.rect(71, 26, 1, 8, RUBY);
    g.rect(74, 26, 2, 4, STONE);
    g.rect(74, 33, 2, 1, STONE);
    pedestal(g, 75, 31, (53, 24, 57, 25));
    g.rect(56, 35, 4, 1, SAPPHIRE);
    g.rect(53, 32, 3, 1, EMERALD);
    g.rect(57, 29, 4, 1, RUBY);
    g.rect(53, 27, 2, 1, STONE);
}

/// The glass bridge over the courtyard, from tower to tower
fn trifoil_span(g: &mut Gen) {
    g.rect(81, 25, 5, 1, RUBY);
    g.rect(88, 24, 5, 1, EMERALD);
    g.rect(95, 25, 5, 1, SAPPHIRE);
    // The keystone pier, and a climb back west to the crown of the arch
    g.rect(103, 24, 7, 1, STONE);
    g.rect(104, 25, 5, 1, STONE);
    g.rect(105, 26, 3, 2, STONE);
    g.rect(111, 21, 3, 1, SAPPHIRE);
    g.rect(105, 18, 4, 1, RUBY);
    g.rect(99, 15, 4, 1, EMERALD);
    g.rect(90, 13, 6, 1, STONE);
    g.rect(91, 14, 4, 1, STONE);
    // Past the pier, two panes end in a curtain of their own color
    g.rect(112, 25, 5, 1, EMERALD);
    g.rect(118, 18, 1, 8, EMERALD);
    g.rect(120, 25, 5, 1, SAPPHIRE);
    g.rect(127, 24, 5, 1, RUBY);
    g.rect(133, 17, 1, 8, RUBY);
    g.rect(135, 25, 5, 1, EMERALD);
    g.rect(142, 26, 5, 1, SAPPHIRE);
}

/// The east tower: the bell chamber on top, the ringers' stair, and a shaft of
/// glass floors down to the Glass Cloister
fn prism_belfry(g: &mut Gen) {
    g.rect(151, 6, 31, G - 6, STONE);
    for k in 0..4 {
        g.rect(155 + k * 3, 5 - k, 23 - k * 6, 1, STONE);
    }
    // Bell chamber
    g.rect(154, 10, 25, 16, tile::AIR);
    g.rect(149, 26, 2, 1, STONE);
    g.rect(151, 22, 3, 4, tile::AIR);
    // The crystal vault. Its lock hangs in a chimney behind three panes, one
    // of each color: no lens lets a ray through all of them, so the lens has
    // to change while the ray flies
    g.rect(168, 20, 11, 6, STONE);
    g.rect(170, 22, 9, 4, tile::AIR);
    g.rect(160, 10, 3, 12, STONE);
    g.rect(161, 12, 1, 10, tile::AIR);
    g.set(161, 21, RUBY);
    g.set(161, 18, EMERALD);
    g.set(161, 14, SAPPHIRE);
    pedestal(g, 161, 12, (168, 22, 169, 25));
    // Upper walkway: a sapphire floor against a sapphire screen
    g.rect(164, 23, 3, 1, RUBY);
    g.rect(163, 18, 2, 1, STONE);
    g.rect(167, 17, 4, 1, SAPPHIRE);
    g.rect(171, 10, 1, 7, SAPPHIRE);
    g.rect(171, 17, 8, 1, STONE);
    // Trapdoor to the ringers' stair
    g.rect(165, 26, 3, 2, RUBY);
    g.rect(154, 28, 25, 16, tile::AIR);
    g.rect(164, 29, 5, 1, tile::PLANK);
    g.rect(171, 32, 4, 1, tile::PLANK);
    g.rect(164, 35, 4, 1, tile::PLANK);
    g.rect(157, 38, 4, 1, tile::PLANK);
    g.rect(163, 41, 4, 1, tile::PLANK);
    g.rect(179, 40, 3, 4, tile::AIR);
    // Shaft of glass floors: from the emerald one, every shift drops you one
    // storey, and each storey has a cell to its right
    g.rect(155, 44, 6, 22, tile::AIR);
    for (r, t) in [(50, EMERALD), (56, SAPPHIRE), (62, RUBY)] {
        g.rect(161, r - 4, 11, 4, tile::AIR);
        g.rect(155, r, 6, 1, t);
    }
    // Foot of the tower: the cloister door and a shortcut back to the courtyard
    g.rect(154, 66, 25, 8, tile::AIR);
    g.rect(179, 70, 3, 4, tile::AIR);
    g.rect(162, 71, 4, 1, tile::PLANK);
    pedestal(g, 153, 69, (151, 70, 153, 73));
}

/// The cathedral: the Glass Cloister on the ground, the Rose Nave on top
fn cathedral(g: &mut Gen) {
    let (c0, c1) = (182, 262);
    g.rect(c0, 30, c1 - c0 + 1, G - 30, STONE);
    for k in 0..8 {
        g.rect(c0 + 4 + k * 4, 29 - k, c1 - c0 - 7 - k * 8, 1, STONE);
    }
    // Glass Cloister: three walls to phase through
    g.rect(c0, 64, 77, 10, tile::AIR);
    g.rect(182, 64, 2, 6, STONE);
    for (c, t) in [(190, RUBY), (195, EMERALD), (200, SAPPHIRE)] {
        g.rect(c, 64, 2, 10, t);
    }
    // Two glass floors over the thorns, with an emerald curtain between them
    g.rect(207, G, 14, 1, tile::AIR);
    g.rect(207, G + 1, 14, 1, tile::SPIKES);
    g.rect(207, G, 6, 1, EMERALD);
    g.rect(213, 64, 1, 10, EMERALD);
    g.rect(215, G, 6, 1, SAPPHIRE);
    // The gallery, with a closed chamber between an emerald and a sapphire wall
    g.rect(225, 71, 3, 1, EMERALD);
    g.rect(229, 68, 18, 1, STONE);
    g.rect(233, 64, 1, 4, EMERALD);
    g.rect(241, 64, 1, 4, SAPPHIRE);
    for (c, t) in [(231, RUBY), (237, EMERALD), (243, SAPPHIRE)] {
        g.rect(c, 69, 1, 5, t);
    }
    // From the end of the gallery a ray opens the choir stair
    g.rect(249, 64, 2, 6, STONE);
    pedestal(g, 249, 67, (249, 70, 250, 73));
    // Choir stair: up through the floor of the nave
    g.rect(251, NAVE, 6, 6, tile::AIR);
    g.rect(255, 71, 3, 1, EMERALD);
    g.rect(251, 68, 3, 1, RUBY);
    g.rect(255, 65, 3, 1, SAPPHIRE);
    g.rect(251, 62, 2, 1, EMERALD);
    g.rect(256, 60, 1, 4, STONE);

    // Rose Nave
    g.rect(182, 32, 77, NAVE - 32, tile::AIR);
    for k in 0..4 {
        g.rect(182, 32 + k, 12 - k * 3, 1, STONE);
        g.rect(247 + k * 3, 32 + k, 12 - k * 3, 1, STONE);
    }
    // The balcony of the ringers' stair and the way down
    g.rect(182, 44, 7, 2, STONE);
    g.rect(189, 46, 3, 1, tile::PLANK);
    g.rect(188, 49, 4, 1, tile::PLANK);
    g.rect(184, 52, 4, 1, tile::PLANK);
    g.rect(188, 55, 4, 1, tile::PLANK);
    // Glass ledges at both ends of the arena: solid ones stop the guardian's
    // shards, and it never falls under them
    g.rect(194, 55, 4, 1, RUBY);
    g.rect(236, 55, 4, 1, SAPPHIRE);
    // The vault: a climb over the nave to its keystone
    g.rect(192, 42, 4, 1, SAPPHIRE);
    g.rect(198, 39, 4, 1, RUBY);
    g.rect(204, 37, 4, 1, EMERALD);
    g.rect(211, 37, 7, 1, STONE);
    g.rect(221, 38, 4, 1, EMERALD);
    g.rect(228, 39, 4, 1, SAPPHIRE);
    g.rect(235, 42, 10, 1, STONE);
    // Door to the terraces
    g.rect(259, NAVE - 4, 4, 4, tile::AIR);
}

/// Four terraces from the nave door down to the pond, with an undercroft
fn twilight_cloister(g: &mut Gen) {
    for (c, w, top) in [(263, 30, NAVE), (293, 12, 62), (305, 12, 66), (317, 10, 70)] {
        g.rect(c, top, w, G - top, STONE);
    }
    // Undercroft: a ruby trapdoor in the terrace and a sapphire back door
    g.rect(268, 65, 20, 5, tile::AIR);
    g.rect(284, NAVE, 3, 7, tile::AIR);
    g.rect(284, NAVE, 3, 1, RUBY);
    g.rect(284, 63, 21, 3, tile::AIR);
    g.rect(288, 66, 1, 4, STONE);
    g.rect(286, 68, 2, 2, STONE);
    g.rect(303, 63, 2, 3, SAPPHIRE);
    g.rect(338, G, 5, 3, tile::WATER);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Citadel, COLS, ROWS, 3_737_373);
    g.w.hint = "Rose Courtyard • X shifts Lens (Ruby/Emerald/Sapphire), Y fires a Prism Ray".to_string();

    let w = COLS as i32 - 2;
    g.rect(1, G, w, 5, STONE);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    g.frame();

    // Rose Courtyard, between the towers: pond and lookout
    g.rect(133, G, 4, 3, tile::WATER);
    g.rect(140, 71, 3, 1, RUBY);
    g.rect(143, 68, 5, 1, STONE);
    // West close: a broken arch on each side of the brawl
    g.rect(36, 71, 4, 1, EMERALD);
    g.rect(41, 68, 5, 1, STONE);
    g.rect(5, 70, 4, 1, STONE);
    g.rect(5, 71, 1, 3, STONE);

    chromatic_stair(&mut g);
    trifoil_span(&mut g);
    prism_belfry(&mut g);
    cathedral(&mut g);
    twilight_cloister(&mut g);

    // Secret rooms: the crypt, the undercroft, the crystal vault and the crown
    g.secret(53, 76, 23, 4);
    g.secret(268, 65, 16, 5);
    g.secret(170, 22, 9, 4);
    g.secret(90, 9, 6, 4);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(100, G, "ROSE COURTYARD", STONE);
    g.shrine(273, NAVE, "TWILIGHT CLOISTER", STONE);
    g.shrine(72, G, "CHROMATIC STAIR", STONE);
    g.shrine(172, G, "GLASS CLOISTER", STONE);
    g.shrine(156, 26, "PRISM BELFRY", STONE);
    g.shrine(66, 24, "TRIFOIL SPAN", STONE);
    g.portal_at_shrine(1);

    g.brawl(
        "NAVE BRAWL",
        22,
        G,
        &[EnemyKind::GlassMoth, EnemyKind::GargoyleImp, EnemyKind::BellWisp, EnemyKind::ShardKnight],
    );
    g.guardian(GuardianKind::PrismGargoyle, "PRISM GARGOYLE", GARG_C, NAVE, GARG_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = GARG_H;
        gd.y = (NAVE as f32 - 5.0) * TS;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Rose Jewels (goals)
    // ------------------------------------------------------------------
    g.fragment(146, 67, "On the Rose Courtyard lookout above the ruby step");
    g.fragment(57, 79, "In the crypt under the Chromatic Stair, below a ruby trapdoor");
    g.fragment(237, 67, "Between the Emerald and Sapphire walls of the Glass Cloister");
    g.fragment(174, 25, "In the crystal vault of the Prism Belfry");
    g.fragment(174, 16, "Past the sapphire screen on the upper Belfry walkway");
    g.fragment(92, 12, "On the crown of the arch, high above the Trifoil Span");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "DEAN AURORA",
        108,
        G,
        &[
            "Welcome to Prism Citadel, traveler! Take this crystal lens — three colors rule these halls.",
            "X shifts your Lens between Ruby, Emerald and Sapphire. Only glass of the active color is solid!",
            "Climb the Chromatic Stair to the west, cross the Trifoil Span over our heads and go down the Belfry to the Rose Nave.",
            "Y fires a Prism Ray. It flies through faint glass, stops at solid glass and opens crystal gates for good.",
            "In the Rose Nave, the Prism Gargoyle's heart shifts colors. Match its color with X and shoot it with Y!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "GLAZE",
        115,
        G,
        &["Polished lenses, stained-glass charms and warm candles! ▲ to buy."],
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
        "LITTLE IRIS",
        86,
        G,
        &[
            "Red, green, blue! Tap X right as you hop from step to step on the Chromatic Stair!",
            "A glass floor is a trapdoor: stand on it, shift X, and down you go!",
            "My favorite trick: fire a ray, then shift X while it flies. The glass ahead of it fades just in time!",
            "The Gargoyle's shield flickers before its heart changes. Wait for the new color, then X and Y!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE ROSE SHARD",
        177,
        16,
        "LITTLE IRIS: My favorite Rose Shard fell past the sapphire glass screen on the Belfry walkway! Can you bring it back?",
        "LITTLE IRIS: The floor and the screen are both sapphire. Jump, and shift your Lens (X) in the air!",
        "LITTLE IRIS: My Rose Shard! Look how it catches the twilight. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 97, G);
    g.decor(DecorKind::HouseA, 123, G);
    g.decor(DecorKind::RoseWindow, 91, G);
    g.decor(DecorKind::BrazierStand, 82, G);
    g.decor(DecorKind::StonePillar, 139, G);
    g.decor(DecorKind::RoseWindow, 44, G);
    g.decor(DecorKind::BrazierStand, 34, G);
    g.decor(DecorKind::StonePillar, 11, G);
    g.decor(DecorKind::RoseWindow, 72, 24);
    g.decor(DecorKind::BrazierStand, 176, 44);
    g.decor(DecorKind::StonePillar, 187, G);
    g.decor(DecorKind::RoseWindow, 266, NAVE);
    g.decor(DecorKind::BrazierStand, 291, NAVE);
    g.decor(DecorKind::StonePillar, 330, G);
    g.decor(DecorKind::RoseWindow, 355, G);

    // 2 ring trials: around the courtyard, and down the terraces
    g.trial(
        "COURTYARD CHIME",
        104,
        G,
        &[(109, 71), (114, 70), (119, 71), (124, 69), (129, 70), (135, 71)],
        20,
    );
    g.trial(
        "NAVE SPRINT",
        281,
        NAVE,
        &[(290, 55), (295, 58), (302, 60), (309, 63), (319, 67), (331, 71)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 74, 53, 0);
    g.pickup(PickupKind::Relic, 177, 25, 0);
    g.pickup(PickupKind::Relic, 94, 12, 0);
    g.pickup(PickupKind::Relic, 216, 36, 0);
    g.pickup(PickupKind::Relic, 270, 69, 0);

    g.chest(73, 80, ChestLoot::Orbs(15), false);
    g.chest(77, 24, ChestLoot::Orbs(20), false);
    g.chest(169, 56, ChestLoot::Orbs(20), false);
    g.chest(108, 24, ChestLoot::Orbs(25), false);
    g.chest(169, 62, ChestLoot::Orbs(25), false);
    g.chest(242, 42, ChestLoot::HeartContainer, false);
    g.chest(320, 70, ChestLoot::Orbs(25), false);
    g.chest(7, G, ChestLoot::Orbs(30), true);
    g.chest(273, 70, ChestLoot::Orbs(30), true);

    g.orbs(143, 67, 3, 1, 0);
    g.orbs(64, 70, 3, 1, 0);
    g.orbs(59, 67, 3, 1, 0);
    g.orbs(54, 64, 3, 1, 0);
    g.orbs(82, 24, 4, 1, 0);
    g.orbs(96, 24, 4, 1, 0);
    g.orbs(158, 46, 7, 0, 3);
    g.orbs(120, 24, 5, 1, 0);
    g.orbs(136, 24, 4, 1, 0);
    g.orbs(208, 73, 4, 1, 0);
    g.orbs(216, 73, 5, 1, 0);
    g.orb_arc(192, 41, 8, 2.0);
    g.orb_arc(222, 37, 8, 1.0);
    g.orbs(318, 69, 10, 1, 0);

    for (c, r) in [(42, 67), (175, 19), (98, 12), (212, 35), (236, 65), (346, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(70, 23), (104, 23), (166, 48), (186, 72), (245, 56), (277, 56)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(106, 23), (168, 72), (334, 72)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(131, G, 1);
    g.fishing_spot(336, G, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies
    // ------------------------------------------------------------------
    for (c, r) in [(63, 55), (99, 21), (139, 21), (223, 66), (300, 57)] {
        g.enemy(EnemyKind::GlassMoth, c, r, -1.0);
    }
    for (c, r) in [(47, G), (71, 62), (60, 38), (205, G), (313, 66)] {
        g.enemy(EnemyKind::GargoyleImp, c, r, -1.0);
    }
    for (c, r) in [(125, 20), (160, 33), (208, 34), (226, 34)] {
        g.enemy(EnemyKind::BellWisp, c, r, -1.0);
    }
    for (c, r) in [(70, 50), (170, 44), (240, G), (324, 70)] {
        g.enemy(EnemyKind::ShardKnight, c, r, -1.0);
    }

    g.finish(0)
}
