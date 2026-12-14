// ============================================================================
// R-7 GLACIAR AURORA (360 x 100): un reino helado bajo la aurora boreal.
// El hielo resbala, el agua está helada (X lanza esquirlas que la congelan y
// tienden puentes) y el fuego (Y) derrite muros de hielo y enciende braseros.
// Jefe: el Yeti Glacial (los tres braseros de su cueva encendidos a la vez le
// derriten la armadura de escarcha).
// ============================================================================

use super::Gen;
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 100;
const GROUND: i32 = 80;

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Ice, COLS, ROWS, 161_803);
    g.w.hint =
        "Igloo Village • The water is freezing: X throws ICE that freezes it • Y throws FIRE that melts"
            .to_string();

    // Suelo: nieve arriba, roca debajo, roca madre en los bordes
    g.rect(1, GROUND, COLS as i32 - 2, 1, tile::SNOW);
    g.rect(
        1,
        GROUND + 1,
        COLS as i32 - 2,
        ROWS as i32 - GROUND - 2,
        tile::STONE,
    );
    // Marco de roca madre (3.11.1: antes `set` lo ignoraba y se podía caer fuera del mapa)
    g.frame();

    // ------------------------------------------------------------------
    // 1. Aldea Iglú (inicio): estanque de pesca, sótano y muro de hielo
    // ------------------------------------------------------------------
    g.rect(44, GROUND, 6, 2, tile::WATER);
    g.rect(31, 74, 6, 1, tile::PLANK);
    g.rect(22, 76, 5, 1, tile::PLANK);
    g.rect(16, GROUND, 2, 1, tile::CRACKED);
    g.rect(14, 81, 10, 3, tile::AIR);
    g.secret(14, 81, 10, 3);
    // Cascada congelada: sólo el fuego abre el camino
    g.rect(55, 58, 2, GROUND - 58, tile::ICE_WALL);

    // ------------------------------------------------------------------
    // 2. Lago Helado: témpanos sobre agua helada (congélala para cruzar)
    // ------------------------------------------------------------------
    g.rect(62, GROUND, 76, 7, tile::WATER);
    for (c, w) in [(70, 4), (83, 3), (111, 3), (124, 4)] {
        g.rect(c, GROUND, w, 1, tile::ICE);
    }
    g.rect(96, GROUND, 7, 2, tile::SNOW);
    g.rect(97, GROUND + 2, 5, 5, tile::ICE);
    g.rect(86, 77, 4, 1, tile::PLANK);
    g.rect(116, 77, 4, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 3. Gruta de Cristal: cueva de suelo resbaladizo, carámbanos y un muro
    //    de hielo que hay que derretir
    // ------------------------------------------------------------------
    g.rect(143, 90, 62, 6, tile::AIR);
    g.rect(143, 96, 62, 1, tile::ICE);
    g.rect(143, GROUND, 3, 10, tile::AIR);
    g.rect(200, GROUND, 3, 10, tile::AIR);
    for r in GROUND..96 {
        g.set(144, r, tile::VINE);
        g.set(201, r, tile::VINE);
    }
    g.rect(170, 90, 2, 6, tile::ICE_WALL);
    g.rect(158, 93, 4, 1, tile::PLANK);
    g.rect(184, 93, 5, 1, tile::PLANK);
    // Sala secreta tras la pared agrietada
    g.rect(142, 93, 1, 3, tile::CRACKED);
    g.rect(138, 92, 4, 4, tile::AIR);
    g.secret(138, 92, 4, 4);

    // ------------------------------------------------------------------
    // 4. Tobogán: escalones de nieve hasta la cima y bajada de hielo
    // ------------------------------------------------------------------
    for k in 0..8 {
        let top = 78 - 2 * k;
        g.rect(206 + 3 * k, top, 3, GROUND - top, tile::SNOW);
    }
    g.rect(230, 62, 3, GROUND - 62, tile::SNOW);
    for j in 0..17 {
        let top = 63 + j;
        g.rect(233 + j, top, 1, 1, tile::ICE);
        g.rect(233 + j, top + 1, 1, GROUND - top - 1, tile::SNOW);
    }

    // ------------------------------------------------------------------
    // 5. Picos de la Aurora: témpanos escalonados hasta el Mirador
    // ------------------------------------------------------------------
    for (i, c) in [258, 263, 268, 273, 278, 283, 288].into_iter().enumerate() {
        g.rect(c, 77 - 3 * i as i32, 4, 1, tile::PLANK);
    }
    g.rect(292, 57, 8, GROUND - 57, tile::STONE);
    g.rect(292, 57, 8, 1, tile::SNOW);
    for r in [77, 74, 71, 68, 65, 62, 59] {
        g.rect(300, r, 2, 1, tile::PLANK);
    }
    // Cristal congelado dentro de un bloque de hielo
    g.rect(279, 62, 2, 1, tile::ICE_WALL);

    // ------------------------------------------------------------------
    // 6. Cueva del Yeti (arena) con bóveda secreta
    // ------------------------------------------------------------------
    g.rect(302, 50, 1, GROUND - 3 - 50, tile::STONE);
    g.rect(356, 50, 1, GROUND - 50, tile::STONE);
    g.rect(303, 46, 53, 4, tile::ICE);
    g.rect(303, GROUND, 8, 1, tile::ICE);
    g.rect(316, 75, 5, 1, tile::PLANK);
    g.rect(339, 75, 5, 1, tile::PLANK);
    g.rect(318, 81, 10, 3, tile::AIR);
    g.rect(320, GROUND, 2, 1, tile::CRACKED);
    g.secret(318, 81, 10, 3);

    // Braseros: seis por el glaciar y tres en la cueva del Yeti
    for (c, r) in [
        (25, 79),
        (102, 79),
        (156, 95),
        (196, 95),
        (224, 65),
        (298, 56),
    ] {
        g.brazier(c, r, false);
    }
    g.brazier(314, 79, true);
    g.brazier(329, 79, true);
    g.brazier(344, 79, true);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Santuarios, portal y guardián
    // ------------------------------------------------------------------
    g.shrine(10, GROUND, "IGLOO VILLAGE", tile::SNOW);
    g.shrine(336, GROUND, "YETI'S CAVE", tile::SNOW);
    g.shrine(99, GROUND, "FROZEN LAKE", tile::SNOW);
    g.shrine(150, 96, "CRYSTAL GROTTO", tile::SNOW);
    g.shrine(231, 62, "SLIDE SUMMIT", tile::SNOW);
    g.shrine(295, 57, "AURORA LOOKOUT", tile::SNOW);
    g.portal_at_shrine(1);
    // Desafío de Combate (3.7): tres oleadas de enemigos del reino
    g.brawl("SNOWY BATTLEFIELD", 180, 80, &[EnemyKind::Penguin, EnemyKind::Snowman, EnemyKind::Penguin]);
    g.guardian(GuardianKind::Yeti, "GLACIAL YETI", 329, GROUND, 60.0, 12);

    // Cristales de aurora (objetivos)
    g.fragment(87, 75, "On the Frozen Lake's plank");
    g.fragment(125, 77, "On the lake's last ice floe");
    g.fragment(192, 93, "Behind the Grotto's ice wall");
    g.fragment(231, 58, "At the top of the Slide Summit");
    g.fragment(279, 62, "Frozen inside a block of ice");
    g.fragment(296, 54, "Above the Aurora Lookout");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Habitantes, misión, tienda y desafíos
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Sage,
        "GRANNY SNOW",
        19,
        GROUND,
        &[
            "Welcome to the Aurora Glacier. Bundle up: everything is slippery here.",
            "The glacier water is freezing. Press X to throw ice and freeze it.",
            "Press Y to throw fire: it melts ice walls and lights the braziers.",
            "Every lit brazier restores your health. There are six across the glacier!",
            "The Yeti wears frost armor. Light the three braziers in its cave at once.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "SNOWY OWL",
        29,
        GROUND,
        &["Hoo, hoo! Toasty deals. ▲ to buy."],
        &[
            (ShopKind::TreasureMap, 25),
            (ShopKind::BlockPack, 20),
            (ShopKind::OrbMagnet, 40),
            (ShopKind::HeartContainer, 55),
            (ShopKind::DashTurbo, 70),
        ],
    );
    g.npc(
        NpcKind::Kid,
        "FLAKE",
        37,
        GROUND,
        &[
            "It's hard to stop on ice! Let go of the button before you reach the edge.",
            "Throw ice with ▲ so it goes far, or with ▼ so it lands close.",
            "Icicles hang in the Grotto: run under them!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE LOST SCARF",
        162,
        95,
        "FLAKE: Granny's scarf blew away! It fell into the Crystal Grotto, under the woods.",
        "FLAKE: The scarf is in the Crystal Grotto. Climb down the vine in the woods.",
        "FLAKE: The scarf! I won't be cold anymore. Thank you!",
    );
    // 3.33: the realm's cottage (▲ at its door walks in; see sim/home.rs)
    g.decor(DecorKind::HouseA, 7, GROUND);
    g.decor(DecorKind::Lamp, 14, GROUND);
    g.decor(DecorKind::Igloo, 33, GROUND);
    g.decor(DecorKind::SnowPine, 41, GROUND);
    g.decor(DecorKind::SnowPine, 52, GROUND);
    g.decor(DecorKind::SnowPine, 140, GROUND);
    g.decor(DecorKind::SnowPine, 152, GROUND);
    g.decor(DecorKind::Igloo, 166, GROUND);
    g.decor(DecorKind::SnowPine, 178, GROUND);
    g.decor(DecorKind::SnowPine, 192, GROUND);
    g.decor(DecorKind::SnowPine, 254, GROUND);
    g.decor(DecorKind::SnowPine, 270, GROUND);
    g.decor(DecorKind::Statue, 308, GROUND);
    g.decor(DecorKind::Statue, 350, GROUND);

    g.trial(
        "VILLAGE SNOWFLAKES",
        4,
        GROUND,
        &[(24, 77), (30, 75), (35, 73), (41, 75), (47, 77), (51, 76)],
        20,
    );
    g.trial(
        "SLIDE DESCENT",
        203,
        GROUND,
        &[
            (210, 74),
            (216, 70),
            (222, 66),
            (231, 59),
            (240, 67),
            (248, 76),
        ],
        25,
    );

    // ------------------------------------------------------------------
    // Cofres, reliquias, orbes, pesca
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 19, 83, 0);
    g.pickup(PickupKind::Relic, 139, 95, 0);
    g.pickup(PickupKind::Relic, 322, 83, 0);

    g.chest(59, GROUND, ChestLoot::Orbs(15), false);
    g.chest(90, 87, ChestLoot::HeartContainer, false);
    g.chest(112, GROUND, ChestLoot::Orbs(15), false);
    g.chest(197, 96, ChestLoot::Orbs(18), false);
    g.chest(228, 64, ChestLoot::Orbs(15), false);
    g.chest(299, 57, ChestLoot::Orbs(25), false);
    g.chest(22, 84, ChestLoot::Orbs(30), true);
    g.chest(140, 96, ChestLoot::Orbs(30), true);
    g.chest(325, 84, ChestLoot::HeartContainer, true);

    g.orb_arc(20, 78, 10, 4.0);
    g.orbs(23, 75, 4, 1, 0);
    g.orbs(32, 72, 4, 1, 0);
    g.orbs(63, 77, 6, 1, 0);
    g.orbs(76, 77, 6, 1, 0);
    g.orbs(104, 77, 6, 1, 0);
    g.orbs(130, 77, 6, 1, 0);
    g.orbs(146, 94, 8, 1, 0);
    g.orbs(173, 94, 10, 1, 0);
    g.orb_arc(150, 78, 40, 4.0);
    g.orbs(234, 61, 14, 1, 1);
    g.orbs(259, 75, 4, 1, 0);
    g.orbs(284, 60, 4, 1, 0);
    g.orb_arc(306, 78, 20, 5.0);
    for (c, r) in [
        (33, 72),
        (98, 72),
        (157, 93),
        (226, 60),
        (289, 55),
        (311, 74),
    ] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(12, 79), (100, 79), (160, 95), (252, 79), (334, 79)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(40, 79), (148, 79), (256, 79)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(42, GROUND, 1);
    g.fishing_spot(60, GROUND, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemigos
    // ------------------------------------------------------------------
    for (c, r) in [
        (155, GROUND),
        (186, GROUND),
        (178, 96),
        (194, 96),
        (262, GROUND),
        (276, GROUND),
        (126, GROUND),
    ] {
        g.enemy(EnemyKind::Penguin, c, r, -1.0);
    }
    for (c, r) in [(172, GROUND), (216, 72), (285, GROUND), (182, 96)] {
        g.enemy(EnemyKind::Snowman, c, r, -1.0);
    }
    for c in [154, 160, 166, 177, 188] {
        g.enemy(EnemyKind::Icicle, c, 91, 1.0);
    }
    g.bat(163, 91);
    g.bat(190, 91);

    g.finish(0)
}
