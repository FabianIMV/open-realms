// ============================================================================
// R-27 CORRUPTED CARTRIDGE (380 x 90): inside a damaged game cartridge. The
// Debug Room (the village, with the hidden debug menu floating over it),
// the Static Plains and their static pits, the Palette Swamp, the Overflow
// Stairs (the same ledge over and over, each one too high to jump), the Dead
// Pixel Cave with its corrupted gates, the Checksum Vault where the
// Fragmented Sprite blinks around its altar, and the credits at the end.
//  - Y copies the data block in front of you; X pastes a copy of it.
//  - Data bricks bridge the static pits, bounce bytes spring you up the
//    Overflow Stairs and heavy bytes press the byte plates that open the
//    corrupted gates.
// ============================================================================

use super::Gen;
use crate::sim::cartridge::{
    ALTAR_C, ARENA_FLOOR, ARENA_L, ARENA_R, ARENA_TOP, CAVE_L, CAVE_R, CAVE_TOP, DEBUG_MENU, G, SPRITE_HP, SPRITE_SIZE,
};
use crate::types::*;

const COLS: usize = 380;
const ROWS: usize = 90;
/// Tops of the three Overflow Stairs ledges (the last one is the plateau)
const LEDGE1: i32 = 68;
const LEDGE2: i32 = 62;
const PLATEAU: i32 = 56;
/// The top of the dead-pixel mass over the cave and the vault
const MASS_TOP: i32 = 44;

/// A pit of static: columns c0..=c1, four rows deep
fn static_pit(g: &mut Gen, c0: i32, c1: i32) {
    g.rect(c0, G, c1 - c0 + 1, 4, tile::STATIC);
}

/// A byte plate on the floor at column `pc` that opens the corrupted gate
/// standing in column `gc` (from the cave's top down to the floor)
fn plate_and_gate(g: &mut Gen, pc: i32, gc: i32) {
    g.set(pc, G, tile::BYTE_PLATE);
    g.rect(gc, CAVE_TOP, 1, G - CAVE_TOP, tile::GLITCH_GATE);
    g.w.byte_links.push([pc, G, gc, CAVE_TOP]);
}

