// ============================================================================
// R-5 RELOJERÍA ETERNA (360 x 100): una ciudad-reloj donde el tiempo es la
// herramienta. X detiene el tiempo (péndulos, enemigos, disparos y cintas),
// Y crea un ECO: vuelves 2 s atrás y tu eco sigue pisando las placas que
// abren las compuertas. Jefe: el Gran Relojero (sólo cae si congelas el tiempo).
//
// 3.50: the city grew upwards. The Pendulum Tower is climbed on the hands of
// two giant dials (they turn, and X stops them), its bell loft leads to a walk
// over the rooftops of the clock houses, the workshop has a gallery with
// piston lifts, and a third dial climbs out of the dunes. Shrines, chests,
// gates, goals and villagers keep their place, number and order: old saves
// fit on this map as they are.
// ============================================================================

use super::Gen;
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 100;
const GROUND: i32 = 80;

/// 3.50: a clock house: brass roof, brick walls with lit windows and an arcade
/// at the bottom, open to the street.
fn clock_house(g: &mut Gen, c: i32, roof: i32, w: i32) {
    g.rect(c - 1, roof, w + 2, 1, tile::BRASS);
    g.rect(c, roof + 1, w, GROUND - 4 - roof, tile::BRICK);
    let mut r = roof + 4;
    while r < GROUND - 8 {
        for k in 0..w / 3 {
            g.rect(c + 1 + k * 3, r, 1, 2, tile::GLASS);
        }
        r += 5;
    }
}

