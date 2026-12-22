// ============================================================================
// R-3 FOSA MAGNÉTICA (352 x 128): muelles industriales, bóveda magnética en
// el cielo, fábrica con sala secreta, plataforma central del Leviatán, mar
// abisal con arrecifes, bosques de algas, laboratorio hundido y la fosa.
//
// 3.50: pole trolleys. Their rail runs from a blue end to a red end, and they
// roll to the end of YOUR pole: flip it (Y) to call one, or to ride it. Three
// of them climb to the sky vault. Under the sea there are air bells to breathe
// in and an old submarine with its own air.
// ============================================================================

use super::Gen;
use crate::types::*;

const COLS: usize = 352;
const ROWS: usize = 128;
const SEA: i32 = 52;

fn magnet_block(g: &mut Gen, c: i32, r: i32, w: i32, h: i32, red: bool) {
    g.rect(
        c,
        r,
        w,
        h,
        if red {
            tile::MAGNET_RED
        } else {
            tile::MAGNET_BLUE
        },
    );
}

/// A trolley that rolls to the first point while you are blue (-) and to the
/// second one while you are red (+)
fn pole_trolley(g: &mut Gen, blue: (i32, i32), red: (i32, i32)) {
    let at = |(c, r): (i32, i32)| (c as f32 * TS, r as f32 * TS);
    let ((x0, y0), (x1, y1)) = (at(blue), at(red));
    g.ferry(3, 1.0, FerryPath::Pole { x0, y0, x1, y1 });
}