/// A checker slime and the twin it splits off when stomped (asleep until then)
fn slime(g: &mut Gen, c: i32) {
    g.enemy(EnemyKind::CheckerSlime, c, G, -1.0);
    let parent = g.w.enemies.len() - 1;
    g.enemy(EnemyKind::CheckerSlime, c, G, 1.0);
    let twin = g.w.enemies.len() - 1;
    if let Some(e) = g.w.enemies.last_mut() {
        e.alive = false;
        e.respawn_timer = i32::MAX;
        e.state = 1;
    }
    g.w.slime_twins.push((parent, twin));
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Cartridge, COLS, ROWS, 2_727_272);
    g.w.hint = "Debug Room • Y copies a data block • X pastes a copy of it".to_string();

    let w = COLS as i32 - 2;
    // Static sky, glitched ground and a deep layer of plain stone under it
    g.rect(1, G, w, 1, tile::GLITCH_GROUND);
    g.rect(1, G + 1, w, ROWS as i32 - G - 2, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. The Debug Room (the village). A shelf of sample data blocks, and
    //    high over it the hidden debug menu: bounce up there with a byte
    // ------------------------------------------------------------------
    g.set(29, G - 1, tile::DATA_BRICK);
    g.set(31, G - 1, tile::BOUNCE_BYTE);
    g.set(33, G - 1, tile::HEAVY_BYTE);
    let (mc, mr, mw, mh) = DEBUG_MENU;
    g.rect(mc - 1, mr - 1, mw + 2, 1, tile::MISSING);
    g.rect(mc - 1, mr + mh, mw + 2, 1, tile::MISSING);
    g.rect(mc + mw, mr - 1, 1, mh + 2, tile::MISSING);
    g.secret(mc, mr, mw, mh);

    // ------------------------------------------------------------------
    // 2. The Static Plains: three pits of static too wide to jump. Bridge
    //    them with pasted data bricks. A loose tile fragment floats high
    //    over the plain (bounce up to it)
    // ------------------------------------------------------------------
    g.set(58, G - 1, tile::DATA_BRICK);
    static_pit(&mut g, 62, 71);
    static_pit(&mut g, 88, 99);
    g.rect(104, 66, 5, 1, tile::PLANK);
    static_pit(&mut g, 112, 121);

    // ------------------------------------------------------------------
    // 3. The Palette Swamp: pools of mismatched colour, a sunken grotto and
    //    a missing-texture island
    // ------------------------------------------------------------------
    g.rect(140, G, 10, 4, tile::WATER);
    g.rect(150, 76, 4, 2, tile::WATER);
    g.secret(150, 76, 4, 2);
    g.rect(157, 70, 3, 1, tile::MISSING);
    g.rect(165, G, 12, 4, tile::WATER);
    g.rect(169, 71, 3, 7, tile::MISSING);

    // ------------------------------------------------------------------
    // 4. The Overflow Stairs: the same ledge, overflowing upwards, each one
    //    six rows over the last. Paste a bounce byte at the foot of each.
    //    A hidden alcove in the plateau's side
    // ------------------------------------------------------------------
    g.rect(203, LEDGE1, 10, G - LEDGE1, tile::MISSING);
    g.rect(213, LEDGE2, 10, G - LEDGE2, tile::MISSING);
    g.rect(223, PLATEAU, 18, G - PLATEAU, tile::MISSING);
    for (c0, n, top) in [(203, 10, LEDGE1), (213, 10, LEDGE2), (223, 18, PLATEAU)] {
        g.rect(c0, top, n, 1, tile::GLITCH_GROUND);
    }
    g.set(236, PLATEAU - 1, tile::HEAVY_BYTE);
    g.rect(223, LEDGE2 - 2, 6, 2, tile::AIR);
    g.secret(223, LEDGE2 - 2, 6, 2);
    // The cave's back pocket, dug into the plateau at floor level
    g.rect(236, G - 4, 5, 4, tile::AIR);
    g.secret(236, G - 4, 5, 4);

    // ------------------------------------------------------------------
    // 5. The Dead Pixel Cave: a shaft drops from the plateau into a long
    //    dark cave under a slab of dead pixels. A corrupted gate halfway,
    //    another one into the vault
    // ------------------------------------------------------------------
    g.rect(244, MASS_TOP, CAVE_R - 243, CAVE_TOP - MASS_TOP, tile::STONE);
    g.rect(244, MASS_TOP, CAVE_R - 243, 1, tile::MISSING);
    g.rect(CAVE_L, PLATEAU, 3, CAVE_TOP - PLATEAU, tile::AIR);
    plate_and_gate(&mut g, 264, 268);
    plate_and_gate(&mut g, 297, 301);

    // ------------------------------------------------------------------
    // 6. The Checksum Vault (the arena) and 7. the credits
    // ------------------------------------------------------------------
    g.rect(301, MASS_TOP, 56, ARENA_TOP - MASS_TOP, tile::STONE);
    g.rect(301, MASS_TOP, 56, 1, tile::MISSING);
    g.rect(301, ARENA_TOP, 1, CAVE_TOP - ARENA_TOP, tile::STONE);
    g.rect(356, ARENA_TOP, 1, CAVE_TOP - ARENA_TOP, tile::STONE);
    g.set(ALTAR_C, ARENA_FLOOR - 1, tile::ALTAR);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(7, G, "DEBUG ROOM", tile::GLITCH_GROUND);
    g.shrine(360, G, "CREDITS ROLL", tile::GLITCH_GROUND);
    g.shrine(54, G, "STATIC PLAINS", tile::GLITCH_GROUND);
    g.shrine(134, G, "PALETTE SWAMP", tile::GLITCH_GROUND);
    g.shrine(195, G, "OVERFLOW STAIRS", tile::GLITCH_GROUND);
    g.shrine(249, G, "DEAD PIXEL CAVE", tile::GLITCH_GROUND);
    g.shrine(291, G, "CHECKSUM VAULT", tile::GLITCH_GROUND);
    g.portal_at_shrine(1);
    // Combat Challenge: firm ground in 363..=377 with open air above
    g.brawl(
        "BUFFER BRAWL",
        370,
        G,
        &[EnemyKind::PixelMite, EnemyKind::CheckerSlime, EnemyKind::LagGhost],
    );
    let gc = (ARENA_L + ARENA_R + 1) / 2;
    g.guardian(GuardianKind::FragmentedSprite, "THE FRAGMENTED SPRITE", gc, ARENA_FLOOR - 3, SPRITE_SIZE, SPRITE_HP);

    // ------------------------------------------------------------------
    // 6 Save Fragments (goals)
    // ------------------------------------------------------------------
    g.fragment(93, G - 1, "Over the widest static pit of the Static Plains");
    g.fragment(106, 65, "On the tile fragment floating over the Static Plains");
    g.fragment(145, 76, "At the bottom of the first pool of the Palette Swamp");
    g.fragment(170, 70, "On the missing-texture island of the Palette Swamp");
    g.fragment(232, PLATEAU - 1, "At the top of the Overflow Stairs");
    g.fragment(284, G - 1, "Behind the first corrupted gate of the Dead Pixel Cave");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "SYSOP OOLA",
        19,
        G,
        &[
            "Careful, wanderer! This cartridge is badly damaged. Half the world failed to load and the rest is held together with tape.",
            "The blocks with data in them still work, though. Stand next to one and press Y to COPY it. The block stays put.",
            "Then press X to PASTE a copy in front of you. Only three copies exist at once: one more and the oldest dissolves.",
            "Bricks bridge the static, bounce bytes spring you up high and heavy bytes fall hard enough to press a byte plate.",
            "The Fragmented Sprite guards the Checksum Vault. You can't stomp it. Copy one of its shards and paste it back into the altar!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "VENDOR VRAM",
        25,
        G,
        &["Spare lives, slightly used save slots and maps of levels that never shipped! ▲ to buy."],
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
        "LITTLE PATCH",
        38,
        G,
        &[
            "The shelf over there has one of each block. Copy them, paste them, see what they do!",
            "The static pits are way too wide to jump. But a pasted brick holds right over the static.",
            "There's something floating up over the Debug Room. You'd need a really bouncy byte to get there...",
            "The gates in the cave won't open for me. I'm too light for the plates, I think.",
        ],
        &[],
    );
    g.quest(
        2,
        "THE MEMORY CARD",
        280,
        G - 1,
        "LITTLE PATCH: I dropped my memory card in the Dead Pixel Cave, behind a corrupted gate... Can you get it back? All my saves are on it!",
        "LITTLE PATCH: It's in the cave, past the first gate. A heavy byte on the plate opens it. There's one at the top of the stairs!",
        "LITTLE PATCH: My memory card! And all my saves are still there. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 13, G);
    g.decor(DecorKind::DebugTerminal, 22, G);
    g.decor(DecorKind::GarbledSign, 28, G);
    g.decor(DecorKind::ColorBars, 41, G);
    g.decor(DecorKind::BigCursor, 48, 67);
    g.decor(DecorKind::GarbledSign, 60, G);
    g.decor(DecorKind::TileFragment, 78, 66);
    g.decor(DecorKind::ColorBars, 85, G);
    g.decor(DecorKind::TileFragment, 96, 64);
    g.decor(DecorKind::GarbledSign, 110, G);
    g.decor(DecorKind::TileFragment, 126, 65);
    g.decor(DecorKind::ColorBars, 138, G);
    g.decor(DecorKind::GarbledSign, 162, G);
    g.decor(DecorKind::TileFragment, 180, 64);
    g.decor(DecorKind::DebugTerminal, 199, G);
    g.decor(DecorKind::GarbledSign, 207, LEDGE1);
    g.decor(DecorKind::GarbledSign, 217, LEDGE2);
    g.decor(DecorKind::GarbledSign, 227, PLATEAU);
    g.decor(DecorKind::BigCursor, 239, PLATEAU);
    g.decor(DecorKind::ColorBars, 256, G);
    g.decor(DecorKind::DebugTerminal, 274, G);
    g.decor(DecorKind::GarbledSign, 294, G);
    g.decor(DecorKind::ColorBars, 310, G);
    g.decor(DecorKind::ColorBars, 350, G);
    g.decor(DecorKind::BigCursor, 366, G);
    g.decor(DecorKind::GarbledSign, 377, G);

    // 2 ring trials
    g.trial(
        "STATIC SPRINT",
        73,
        G,
        &[(75, 70), (77, 68), (79, 70), (81, 68), (83, 70), (86, 69)],
        20,
    );
    g.trial(
        "SWAMP SKIP",
        152,
        G,
        &[(154, 70), (156, 68), (158, 68), (160, 70), (162, 69), (163, 71)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 48, mr + mh - 1, 0);
    g.pickup(PickupKind::Relic, 66, G - 1, 0);
    g.pickup(PickupKind::Relic, 152, 77, 0);
    g.pickup(PickupKind::Relic, 218, LEDGE2 - 1, 0);
    g.pickup(PickupKind::Relic, 238, G - 1, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(mc + 1, mr + mh, ChestLoot::Orbs(40), false);
    g.chest(84, G, ChestLoot::Orbs(20), false);
    g.chest(108, 66, ChestLoot::Orbs(25), false);
    g.chest(128, G, ChestLoot::Orbs(20), false);
    g.chest(186, G, ChestLoot::Orbs(20), false);
    g.chest(226, PLATEAU, ChestLoot::HeartContainer, false);
    g.chest(258, G, ChestLoot::Orbs(20), false);
    g.chest(287, G, ChestLoot::Orbs(25), false);
    g.chest(354, G, ChestLoot::Orbs(25), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(227, LEDGE2, ChestLoot::Orbs(30), true);

    g.orb_arc(8, 70, 6, 2.0);
    g.orbs(43, 72, 4, 1, 0);
    g.orbs(mc, mr + mh - 1, 3, 1, 0);
    g.orbs(62, 73, 10, 1, 0);
    g.orbs(88, 72, 12, 1, 0);
    g.orbs(104, 65, 3, 1, 0);
    g.orbs(112, 73, 10, 1, 0);
    g.orb_arc(141, 72, 8, 2.0);
    g.orbs(157, 69, 3, 1, 0);
    g.orb_arc(165, 71, 12, 3.0);
    g.orbs(180, 72, 4, 1, 0);
    g.orbs(204, LEDGE1 - 1, 4, 1, 0);
    g.orbs(214, LEDGE2 - 1, 4, 1, 0);
    g.orbs(228, PLATEAU - 1, 3, 1, 0);
    g.orbs(245, 72, 4, 1, 0);
    g.orbs(255, 72, 6, 1, 0);
    g.orbs(270, 72, 6, 1, 0);
    g.orbs(292, 69, 3, 1, 0);
    g.orb_arc(310, 72, 10, 3.0);
    g.orb_arc(338, 72, 10, 3.0);
    g.orbs(362, 72, 3, 1, 0);

    for (c, r) in [(24, 70), (93, 69), (158, 66), (219, 58), (276, 70), (348, 70)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(16, 72), (101, 72), (178, 72), (230, PLATEAU - 2), (262, 72), (358, 72)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(35, 72), (182, 73), (352, 72)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(138, G, 1);
    g.fishing_spot(163, G, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for c in [75, 77, 79, 102, 104, 124, 126, 186, 188, 201] {
        g.enemy(EnemyKind::PixelMite, c, G, -1.0);
    }
    for (c, r) in [(66, 70), (94, 69), (116, 70), (145, 70), (172, 66), (278, 68), (190, 68)] {
        g.enemy(EnemyKind::ScanlineBat, c, r, -1.0);
    }
    for (c, r) in [(209, 64), (255, 69), (275, 69), (289, 69), (235, 53)] {
        g.enemy(EnemyKind::LagGhost, c, r, -1.0);
    }
    for c in [156, 161, 181, 259, 283] {
        slime(&mut g, c);
    }

    g.finish(0)
}