/// Muro de ladrillo con una compuerta del tiempo de 3 casillas abajo.
fn gate_wall(g: &mut Gen, c: i32, top: i32, floor: i32, plates: &[(i32, i32)], need_all: bool) {
    g.rect(c, top, 1, floor - 3 - top, tile::BRICK);
    g.time_gate(plates, c, floor - 3, 3, need_all);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Clock, COLS, ROWS, 918_273);
    g.w.hint =
        "Clock Square • X STOPS time • Y makes an ECHO: you go back 2 s".to_string();

    // Suelo de la ciudad: latón arriba, ladrillo debajo, roca madre en los bordes
    g.rect(1, GROUND, COLS as i32 - 2, 1, tile::BRASS);
    g.rect(
        1,
        GROUND + 1,
        COLS as i32 - 2,
        ROWS as i32 - GROUND - 2,
        tile::BRICK,
    );
    // Marco de roca madre (3.11.1: antes `set` lo ignoraba y se podía caer fuera del mapa)
    g.frame();

    // ------------------------------------------------------------------
    // 1. Plaza del Reloj (inicio): fuente para pescar y sótano secreto
    // ------------------------------------------------------------------
    g.rect(44, GROUND, 6, 2, tile::WATER);
    g.rect(22, 76, 5, 1, tile::PLANK);
    g.rect(31, 73, 5, 1, tile::PLANK);
    g.rect(40, 75, 4, 1, tile::PLANK);
    g.rect(52, 76, 5, 1, tile::PLANK);
    g.rect(16, GROUND, 2, 1, tile::CRACKED);
    g.rect(14, 81, 10, 3, tile::AIR);
    g.secret(14, 81, 10, 3);
    // Compuerta de práctica: la placa está al lado
    gate_wall(&mut g, 63, 50, GROUND, &[(60, GROUND)], false);

    // ------------------------------------------------------------------
    // 2. Taller de Engranajes: cintas sobre pinchos y pasillo de péndulos
    // ------------------------------------------------------------------
    g.rect(72, GROUND, 28, 2, tile::AIR);
    g.rect(72, GROUND + 2, 28, 1, tile::SPIKES);
    g.rect(74, 77, 6, 1, tile::BELT_L);
    g.rect(83, 75, 6, 1, tile::BELT_R);
    g.rect(92, 77, 5, 1, tile::BELT_L);
    // Pasillo de péndulos (techo bajo: no se saltan, se esquivan o se congelan)
    g.rect(101, 75, 19, 1, tile::BRASS);
    g.rect(101, 60, 19, 15, tile::BRICK);
    // Primera compuerta del eco: la placa queda lejos (9 casillas)
    gate_wall(&mut g, 131, 40, GROUND, &[(122, GROUND)], false);

    // ------------------------------------------------------------------
    // 3. Torre del Péndulo: plataformas en zigzag, péndulos y cucús
    // ------------------------------------------------------------------
    g.rect(171, 40, 1, GROUND - 3 - 40, tile::BRICK);
    // Lower dial: from the ground up to the landing
    g.dial(147, 66, 11.0, 6, 3, 1500.0);
    g.rect(145, 66, 5, 1, tile::PLANK); // its hub, with a chest: drop from above
    g.rect(150, 54, 7, 1, tile::PLANK); // landing between the dials
    // Upper dial: it turns the other way, up to the bell loft
    g.dial(160, 44, 8.0, 4, 3, -1100.0);
    g.rect(140, 35, 20, 1, tile::PLANK);
    g.rect(163, 36, 7, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 4. Salón de los Ecos (subterráneo): puzles de placas y compuertas
    // ------------------------------------------------------------------
    g.rect(176, 86, 75, 10, tile::AIR);
    g.rect(176, 96, 75, 1, tile::BRASS);
    g.rect(176, GROUND, 3, 6, tile::AIR);
    g.rect(246, GROUND, 3, 6, tile::AIR);
    for r in GROUND..96 {
        g.set(178, r, tile::VINE);
        g.set(247, r, tile::VINE);
    }
    // Eco simple: placa a 10 casillas de la compuerta
    gate_wall(&mut g, 200, 86, 96, &[(190, 96)], false);
    // Eco doble: tú en una placa y tu eco en la otra
    gate_wall(&mut g, 230, 86, 96, &[(219, 96), (227, 96)], true);
    // Bodega secreta tras una pared agrietada
    g.rect(251, 93, 1, 3, tile::CRACKED);
    g.rect(252, 92, 6, 4, tile::AIR);
    g.secret(252, 92, 6, 4);

    // Balconies of the hall: the way over the enemies, and a view of the plates
    for (c, r, w) in [(193, 92, 4), (207, 92, 5), (214, 89, 6), (233, 92, 4), (239, 89, 6)] {
        g.rect(c, r, w, 1, tile::PLANK);
    }

    // ------------------------------------------------------------------
    // 4b. The Mainspring (3.50): a long tunnel under the tower, with belts,
    //     pistons and pendulums over the spikes, and its treasure at the end
    // ------------------------------------------------------------------
    g.rect(168, GROUND, 3, 8, tile::AIR);
    g.rect(106, 87, 65, 9, tile::AIR);
    g.rect(106, 96, 65, 1, tile::BRASS);
    for r in GROUND..96 {
        g.set(169, r, tile::VINE);
    }
    g.rect(147, 96, 14, 1, tile::AIR);
    g.rect(147, 97, 14, 1, tile::SPIKES);
    g.rect(150, 94, 4, 1, tile::BELT_L);
    g.rect(156, 93, 4, 1, tile::BELT_R);
    g.rect(122, 96, 16, 1, tile::AIR);
    g.rect(122, 97, 16, 1, tile::SPIKES);
    g.ferry_line(3, (134, 95), (123, 95), 420.0, 0.0);
    g.rect(140, 87, 5, 5, tile::BRICK); // a low pass, with a pendulum in it
    g.rect(106, 92, 6, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 5. Jardín de Arena: oasis, dunas y relojes de arena gigantes
    // ------------------------------------------------------------------
    g.rect(252, GROUND, 48, 1, tile::SAND);
    g.rect(270, GROUND, 6, 2, tile::WATER);
    // Dunes on the way out of the oasis
    g.rect(277, 79, 6, 1, tile::SAND);
    g.rect(291, 79, 8, 1, tile::SAND);
    g.rect(293, 78, 5, 1, tile::SAND);
    // The sun dial: ride it up to the ledge
    g.dial(284, 71, 5.5, 4, 3, 900.0);
    g.rect(283, 71, 3, 1, tile::PLANK);
    g.rect(288, 65, 7, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 6. Campanario del Gran Relojero (arena del jefe) con bóveda secreta
    // ------------------------------------------------------------------
    g.rect(302, 50, 1, GROUND - 3 - 50, tile::BRICK);
    g.rect(356, 50, 1, GROUND - 50, tile::BRICK);
    g.rect(309, 76, 5, 1, tile::PLANK);
    g.rect(345, 76, 5, 1, tile::PLANK);
    g.rect(320, 81, 12, 3, tile::AIR);
    g.rect(322, GROUND, 2, 1, tile::CRACKED);
    g.secret(320, 81, 12, 3);

    // ------------------------------------------------------------------
    // 7. The rooftops (3.50): clock houses you walk over, with an arcade
    //    under each one for the street
    // ------------------------------------------------------------------
    clock_house(&mut g, 181, 44, 11);
    clock_house(&mut g, 196, 50, 9);
    clock_house(&mut g, 231, 56, 11);

    g.compute_surface();

    // Floating pieces go after the surface is known: the sky shows under them
    g.rect(173, 40, 6, 1, tile::PLANK);
    g.rect(184, 44, 6, 1, tile::BELT_L);
    g.rect(192, 47, 3, 1, tile::PLANK);
    // The street between the houses is wide: a gondola crosses over it
    g.ferry_line(3, (206, 50), (227, 55), 520.0, 0.0);
    g.rect(243, 60, 4, 1, tile::PLANK);
    g.rect(249, 64, 4, 1, tile::PLANK);
    g.rect(255, 68, 5, 1, tile::PLANK);
    // Town: a stair of balconies up to the old belfry
    g.rect(37, 70, 5, 1, tile::PLANK);
    g.rect(29, 67, 6, 1, tile::PLANK);
    g.rect(36, 64, 5, 1, tile::PLANK);
    g.rect(43, 61, 12, 1, tile::BRASS);
    // Workshop gallery: two piston lifts over the spikes, up to the roof of
    // the pendulum hallway
    g.ferry_line(2, (90, 77), (90, 66), 300.0, 0.0);
    g.rect(80, 71, 5, 1, tile::PLANK);
    g.rect(75, 68, 4, 1, tile::PLANK);
    g.rect(93, 65, 5, 1, tile::PLANK);
    g.ferry_line(2, (99, 66), (99, 59), 260.0, 0.5);

    // ------------------------------------------------------------------
    // Santuarios, portal y guardián
    // ------------------------------------------------------------------
    g.shrine(10, GROUND, "CLOCK SQUARE", tile::BRASS);
    g.shrine(329, GROUND, "BELL TOWER", tile::BRASS);
    g.shrine(140, GROUND, "PENDULUM TOWER", tile::BRASS);
    g.shrine(186, 96, "HALL OF ECHOES", tile::BRASS);
    g.shrine(258, GROUND, "SAND GARDEN", tile::SAND);
    g.shrine(67, GROUND, "GEAR WORKSHOP", tile::BRASS);
    g.portal_at_shrine(1);
    // Desafío de Combate (3.7): tres oleadas de enemigos del reino
    g.brawl("GEAR RING", 216, 80, &[EnemyKind::Windup, EnemyKind::Bat, EnemyKind::Windup]);
    g.guardian(
        GuardianKind::ClockMaster,
        "GRAND CLOCKMAKER",
        329,
        74,
        56.0,
        12,
    );

    // Engranajes dorados (objetivos)
    g.fragment(86, 73, "On the Workshop's conveyor belt");
    g.fragment(117, 78, "At the end of the pendulum hallway");
    g.fragment(150, 33, "At the top of the Pendulum Tower");
    g.fragment(207, 94, "Behind the echo gate");
    g.fragment(240, 94, "Behind the two-plate gate");
    g.fragment(290, 64, "High up in the Sand Garden");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Habitantes, misión, tienda y desafíos
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Sage,
        "OLD CLOCKMAKER",
        19,
        GROUND,
        &[
            "Here, time obeys. Press X and everything stops for a few seconds.",
            "Frozen, enemies can't hurt you and the pendulums stand still.",
            "Press Y and you'll go back to where you were 2 seconds ago... but your echo stays!",
            "Your echo keeps standing on the golden plates. Use it to open faraway gates.",
            "The Grand Clockmaker only falls to the ground when time is stopped.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "CLOCKMAKER OWL",
        27,
        GROUND,
        &["Tick-tock! ▲ to buy."],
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
        "TICK",
        37,
        GROUND,
        &[
            "Step on the golden plate and the gate opens for a little while!",
            "If the plate is far: wait by the gate, run to the plate and press Y.",
            "The purple silhouette shows you where the echo will take you.",
        ],
        &[],
    );
    g.quest(
        2,
        "THE WIND-UP KEY",
        293,
        64,
        "TICK: I lost my soldier's wind-up key! I think it's up high in the Sand Garden.",
        "TICK: The key is at the very top of the Sand Garden. The belts help you climb!",
        "TICK: My key! My little soldier marches again! Here, this is for you.",
    );
    g.decor(DecorKind::Lamp, 14, GROUND);
    g.decor(DecorKind::Clock, 31, GROUND);
    g.decor(DecorKind::HouseA, 56, GROUND);
    g.decor(DecorKind::Sign, 59, GROUND);
    g.decor(DecorKind::Gear, 67, GROUND);
    g.decor(DecorKind::Barrel, 100, GROUND);
    g.decor(DecorKind::Clock, 160, GROUND);
    g.decor(DecorKind::Sign, 174, GROUND);
    g.decor(DecorKind::Gear, 196, 96);
    g.decor(DecorKind::Pillar, 215, 96);
    g.decor(DecorKind::Sign, 244, GROUND);
    g.decor(DecorKind::Flowers, 266, GROUND);
    g.decor(DecorKind::Bush, 279, 79);
    g.decor(DecorKind::Gear, 298, 79);
    g.decor(DecorKind::Pillar, 304, GROUND);
    g.decor(DecorKind::Statue, 316, GROUND);
    g.decor(DecorKind::Statue, 342, GROUND);
    g.decor(DecorKind::Pillar, 354, GROUND);

    g.trial(
        "SQUARE CLOCK",
        4,
        GROUND,
        &[(24, 74), (33, 71), (42, 73), (50, 72), (54, 74), (58, 77)],
        20,
    );
    g.trial(
        "PENDULUM STAIRS",
        164,
        GROUND,
        &[
            (157, 71),
            (157, 61),
            (147, 53),
            (153, 45),
            (160, 34),
            (149, 33),
        ],
        34,
    );

    // ------------------------------------------------------------------
    // Cofres, reliquias, orbes, pesca
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 19, 83, 0);
    g.pickup(PickupKind::Relic, 255, 95, 0);
    g.pickup(PickupKind::Relic, 326, 83, 0);

    g.chest(54, 76, ChestLoot::Orbs(15), false);
    g.chest(114, GROUND, ChestLoot::Orbs(15), false);
    g.chest(147, 66, ChestLoot::Orbs(12), false);
    g.chest(211, 96, ChestLoot::HeartContainer, false);
    g.chest(243, 96, ChestLoot::Orbs(25), false);
    g.chest(296, 78, ChestLoot::Orbs(18), false);
    g.chest(22, 84, ChestLoot::Orbs(30), true);
    g.chest(256, 96, ChestLoot::Orbs(30), true);
    g.chest(330, 84, ChestLoot::HeartContainer, true);

    g.orb_arc(20, 78, 10, 4.0);
    g.orbs(23, 75, 4, 1, 0);
    g.orbs(32, 72, 4, 1, 0);
    g.orb_arc(73, 76, 26, 6.0);
    g.orbs(103, 78, 14, 1, 0);
    g.orbs(137, 78, 10, 1, 0);
    g.orbs(148, 33, 12, 1, 0);
    g.orbs(180, 94, 8, 1, 0);
    g.orbs(203, 94, 10, 1, 0);
    g.orbs(232, 94, 10, 1, 0);
    g.orb_arc(260, 78, 10, 4.0);
    g.orbs(277, 77, 5, 1, 0);
    g.orb_arc(306, 78, 20, 5.0);
    for (c, r) in [
        (33, 70),
        (86, 70),
        (156, 33),
        (214, 92),
        (284, 69),
        (311, 74),
    ] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(12, 79), (142, 79), (188, 95), (262, 79), (334, 79)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(40, 79), (172, 79), (264, 79)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(42, GROUND, 1);
    g.fishing_spot(268, GROUND, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemigos
    // ------------------------------------------------------------------
    for c in [105, 110, 115] {
        g.enemy(EnemyKind::Pendulum, c, 77, 1.0);
    }
    for (c, r) in [(163, 60), (146, 46), (142, 94), (117, 90)] {
        g.enemy(EnemyKind::Pendulum, c, r, 1.0);
    }
    for (c, r) in [
        (68, GROUND),
        (108, GROUND),
        (184, 96),
        (212, 96),
        (238, 96),
        (281, 79),
        (114, 96),
    ] {
        g.enemy(EnemyKind::Windup, c, r, -1.0);
    }
    for (c, r, d) in [
        (136, 62, 1.0),
        (166, 50, -1.0),
        (205, 90, -1.0),
        (299, 74, -1.0),
    ] {
        g.enemy(EnemyKind::Cuckoo, c, r, d);
    }
    g.bat(195, 87);
    g.bat(222, 87);

    g.finish(0)
}
