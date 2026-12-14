// ============================================================================
// R-19 PUERTO DE MAREAS (360 x 100): una bahía bajo la luna llena.
// La Aldea del Faro (en el acantilado), las Pozas de Marea (con la Roca de
// las Gaviotas), el Barco Hundido (con su bodega y su cofa), el Jardín de
// Coral (con la balsa del pozo y la Bóveda de Coral), la Cueva Marina (con
// la Gruta de las Perlas), el Muelle Viejo (con la Gruta de la Almeja), la
// Laguna de la Campana y el Embarcadero de los Pescadores.
//  - X sube la marea y Y la baja (baja, media y alta).
//  - Las balsas suben con el agua y las almejas gigantes se abren sumergidas.
// ============================================================================

use super::Gen;
use crate::sim::tides::{init_tides, ARENA_FLOOR, KING_H, KING_W};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 100;
/// Cima del acantilado (aldea y embarcadero) y fondo del mar
const CLIFF: i32 = 75;
const SEABED: i32 = 90;

/// Columna de roca de la fila `top` hasta el fondo del mar
fn column(g: &mut Gen, c: i32, top: i32, t: u8) {
    for r in top..SEABED {
        g.set(c, r, t);
    }
}

/// Montículo submarino con la cima plana en `top` de c0 a c1 y laderas en
/// escalones de 2 filas hasta el fondo
fn mound(g: &mut Gen, c0: i32, c1: i32, top: i32) {
    for c in c0..=c1 {
        column(g, c, top, tile::ROCK);
    }
    let mut k = 1;
    loop {
        let r = top + 2 * k;
        if r >= SEABED {
            break;
        }
        column(g, c0 - k, r, tile::ROCK);
        column(g, c1 + k, r, tile::ROCK);
        k += 1;
    }
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Tides, COLS, ROWS, 1_919_191);
    g.w.hint = "Lighthouse Village • X raises the TIDE • Y lowers it • Rafts float up with the water"
        .to_string();

    let w = COLS as i32 - 2;
    // Fondo del mar: arena y piedra
    g.rect(1, SEABED, w, 2, tile::SAND);
    g.rect(1, SEABED + 2, w, ROWS as i32 - SEABED - 3, tile::STONE);
    // Acantilado de la aldea (oeste) y del embarcadero (este)
    for (c0, c1) in [(1, 41), (298, w)] {
        g.rect(c0, CLIFF, c1 - c0 + 1, 1, tile::GRASS);
        g.rect(c0, CLIFF + 1, c1 - c0 + 1, 4, tile::DIRT);
        g.rect(c0, CLIFF + 5, c1 - c0 + 1, SEABED - CLIFF - 5, tile::STONE);
    }
    g.frame();

    // Escalera de piedra que baja del acantilado al mar (y la del este)
    for (k, top) in [77, 79, 81, 83, 85, 87, 88, 89].iter().enumerate() {
        column(&mut g, 42 + k as i32, *top, tile::ROCK);
        column(&mut g, 297 - k as i32, *top, tile::ROCK);
    }

    // ------------------------------------------------------------------
    // 1. Pozas de Marea: dos pozas hondas (con agua aunque baje la marea) y
    //    la Roca de las Gaviotas, que sólo se alcanza con marea alta.
    // ------------------------------------------------------------------
    for c0 in [53, 66] {
        g.rect(c0, SEABED, 5, 3, tile::AIR);
    }
    for c in 60..=62 {
        column(&mut g, c, 78, tile::ROCK);
    }

    // ------------------------------------------------------------------
    // 2. Barco Hundido: casco de madera con bodega (dos puertas al fondo del
    //    mar), cubierta, mástil, verga y cofa. Isla con santuario al lado.
    // ------------------------------------------------------------------
    mound(&mut g, 76, 80, 78);
    g.rect(86, 89, 27, 1, tile::HULL);
    for c in [86, 112] {
        g.rect(c, 83, 1, 4, tile::HULL);
    }
    g.rect(87, 83, 25, 1, tile::PLANK);
    // Camarote del capitán (secreto), al fondo de la bodega
    g.rect(105, 84, 1, 3, tile::HULL);
    g.secret(106, 84, 6, 5);
    g.rect(99, 75, 1, 8, tile::HULL);
    for c in 95..=103 {
        if c != 99 {
            g.set(c, 77, tile::PLANK);
        }
    }
    g.rect(96, 74, 7, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 3. Jardín de Coral: corales, la Bóveda de Coral (tras una almeja) y el
    //    pozo de la balsa, que sube con la marea hasta la Terraza de Coral.
    // ------------------------------------------------------------------
    g.rect(114, 84, 7, 1, tile::ROCK);
    g.rect(114, 85, 1, 5, tile::ROCK);
    g.rect(120, 85, 1, 3, tile::ROCK);
    g.set(120, 88, tile::CLAM);
    g.set(120, 89, tile::CLAM);
    g.w.clams.push((120, 88));
    g.w.clams.push((120, 89));
    for (c, top) in [(123, 87), (125, 86), (144, 87), (148, 86)] {
        column(&mut g, c, top, tile::CORAL);
    }
    g.rect(127, 72, 1, 15, tile::ROCK);
    g.rect(134, 79, 1, 8, tile::ROCK);
    g.w.rafts.push(Raft { c: 128, w: 6, top: 78, floor: 89, row: -1 });
    g.rect(135, 75, 8, 6, tile::ROCK);
    g.rect(135, 75, 8, 1, tile::CORAL);
    mound(&mut g, 152, 156, 78);

    // ------------------------------------------------------------------
    // 4. Cueva Marina: un peñón con un túnel al fondo del mar (seco con
    //    marea baja) y la Gruta de las Perlas, con aire arriba.
    // ------------------------------------------------------------------
    g.rect(163, 77, 38, 10, tile::ROCK);
    g.rect(172, 78, 9, 9, tile::AIR);
    g.secret(172, 78, 9, 12);

    // ------------------------------------------------------------------
    // 5. Muelle Viejo: un muelle de tablas y, debajo, la Gruta de la Almeja
    //    (su puerta sólo se abre bajo el agua).
    // ------------------------------------------------------------------
    g.rect(201, 77, 45, 1, tile::PLANK);
    // Tablones firmes del muelle (pesca y tótem del desafío)
    for c in [205, 216, 226] {
        g.set(c, 77, tile::HULL);
    }
    g.rect(222, 84, 11, 1, tile::ROCK);
    g.rect(222, 85, 1, 3, tile::ROCK);
    g.set(222, 88, tile::CLAM);
    g.set(222, 89, tile::CLAM);
    g.w.clams.push((222, 88));
    g.w.clams.push((222, 89));
    g.rect(232, 85, 1, 5, tile::ROCK);
    g.secret(223, 85, 9, 5);

    // ------------------------------------------------------------------
    // 6. Laguna de la Campana: la Roca de la Campana (montículo) y dos
    //    tablones para esperar sobre el agua.
    // ------------------------------------------------------------------
    mound(&mut g, 246, 254, 78);
    g.rect(268, 78, 5, 1, tile::PLANK);
    g.rect(280, 78, 5, 1, tile::PLANK);
    g.w.rafts.push(Raft { c: 274, w: 5, top: 78, floor: 89, row: -1 });
    // Escalón seco para el gong de la revancha, junto a la laguna
    column(&mut g, 259, 85, tile::ROCK);

    g.compute_surface();
    // La marea: casillas que cubre, balsas y almejas (con marea media)
    init_tides(&mut g.w);

    // ------------------------------------------------------------------
    // Santuarios, portal, Desafío de Combate y guardián
    // ------------------------------------------------------------------
    g.shrine(7, CLIFF, "LIGHTHOUSE VILLAGE", tile::GRASS);
    g.shrine(306, CLIFF, "FISHERS' WHARF", tile::GRASS);
    g.shrine(78, 78, "SHIPWRECK COVE", tile::ROCK);
    g.shrine(154, 78, "CORAL GARDEN", tile::ROCK);
    g.shrine(190, 77, "SEA CAVE", tile::ROCK);
    g.shrine(212, 77, "OLD PIER", tile::HULL);
    g.shrine(248, 78, "BELL LAGOON", tile::ROCK);
    g.portal_at_shrine(1);
    // Desafío de Combate: suelo firme en 315..=329 con aire libre encima
    g.brawl(
        "WHARF BRAWL",
        322,
        CLIFF,
        &[EnemyKind::Mudskipper, EnemyKind::Tidestar, EnemyKind::Sawfish, EnemyKind::Bat],
    );
    // Duerme en el fondo de su laguna
    g.guardian(GuardianKind::BellshellKing, "BELLSHELL KING", 270, ARENA_FLOOR, KING_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = KING_H;
        gd.y = ARENA_FLOOR as f32 * TS - KING_H;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Perlas Lunares (objetivos)
    // ------------------------------------------------------------------
    g.fragment(61, 76, "On top of Gull Rock (only with high tide)");
    g.fragment(101, 73, "In the crow's nest of the shipwreck");
    g.fragment(176, 81, "In the Pearl Grotto, inside the sea cave");
    g.fragment(227, 87, "In the Clam Grotto, under the old pier");
    g.fragment(139, 73, "On the Coral Terrace (ride the raft up)");
    g.fragment(108, 87, "In the hold of the shipwreck");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Habitantes, misión, tienda y desafíos de anillos
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "KEEPER BRINE",
        24,
        CLIFF,
        &[
            "Welcome to Tide Harbor, traveler! Here the moon lends you the tide.",
            "Press X to raise the tide one level and Y to lower it: low, mid and high.",
            "With low tide you can walk on the sea floor: the sea cave and the ship's hold dry up.",
            "With high tide you can swim up to the high rocks. Watch your air when you dive!",
            "Rafts float on the water. Stand on one and raise the tide: it lifts you up.",
            "The giant clams only open underwater. And the Bellshell King... he only fears dry sand.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "TRADER KELPIE",
        35,
        CLIFF,
        &["Fresh from the tide pools! Gear for divers. ▲ to buy."],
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
        "LITTLE PEBBLE",
        39,
        CLIFF,
        &[
            "Gull Rock is too high! Only with high tide can you swim up to its top.",
            "Sawfish get stranded when the tide goes out. Then they just flop around!",
            "Tidestars spin like saws underwater. On dry sand you can stomp them.",
            "There's a raft in the Coral Garden. Stand on it and raise the tide!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE SHIP IN A BOTTLE",
        55,
        92,
        "LITTLE PEBBLE: My grandpa's ship in a bottle fell into a tide pool! Can you bring it back to me?",
        "LITTLE PEBBLE: It's at the bottom of the first tide pool. Lower the tide to reach it!",
        "LITTLE PEBBLE: My ship in a bottle! Its tiny sailors can finally come home. Thank you!",
    );

    // Decoración del mundo (>= 12)
    // 3.33: the realm's cottage (▲ at its door walks in; see sim/home.rs)
    g.decor(DecorKind::HouseA, 14, CLIFF);
    g.decor(DecorKind::Sign, 3, CLIFF);
    g.decor(DecorKind::Lighthouse, 11, CLIFF);
    g.decor(DecorKind::NetRack, 20, CLIFF);
    g.decor(DecorKind::Lamp, 27, CLIFF);
    g.decor(DecorKind::Lamp, 33, CLIFF);
    g.decor(DecorKind::Buoy, 41, CLIFF);
    g.decor(DecorKind::Anchor, 90, 83);
    g.decor(DecorKind::Barrel, 155, 78);
    g.decor(DecorKind::Buoy, 204, 77);
    g.decor(DecorKind::Crate, 240, 77);
    g.decor(DecorKind::NetRack, 300, CLIFF);
    g.decor(DecorKind::Buoy, 311, CLIFF);
    g.decor(DecorKind::Barrel, 334, CLIFF);
    g.decor(DecorKind::HouseB, 341, CLIFF);
    g.decor(DecorKind::Lamp, 352, CLIFF);

    // 2 Desafíos de anillos
    g.trial(
        "BEACH SPRINT",
        3,
        CLIFF,
        &[(8, 71), (13, 70), (18, 71), (23, 69), (28, 70), (33, 71)],
        20,
    );
    g.trial(
        "PIER DASH",
        226,
        77,
        &[(221, 74), (217, 73), (213, 74), (209, 73), (205, 74), (202, 73)],
        20,
    );

    // ------------------------------------------------------------------
    // Reliquias, cofres, orbes, bloques y pesca
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 97, 73, 0);
    g.pickup(PickupKind::Relic, 57, 92, 0);
    g.pickup(PickupKind::Relic, 117, 88, 0);
    g.pickup(PickupKind::Relic, 196, 88, 0);

    g.chest(37, CLIFF, ChestLoot::Orbs(15), false);
    g.chest(68, 93, ChestLoot::Orbs(20), false);
    g.chest(102, 89, ChestLoot::Orbs(20), false);
    g.chest(141, 75, ChestLoot::Orbs(20), false);
    g.chest(118, 90, ChestLoot::HeartContainer, false);
    g.chest(253, 78, ChestLoot::Orbs(20), false);
    g.chest(347, CLIFF, ChestLoot::Orbs(25), false);
    g.chest(110, 89, ChestLoot::Orbs(30), true);
    g.chest(178, 90, ChestLoot::Orbs(30), true);
    g.chest(229, 90, ChestLoot::Orbs(30), true);

    g.orb_arc(50, 84, 16, 3.0);
    g.orbs(44, 76, 6, 1, 1);
    g.orbs(52, 88, 8, 1, 0);
    g.orbs(64, 80, 8, 1, 0);
    g.orbs(88, 81, 10, 1, 0);
    g.orbs(88, 87, 6, 1, 0);
    g.orbs(115, 81, 10, 1, 0);
    g.orbs(129, 76, 4, 1, 0);
    g.orbs(159, 80, 3, 1, 0);
    g.orbs(165, 88, 6, 1, 0);
    g.orbs(183, 88, 14, 1, 0);
    g.orbs(203, 75, 14, 1, 0);
    g.orbs(234, 82, 6, 1, 0);
    g.orbs(262, 82, 10, 1, 0);
    g.orbs(275, 88, 10, 1, 0);
    g.orb_arc(300, 73, 50, 3.0);

    for (c, r) in [(30, 70), (58, 82), (99, 71), (139, 82), (176, 79), (276, 76)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(12, 74), (78, 76), (154, 76), (212, 76), (248, 76), (355, 74)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(22, 74), (190, 76), (318, 74)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(205, 77, 1);
    g.fishing_spot(216, 77, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemigos (todos derrotables; el primer dorado es un saltarín)
    // ------------------------------------------------------------------
    for (c, r) in [(51, SEABED), (64, SEABED), (89, 89), (162, SEABED), (205, SEABED)] {
        g.enemy(EnemyKind::Mudskipper, c, r, 1.0);
    }
    for (c, r) in [(59, SEABED), (124, SEABED), (140, SEABED), (185, SEABED), (237, SEABED)] {
        g.enemy(EnemyKind::Tidestar, c, r, -1.0);
    }
    for (c, r) in [(68, 88), (100, 88), (138, 87), (210, 86), (236, 86)] {
        g.enemy(EnemyKind::Sawfish, c, r, 1.0);
    }

    g.finish(0)
}
