// ============================================================================
// R-15 DUNAS DEL RELOJ DE ARENA (360 x 100): un desierto dorado al atardecer.
// El Oasis de la Caravana, el Mar de Dunas (con la Tumba de la Caravana), el
// Cañón Seco (con la Cueva del Cañón), el Templo del Reloj (con la Cámara del
// Reloj), el Oasis Escondido, las Ruinas de la Caravana y la Guarida del
// Escorpión.
//  - X cava arena suelta con la PALA y te la llevas (hasta 5 puñados).
//  - Y la VIERTE: cae, se desliza y se apila. Rampas, rellenos y entierros.
//  - La arenisca no se cava. Las arenas movedizas te hunden despacio.
// ============================================================================

use super::Gen;
use crate::sim::dunes::{settle_all, ARENA_FLOOR};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 100;
const GROUND: i32 = ARENA_FLOOR;

/// Duna en forma de pirámide escalonada (estable): centro `c`, alto `h`,
/// apoyada sobre la fila `base` (la primera fila de la duna es base - 1)
fn dune_hill(g: &mut Gen, c: i32, h: i32, base: i32) {
    for k in 1..=h {
        let half = h - k;
        for cc in (c - half)..=(c + half) {
            g.set(cc, base - k, tile::DUNE);
        }
    }
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Dunes, COLS, ROWS, 1_515_151);
    g.w.hint = "Caravan Oasis • X digs sand with the SHOVEL, Y POURS it: it falls and piles up • You can carry up to 5 handfuls!"
        .to_string();

    // Arena firme, piedra y marco de roca madre (la arenisca es de las
    // construcciones: mesetas, templo y columnas)
    let w = COLS as i32 - 2;
    g.rect(1, GROUND, w, 5, tile::SAND);
    g.rect(1, 85, w, ROWS as i32 - 86, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 2. Mar de Dunas: la superficie es arena suelta (los peces nadan en
    //    ella) y hay dunas que se suben como escaleras. Una hoya de arenas
    //    movedizas demasiado ancha para saltarla: se rellena con arena. Bajo
    //    la arena, un pozo con una enredadera baja a la Tumba de la Caravana.
    // ------------------------------------------------------------------
    g.rect(55, GROUND, 47, 1, tile::DUNE);
    dune_hill(&mut g, 57, 3, GROUND);
    dune_hill(&mut g, 65, 4, GROUND);
    g.rect(71, GROUND, 8, 2, tile::QUICKSAND);
    dune_hill(&mut g, 84, 3, GROUND);
    // Tumba de la Caravana (secreta)
    g.rect(86, 83, 12, 4, tile::AIR);
    for r in 81..=86 {
        g.set(90, r, tile::VINE);
    }
    g.secret(86, 83, 12, 4);

    // ------------------------------------------------------------------
    // 3. Cañón Seco: una meseta de arenisca de 5 casillas. Con la arena de
    //    la duna de al lado se arma una rampa para subir. Arriba, un pozo
    //    tapado con arena baja a la Cueva del Cañón (con enredadera).
    // ------------------------------------------------------------------
    dune_hill(&mut g, 109, 3, GROUND);
    g.rect(117, 75, 15, 5, tile::SANDSTONE);
    g.rect(121, 77, 9, 2, tile::AIR);
    g.set(124, 75, tile::DUNE);
    g.set(124, 76, tile::DUNE);
    for r in 77..=78 {
        g.set(124, r, tile::VINE);
    }
    g.secret(121, 77, 9, 2);

    // ------------------------------------------------------------------
    // 4. Templo del Reloj: dos pisos de arenisca. En el piso de abajo, una
    //    fosa llena de arena; se sube al de arriba por un hueco del techo,
    //    con un montón de arena bajo él. Arriba, tras una pared con un
    //    tapón de arena a ras del piso, la Cámara del Reloj.
    // ------------------------------------------------------------------
    g.rect(146, 65, 37, 1, tile::SANDSTONE);
    g.rect(146, 66, 1, 12, tile::SANDSTONE);
    g.rect(182, 66, 1, 12, tile::SANDSTONE);
    g.rect(147, 75, 35, 1, tile::SANDSTONE);
    g.rect(170, 75, 2, 1, tile::AIR);
    // Fosa de arena del piso de abajo (cantera)
    g.rect(152, GROUND, 7, 2, tile::AIR);
    g.rect(152, GROUND, 7, 2, tile::DUNE);
    // Pared de la Cámara del Reloj y su tapón de arena
    g.rect(175, 66, 1, 9, tile::SANDSTONE);
    g.set(175, 74, tile::DUNE);
    g.secret(176, 69, 6, 6);

    // ------------------------------------------------------------------
    // 5. Oasis Escondido: laguna con dos lugares de pesca
    // ------------------------------------------------------------------
    g.rect(196, GROUND, 11, 3, tile::WATER);

    // ------------------------------------------------------------------
    // 6. Ruinas de la Caravana: columnas, un arco y arenas movedizas
    // ------------------------------------------------------------------
    g.rect(224, 76, 2, 4, tile::SANDSTONE);
    dune_hill(&mut g, 231, 3, GROUND);
    g.rect(236, 74, 2, 6, tile::SANDSTONE);
    g.rect(240, GROUND, 5, 1, tile::QUICKSAND);
    g.rect(248, 75, 2, 5, tile::SANDSTONE);
    g.rect(252, 75, 1, 5, tile::SANDSTONE);
    g.rect(258, 75, 1, 5, tile::SANDSTONE);
    g.rect(252, 74, 7, 1, tile::SANDSTONE);
    g.rect(262, GROUND, 4, 2, tile::QUICKSAND);

    // ------------------------------------------------------------------
    // 7. Guarida del Escorpión (arena del guardián): suelo de arena suelta
    //    sobre arenisca; el escorpión se entierra en ella
    // ------------------------------------------------------------------
    g.rect(296, 68, 1, 10, tile::SANDSTONE);
    g.rect(297, GROUND, 51, 2, tile::DUNE);
    // Losas de arenisca a la entrada (allí aparece el gong de la revancha)
    g.rect(308, GROUND, 6, 2, tile::SANDSTONE);
    g.rect(348, 56, 11, 24, tile::SANDSTONE);

    // La arena se asienta antes de colocar lo demás
    settle_all(&mut g.w);
    g.compute_surface();

    // ------------------------------------------------------------------
    // Santuarios, portal, Desafío de Combate y guardián
    // ------------------------------------------------------------------
    g.shrine(10, GROUND, "CARAVAN OASIS", tile::SAND);
    g.shrine(341, GROUND, "SCORPION'S LAIR", tile::SAND);
    g.shrine(51, GROUND, "SEA OF DUNES", tile::SAND);
    g.shrine(104, GROUND, "DRY CANYON", tile::SAND);
    g.shrine(140, GROUND, "CLOCK TEMPLE", tile::SAND);
    g.shrine(214, GROUND, "CARAVAN RUINS", tile::SAND);
    g.portal_at_shrine(1);
    // Desafío de Combate: suelo firme en 271..=285 con aire libre encima
    g.brawl(
        "CARAVAN TRACK",
        278,
        GROUND,
        &[EnemyKind::RollerBeetle, EnemyKind::Vulture, EnemyKind::Beetle, EnemyKind::Bat],
    );
    g.guardian(GuardianKind::HourglassScorpion, "HOURGLASS SCORPION", 322, GROUND, 64.0, 8);
    if let Some(b) = g.w.guardian.as_mut() {
        b.h = 32.0;
        b.y = GROUND as f32 * TS - b.h;
        b.home_y = b.y;
    }

    // ------------------------------------------------------------------
    // 6 Escarabajos de Ámbar (objetivos)
    // ------------------------------------------------------------------
    g.fragment(65, 75, "At the top of the Great Dune in the Sea of Dunes");
    g.fragment(94, 86, "In the Caravan Tomb, under the Sea of Dunes");
    g.fragment(126, 78, "In the Canyon Cave, under the mesa");
    g.fragment(162, 73, "On the upper floor of the Clock Temple");
    g.fragment(179, 72, "In the Clock Chamber, behind the sand plug");
    g.fragment(236, 73, "On the tallest column of the Ruins");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Habitantes, misión, tienda y desafíos de anillos
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "GRANNY DUNE",
        16,
        GROUND,
        &[
            "Welcome to the Hourglass Dunes, traveler! Here time is measured in sand.",
            "X is your shovel: it digs the loose (golden) sand in front of you. With ▲ you dig up and with ▼, down.",
            "Y pours a handful: the sand falls, slides and piles up. That's how you build ramps to climb.",
            "Quicksand sinks you slowly. Jump to get out, or pour sand on it to fill it.",
            "Sandstone is hard: the shovel does nothing to it. And falling sand buries bugs.",
            "The Hourglass Scorpion travels under the sand. If you pour sand on its mound, it gets stuck.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "MERCHANT SIROCCO",
        22,
        GROUND,
        &["Dates, cloth and gear for the journey! Well, only gear today. ▲ to buy."],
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
        "SANDY",
        28,
        GROUND,
        &[
            "Did you know sand piles up on its own? Pour it next to a wall and climb the ramp.",
            "They say there's a well with a vine under the Sea of Dunes. Dig where there are no dunes!",
            "On the Canyon mesa there's sand plugging a hole. What could be below?",
            "Watch out for sandfish! If you dig right where they swim, they leap out.",
        ],
        &[],
    );
    g.quest(
        2,
        "THE SAND COMPASS",
        128,
        74,
        "SANDY: I dropped the caravan's compass! It's on top of the Dry Canyon mesa. Can you bring it to me?",
        "SANDY: It's up on the Canyon mesa. Build a sand ramp next to the wall.",
        "SANDY: My compass! Now the caravan will never get lost. Thank you!",
    );

    // Decoración del mundo (>= 12)
    // 3.33: the realm's cottage (▲ at its door walks in; see sim/home.rs)
    g.decor(DecorKind::HouseB, 38, GROUND);
    g.decor(DecorKind::Palm, 4, GROUND);
    g.decor(DecorKind::Sign, 7, GROUND);
    g.decor(DecorKind::Tent, 19, GROUND);
    g.decor(DecorKind::Tent, 25, GROUND);
    g.decor(DecorKind::Palm, 32, GROUND);
    g.decor(DecorKind::Palm, 46, GROUND);
    g.decor(DecorKind::Cactus, 70, GROUND);
    g.decor(DecorKind::Cactus, 113, GROUND);
    g.decor(DecorKind::Hourglass, 158, 75);
    g.decor(DecorKind::Palm, 193, GROUND);
    g.decor(DecorKind::Palm, 209, GROUND);
    g.decor(DecorKind::Cactus, 246, GROUND);
    g.decor(DecorKind::Barrel, 270, GROUND);
    g.decor(DecorKind::Cactus, 290, GROUND);
    g.decor(DecorKind::Hourglass, 344, GROUND);

    // 2 Desafíos de anillos
    g.trial(
        "CARAVAN RACE",
        3,
        GROUND,
        &[(8, 76), (14, 75), (20, 76), (26, 74), (31, 75), (35, 76)],
        20,
    );
    g.trial(
        "OASIS FLIGHT",
        190,
        GROUND,
        &[(194, 76), (198, 74), (201, 75), (204, 73), (207, 75), (211, 76)],
        22,
    );

    // ------------------------------------------------------------------
    // Reliquias, cofres, orbes, bloques y pesca
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 88, 86, 0);
    g.pickup(PickupKind::Relic, 122, 78, 0);
    g.pickup(PickupKind::Relic, 166, 73, 0);
    g.pickup(PickupKind::Relic, 255, 73, 0);

    g.chest(292, GROUND, ChestLoot::Orbs(15), false);
    g.chest(100, GROUND, ChestLoot::Orbs(20), false);
    g.chest(130, 75, ChestLoot::Orbs(20), false);
    g.chest(149, GROUND, ChestLoot::Orbs(20), false);
    g.chest(150, 75, ChestLoot::HeartContainer, false);
    g.chest(212, GROUND, ChestLoot::Orbs(20), false);
    g.chest(268, GROUND, ChestLoot::Orbs(25), false);
    g.chest(96, 87, ChestLoot::Orbs(30), true);
    g.chest(128, 79, ChestLoot::Orbs(30), true);
    g.chest(180, 75, ChestLoot::Orbs(30), true);

    g.orb_arc(20, 78, 10, 4.0);
    g.orbs(54, 77, 3, 1, 0);
    g.orbs(62, 74, 6, 1, 0);
    g.orbs(71, 77, 8, 1, 0);
    g.orbs(82, 75, 5, 1, 0);
    g.orbs(87, 85, 3, 2, 0);
    g.orbs(118, 73, 6, 2, 0);
    g.orbs(150, 77, 5, 2, 0);
    g.orbs(150, 71, 6, 3, 0);
    g.orbs(186, 77, 3, 2, 0);
    g.orbs(197, 77, 5, 2, 0);
    g.orbs(226, 74, 1, 0, 0);
    g.orbs(240, 77, 5, 1, 0);
    g.orb_arc(268, 78, 8, 3.0);
    g.orb_arc(300, 78, 30, 4.0);

    for (c, r) in [(30, 74), (68, 73), (114, 74), (168, 72), (204, 76), (276, 74)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(12, 79), (104, 76), (140, 76), (214, 76), (338, 79)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(6, 79), (132, 79), (284, 79)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(195, GROUND, 1);
    g.fishing_spot(208, GROUND, -1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemigos (todos derrotables; los peces de arena nadan enterrados, así
    // que nunca son dorados: el primer dorado es un escarabajo rodador)
    // ------------------------------------------------------------------
    for (c, r) in [(60, GROUND), (80, GROUND), (88, GROUND), (101, GROUND), (229, 79), (233, 79)] {
        g.enemy(EnemyKind::SandFish, c, r, -1.0);
    }
    for (c, r) in [(114, GROUND), (134, GROUND), (156, 75), (220, GROUND), (246, GROUND), (290, GROUND)] {
        g.enemy(EnemyKind::RollerBeetle, c, r, -1.0);
    }
    for (c, r) in [(66, 71), (126, 68), (172, 62), (202, 72), (244, 68), (286, 70)] {
        g.enemy(EnemyKind::Vulture, c, r, 1.0);
    }
    g.bat(92, 85);
    g.bat(166, 70);

    // Los peces de arena empiezan dentro de la arena
    for e in g.w.enemies.iter_mut() {
        if e.kind == EnemyKind::SandFish {
            let c = ((e.x + e.w * 0.5) / TS).floor() as usize;
            if let Some(r) = (0..g.w.rows).find(|&r| g.w.tiles[r * g.w.cols + c] == tile::DUNE) {
                e.y = r as f32 * TS + 6.0;
                e.home_y = e.y;
            }
        }
    }

    g.finish(0)
}
