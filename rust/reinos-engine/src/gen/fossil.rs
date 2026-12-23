// ============================================================================
// R-41 FOSSIL HOLLOW (350 x 72): a canyon full of bones, and caves under it.
//
//              mound                 arch                 terrace
//   Village ~~ [o  o] shrine  chime |||  shaft  ~~ [=burrow=]  BONE PIT  ~~ [o ridge o]  portal
//   ------------------------------------|   |--------------\________/--------
//                 burrow | gate o ~~ AMBER CAVES | burrow | o  treasure
//
// Tar pits are fourteen tiles wide and one deep: Nub wades them. Boulders need
// its charge, high ledges its leap; burrows and bone chimes need you on foot.
// ============================================================================

use super::beyond::*;
use super::Gen;
use crate::sim::fossil::{ARENA_L, ARENA_R, BONE_H, BONE_W, G};
use crate::types::*;

const COLS: usize = 350;
const ROWS: usize = 72;
const CANYON: i32 = 40;
const CAVES: i32 = 58;

fn boulder(g: &mut Gen, c: i32, top: i32, floor: i32) {
    g.rect(c, top, 2, floor - top, tile::BOULDER);
}

fn canyon(g: &mut Gen) {
    block(g, 1, 12, 8, CANYON);
    block(g, 344, 12, 348, CANYON);
    g.rect(31, CANYON, 4, 3, tile::WATER);
    sea(g, 84, 97, CANYON, 1);
    // The mound: two leaps up, or straight through its boulders
    block(g, 110, 28, 128, CANYON);
    g.rect(110, 36, 19, 4, tile::AIR);
    boulder(g, 114, 36, CANYON);
    boulder(g, 122, 36, CANYON);
    shelf(g, 105, 108, 34);
    // The rib arch: a chime over your head opens it
    block(g, 146, 18, 154, 29);
    g.rect(146, 30, 1, 3, WALL);
    lock(g, 146, 33, (150, 30, 151, 39));
    // More tar, and the terrace with a burrow right through it
    sea(g, 176, 189, CANYON, 1);
    block(g, 197, 33, 207, CANYON);
    g.rect(197, 39, 11, 1, tile::AIR);
    shelf(g, 201, 205, 27);
    // Old Bonehorn's pit, three rows down
    g.rect(ARENA_L, CANYON, ARENA_R - ARENA_L + 1, G - CANYON, tile::AIR);
    g.rect(ARENA_L, G, ARENA_R - ARENA_L + 1, 1, TOP);
    g.rect(279, CANYON, 4, 3, tile::WATER);
    // Past the pit: the last tar, and a ridge with a boulder in each mouth.
    // Its top is two leaps up from the far side
    sea(g, 288, 301, CANYON, 1);
    block(g, 306, 28, 326, CANYON);
    g.rect(306, 36, 21, 4, tile::AIR);
    boulder(g, 309, 36, CANYON);
    boulder(g, 322, 36, CANYON);
    shelf(g, 328, 331, 34);
}

