// ============================================================================
// R-33 GEARWORK FOUNDRY (360 x 90): a clanking ironworks. Smelter's Row (the
// quench tank, the gantry and the Boiler Bunk) ends at a gear gate; then the
// Molten Gap (two arms make a bridge only if you hold one of them), the
// Stair Press (three arms make a staircase to the girder), the Twin Gaps
// (the floor jams one gear, you hold the other) and a long arm, Rivet Row
// (a girder over two arms), the Brass Colossus's forge with the great arm
// overhead, and the Cooling Yard with its pond.
//  - X turns every gear a quarter turn left, Y right. Arms are solid.
//  - An arm can't swing through you or anything solid: that gear jams while
//    the others turn.
// ============================================================================

use super::Gen;
use crate::sim::foundry::{ARENA_L, ARENA_R, COLOSSUS_H, COLOSSUS_W, G};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;

/// A rotor: a hub at (c, r) and an arm `len` cells long pointing `dir`
/// (0 north, 1 east, 2 south, 3 west)
fn rotor(g: &mut Gen, c: i32, r: i32, len: i32, dir: u8) {
    g.set(c, r, tile::HUB);
    let rot = Rotor { c, r, len, dir };
    for (cc, rr) in rot.cells(dir) {
        if g.get(cc, rr) == tile::AIR {
            g.set(cc, rr, tile::ARM);
        }
    }
    g.w.rotors.push(rot);
}