fn kelp(g: &mut Gen, c: i32, floor: i32, height: i32) {
    for r in (floor - height)..floor {
        if g.get(c, r) == tile::WATER {
            g.set(c, r, tile::KELP);
        }
    }
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Magnet, COLS, ROWS, 314_159);
    g.w.water_row = SEA;
    g.w.hint = "West Dock • Y flips polarity (opposites attract), X pulse, ▼ in the air: quake"
        .to_string();

    for r in 0..(ROWS as i32) {
        g.w.tiles[r as usize * COLS] = tile::BEDROCK;
        g.w.tiles[r as usize * COLS + COLS - 1] = tile::BEDROCK;
    }
    for c in 0..COLS {
        g.w.tiles[(ROWS - 1) * COLS + c] = tile::BEDROCK;
    }
    // Mar abisal
    g.rect(1, SEA, COLS as i32 - 2, ROWS as i32 - SEA - 1, tile::WATER);

    // Lecho marino ondulado con la fosa en el centro
    for c in 1..(COLS as i32 - 1) {
        let cf = c as f32;
        let mut bed = 112.0 + (cf * 0.05).sin() * 4.0 + (cf * 0.13).cos() * 2.0;
        if (118..=172).contains(&c) {
            let t = ((c - 145) as f32 / 27.0).abs();
            bed = 124.0 - t * t * (124.0 - bed);
        }
        let bed = bed.round() as i32;
        for r in bed..(ROWS as i32 - 1) {
            g.set(c, r, if r == bed { tile::SAND } else { tile::STONE });
        }
    }

    // ------------------------------------------------------------------
    // Superficie: muelles, plataformas, fábrica
    // ------------------------------------------------------------------
    g.rect(1, 44, 62, 4, tile::METAL); // Muelle Oeste
    for c in [8, 24, 40, 56] {
        g.rect(c, 48, 2, SEA - 48 + 6, tile::PIPE); // pilotes
    }
    g.rect(68, 40, 10, 1, tile::METAL);
    g.rect(84, 36, 8, 1, tile::METAL);
    g.rect(96, 42, 36, 3, tile::METAL); // Plataforma Central (arena)
    g.rect(104, 45, 2, 12, tile::PIPE);
    g.rect(122, 45, 2, 12, tile::PIPE);
    g.rect(136, 38, 6, 1, tile::METAL);

    // Fábrica: caja de metal con pisos internos y conductos
    g.rect(146, 18, 56, 1, tile::METAL);
    g.rect(146, 19, 1, 27, tile::METAL);
    g.rect(201, 19, 1, 20, tile::METAL);
    g.rect(146, 46, 56, 2, tile::METAL);
    g.rect(147, 19, 54, 27, tile::AIR);
    g.rect(146, 41, 1, 5, tile::AIR); // puerta oeste
    g.rect(201, 39, 1, 7, tile::AIR); // puerta este
    g.rect(150, 38, 20, 1, tile::METAL);
    g.rect(176, 34, 22, 1, tile::METAL);
    g.rect(150, 30, 24, 1, tile::METAL);
    g.rect(178, 26, 20, 1, tile::METAL);
    g.rect(160, 22, 6, 1, tile::PIPE);
    for (c, r0, r1) in [(148, 30, 45), (199, 26, 45), (172, 22, 37)] {
        for r in r0..=r1 {
            if g.get(c, r) == tile::AIR {
                g.set(c, r, tile::VINE);
            }
        }
    }
    // Sala secreta sobre el techo de la fábrica, tras una grieta
    g.rect(186, 13, 14, 1, tile::METAL);
    g.rect(186, 14, 1, 4, tile::METAL);
    g.rect(199, 14, 1, 4, tile::METAL);
    g.rect(187, 14, 12, 4, tile::AIR);
    g.rect(190, 18, 3, 1, tile::CRACKED);
    g.secret(187, 14, 12, 4);
    g.rect(150, 44, 6, 2, tile::GLASS);

    g.rect(210, 40, 10, 1, tile::METAL);
    g.rect(226, 44, 8, 1, tile::METAL);
    g.rect(240, 40, 10, 1, tile::METAL);
    g.rect(256, 36, 8, 1, tile::METAL);
    g.rect(270, 42, 12, 1, tile::METAL);
    g.rect(290, 44, 61, 4, tile::METAL); // Muelle de Acero
    for c in [296, 312, 328, 344] {
        g.rect(c, 48, 2, SEA - 48 + 6, tile::PIPE);
    }
    // Escaleras de cadena desde el agua a los muelles
    for c in [62, 98, 130, 291] {
        for r in 44..(SEA + 4) {
            if !is_solid(g.get(c, r)) {
                g.set(c, r, tile::VINE);
            }
        }
    }
    for (c, r, w) in [(70, 50, 5), (160, 50, 6), (232, 50, 6), (280, 50, 5)] {
        g.rect(c, r, w, 1, tile::METAL);
    }

    // ------------------------------------------------------------------
    // Bóveda magnética del cielo
    // ------------------------------------------------------------------
    let sky: [(i32, i32, bool); 16] = [
        (30, 30, true),
        (44, 24, false),
        (58, 18, true),
        (74, 14, false),
        (90, 20, true),
        (106, 14, false),
        (122, 10, true),
        (138, 16, false),
        (214, 28, true),
        (228, 22, false),
        (242, 16, true),
        (256, 10, false),
        (270, 16, true),
        (284, 22, false),
        (300, 28, true),
        (316, 20, false),
    ];
    for (c, r, red) in sky {
        magnet_block(&mut g, c, r, 4, 2, red);
    }
    g.rect(118, 6, 12, 1, tile::METAL); // Bóveda Magnética
    g.rect(226, 5, 10, 1, tile::METAL);
    for c in 76..=90 {
        g.set(
            c,
            36,
            if c % 2 == 0 {
                tile::MAGNET_RED
            } else {
                tile::MAGNET_BLUE
            },
        );
    }

    // ------------------------------------------------------------------
    // Fondo marino: arrecifes, algas, laboratorio hundido, fosa
    // ------------------------------------------------------------------
    for (c, r, w) in [(14, 62, 22), (60, 70, 26), (180, 66, 24), (300, 64, 30)] {
        g.rect(c, r, w, 3, tile::CORAL);
        g.rect(c + 3, r + 3, w - 6, 2, tile::CORAL);
    }
    // Cueva de coral con grieta
    g.rect(318, 92, 24, 12, tile::CORAL);
    g.rect(320, 94, 20, 8, tile::WATER);
    g.rect(318, 97, 2, 3, tile::CRACKED);
    g.secret(320, 94, 20, 8);
    // Laboratorio hundido con bolsa de aire
    g.rect(226, 92, 44, 1, tile::METAL);
    g.rect(226, 93, 1, 14, tile::METAL);
    g.rect(269, 93, 1, 14, tile::METAL);
    g.rect(226, 107, 44, 2, tile::METAL);
    g.rect(227, 93, 42, 14, tile::AIR);
    g.rect(226, 101, 1, 6, tile::WATER); // compuerta oeste inundada
    g.rect(227, 101, 4, 6, tile::WATER);
    for c in (232..266).step_by(6) {
        g.rect(c, 92, 3, 1, tile::GLASS);
    }
    g.rect(236, 101, 10, 1, tile::METAL);
    g.rect(252, 97, 12, 1, tile::METAL);
    g.secret(231, 93, 38, 14);
    // Paredes de la fosa
    g.rect(116, 70, 3, 40, tile::STONE);
    g.rect(172, 70, 3, 40, tile::STONE);
    g.rect(112, 70, 7, 2, tile::CORAL);
    g.rect(172, 70, 7, 2, tile::CORAL);

    // Bosques de algas
    for c in (8..110).step_by(3) {
        let floor = g.floor_below(c, 90);
        kelp(&mut g, c, floor, 6 + (c % 7));
    }
    for c in (280..346).step_by(3) {
        let floor = g.floor_below(c, 90);
        kelp(&mut g, c, floor, 5 + (c % 9));
    }

    // Columnas de burbujas
    for (c, r, h) in [
        (30, 54, 56),
        (90, 54, 58),
        (144, 56, 66),
        (200, 54, 58),
        (276, 54, 56),
        (330, 54, 40),
    ] {
        g.zone(ZoneKind::Bubbles, c, r, 3, h, 0.45);
    }

    // ------------------------------------------------------------------
    // 3.50: pole trolleys, air bells and the old submarine
    // ------------------------------------------------------------------
    g.rect(52, 41, 4, 1, tile::PLANK);
    pole_trolley(&mut g, (57, 39), (70, 13));
    pole_trolley(&mut g, (79, 13), (113, 7));
    pole_trolley(&mut g, (205, 39), (222, 6));
    pole_trolley(&mut g, (221, 38), (235, 38));
    pole_trolley(&mut g, (283, 40), (305, 18));
    g.rect(309, 19, 6, 1, tile::METAL);
    g.rect(320, 16, 9, 1, tile::METAL);
    // Air bells: glass domes, open at the bottom
    for (c, r) in [(96, 80), (206, 92), (288, 86)] {
        g.rect(c, r, 8, 1, tile::GLASS);
        g.rect(c, r + 1, 1, 3, tile::GLASS);
        g.rect(c + 7, r + 1, 1, 3, tile::GLASS);
        g.rect(c + 1, r + 1, 6, 3, tile::AIR);
    }
    // The old submarine: in from below, through its open hatch
    g.rect(181, 76, 24, 1, tile::METAL);
    g.rect(179, 77, 28, 6, tile::METAL);
    g.rect(181, 83, 24, 1, tile::METAL);
    g.rect(181, 78, 24, 4, tile::AIR);
    g.rect(191, 82, 4, 2, tile::AIR);
    g.rect(190, 73, 6, 3, tile::METAL); // turret
    for c in [184, 188, 198, 202] {
        g.rect(c, 77, 2, 1, tile::GLASS);
    }

    // Superficie = el mar, salvo dentro de la fábrica (paredes de fondo bajo el techo)
    for c in 0..COLS {
        g.w.surface_row[c] = SEA as i16;
    }
    for c in 147..201 {
        g.w.surface_row[c] = 18;
    }
    for c in 187..199 {
        g.w.surface_row[c] = 13;
    }

    // ------------------------------------------------------------------
    // Santuarios, portal y guardián
    // ------------------------------------------------------------------
    g.shrine(12, 44, "WEST DOCK", tile::METAL);
    g.shrine(114, 42, "CENTRAL PLATFORM", tile::METAL);
    g.shrine(160, 38, "FACTORY", tile::METAL);
    g.shrine(330, 44, "STEEL DOCK", tile::METAL);
    g.shrine(26, 62, "HIGH REEF", tile::CORAL);
    g.shrine(258, 97, "SUNKEN LAB", tile::METAL);
    g.shrine(124, 6, "MAGNETIC VAULT", tile::METAL);
    g.portal_at_shrine(1);
    // Desafío de Combate (3.7): tres oleadas de enemigos del reino
    g.brawl("COMBAT DOCK", 304, 44, &[EnemyKind::Crab, EnemyKind::Drone, EnemyKind::Beetle]);
    g.guardian(
        GuardianKind::MagnetLeviathan,
        "LEVIATHAN CORE",
        114,
        41,
        58.0,
        16,
    );

    // ------------------------------------------------------------------
    // Habitantes y desafíos
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Robot,
        "UNIT R-0B",
        22,
        44,
        &[
            "BEEP. Welcome to the Magnetic Trench.",
            "Opposite poles attract. Equal ones launch you.",
            "Press Y touching a magnet of your color: jump!",
            "Bubbles refill your oxygen under the sea.",
            "BEEP. The Leviathan only hurts from the opposite pole.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "MECHANIC VOLTIA",
        34,
        44,
        &["Sparks! ▲ to buy spare parts."],
        &[
            (ShopKind::TreasureMap, 25),
            (ShopKind::PulseAmp, 35),
            (ShopKind::OrbMagnet, 40),
            (ShopKind::HeartContainer, 55),
            (ShopKind::DashTurbo, 70),
        ],
    );
    g.npc(
        NpcKind::Kid,
        "SPARKY",
        46,
        44,
        &[
            "There's something weird on the factory roof!",
            "They say there's a lab under the sea.",
            "You can't see anything in the abyssal trench... brrr!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Robot,
        "BEACON-9",
        340,
        44,
        &[
            "Sensor: coral cave with a crack to the southeast.",
            "Recommendation: Oxygen Tank before diving.",
        ],
        &[],
    );
    g.decor(DecorKind::Sign, 6, 44);
    g.decor(DecorKind::HouseB, 16, 44);
    g.decor(DecorKind::Antenna, 28, 44);
    g.decor(DecorKind::Tent, 36, 44);
    g.decor(DecorKind::Crane, 52, 44);
    g.decor(DecorKind::Crate, 58, 44);
    g.decor(DecorKind::Barrel, 60, 44);
    g.decor(DecorKind::Chimney, 156, 18);
    g.decor(DecorKind::Chimney, 192, 18);
    g.decor(DecorKind::Pillar, 100, 42);
    g.decor(DecorKind::Pillar, 128, 42);
    g.decor(DecorKind::Crane, 300, 44);
    g.decor(DecorKind::HouseA, 318, 44);
    g.decor(DecorKind::Lighthouse, 346, 44);
    g.decor(DecorKind::Crate, 306, 44);
    g.decor(DecorKind::Anchor, 336, 44);

    g.trial(
        "MAGNETIC RALLY",
        48,
        44,
        &[
            (32, 27),
            (46, 21),
            (60, 15),
            (76, 11),
            (92, 17),
            (108, 11),
            (124, 7),
            (140, 13),
        ],
        34,
    );
    g.trial(
        "ABYSSAL DIVE",
        308,
        44,
        &[
            (300, 58),
            (290, 70),
            (276, 82),
            (262, 88),
            (246, 98),
            (230, 104),
            (210, 96),
            (196, 84),
        ],
        34,
    );

    // ------------------------------------------------------------------
    // Fragmentos, mejoras, cofres, reliquias y orbes
    // ------------------------------------------------------------------
    g.fragment(76, 11, "Alpha Magnet");
    g.fragment(124, 4, "Magnetic Vault");
    g.fragment(190, 23, "Inside the Factory");
    g.fragment(72, 77, "Under the Coral Reef");
    g.fragment(248, 104, "Sunken Lab");
    g.fragment(145, 121, "Bottom of the Abyssal Trench");

    g.pickup(PickupKind::UpMagnetBoots, 86, 34, 0);
    g.pickup(PickupKind::UpOxygen, 22, 60, 0);

    g.pickup(PickupKind::Relic, 231, 3, 0);
    g.pickup(PickupKind::Relic, 330, 99, 0);
    g.pickup(PickupKind::Relic, 160, 110, 0);

    g.chest(196, 18, ChestLoot::HeartContainer, true);
    g.chest(122, 6, ChestLoot::Orbs(20), false);
    g.chest(84, 70, ChestLoot::Orbs(15), false);
    g.chest(262, 97, ChestLoot::HeartContainer, false);
    g.chest(138, 123, ChestLoot::Orbs(30), false);
    g.chest(338, 102, ChestLoot::Orbs(18), true);
    g.chest(320, 44, ChestLoot::Orbs(12), false);
    g.chest(192, 46, ChestLoot::Orbs(10), false);

    g.orbs(66, 38, 6, 2, 0);
    g.orb_arc(78, 34, 10, 3.0);
    g.orbs(100, 40, 14, 2, 0);
    g.orbs(152, 36, 8, 2, 0);
    g.orbs(178, 32, 10, 2, 0);
    g.orbs(152, 28, 10, 2, 0);
    g.orb_arc(204, 38, 12, 4.0);
    g.orb_arc(236, 38, 14, 4.0);
    g.orb_arc(262, 34, 14, 4.0);
    g.orbs(34, 28, 6, 4, -2);
    g.orbs(218, 26, 6, 4, -2);
    g.orbs(16, 70, 8, 3, 1);
    g.orbs(130, 80, 10, 0, 4);
    g.orbs(160, 80, 10, 0, 4);
    g.orbs(232, 98, 10, 3, 0);
    g.orbs(290, 72, 8, 3, 2);
    g.pickup(PickupKind::BigOrb, 124, 12, 0);
    g.pickup(PickupKind::BigOrb, 258, 8, 0);
    g.pickup(PickupKind::BigOrb, 170, 24, 0);
    g.pickup(PickupKind::BigOrb, 150, 118, 0);
    g.pickup(PickupKind::BigOrb, 328, 98, 0);
    g.pickup(PickupKind::BigOrb, 240, 95, 0);

    for (c, r) in [
        (18, 43),
        (110, 41),
        (180, 33),
        (310, 43),
        (244, 100),
        (64, 69),
    ] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }

    // ------------------------------------------------------------------
    // Enemigos
    // ------------------------------------------------------------------
    for (c, r) in [
        (50, 44),
        (110, 42),
        (160, 46),
        (188, 34),
        (300, 44),
        (324, 44),
        (244, 40),
    ] {
        g.enemy(EnemyKind::Crab, c, r, 1.0);
    }
    for (c, r) in [
        (60, 26),
        (100, 28),
        (150, 12),
        (220, 34),
        (264, 26),
        (310, 30),
        (180, 40),
    ] {
        g.enemy(EnemyKind::Drone, c, r, -1.0);
    }
    for (c, r) in [
        (44, 64),
        (88, 78),
        (138, 90),
        (196, 74),
        (248, 84),
        (310, 78),
        (150, 104),
    ] {
        g.enemy(EnemyKind::Jelly, c, r, 1.0);
    }
    for (c, r) in [
        (70, 88),
        (140, 116),
        (156, 100),
        (210, 102),
        (300, 96),
        (334, 70),
    ] {
        g.enemy(EnemyKind::Puffer, c, r, 1.0);
    }

    // ------------------------------------------------------------------
    // Barco hundido, buza, cajas de bloques y misión del engranaje
    // ------------------------------------------------------------------
    let bed = g.floor_below(54, 90);
    let deck = bed - 7;
    g.rect(40, deck, 29, 1, tile::ROOT);
    g.rect(40, deck, 1, bed - deck, tile::ROOT);
    g.rect(68, deck, 1, bed - deck, tile::ROOT);
    g.rect(40, bed - 1, 29, 1, tile::ROOT);
    g.rect(41, deck + 1, 27, bed - deck - 2, tile::WATER);
    g.rect(49, deck, 2, 1, tile::CRACKED);
    g.secret(41, deck + 1, 27, bed - deck - 2);
    g.decor(DecorKind::Mast, 58, deck);
    g.chest(62, bed - 1, ChestLoot::Orbs(35), true);
    g.pickup(PickupKind::BigOrb, 46, bed - 3, 0);
    g.pickup(PickupKind::BigOrb, 54, bed - 3, 0);
    let gear_floor = g.floor_below(80, 90);
    g.quest(
        0,
        "THE GOLDEN GEAR",
        80,
        gear_floor - 1,
        "R-0B: BEEP. I lost my GOLDEN GEAR on the seabed, next to a sunken ship. Will you look for it?",
        "R-0B: Look west on the seabed, near the sunken ship. The bubbles take you up fast.",
        "R-0B: BEEP BEEP! Systems at 100%. Thank you, human.",
    );
    g.npc(
        NpcKind::Sailor,
        "DIVER",
        18,
        62,
        &[
            "Hold ▲ or A in the bubbles: express elevator!",
            "Press A near the surface to jump out.",
            "Stuck? Put a magnet under your feet with the block button and press Y.",
            "A ship sank west of the seabed...",
        ],
        &[],
    );
    for (c, r) in [
        (20, 43),
        (60, 43),
        (100, 41),
        (234, 49),
        (282, 49),
        (40, 70),
        (150, 92),
        (250, 88),
        (320, 60),
        (90, 100),
    ] {
        if !is_solid(g.get(c, r)) {
            g.pickup(PickupKind::BlockCrate, c, r, 900);
        }
    }
    g.orbs(70, 76, 8, 2, 2);
    g.orbs(30, 90, 6, 2, 0);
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
        .push("With the block button you can build magnet bridges over the sea!");
    // ------------------------------------------------------------------
    // Ronda 5: Anguilas Eléctricas, Torretas de la fábrica y pesca en muelles
    // ------------------------------------------------------------------
    for (c, r) in [(100, 66), (120, 88), (230, 76), (280, 82)] {
        g.enemy(EnemyKind::Eel, c, r, 1.0);
    }
    for (c, r, dir) in [(172, 46, -1.0), (194, 34, -1.0), (316, 44, 1.0)] {
        g.enemy(EnemyKind::Turret, c, r, dir);
    }
    g.fishing_spot(61, 44, 1);
    g.fishing_spot(130, 42, 1);

    g.finish(0)
}
