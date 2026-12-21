// ============================================================================
// R-37 PRISM CITADEL (360 x 90): twilight stained-glass cathedral spires.
// The Rose Courtyard, the Chromatic Stair (Ruby -> Emerald -> Sapphire steps),
// the Glass Cloister (phase past tinted walls by shifting lens), the Prism
// Belfry (light crystal pedestals with Prism Ray to open crystal gates), the
// Trifoil Span, the Prism Gargoyle's Rose Nave, and Twilight Cloister.
//  - X shifts the Chromatic Lens: Ruby (1) -> Emerald (2) -> Sapphire (3).
//    Only stained glass of the active lens color is solid; the other two turn
//    into glowing outlines you walk right through.
//  - Y fires a Prism Ray of the current lens color: lights PRISM_LOCK ->
//    PRISM_LIT (opens linked CRYSTAL_GATE for good) and shatters the Prism
//    Gargoyle's shield when your lens matches its glowing chest gem!
// ============================================================================

use super::Gen;
use crate::sim::citadel::{G, GARG_H, GARG_W, LINK_PRISM};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;

/// A prism pedestal at (c, r) that opens the crystal gate in c0..=c1 x r0..=r1
fn pedestal(g: &mut Gen, c: i32, r: i32, gate: (i32, i32, i32, i32)) {
    g.set(c, r, tile::PRISM_LOCK);
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::CRYSTAL_GATE);
    g.w.links.push(Link {
        c,
        r,
        c0,
        r0,
        c1,
        r1,
        kind: LINK_PRISM,
    });
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Citadel, COLS, ROWS, 3_737_373);
    g.w.hint = "Rose Courtyard • X shifts Lens (Ruby/Emerald/Sapphire), Y fires a Prism Ray".to_string();

    let w = COLS as i32 - 2;
    g.rect(1, G, w, 5, tile::CITADEL_STONE);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Rose Courtyard: reflecting pool + Ruby/Emerald lookout step
    // ------------------------------------------------------------------
    g.rect(40, G, 4, 3, tile::WATER);
    g.rect(46, 71, 3, 1, tile::RUBY_ON);
    g.rect(49, 68, 5, 1, tile::CITADEL_STONE);
    g.secret(49, 65, 5, 3);

    // ------------------------------------------------------------------
    // 2. Chromatic Stair: climb Ruby -> Emerald -> Sapphire stained-glass
    //    platforms to reach the upper gallery and its prism pedestal
    // ------------------------------------------------------------------
    g.rect(64, 71, 4, 1, tile::RUBY_ON);
    g.rect(69, 68, 4, 1, tile::EMERALD_OFF);
    g.rect(74, 65, 4, 1, tile::SAPPHIRE_OFF);
    g.rect(79, 65, 10, 1, tile::CITADEL_STONE);
    g.rect(79, 66, 10, 8, tile::CITADEL_STONE);
    g.rect(79, 70, 10, 4, tile::AIR);
    pedestal(&mut g, 82, 64, (79, 70, 80, 73));

    // ------------------------------------------------------------------
    // 3. Glass Cloister: alternating Ruby, Emerald and Sapphire walls to
    //    phase through by shifting the lens
    // ------------------------------------------------------------------
    g.rect(104, 66, 28, 2, tile::CITADEL_STONE);
    g.rect(108, 68, 2, 6, tile::RUBY_ON);
    g.rect(116, 68, 2, 6, tile::EMERALD_OFF);
    g.rect(124, 68, 2, 6, tile::SAPPHIRE_OFF);
    g.secret(118, 68, 5, 6);

    // ------------------------------------------------------------------
    // 4. Prism Belfry: stained-glass platforms & crystal vault
    // ------------------------------------------------------------------
    g.rect(152, 71, 4, 1, tile::EMERALD_OFF);
    g.rect(156, 67, 24, 1, tile::CITADEL_STONE);
    g.rect(156, 68, 24, 6, tile::CITADEL_STONE);
    g.rect(164, 69, 16, 5, tile::AIR);
    pedestal(&mut g, 160, 66, (178, 69, 179, 73));
    g.secret(168, 69, 6, 4);
    // Upper walkway sealed by a Sapphire glass screen
    g.rect(183, 67, 15, 1, tile::PLANK);
    g.rect(188, 63, 2, 4, tile::SAPPHIRE_OFF);

    // ------------------------------------------------------------------
    // 5. Trifoil Span: chasm bridged by Ruby, Emerald and Sapphire glass
    // ------------------------------------------------------------------
    g.rect(212, G, 26, 5, tile::AIR);
    g.rect(212, G + 5, 26, 1, tile::SPIKES);
    g.rect(214, G - 1, 6, 1, tile::RUBY_ON);
    g.rect(222, G - 2, 6, 1, tile::EMERALD_OFF);
    g.rect(230, G - 1, 6, 1, tile::SAPPHIRE_OFF);
    g.rect(223, 66, 5, 1, tile::CITADEL_STONE);
    g.secret(223, 63, 5, 3);

    // ------------------------------------------------------------------
    // 6. Rose Nave (Guardian Arena, cols 252..=298): open marble floor
    //    with two stained-glass choir ledges
    // ------------------------------------------------------------------
    g.rect(256, 69, 4, 1, tile::RUBY_ON);
    g.rect(290, 69, 4, 1, tile::SAPPHIRE_OFF);

    // ------------------------------------------------------------------
    // 7. Twilight Cloister pond
    // ------------------------------------------------------------------
    g.rect(330, G, 5, 3, tile::WATER);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(6, G, "ROSE COURTYARD", tile::CITADEL_STONE);
    g.shrine(315, G, "TWILIGHT CLOISTER", tile::CITADEL_STONE);
    g.shrine(58, G, "CHROMATIC STAIR", tile::CITADEL_STONE);
    g.shrine(98, G, "GLASS CLOISTER", tile::CITADEL_STONE);
    g.shrine(145, G, "PRISM BELFRY", tile::CITADEL_STONE);
    g.shrine(205, G, "TRIFOIL SPAN", tile::CITADEL_STONE);
    g.portal_at_shrine(1);

    g.brawl(
        "NAVE BRAWL",
        346,
        G,
        &[EnemyKind::GlassMoth, EnemyKind::GargoyleImp, EnemyKind::BellWisp, EnemyKind::ShardKnight],
    );
    g.guardian(GuardianKind::PrismGargoyle, "PRISM GARGOYLE", 275, G, GARG_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = GARG_H;
        gd.y = (G as f32 - 5.0) * TS;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Rose Jewels (goals)
    // ------------------------------------------------------------------
    g.fragment(51, 67, "On the Rose Courtyard lookout above the ruby step");
    g.fragment(84, 72, "Inside the passage beneath the Chromatic Stair");
    g.fragment(120, 72, "Between the Emerald and Sapphire walls of the Glass Cloister");
    g.fragment(171, 72, "In the crystal vault of the Prism Belfry");
    g.fragment(193, 66, "Past the sapphire screen on the upper Belfry walkway");
    g.fragment(225, 65, "On the stone keystone above the Trifoil Span");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "DEAN AURORA",
        18,
        G,
        &[
            "Welcome to Prism Citadel, traveler! Take this crystal lens — three colors rule these halls.",
            "X shifts your Lens between Ruby, Emerald and Sapphire. Only glass of the active color is solid!",
            "The other two colors fade to thin outlines you can walk right through.",
            "Y fires a Prism Ray that lights crystal pedestals and opens their crystal gates for good.",
            "In the Rose Nave, the Prism Gargoyle's heart shifts colors. Match its color with X and shoot it with Y!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "GLAZE",
        26,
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
        33,
        G,
        &[
            "Red, green, blue! Tap X right as you hop from step to step on the Chromatic Stair!",
            "If you stand inside faded glass and shift X, don't worry — it waits until you step out!",
            "Shoot crystal pedestals with Y to chime open their crystal gates!",
            "Watch the Gargoyle's chest gem: match that color with X, then blast it with Y!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE ROSE SHARD",
        195,
        66,
        "LITTLE IRIS: My favorite Rose Shard fell past the sapphire glass screen on the Belfry walkway! Can you bring it back?",
        "LITTLE IRIS: Shift your Lens (X) away from Sapphire to walk right through the blue glass screen!",
        "LITTLE IRIS: My Rose Shard! Look how it catches the twilight. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 12, G);
    g.decor(DecorKind::RoseWindow, 22, G);
    g.decor(DecorKind::BrazierStand, 37, G);
    g.decor(DecorKind::StonePillar, 54, G);
    g.decor(DecorKind::RoseWindow, 92, G);
    g.decor(DecorKind::BrazierStand, 102, G);
    g.decor(DecorKind::StonePillar, 138, G);
    g.decor(DecorKind::RoseWindow, 181, G);
    g.decor(DecorKind::BrazierStand, 209, G);
    g.decor(DecorKind::StonePillar, 245, G);
    g.decor(DecorKind::RoseWindow, 306, G);
    g.decor(DecorKind::BrazierStand, 323, G);
    g.decor(DecorKind::StonePillar, 338, G);
    g.decor(DecorKind::RoseWindow, 355, G);

    // 2 ring trials
    g.trial(
        "COURTYARD CHIME",
        3,
        G,
        &[(8, 71), (13, 70), (18, 71), (23, 69), (28, 70), (33, 71)],
        20,
    );
    g.trial(
        "NAVE SPRINT",
        239,
        G,
        &[(241, 72), (243, 70), (245, 69), (247, 70), (249, 72), (251, 73)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 52, 67, 0);
    g.pickup(PickupKind::Relic, 85, 64, 0);
    g.pickup(PickupKind::Relic, 170, 72, 0);
    g.pickup(PickupKind::Relic, 226, 65, 0);
    g.pickup(PickupKind::Relic, 352, 73, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(86, 65, ChestLoot::Orbs(20), false);
    g.chest(102, G, ChestLoot::Orbs(20), false);
    g.chest(158, 67, ChestLoot::Orbs(25), false);
    g.chest(201, G, ChestLoot::Orbs(25), false);
    g.chest(243, G, ChestLoot::HeartContainer, false);
    g.chest(311, G, ChestLoot::Orbs(25), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(173, 74, ChestLoot::Orbs(30), true);

    g.orbs(49, 67, 4, 1, 0);
    g.orbs(65, 70, 3, 1, 0);
    g.orbs(70, 67, 3, 1, 0);
    g.orbs(75, 64, 3, 1, 0);
    g.orbs(111, 72, 4, 1, 0);
    g.orbs(119, 72, 4, 1, 0);
    g.orbs(158, 66, 8, 1, 0);
    g.orbs(185, 66, 5, 1, 0);
    g.orbs(215, 72, 4, 1, 0);
    g.orbs(223, 71, 4, 1, 0);
    g.orbs(231, 72, 4, 1, 0);
    g.orb_arc(260, 72, 8, 2.0);
    g.orb_arc(280, 72, 8, 2.0);
    g.orbs(318, 73, 10, 1, 0);

    for (c, r) in [(24, 72), (83, 63), (121, 71), (171, 65), (225, 62), (326, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(54, 72), (91, 72), (135, 72), (148, 72), (203, 72), (318, 72)] {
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
    for (c, r) in [(62, 64), (112, 62), (165, 61), (220, 61), (308, 64)] {
        g.enemy(EnemyKind::GlassMoth, c, r, -1.0);
    }
    for (c, r) in [(90, G), (139, G), (162, 67), (242, G), (321, G)] {
        g.enemy(EnemyKind::GargoyleImp, c, r, -1.0);
    }
    for (c, r) in [(76, 61), (128, 62), (190, 61), (340, 64)] {
        g.enemy(EnemyKind::BellWisp, c, r, -1.0);
    }
    for (c, r) in [(95, G), (142, G), (200, G), (310, G)] {
        g.enemy(EnemyKind::ShardKnight, c, r, -1.0);
    }

    g.finish(0)
}