/// A pit of molten metal from column c0 to c1
fn molten(g: &mut Gen, c0: i32, c1: i32) {
    g.rect(c0, G, c1 - c0 + 1, 3, tile::LAVA);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Foundry, COLS, ROWS, 3_333_333);
    g.w.hint = "Smelter's Row • X turns every gear left, Y right • stand in an arm's way to hold its gear".to_string();

    let w = COLS as i32 - 2;
    // Iron floor plates, brick under them and rock deeper down
    g.rect(1, G, w, 1, tile::FOUNDRY_FLOOR);
    g.rect(1, G + 1, w, 4, tile::FOUNDRY_WALL);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Smelter's Row: the quench tank, the gantry (a secret above it) and
    //    the gear gate at the end of the row
    // ------------------------------------------------------------------
    g.rect(40, G, 4, 3, tile::WATER);
    g.rect(46, 72, 2, 2, tile::FOUNDRY_FLOOR);
    g.rect(48, 69, 4, 1, tile::PLANK);
    g.secret(48, 66, 4, 3);
    g.rect(56, 58, 1, 12, tile::FOUNDRY_WALL);
    rotor(&mut g, 56, 70, 3, 2);

    // ------------------------------------------------------------------
    // 2. The Molten Gap: two arms make a bridge, but they always turn
    //    together; stand on the west hub to hold it while the east one turns
    // ------------------------------------------------------------------
    molten(&mut g, 66, 77);
    rotor(&mut g, 65, 73, 6, 0);
    rotor(&mut g, 78, 73, 6, 0);

    // ------------------------------------------------------------------
    // 3. The Stair Press: three arms make a staircase up to the girder
    // ------------------------------------------------------------------
    rotor(&mut g, 114, 71, 3, 0);
    rotor(&mut g, 120, 68, 3, 2);
    rotor(&mut g, 114, 65, 3, 0);
    g.rect(117, 62, 7, 1, tile::PLANK);
    g.secret(117, 59, 6, 3);

    // ------------------------------------------------------------------
    // 4. The Twin Gaps: the floor jams one gear, you hold the other; then a
    //    long arm reaches across the third pit
    // ------------------------------------------------------------------
    molten(&mut g, 150, 161);
    rotor(&mut g, 149, 73, 6, 3);
    rotor(&mut g, 162, 73, 6, 1);
    molten(&mut g, 175, 186);
    rotor(&mut g, 174, 73, 12, 0);

    // ------------------------------------------------------------------
    // 5. Rivet Row: two arms up to a girder
    // ------------------------------------------------------------------
    rotor(&mut g, 215, 71, 4, 0);
    rotor(&mut g, 221, 68, 4, 0);
    g.rect(212, 65, 6, 1, tile::PLANK);
    g.secret(212, 62, 6, 3);

    // ------------------------------------------------------------------
    // 6. The Colossus's forge: the great arm hangs over the middle
    // ------------------------------------------------------------------
    rotor(&mut g, (ARENA_L + ARENA_R) / 2, 64, 7, 1);

    // ------------------------------------------------------------------
    // 7. The Cooling Yard: a pond
    // ------------------------------------------------------------------
    g.rect(330, G, 5, 3, tile::WATER);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(6, G, "SMELTER'S ROW", tile::FOUNDRY_FLOOR);
    g.shrine(315, G, "THE COOLING YARD", tile::FOUNDRY_FLOOR);
    g.shrine(88, G, "MOLTEN GAP", tile::FOUNDRY_FLOOR);
    g.shrine(104, G, "STAIR PRESS", tile::FOUNDRY_FLOOR);
    g.shrine(192, G, "TWIN GAPS", tile::FOUNDRY_FLOOR);
    g.shrine(240, G, "RIVET ROW", tile::FOUNDRY_FLOOR);
    g.portal_at_shrine(1);
    // Combat Challenge: firm plates in 339..=353 with open air above
    g.brawl(
        "FURNACE BRAWL",
        346,
        G,
        &[EnemyKind::SparkMite, EnemyKind::CogCrab, EnemyKind::SteamImp, EnemyKind::Bat],
    );
    g.guardian(GuardianKind::BrassColossus, "BRASS COLOSSUS", 270, G, COLOSSUS_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = COLOSSUS_H;
        gd.y = G as f32 * TS - COLOSSUS_H;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Brass Cogs (goals)
    // ------------------------------------------------------------------
    g.fragment(50, 68, "On the gantry above Smelter's Row");
    g.fragment(71, 71, "Over the Molten Gap");
    g.fragment(121, 61, "On the girder of the Stair Press");
    g.fragment(155, 71, "Over the first of the Twin Gaps");
    g.fragment(180, 71, "Over the pit of the long arm");
    g.fragment(215, 64, "On the girder of Rivet Row");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "FOREMAN BRASSICA",
        18,
        G,
        &[
            "Welcome to the Foundry, kid! Every gear in this place is linked to every other. Turn one, you turn them all.",
            "X turns every gear a quarter turn to the left, Y to the right. The iron arms are solid: bridges, steps, gates.",
            "An arm can't swing through you. Stand in its way, or right on its hub, and that gear jams while the rest keep turning.",
            "Anything solid jams an arm too: the floor, a wall, even one of your crates.",
            "The Brass Colossus guards the forge. Stomps just clang off its armour... but the great arm over the forge could knock some sense into it.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "WIDGET",
        26,
        G,
        &["Bolts, springs and hot cocoa from the boiler! ▲ to buy."],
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
        "LITTLE SPROCKET",
        33,
        G,
        &[
            "The gate at the end of the row is a gear arm. Turn the gears and it swings open!",
            "At the Molten Gap the two arms never point the same way... unless you stand on one of the hubs!",
            "A gear arm sweeping past knocks the critters right over. Clang!",
            "When an arm hits the floor it just jams. That can be handy!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE GOLDEN WRENCH",
        122,
        61,
        "LITTLE SPROCKET: My golden wrench flew up onto the girder of the Stair Press! Can you get it back?",
        "LITTLE SPROCKET: Turn the gears so the arms make a staircase up to the girder!",
        "LITTLE SPROCKET: My golden wrench! Now I can tighten every bolt in the Foundry. Thanks!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 12, G);
    g.decor(DecorKind::Furnace, 22, G);
    g.decor(DecorKind::Anvil, 37, G);
    g.decor(DecorKind::GearPile, 51, G);
    g.decor(DecorKind::SteamPipe, 60, G);
    g.decor(DecorKind::Furnace, 96, G);
    g.decor(DecorKind::GearPile, 130, G);
    g.decor(DecorKind::SteamPipe, 200, G);
    g.decor(DecorKind::Anvil, 228, G);
    g.decor(DecorKind::Furnace, 262, G);
    g.decor(DecorKind::GearPile, 306, G);
    g.decor(DecorKind::SteamPipe, 322, G);
    g.decor(DecorKind::Anvil, 338, G);
    g.decor(DecorKind::Furnace, 356, G);

    // 2 ring trials
    g.trial(
        "FURNACE DASH",
        3,
        G,
        &[(8, 71), (13, 70), (18, 71), (23, 69), (28, 70), (33, 71)],
        20,
    );
    g.trial(
        "RIVET RUN",
        246,
        G,
        &[(248, 72), (250, 70), (252, 69), (254, 70), (256, 72), (257, 73)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 49, 68, 0);
    g.pickup(PickupKind::Relic, 119, 61, 0);
    g.pickup(PickupKind::Relic, 213, 64, 0);
    g.pickup(PickupKind::Relic, 100, 73, 0);
    g.pickup(PickupKind::Relic, 352, 73, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(84, G, ChestLoot::Orbs(20), false);
    g.chest(108, G, ChestLoot::Orbs(20), false);
    g.chest(123, 62, ChestLoot::Orbs(25), false);
    g.chest(140, G, ChestLoot::Orbs(25), false);
    g.chest(190, G, ChestLoot::HeartContainer, false);
    g.chest(312, G, ChestLoot::Orbs(25), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(216, 65, ChestLoot::Orbs(30), true);

    g.orbs(46, 71, 2, 1, 0);
    g.orbs(48, 68, 4, 1, 0);
    g.orbs(66, 72, 4, 1, 0);
    g.orbs(73, 72, 4, 1, 0);
    g.orbs(115, 70, 3, 1, 0);
    g.orbs(117, 67, 3, 1, 0);
    g.orbs(115, 64, 3, 1, 0);
    g.orbs(150, 72, 4, 1, 0);
    g.orbs(157, 72, 4, 1, 0);
    g.orbs(176, 72, 4, 1, 0);
    g.orbs(182, 72, 4, 1, 0);
    g.orbs(216, 70, 4, 1, 0);
    g.orbs(217, 67, 4, 1, 0);
    g.orb_arc(262, 72, 8, 2.0);
    g.orb_arc(286, 72, 8, 2.0);
    g.orbs(318, 73, 10, 1, 0);
    g.orb_arc(330, 72, 5, 1.5);

    for (c, r) in [(24, 72), (72, 70), (122, 60), (156, 70), (218, 63), (326, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(52, 72), (86, 72), (110, 72), (165, 72), (198, 72), (318, 72)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(45, 72), (142, 72), (310, 72)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(38, G, 1);
    g.fishing_spot(328, G, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for (c, r) in [(98, G), (138, G), (205, G), (232, G), (320, G)] {
        g.enemy(EnemyKind::SparkMite, c, r, -1.0);
    }
    for (c, r) in [(92, G), (127, G), (196, G), (309, G)] {
        g.enemy(EnemyKind::CogCrab, c, r, -1.0);
    }
    for (c, r) in [(108, 62), (168, 62), (226, 60), (340, 64)] {
        g.enemy(EnemyKind::SteamImp, c, r, -1.0);
    }
    for (c, r) in [(94, 64), (134, 60), (203, 62), (250, 60)] {
        g.enemy(EnemyKind::RivetBat, c, r, 1.0);
    }

    g.finish(0)
}