fn amber_caves(g: &mut Gen) {
    room(g, 122, 50, 178, CAVES);
    // The shaft: Nub's leap takes you from ledge to ledge
    g.rect(160, CANYON, 5, 10, tile::AIR);
    plank(g, 160, 162, CANYON);
    shelf(g, 160, 161, 52);
    shelf(g, 163, 164, 46);
    // West: tar, a boulder and a chime, and a burrow at the very end
    sea(g, 139, 152, CAVES, 1);
    boulder(g, 134, 50, CAVES);
    g.rect(130, 50, 1, 2, WALL);
    lock(g, 130, 52, (126, 50, 127, 57));
    g.rect(114, 57, 8, 1, tile::AIR);
    room(g, 106, 54, 113, CAVES);
    // East: a burrow, and Nub again on the other side
    g.rect(179, 57, 7, 1, tile::AIR);
    room(g, 186, 50, 214, CAVES);
    boulder(g, 197, 50, CAVES);
    shelf(g, 206, 210, 52);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Fossil, COLS, ROWS, 4_141_414);
    g.w.hint = "Fossil Hollow • Y hops on Nub and leaps off, X throws a pebble (on Nub: charge)".to_string();

    ground(&mut g, CANYON);
    canyon(&mut g);
    amber_caves(&mut g);

    g.secret(110, 24, 19, 4);
    g.secret(199, 38, 7, 2);
    g.secret(201, 23, 5, 4);
    g.secret(106, 54, 8, 4);
    g.secret(199, 50, 16, 8);
    g.secret(306, 24, 21, 4);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(41, CANYON, "DIG CAMP", TOP);
    g.shrine(337, CANYON, "HATCHING GROUND", TOP);
    g.shrine(102, CANYON, "TAR FLATS", TOP);
    g.shrine(137, CANYON, "RIB CANYON", TOP);
    g.shrine(219, CANYON, "FERN TERRACE", TOP);
    g.shrine(170, CAVES, "AMBER CAVES", TOP);
    g.portal_at_shrine(1);

    g.brawl(
        "HATCHLING RUMBLE",
        20,
        CANYON,
        &[EnemyKind::Raptorling, EnemyKind::TarBlob, EnemyKind::Pterling, EnemyKind::Ammonite],
    );
    guardian(&mut g, GuardianKind::Bonehorn, "OLD BONEHORN", (ARENA_L + ARENA_R) / 2, G, BONE_W, BONE_H);

    // ------------------------------------------------------------------
    // 6 golden bones (goals)
    // ------------------------------------------------------------------
    g.fragment(119, 27, "On top of the mound: leap off Nub (Y) at the top of its jump");
    g.fragment(118, 38, "Inside the mound, between two boulders");
    g.fragment(202, 39, "In the burrow under the Fern Terrace: only on foot");
    g.fragment(203, 26, "On the highest ledge of the Fern Terrace");
    g.fragment(109, 57, "At the end of the west burrow of the Amber Caves");
    g.fragment(208, 51, "High up in the treasure room of the Amber Caves");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "PROFESSOR STRATA",
        48,
        CANYON,
        &[
            "Welcome to Fossil Hollow! Careful with your backpack, that egg is... oh! It hatched! It thinks you're its family.",
            "Press Y and Nub carries you. It runs fast, and the tar doesn't bother it one bit.",
            "On Nub, X is a charge: head down and through the boulders! Press Y again to hop off with a big leap.",
            "On foot you fit into the burrows, and X throws a pebble. Ring the bone chimes and their gates open for good.",
            "Old Bonehorn charges until its horns stick in the wall. That's when Nub should ram it!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "TROWEL",
        55,
        CANYON,
        &["Brushes, maps and slightly used fossils! ▲ to buy."],
        &SHOP,
    );
    g.npc(
        NpcKind::Kid,
        "LITTLE AMBER",
        71,
        CANYON,
        &[
            "Jump with Nub, and press Y right at the top. You go so high!",
            "If something hits you, Nub hides in its egg for a moment. It's okay, it always comes back out!",
            "Hold ▲ and press X to throw a pebble up. Ding!",
            "Nub can't fit in the burrows. It gets a little sad about it.",
        ],
        &[],
    );
    g.quest(
        2,
        "THE FIRST FEATHER",
        212,
        57,
        "LITTLE AMBER: They say there's a piece of amber with a feather inside, deep in the caves. I want to see it so much!",
        "LITTLE AMBER: East of the shrine of the Amber Caves there's a burrow. After it, call Nub and smash the boulder!",
        "LITTLE AMBER: Look, a real feather, from before there were birds! I'll never, ever lose it.",
    );

    g.decor(DecorKind::Sign, 81, CANYON);
    g.decor(DecorKind::HouseB, 63, CANYON);
    g.decor(DecorKind::RibArch, 13, CANYON);
    g.decor(DecorKind::FernTree, 37, CANYON);
    g.decor(DecorKind::DinoEgg, 67, CANYON);
    g.decor(DecorKind::FernTree, 77, CANYON);
    g.decor(DecorKind::DinoEgg, 113, 28);
    g.decor(DecorKind::FernTree, 125, 28);
    g.decor(DecorKind::RibArch, 132, CANYON);
    g.decor(DecorKind::FernTree, 157, CANYON);
    g.decor(DecorKind::RibArch, 171, CANYON);
    g.decor(DecorKind::FernTree, 199, 33);
    g.decor(DecorKind::DinoEgg, 212, CANYON);
    g.decor(DecorKind::FernTree, 226, CANYON);
    g.decor(DecorKind::RibArch, 156, CAVES);
    g.decor(DecorKind::DinoEgg, 192, CAVES);
    g.decor(DecorKind::RibArch, 202, CAVES);
    g.decor(DecorKind::FernTree, 276, CANYON);
    g.decor(DecorKind::RibArch, 316, CANYON);
    g.decor(DecorKind::FernTree, 311, 28);
    g.decor(DecorKind::DinoEgg, 323, 28);
    g.decor(DecorKind::DinoEgg, 342, CANYON);

    g.trial(
        "NUB'S GALLOP",
        167,
        CANYON,
        &[(173, 37), (179, 39), (186, 39), (192, 37), (195, 34)],
        20,
    );
    g.trial(
        "TAR TROT",
        155,
        CAVES,
        &[(151, 57), (145, 57), (139, 56), (137, 55)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 126, 27, 0);
    g.pickup(PickupKind::Relic, 204, 39, 0);
    g.pickup(PickupKind::Relic, 124, 57, 0);
    g.pickup(PickupKind::Relic, 106, 57, 0);
    g.pickup(PickupKind::Relic, 206, 51, 0);
    g.pickup(PickupKind::Relic, 308, 27, 0);

    g.chest(107, 34, ChestLoot::Orbs(15), false);
    g.chest(116, 28, ChestLoot::Orbs(20), false);
    g.chest(120, CANYON, ChestLoot::Orbs(20), false);
    g.chest(205, 27, ChestLoot::HeartContainer, false);
    g.chest(194, CAVES, ChestLoot::Orbs(25), false);
    g.chest(132, CAVES, ChestLoot::Orbs(25), false);
    g.chest(231, CANYON, ChestLoot::Orbs(20), false);
    g.chest(111, CAVES, ChestLoot::Orbs(30), true);
    g.chest(209, CAVES, ChestLoot::Orbs(30), true);
    g.chest(317, 28, ChestLoot::Orbs(30), false);

    g.orbs(86, 38, 10, 1, 0);
    g.orbs(116, 38, 5, 1, 0);
    g.orbs(118, 27, 6, 1, 0);
    g.orbs(140, 39, 5, 1, 0);
    g.orbs(178, 38, 10, 1, 0);
    g.orbs(198, 39, 4, 1, 0);
    g.orbs(205, 39, 3, 1, 0);
    g.orbs(141, 56, 10, 1, 0);
    g.orbs(180, 57, 6, 1, 0);
    g.orbs(200, 57, 6, 1, 0);
    g.orbs(222, 39, 5, 1, 0);
    g.orbs(290, 38, 10, 1, 0);
    g.orbs(313, 38, 6, 1, 0);

    for (c, r) in [(106, 31), (122, 25), (164, 43), (200, 31), (188, 55), (112, 56), (330, 31)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(80, 38), (130, 38), (173, 38), (228, 38), (136, 55), (276, 38), (304, 38)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(104, 38), (156, 38), (175, 56), (286, 38)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(29, CANYON, 1);
    g.fishing_spot(277, CANYON, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (none in the pit: its fight is a duel)
    // ------------------------------------------------------------------
    for (c, r) in [(143, CANYON), (170, CANYON), (194, CANYON), (190, CAVES), (333, CANYON)] {
        g.enemy(EnemyKind::Raptorling, c, r, -1.0);
    }
    for (c, r) in [(91, 34), (183, 33), (118, 23), (146, 53), (212, 30), (295, 33)] {
        g.enemy(EnemyKind::Pterling, c, r, -1.0);
    }
    for (c, r) in [(122, 28), (228, CANYON), (156, CAVES), (204, CAVES), (320, 28)] {
        g.enemy(EnemyKind::Ammonite, c, r, -1.0);
    }
    for (c, r) in [(107, CANYON), (174, CANYON), (163, CAVES), (176, CAVES), (208, CAVES)] {
        g.enemy(EnemyKind::TarBlob, c, r, -1.0);
    }

    g.finish(0)
}
