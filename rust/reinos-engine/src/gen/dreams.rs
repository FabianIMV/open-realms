// ============================================================================
// R-16 VALLE DE LOS SUEÑOS (360 x 100): un valle de almohadas bajo la luna.
// La Aldea de la Almohada, el Prado de las Ovejas (con la Madriguera de la
// Oveja), el Bosque de Pesadillas (con la Gruta de las Pesadillas), el
// Castillo de Almohadas (con la Alcoba de los Juguetes) y la Escalera de
// Nubes, el Lago de la Luna, el Jardín Dormido y la Alcoba del Insomne.
//  - X canta una CANCIÓN DE CUNA: duerme bichos sobre nubes sólidas y vuelve
//    flores las espinas de pesadilla.
//  - Y hace sonar el DESPERTADOR: si estás sobre un dormido, ¡despegas!
//  - Las almohadas rebotan más alto cuanto más alto caes.
// ============================================================================

use super::Gen;
use crate::sim::dreams::{ARENA_FLOOR, INSOMNIAC_ROW};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 100;
const GROUND: i32 = ARENA_FLOOR;

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Dreams, COLS, ROWS, 1_616_161);
    g.w.hint = "Pillow Village • X sings a LULLABY (puts bugs to sleep) • Y rings the ALARM • Pillows bounce!"
        .to_string();

    // Pasto, tierra, piedra y marco de roca madre
    let w = COLS as i32 - 2;
    g.rect(1, GROUND, w, 1, tile::GRASS);
    g.rect(1, GROUND + 1, w, 4, tile::DIRT);
    g.rect(1, 85, w, ROWS as i32 - 86, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Aldea de la Almohada: una cama elástica a la salida
    // ------------------------------------------------------------------
    g.rect(38, GROUND, 2, 1, tile::PILLOW);

    // ------------------------------------------------------------------
    // 2. Prado de las Ovejas: almohadas en el pasto y una columna alta que
    //    sólo se alcanza rebotando. La Madriguera de la Oveja, bajo el pasto
    //    (se baja por una enredadera).
    // ------------------------------------------------------------------
    g.rect(58, GROUND, 2, 1, tile::PILLOW);
    g.rect(66, GROUND, 3, 1, tile::PILLOW);
    g.rect(70, 74, 3, 1, tile::GRASS);
    g.rect(70, 75, 3, 5, tile::DIRT);
    // Madriguera de la Oveja (secreta)
    g.rect(86, 82, 9, 3, tile::AIR);
    for r in GROUND..=84 {
        g.set(88, r, tile::VINE);
    }
    g.secret(86, 82, 9, 3);

    // ------------------------------------------------------------------
    // 3. Bosque de Pesadillas: un muro de espinas que corta el camino y un
    //    foso de espinas demasiado ancho para saltarlo. Calmadas, son flores:
    //    con ▼ se baja por ellas a la Gruta de las Pesadillas.
    // ------------------------------------------------------------------
    g.rect(112, 73, 2, 7, tile::NIGHTMARE);
    g.rect(120, GROUND, 12, 2, tile::NIGHTMARE);
    g.rect(120, 82, 12, 5, tile::AIR);
    for r in 82..=86 {
        g.set(131, r, tile::VINE);
    }
    g.secret(120, 82, 12, 5);

    // ------------------------------------------------------------------
    // 4. Castillo de Almohadas: dos pisos. Una almohada adentro te sube por
    //    el hueco del piso. Tras un tapón de espinas, la Alcoba de los
    //    Juguetes. Afuera, la Escalera de Nubes sube hasta el techo.
    // ------------------------------------------------------------------
    g.rect(160, 68, 27, 1, tile::PILLOW);
    g.rect(160, 69, 1, 9, tile::PILLOW);
    g.rect(186, 69, 1, 11, tile::PILLOW);
    g.rect(161, 75, 25, 1, tile::PILLOW);
    g.rect(178, 75, 2, 1, tile::AIR);
    g.rect(178, GROUND, 2, 1, tile::PILLOW);
    // Tapón de espinas y Alcoba de los Juguetes (secreta)
    g.rect(186, 73, 1, 2, tile::NIGHTMARE);
    g.rect(186, 68, 9, 1, tile::BRICK);
    g.rect(194, 69, 1, 6, tile::BRICK);
    g.rect(187, 75, 8, 5, tile::BRICK);
    g.secret(187, 69, 7, 6);
    // Escalera de Nubes
    g.rect(150, 77, 2, 1, tile::CLOUD);
    g.rect(153, 74, 2, 1, tile::CLOUD);
    g.rect(156, 71, 2, 1, tile::CLOUD);

    // ------------------------------------------------------------------
    // 5. Lago de la Luna: una nube flota sobre el agua; se llega rebotando
    //    en la almohada de la orilla
    // ------------------------------------------------------------------
    g.rect(207, GROUND, 13, 3, tile::WATER);
    g.rect(203, GROUND, 2, 1, tile::PILLOW);
    g.rect(211, 74, 4, 1, tile::CLOUD);

    // ------------------------------------------------------------------
    // 6. Jardín Dormido: matas de espinas y una repisa alta (sólo se llega
    //    despegando desde un dormido con el despertador)
    // ------------------------------------------------------------------
    g.rect(240, 74, 13, 1, tile::BRICK);
    g.rect(256, 79, 2, 1, tile::NIGHTMARE);
    g.rect(264, 78, 1, 2, tile::NIGHTMARE);

    // ------------------------------------------------------------------
    // 7. Alcoba del Insomne (arena del guardián): dos flores para pisarlo
    //    desde arriba cuando duerme
    // ------------------------------------------------------------------
    g.rect(296, 68, 1, 10, tile::PILLOW);
    g.rect(306, 76, 4, 1, tile::DREAM_FLOWER);
    g.rect(334, 76, 4, 1, tile::DREAM_FLOWER);
    g.rect(348, 56, 11, 24, tile::BRICK);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Santuarios, portal, Desafío de Combate y guardián
    // ------------------------------------------------------------------
    g.shrine(10, GROUND, "PILLOW VILLAGE", tile::GRASS);
    g.shrine(341, GROUND, "INSOMNIAC'S BEDROOM", tile::GRASS);
    g.shrine(50, GROUND, "SHEEP MEADOW", tile::GRASS);
    g.shrine(104, GROUND, "NIGHTMARE WOODS", tile::GRASS);
    g.shrine(145, GROUND, "PILLOW CASTLE", tile::GRASS);
    g.shrine(226, GROUND, "MOON LAKE", tile::GRASS);
    g.portal_at_shrine(1);
    // Desafío de Combate: suelo firme en 271..=285 con aire libre encima
    g.brawl(
        "BATTLE CRADLE",
        278,
        GROUND,
        &[EnemyKind::DreamSheep, EnemyKind::Nightmare, EnemyKind::AlarmClock, EnemyKind::Bat],
    );
    g.guardian(GuardianKind::Insomniac, "THE INSOMNIAC", 322, GROUND, 72.0, 8);
    if let Some(b) = g.w.guardian.as_mut() {
        b.h = 64.0;
        b.y = INSOMNIAC_ROW as f32 * TS;
        b.home_y = b.y;
    }

    // ------------------------------------------------------------------
    // 6 Estrellas de Sueño (objetivos)
    // ------------------------------------------------------------------
    g.fragment(71, 73, "On the column in the Sheep Meadow (bounce!)");
    g.fragment(125, 86, "In the Nightmare Grotto, under the thorn pit");
    g.fragment(173, 67, "On the roof of the Pillow Castle");
    g.fragment(190, 74, "In the Toy Bedroom, behind the castle's thorns");
    g.fragment(212, 73, "On the cloud floating over Moon Lake");
    g.fragment(248, 73, "On the high shelf of the Sleeping Garden");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Habitantes, misión, tienda y desafíos de anillos
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "GRANDPA DOZE",
        16,
        GROUND,
        &[
            "Welcome to the Valley of Dreams! Everything here is sleepy... except the nightmares.",
            "X sings a lullaby: the note flies and the bug it touches falls asleep on a cloud. Hop on top!",
            "With ▲ or ▼ the note goes out diagonally. That's how you put flyers to sleep, and their cloud stays floating.",
            "Y rings the alarm: it wakes sleepers with a fright. If you're standing on one, it launches you into the air!",
            "Pillows give your fall back: the higher you fall, the higher you bounce. Hold ▼ to not bounce.",
            "Nightmare thorns prick. Sing to them and they turn into flowers. And the Insomniac only falls asleep when it yawns.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "MERCHANT MOONIE",
        22,
        GROUND,
        &["Warm milk, nightcaps and gear for dreaming! Well, only gear today. ▲ to buy."],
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
        "PAJAMITO",
        28,
        GROUND,
        &[
            "Did you know sleeping sheep are fluffy? And if an alarm rings, they fly off!",
            "Walking Alarm Clocks ring on their own. If you're on a sleeper near one... liftoff!",
            "There's a grotto under the Woods' thorn pit. You cross dream flowers with ▼.",
            "There's a wall with thorns in the Pillow Castle. What could be behind it?",
        ],
        &[],
    );
    g.quest(
        2,
        "THE TEDDY BEAR",
        170,
        74,
        "PAJAMITO: I can't sleep without my teddy! I left it on the top floor of the Pillow Castle. Can you bring it to me?",
        "PAJAMITO: It's on the top floor of the castle. The pillow inside takes you up through the gap.",
        "PAJAMITO: My teddy! Now I'll have sweet dreams for sure. Thank you!",
    );

    // Decoración del mundo (>= 12)
    // 3.33: the realm's cottage (▲ at its door walks in; see sim/home.rs)
    g.decor(DecorKind::HouseA, 35, GROUND);
    g.decor(DecorKind::NightLamp, 4, GROUND);
    g.decor(DecorKind::Sign, 7, GROUND);
    g.decor(DecorKind::Bed, 19, GROUND);
    g.decor(DecorKind::Bed, 25, GROUND);
    g.decor(DecorKind::ToyBlocks, 32, GROUND);
    g.decor(DecorKind::NightLamp, 44, GROUND);
    g.decor(DecorKind::ToyBlocks, 63, GROUND);
    g.decor(DecorKind::NightLamp, 100, GROUND);
    g.decor(DecorKind::ToyBlocks, 166, 75);
    g.decor(DecorKind::Bed, 182, GROUND);
    g.decor(DecorKind::NightLamp, 200, GROUND);
    g.decor(DecorKind::NightLamp, 231, GROUND);
    g.decor(DecorKind::ToyBlocks, 268, GROUND);
    g.decor(DecorKind::NightLamp, 292, GROUND);
    g.decor(DecorKind::Bed, 344, GROUND);

    // 2 Desafíos de anillos
    g.trial(
        "PILLOW RACE",
        3,
        GROUND,
        &[(8, 76), (14, 75), (20, 76), (26, 74), (31, 75), (35, 76)],
        20,
    );
    g.trial(
        "SHEEP FLIGHT",
        53,
        GROUND,
        &[(56, 76), (59, 73), (63, 75), (67, 72), (75, 73), (80, 76)],
        22,
    );

    // ------------------------------------------------------------------
    // Reliquias, cofres, orbes, bloques y pesca
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 92, 84, 0);
    g.pickup(PickupKind::Relic, 122, 86, 0);
    g.pickup(PickupKind::Relic, 183, 74, 0);
    g.pickup(PickupKind::Relic, 245, 73, 0);

    g.chest(40, GROUND, ChestLoot::Orbs(15), false);
    g.chest(98, GROUND, ChestLoot::Orbs(20), false);
    g.chest(140, GROUND, ChestLoot::Orbs(20), false);
    g.chest(164, 75, ChestLoot::HeartContainer, false);
    g.chest(198, GROUND, ChestLoot::Orbs(20), false);
    g.chest(236, GROUND, ChestLoot::Orbs(20), false);
    g.chest(251, 74, ChestLoot::Orbs(25), false);
    g.chest(290, GROUND, ChestLoot::Orbs(25), false);
    g.chest(91, 85, ChestLoot::Orbs(30), true);
    g.chest(128, 87, ChestLoot::Orbs(30), true);
    g.chest(192, 75, ChestLoot::Orbs(30), true);

    g.orb_arc(20, 78, 10, 4.0);
    g.orbs(57, 75, 4, 1, 0);
    g.orbs(66, 72, 3, 1, 0);
    g.orbs(76, 77, 5, 1, 0);
    g.orbs(87, 83, 6, 1, 0);
    g.orbs(108, 77, 3, 1, 0);
    g.orbs(121, 84, 9, 1, 0);
    g.orbs(150, 76, 2, 0, 0);
    g.orbs(153, 73, 2, 0, 0);
    g.orbs(156, 70, 2, 0, 0);
    g.orbs(163, 66, 8, 2, 0);
    g.orbs(166, 73, 6, 2, 0);
    g.orbs(206, 75, 5, 1, -1);
    g.orbs(241, 72, 6, 2, 0);
    g.orb_arc(268, 78, 8, 3.0);
    g.orb_arc(300, 78, 30, 4.0);

    for (c, r) in [(30, 74), (71, 70), (126, 84), (176, 73), (213, 71), (252, 71)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(12, 79), (52, 79), (106, 79), (147, 79), (228, 79), (338, 79)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(6, 79), (134, 79), (284, 79)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(205, GROUND, 1);
    g.fishing_spot(221, GROUND, -1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemigos (todos derrotables)
    // ------------------------------------------------------------------
    for (c, r) in [(56, GROUND), (78, GROUND), (95, GROUND), (170, GROUND), (238, GROUND), (246, GROUND)] {
        g.enemy(EnemyKind::DreamSheep, c, r, -1.0);
    }
    for (c, r) in [(116, 71), (136, 70), (158, 66), (214, 70), (244, 69), (286, 70)] {
        g.enemy(EnemyKind::Nightmare, c, r, 1.0);
    }
    for (c, r) in [(100, GROUND), (142, GROUND), (174, 75), (233, GROUND), (260, GROUND), (288, GROUND)] {
        g.enemy(EnemyKind::AlarmClock, c, r, -1.0);
    }
    g.bat(90, 83);
    g.bat(126, 84);

    g.finish(0)
}
