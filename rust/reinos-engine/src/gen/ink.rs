// ============================================================================
// R-2 ARCHIPIÉLAGO TINTA (400 x 96): puerto con faro, cadena de islas,
// torre de tinta verde, barco naufragado con bodega secreta, isla-arena del
// Kraken, arrecife, faro del este y un archipiélago celeste entre nubes.
//
// 3.50: paper boats sail between the islets, so the sea of ink is a road of
// its own; a giant ink bottle floats by the wind geyser, with its treasure
// inside; the shipwreck has a crow's nest, and the sky one more island.
// ============================================================================

use super::Gen;
use crate::types::*;

const COLS: usize = 400;
const ROWS: usize = 96;

/// Isla flotante: playa arriba y roca que se estrecha hacia abajo.
fn island(g: &mut Gen, c: i32, top: i32, w: i32, h: i32) {
    g.rect(c, top, w, 1, tile::SAND);
    for i in 1..h {
        let inset = (i * i) / 3;
        if w - inset * 2 <= 1 {
            break;
        }
        g.rect(c + inset, top + i, w - inset * 2, 1, tile::ROCK);
    }
}

fn paint_row(g: &mut Gen, c0: i32, c1: i32, r: i32, color: u8) {
    for c in c0..=c1 {
        g.w.paint[r as usize * COLS + c as usize] = color;
    }
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Ink, COLS, ROWS, 271_828);
    g.w.hint = "Ink Harbor • X shoots ink, Y switches color, hold A to glide".to_string();

    // Marco y mar de tinta
    for r in 0..(ROWS as i32) {
        g.w.tiles[r as usize * COLS] = tile::BEDROCK;
        g.w.tiles[r as usize * COLS + COLS - 1] = tile::BEDROCK;
    }
    for c in 0..COLS {
        g.w.tiles[(ROWS - 1) * COLS + c] = tile::BEDROCK;
        for r in 91..(ROWS - 1) {
            g.w.tiles[r * COLS + c] = tile::INK_SEA;
        }
    }

    // ------------------------------------------------------------------
    // Ruta principal de islas
    // ------------------------------------------------------------------
    island(&mut g, 4, 60, 56, 9); // Puerto Tinta
    g.rect(60, 60, 8, 1, tile::PLANK); // Muelle
    island(&mut g, 72, 58, 16, 6);
    island(&mut g, 93, 54, 16, 6);
    island(&mut g, 118, 58, 20, 7);
    island(&mut g, 146, 52, 16, 7); // Isla Torre
    g.rect(151, 26, 3, 26, tile::ROCK); // Torre de tinta verde
    g.rect(150, 26, 5, 1, tile::ROCK);

    // Barco naufragado sobre arrecife
    island(&mut g, 172, 82, 46, 6);
    g.rect(178, 74, 36, 1, tile::ROOT); // cubierta
    g.rect(176, 73, 3, 1, tile::ROOT); // proa
    g.rect(213, 72, 3, 2, tile::ROOT); // popa
    g.rect(178, 75, 1, 7, tile::ROOT);
    g.rect(213, 75, 1, 7, tile::ROOT);
    g.rect(179, 81, 34, 1, tile::ROOT);
    g.rect(179, 75, 34, 6, tile::AIR); // bodega
    g.rect(186, 74, 2, 1, tile::CRACKED); // escotilla agrietada
    g.secret(179, 75, 34, 6);
    // Camarote del capitán
    g.rect(200, 68, 9, 1, tile::ROOT);
    g.rect(200, 69, 1, 3, tile::ROOT);
    g.rect(208, 69, 1, 3, tile::ROOT);
    g.rect(201, 69, 7, 5, tile::AIR);
    // Rampas para subir desde la cubierta
    g.rect(170, 70, 5, 1, tile::PLANK);
    g.rect(165, 64, 5, 1, tile::PLANK);
    g.rect(160, 58, 5, 1, tile::PLANK);

    island(&mut g, 226, 58, 38, 9); // Arena central del Kraken
    g.rect(239, 59, 11, 4, tile::ROCK);
    g.rect(240, 58, 2, 1, tile::CRACKED);
    g.rect(240, 63, 10, 1, tile::ROCK);
    g.rect(240, 59, 9, 4, tile::AIR); // gruta bajo la arena
    g.secret(241, 59, 8, 4);
    island(&mut g, 272, 54, 16, 6);
    island(&mut g, 296, 60, 22, 7); // Arrecife Este
    island(&mut g, 330, 56, 16, 6);
    island(&mut g, 356, 52, 40, 10); // Faro Este
    g.rect(368, 52, 3, 1, tile::CRACKED);
    g.rect(367, 53, 8, 3, tile::AIR); // gruta del faro
    g.rect(367, 56, 8, 1, tile::ROCK);
    g.secret(367, 53, 8, 3);
    // Saliente bajo junto al mar
    island(&mut g, 378, 84, 14, 4);
    g.rect(372, 70, 4, 1, tile::PLANK);
    g.rect(380, 76, 4, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // Archipiélago celeste y senderos de nubes
    // ------------------------------------------------------------------
    island(&mut g, 60, 26, 16, 5); // Isla Nube
    island(&mut g, 112, 18, 26, 6); // Atalaya Alta
    island(&mut g, 180, 24, 16, 5);
    island(&mut g, 260, 20, 16, 5);
    island(&mut g, 360, 16, 18, 5);
    for (c, r) in [
        (84, 34),
        (96, 30),
        (100, 22),
        (156, 30),
        (166, 34),
        (200, 30),
        (210, 36),
        (236, 38),
        (246, 34),
        (256, 30),
        (282, 30),
        (292, 34),
        (304, 38),
        (316, 34),
        (328, 30),
        (340, 26),
        (350, 22),
    ] {
        g.rect(c, r, 5, 1, tile::CLOUD);
    }

    // The giant ink bottle: in through its neck, over the ink it still has
    g.rect(116, 67, 20, 14, tile::GLASS);
    g.rect(117, 68, 18, 12, tile::AIR);
    g.rect(117, 78, 18, 2, tile::INK_SEA);
    g.rect(114, 70, 3, 1, tile::GLASS); // neck
    g.rect(114, 74, 3, 1, tile::GLASS);
    g.rect(116, 71, 1, 3, tile::AIR);
    for (c, r, w) in [(117, 74, 3), (122, 76, 3), (127, 74, 3), (131, 71, 4)] {
        g.rect(c, r, w, 1, tile::PLANK);
    }
    // Sky island over the eastern current, with two painted trampolines
    island(&mut g, 305, 13, 16, 5);
    // Crow's nest of the shipwreck
    g.rect(195, 65, 3, 1, tile::PLANK);
    g.rect(189, 62, 5, 1, tile::PLANK);
    // Two decks on the Kraken's island, out of the reach of its landing
    g.rect(228, 54, 5, 1, tile::PLANK);
    g.rect(257, 54, 5, 1, tile::PLANK);

    // Corrientes ascendentes
    g.zone(ZoneKind::Updraft, 108, 22, 6, 32, 0.74);
    g.zone(ZoneKind::Updraft, 139, 18, 6, 40, 0.78);
    g.zone(ZoneKind::Updraft, 219, 18, 6, 40, 0.78);
    g.zone(ZoneKind::Updraft, 322, 14, 6, 42, 0.78);
    g.zone(ZoneKind::Updraft, 165, 50, 5, 26, 0.7);

    // Pintura tutorial
    paint_row(&mut g, 82, 87, 58, paint::BLUE);
    paint_row(&mut g, 120, 134, 58, paint::ORANGE);
    for r in 42..52 {
        g.w.paint[r * COLS + 150] = paint::GREEN;
    }
    paint_row(&mut g, 300, 304, 60, paint::BLUE);
    paint_row(&mut g, 308, 310, 13, paint::BLUE);
    paint_row(&mut g, 314, 316, 13, paint::BLUE);

    g.compute_surface();
    for c in 0..COLS {
        g.w.surface_row[c] = ROWS as i16;
    }

    // ------------------------------------------------------------------
    // Santuarios, portal y guardián
    // ------------------------------------------------------------------
    g.shrine(12, 60, "INK HARBOR", tile::SAND);
    g.shrine(245, 58, "CENTRAL ISLAND", tile::SAND);
    g.shrine(124, 18, "HIGH WATCHTOWER", tile::SAND);
    g.shrine(190, 74, "SHIPWRECK", tile::ROOT);
    g.shrine(307, 60, "EAST REEF", tile::SAND);
    g.shrine(380, 52, "EAST LIGHTHOUSE", tile::SAND);
    g.portal_at_shrine(1);
    // Desafío de Combate (3.7): tres oleadas de enemigos del reino
    g.brawl("DUEL ISLET", 101, 54, &[EnemyKind::Crab, EnemyKind::Eraser, EnemyKind::Gull]);
    g.guardian(
        GuardianKind::ChromaKraken,
        "CHROMATIC KRAKEN",
        245,
        56,
        60.0,
        15,
    );

    // ------------------------------------------------------------------
    // Habitantes y desafíos
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Sailor,
        "CAPTAIN TIDE",
        24,
        60,
        &[
            "Ahoy! These islands float on living ink.",
            "Light the 6 beacons with their ink color.",
            "Blue bounces, orange speeds up, green sticks.",
            "Hold A in the air to glide.",
            "There's a broken hatch on the sunken ship...",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "MERCHANT PARROT",
        36,
        60,
        &["Rrrk! ▲ to buy. Rrrk!"],
        &[
            (ShopKind::TreasureMap, 25),
            (ShopKind::RapidInk, 35),
            (ShopKind::OrbMagnet, 40),
            (ShopKind::HeartContainer, 55),
            (ShopKind::DashTurbo, 70),
        ],
    );
    g.npc(
        NpcKind::Kid,
        "CHALK GIRL",
        46,
        60,
        &[
            "Paint the floor blue and jump: boing!",
            "The Ink Blots wipe your paint. Watch out!",
            "Glide into the wind and you'll rise to the sky.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Sailor,
        "LOOKOUT",
        386,
        52,
        &[
            "From here I can see a relic by the sea...",
            "The Kraken only hurts from the color it shows.",
            "One wall of this lighthouse sounds hollow.",
        ],
        &[],
    );
    g.decor(DecorKind::Sign, 8, 60);
    g.decor(DecorKind::HouseA, 20, 60);
    g.decor(DecorKind::Lamp, 30, 60);
    g.decor(DecorKind::Tent, 38, 60);
    g.decor(DecorKind::HouseB, 50, 60);
    g.decor(DecorKind::Crate, 57, 60);
    g.decor(DecorKind::Barrel, 59, 60);
    g.decor(DecorKind::Anchor, 66, 60);
    g.decor(DecorKind::Lighthouse, 392, 52);
    g.decor(DecorKind::HouseB, 372, 52);
    g.decor(DecorKind::Lamp, 362, 52);
    g.decor(DecorKind::Mast, 194, 74);
    g.decor(DecorKind::Barrel, 182, 74);
    g.decor(DecorKind::Crate, 210, 74);
    g.decor(DecorKind::Statue, 236, 58);
    g.decor(DecorKind::Pillar, 254, 58);
    g.decor(DecorKind::Bush, 98, 54);
    g.decor(DecorKind::Rock, 128, 58);
    g.decor(DecorKind::Bush, 306, 60);
    g.decor(DecorKind::Flowers, 118, 18);
    g.decor(DecorKind::Rock, 132, 18);

    g.trial(
        "WIND FLIGHT",
        126,
        58,
        &[
            (134, 54),
            (141, 46),
            (141, 36),
            (141, 26),
            (132, 16),
            (120, 14),
            (104, 20),
            (98, 28),
        ],
        32,
    );
    g.trial(
        "CLOUD REGATTA",
        232,
        58,
        &[
            (238, 36),
            (248, 32),
            (258, 28),
            (270, 18),
            (284, 28),
            (294, 32),
            (306, 36),
            (318, 32),
            (330, 28),
        ],
        36,
    );

    // ------------------------------------------------------------------
    // Faros, mejoras, cofres, reliquias y orbes
    // ------------------------------------------------------------------
    g.beacon(65, 60, paint::BLUE);
    g.beacon(68, 26, paint::BLUE);
    g.beacon(206, 74, paint::ORANGE);
    g.beacon(300, 60, paint::ORANGE);
    g.beacon(152, 26, paint::GREEN);
    g.beacon(370, 16, paint::GREEN);
    g.w.fragments_needed = 6;

    g.pickup(PickupKind::UpPaintOrange, 100, 52, 0);
    g.pickup(PickupKind::UpPaintGreen, 204, 72, 0);

    g.pickup(PickupKind::Relic, 188, 22, 0);
    g.pickup(PickupKind::Relic, 245, 61, 0);
    g.pickup(PickupKind::Relic, 386, 82, 0);

    g.chest(196, 81, ChestLoot::HeartContainer, true);
    g.chest(202, 74, ChestLoot::Orbs(15), false);
    g.chest(268, 20, ChestLoot::Orbs(25), false);
    g.chest(312, 60, ChestLoot::Orbs(12), false);
    g.chest(247, 63, ChestLoot::HeartContainer, true);
    g.chest(372, 56, ChestLoot::Orbs(18), true);
    g.chest(130, 18, ChestLoot::Orbs(20), false);
    g.chest(338, 56, ChestLoot::Orbs(10), false);

    g.orb_arc(66, 58, 8, 3.0);
    g.orb_arc(86, 54, 8, 4.0);
    g.orb_arc(108, 52, 10, 3.0);
    g.orbs(140, 50, 6, 0, -4);
    g.orb_arc(160, 50, 14, 4.0);
    g.orbs(180, 72, 10, 3, 0);
    g.orbs(182, 78, 10, 3, 0);
    g.orb_arc(214, 70, 12, 6.0);
    g.orbs(230, 56, 10, 3, 0);
    g.orb_arc(262, 54, 10, 4.0);
    g.orb_arc(286, 52, 10, 4.0);
    g.orb_arc(318, 56, 12, 4.0);
    g.orb_arc(344, 52, 12, 4.0);
    g.orbs(116, 16, 10, 2, 0);
    g.orbs(86, 32, 5, 3, 0);
    g.orbs(238, 34, 8, 4, 0);
    g.orbs(360, 14, 8, 2, 0);
    g.pickup(PickupKind::BigOrb, 152, 24, 0);
    g.pickup(PickupKind::BigOrb, 70, 24, 0);
    g.pickup(PickupKind::BigOrb, 194, 78, 0);
    g.pickup(PickupKind::BigOrb, 266, 18, 0);
    g.pickup(PickupKind::BigOrb, 384, 74, 0);
    g.pickup(PickupKind::BigOrb, 342, 24, 0);

    for (c, r) in [
        (16, 59),
        (128, 57),
        (232, 57),
        (310, 59),
        (370, 51),
        (126, 17),
    ] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }

    // ------------------------------------------------------------------
    // Enemigos
    // ------------------------------------------------------------------
    for (c, r) in [
        (78, 58),
        (124, 58),
        (232, 58),
        (256, 58),
        (300, 60),
        (336, 56),
        (364, 52),
        (120, 18),
    ] {
        g.enemy(EnemyKind::Eraser, c, r, 1.0);
    }
    for (c, r) in [(98, 54), (190, 74), (278, 54), (310, 60), (384, 52)] {
        g.enemy(EnemyKind::Inkling, c, r, -1.0);
    }
    for (c, r) in [
        (90, 44),
        (130, 40),
        (176, 46),
        (216, 50),
        (270, 42),
        (322, 46),
        (356, 38),
        (200, 26),
        (300, 24),
    ] {
        g.enemy(EnemyKind::Gull, c, r, -1.0);
    }

    // ------------------------------------------------------------------
    // Ruta de los Islotes, géiseres de viento, cajas de bloques y misión
    // ------------------------------------------------------------------
    for c in [
        24, 40, 58, 76, 96, 118, 140, 160, 230, 248, 290, 312, 336, 356,
    ] {
        island(&mut g, c, 87, 5, 2);
    }
    // 3.50: paper boats from islet to islet (each one leaves at its own time)
    for (k, (c0, c1)) in [
        (29, 36),
        (45, 54),
        (63, 72),
        (81, 92),
        (101, 114),
        (123, 136),
        (145, 156),
        (218, 226),
        (253, 286),
        (295, 308),
        (317, 332),
        (341, 352),
        (361, 374),
    ]
    .into_iter()
    .enumerate()
    {
        let period = 260.0 + (c1 - c0) as f32 * 24.0;
        g.ferry_line(4, (c0, 87), (c1, 87), period, (k as f32 * 0.37).fract());
    }
    for (c, w) in [(109, 5), (139, 6), (219, 6), (322, 6)] {
        g.zone(ZoneKind::Updraft, c, 56, w, 34, 0.82);
    }
    for (c, r) in [
        (42, 86),
        (98, 86),
        (162, 86),
        (292, 86),
        (358, 86),
        (22, 59),
        (130, 57),
        (238, 57),
        (338, 55),
    ] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    for (c, r) in [(60, 86), (120, 86), (232, 86), (314, 86), (142, 86)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    g.orbs(26, 85, 5, 4, 0);
    g.orbs(250, 85, 6, 3, 0);
    g.w.player.blocks = 12;
    g.w.npcs[1].shop.insert(
        1,
        ShopItem {
            kind: ShopKind::BlockPack,
            price: 20,
            sold: false,
        },
    );
    g.w.npcs[2]
        .lines
        .push("If you fall, press the block button in the air: a crate saves you!");
    g.w.npcs[0]
        .lines
        .push("With the block button you build crate bridges between islands.");
    g.quest(
        0,
        "THE SPYGLASS",
        250,
        86,
        "CAPTAIN: I dropped my spyglass on the islets of the ink sea! Build crate bridges to get there.",
        "CAPTAIN: The spyglass is on an islet below Central Island. The wind geysers lift you back up.",
        "CAPTAIN: My spyglass! Now I can see the whole archipelago.",
    );
    // ------------------------------------------------------------------
    // Ronda 5: Tiburones de Tinta y pesca desde los islotes
    // ------------------------------------------------------------------
    for (c, dir) in [(50, 1.0), (130, -1.0), (270, 1.0), (340, -1.0)] {
        g.enemy(EnemyKind::InkShark, c, 92, dir);
    }
    g.fishing_spot(27, 87, 1);
    g.fishing_spot(251, 87, 1);

    g.finish(0)
}
