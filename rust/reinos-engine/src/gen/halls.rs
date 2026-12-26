// ============================================================================
// R-26 HUMMING HALLS (380 x 90): an office that never ends. The Break Room
// with its villagers, the Wallpaper Hall and the stairs that climb into the
// ceiling (with the Small Room hidden under them), the Looping Hallway
// upstairs, the Pool Rooms with their pale water and a hidden tile room, the
// Stockroom shelves, the Empty Garage, the Grand Room (far too big, with Old
// Flicker on its ceiling rail) and the Exit Lobby.
//  - X is the light switch: in the dark the filing cabinets shuffle towards
//    you, the flicker tubes fall and the swivel chairs roll.
//  - Y is the chalk: it draws a door on a seam in the wallpaper (and it
//    opens), or leaves a mark that stops the Looping Hallway from looping.
// ============================================================================

use super::Gen;
use crate::sim::halls::{ARENA_FLOOR, ARENA_L, ARENA_R, FLICKER_H, FLICKER_W, LOOP_L, LOOP_PAD, LOOP_PERIOD, LOOP_R, RAIL_ROW};
use crate::sim::odd::{HALLS_DOORS, SHY_C0, SHY_C1, SHY_FLOOR, SHY_TOP};
use crate::types::*;

const COLS: usize = 380;
const ROWS: usize = 90;
/// Floor of the main level
const G: i32 = 74;
/// Floor of the upper hallway (the Looping Hallway)
const UP: i32 = 63;

/// Carves the air of a room: columns c0..=c1, rows top..floor-1
fn room(g: &mut Gen, c0: i32, c1: i32, top: i32, floor: i32) {
    g.rect(c0, top, c1 - c0 + 1, floor - top, tile::AIR);
}

/// A flicker tube on the ceiling whose lowest solid row is `ceil`
fn tube(g: &mut Gen, c: i32, ceil: i32) {
    g.enemy(EnemyKind::FlickerTube, c, ceil + 2, -1.0);
    if let Some(e) = g.w.enemies.last_mut() {
        e.y = (ceil + 1) as f32 * TS;
        e.home_y = e.y;
    }
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Halls, COLS, ROWS, 2_626_262);
    g.w.hint = "Break Room • X lights • Y chalk, or slip through walls (with ▲ ▼ too) • ▲ opens doors".to_string();

    let w = COLS as i32 - 2;
    // Everything is wall; the rooms are carved out of it. Carpet on the
    // floor and a concrete slab under it
    g.rect(1, 1, w, G - 1, tile::HALL_WALL);
    g.rect(1, G, w, 1, tile::CARPET);
    g.rect(1, G + 1, w, ROWS as i32 - G - 2, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. The Break Room (the village) and its top shelf, reached on a
    //    filing cabinet you call over in the dark
    // ------------------------------------------------------------------
    room(&mut g, 2, 47, 64, G);
    g.rect(42, 70, 6, 1, tile::CARPET);
    g.set(37, 73, tile::CABINET);

    // ------------------------------------------------------------------
    // 2. The Wallpaper Hall: stairs that climb right into the ceiling. The
    //    stairwell above them is a seam (chalk it open) and the hollow under
    //    them is the Small Room, behind a seam of its own
    // ------------------------------------------------------------------
    room(&mut g, 48, 65, 69, G);
    for k in 1..=10 {
        let (c, top) = (56 + 2 * k, 73 - k);
        g.rect(c, top, 2, 73 - top, tile::CARPET);
    }
    for k in 3..=10 {
        let (c, top) = (56 + 2 * k, 73 - k);
        for r in top - 4..top {
            for cc in c..c + 2 {
                if g.get(cc, r) == tile::HALL_WALL {
                    g.set(cc, r, tile::SEAM);
                }
            }
        }
    }
    // The Small Room: one row high, from under the first step to the last
    g.rect(59, 73, 19, 1, tile::AIR);
    g.set(58, 73, tile::SEAM);
    g.secret(59, 73, 19, 1);
    g.secret(66, 59, 12, 9);

    // ------------------------------------------------------------------
    // 3. Upstairs: the landing and the Looping Hallway, then a hole in the
    //    floor down to the Pool Rooms
    // ------------------------------------------------------------------
    room(&mut g, 78, 175, 58, UP);
    g.rect(78, UP, 94, 1, tile::CARPET);
    g.rect(172, UP, 4, 1, tile::AIR);

    // ------------------------------------------------------------------
    // 4. The Pool Rooms: white tiles and pale water. Tiled steps lead back
    //    up to the hole; a lifeguard chair (call a cabinet over); diving
    //    boards up to a seam and the hidden tile room behind it
    // ------------------------------------------------------------------
    room(&mut g, 168, 215, 64, G);
    room(&mut g, 216, 244, 58, G);
    g.rect(168, G, 77, 1, tile::POOL_TILE);
    g.rect(172, 65, 4, 1, tile::POOL_TILE);
    g.rect(176, 68, 4, 1, tile::POOL_TILE);
    g.rect(180, 71, 4, 1, tile::POOL_TILE);
    g.rect(185, G, 10, 5, tile::POOL_TILE);
    g.rect(186, G, 8, 4, tile::WATER);
    g.rect(204, 70, 3, 4, tile::POOL_TILE);
    g.set(197, 73, tile::CABINET);
    g.rect(219, G, 17, 6, tile::POOL_TILE);
    g.rect(220, G, 15, 5, tile::WATER);
    g.rect(236, 71, 4, 1, tile::POOL_TILE);
    g.rect(231, 68, 4, 1, tile::POOL_TILE);
    g.rect(236, 65, 9, 1, tile::POOL_TILE);
    g.rect(245, 62, 1, 3, tile::SEAM);
    room(&mut g, 246, 252, 62, 65);
    g.rect(246, 65, 7, 1, tile::POOL_TILE);
    g.secret(246, 62, 7, 3);

    // ------------------------------------------------------------------
    // 5. The Stockroom: tall metal shelves (you can jump up through them)
    // ------------------------------------------------------------------
    room(&mut g, 245, 253, 69, G);
    room(&mut g, 254, 276, 56, G);
    for (c, r) in [(258, 71), (267, 68), (258, 65), (267, 62), (258, 59)] {
        g.rect(c, r, 8, 1, tile::PLANK);
    }
    g.set(256, 73, tile::CABINET);
    g.set(256, 72, tile::CABINET);
    g.set(275, 73, tile::CABINET);

    // ------------------------------------------------------------------
    // 6. The Empty Garage: concrete, low beams and a parking ledge (call a
    //    cabinet over)
    // ------------------------------------------------------------------
    g.rect(277, 56, 33, 8, tile::STONE);
    g.rect(277, G, 33, 1, tile::STONE);
    room(&mut g, 277, 309, 64, G);
    g.rect(291, 64, 2, 3, tile::STONE);
    g.rect(299, 64, 2, 3, tile::STONE);
    g.rect(303, 70, 7, 1, tile::STONE);
    g.set(285, 73, tile::CABINET);

    // ------------------------------------------------------------------
    // 7. The Grand Room (far too big) and 8. the Exit Lobby
    // ------------------------------------------------------------------
    room(&mut g, 310, 356, RAIL_ROW, G);
    room(&mut g, 357, 378, 64, G);

    // ------------------------------------------------------------------
    // 9. 3.54: the rooms between the rooms. No stairs lead to them: you slip
    //    through the walls (Y) or take a wrong door (▲)
    // ------------------------------------------------------------------
    // A meadow indoors, right over the Looping Hallway
    room(&mut g, 82, 122, 46, 51);
    g.rect(82, 51, 41, 1, tile::GRASS);
    g.rect(82, 52, 41, 2, tile::DIRT);
    // The office on the ceiling, over the Pool Rooms
    room(&mut g, 188, 236, 46, 51);
    g.rect(188, 51, 49, 1, tile::CARPET);
    // The meeting, over the Stockroom
    room(&mut g, 262, 298, 40, 49);
    g.rect(262, 49, 37, 1, tile::CARPET);
    // The shy hallway, on top of everything (only a door leads there)
    room(&mut g, SHY_C0, SHY_C1, SHY_TOP, SHY_FLOOR);
    g.rect(SHY_C0, SHY_FLOOR, SHY_C1 - SHY_C0 + 1, 1, tile::CARPET);
    // The even smaller room, over the Wallpaper Hall
    room(&mut g, 50, 55, 62, 64);
    g.rect(50, 64, 6, 1, tile::CARPET);
    // The break room, again, under the Break Room
    room(&mut g, 5, 28, 79, 86);
    g.rect(5, 86, 24, 1, tile::CARPET);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(7, G, "BREAK ROOM", tile::CARPET);
    g.shrine(360, G, "THE LAST EXIT", tile::CARPET);
    g.shrine(52, G, "WALLPAPER HALL", tile::CARPET);
    g.shrine(166, UP, "HALLWAY'S END", tile::CARPET);
    g.shrine(211, G, "POOL ROOMS", tile::POOL_TILE);
    g.shrine(249, G, "STOCKROOM", tile::CARPET);
    g.shrine(280, G, "EMPTY GARAGE", tile::STONE);
    g.portal_at_shrine(1);
    // Combat Challenge: firm ground in 363..=377 with open air above
    g.brawl(
        "LOBBY BRAWL",
        370,
        G,
        &[EnemyKind::SwivelChair, EnemyKind::CautionHopper, EnemyKind::Buzzfly],
    );
    let gc = (ARENA_L + ARENA_R + 1) / 2;
    g.guardian(GuardianKind::OldFlicker, "OLD FLICKER", gc, ARENA_FLOOR, FLICKER_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = FLICKER_H;
        gd.y = RAIL_ROW as f32 * TS;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Spare Bulbs (goals)
    // ------------------------------------------------------------------
    g.fragment(45, 69, "On the top shelf of the Break Room");
    g.fragment(170, 61, "At the far end of the Looping Hallway");
    g.fragment(205, 69, "On the lifeguard chair in the first Pool Room");
    g.fragment(261, 58, "On the highest shelf of the Stockroom");
    g.fragment(307, 69, "On the parking ledge of the Empty Garage");
    g.fragment(250, 64, "In the hidden tile room behind the diving boards");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "CUSTODIAN BRAM",
        19,
        G,
        &[
            "Oh! Another wanderer. These halls hum and hum... and they go on a lot longer than they should.",
            "Here, a light switch that works anywhere. X turns the lights off... and in the dark, things that sit still start to move.",
            "The filing cabinets shuffle towards you in the dark. Stand where you want one and wait. Lights on, and it stays put.",
            "And take this chalk. Y on a seam in the wallpaper draws a door, and the door opens. In the dark, the honest exit signs glow over them.",
            "Old Flicker hangs in the Grand Room. Cut its power with the switch and it comes crashing down. Then stomp it, quick!",
            "Some walls here aren't very sure of themselves. Press Y against one, or ▲ + Y under a ceiling, and you slip right through.",
            "And if someone tall with a lampshade shows up in the dark... keep looking at him. He only walks when you don't.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "VENDOR VAL",
        26,
        G,
        &["Snacks, spare fuses and maps of hallways nobody ever finished! ▲ to buy."],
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
        "LITTLE TACK",
        32,
        G,
        &[
            "The cabinet by the top shelf moves when it's dark. I've seen it!",
            "The stairs in the hall go right into the ceiling. Somebody should draw a door up there.",
            "The long hallway upstairs never ends... unless you mark the wall. Then it can't trick you!",
            "There's a room under the stairs so small only kids fit in it. And you!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE GLOW YO-YO",
        77,
        73,
        "LITTLE TACK: My glow yo-yo rolled into the Small Room under the stairs... Can you get it back?",
        "LITTLE TACK: The Small Room is under the stairs in the hall. Its door is a seam: chalk it with Y!",
        "LITTLE TACK: My glow yo-yo! Now I can find my way in the dark. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 13, G);
    g.decor(DecorKind::WaterCooler, 23, G);
    g.decor(DecorKind::OfficePlant, 29, G);
    g.decor(DecorKind::OfficePlant, 40, G);
    g.decor(DecorKind::FalseExit, 46, 66);
    g.decor(DecorKind::FalseExit, 55, 71);
    g.decor(DecorKind::ExitSign, 61, 70);
    // The Looping Hallway: the same door and the same lying sign, every
    // stretch of it, from one look-alike end to the other
    let mut c = LOOP_L - LOOP_PAD;
    while c < LOOP_R + LOOP_PAD {
        g.decor(DecorKind::WallDoor, c + 3, UP);
        g.decor(DecorKind::FalseExit, c + 7, 60);
        c += LOOP_PERIOD;
    }
    g.decor(DecorKind::OfficePlant, 171, UP);
    g.decor(DecorKind::WaterCooler, 170, G);
    g.decor(DecorKind::FalseExit, 214, 67);
    g.decor(DecorKind::ExitSign, 243, 63);
    g.decor(DecorKind::WallDoor, 252, G);
    g.decor(DecorKind::WallDoor, 304, G);
    g.decor(DecorKind::OfficePlant, 316, G);
    g.decor(DecorKind::WallDoor, 330, 60);
    g.decor(DecorKind::FalseExit, 340, 56);
    g.decor(DecorKind::WaterCooler, 352, G);
    g.decor(DecorKind::ExitSign, 365, 67);
    g.decor(DecorKind::OfficePlant, 377, G);

    // 3.54: the doors of the rooms between the rooms, and every door of the
    // shy hallway but the last (they repeat like the ones downstairs)
    for d in HALLS_DOORS.iter().filter(|d| d.r < 55 || d.r > 80 || d.c == 54) {
        g.decor(DecorKind::WallDoor, d.c, d.r);
    }
    let mut c = 96;
    while c < 165 {
        g.decor(DecorKind::WallDoor, c, SHY_FLOOR);
        c += LOOP_PERIOD;
    }

    // 2 ring trials
    g.trial(
        "BREAK ROOM DASH",
        3,
        G,
        &[(8, 70), (13, 67), (18, 70), (23, 67), (28, 70), (34, 68)],
        20,
    );
    g.trial(
        "POOL LAPS",
        214,
        G,
        &[(218, 70), (223, 69), (228, 70), (233, 66), (238, 69), (242, 70)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 78, 62, 0);
    g.pickup(PickupKind::Relic, 68, 73, 0);
    g.pickup(PickupKind::Relic, 182, 70, 0);
    g.pickup(PickupKind::Relic, 271, 61, 0);
    g.pickup(PickupKind::Relic, 248, 64, 0);

    g.chest(43, 70, ChestLoot::Orbs(15), false);
    g.chest(49, G, ChestLoot::Orbs(20), false);
    g.chest(74, G, ChestLoot::Orbs(25), false);
    g.chest(79, UP, ChestLoot::Orbs(20), false);
    g.chest(174, 65, ChestLoot::Orbs(20), false);
    g.chest(251, 65, ChestLoot::HeartContainer, false);
    g.chest(268, G, ChestLoot::Orbs(20), false);
    g.chest(305, 70, ChestLoot::Orbs(25), false);
    g.chest(354, G, ChestLoot::Orbs(25), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(322, G, ChestLoot::Orbs(30), true);

    g.orb_arc(8, 70, 6, 2.0);
    g.orbs(50, 72, 4, 1, 0);
    for k in 1..=2 {
        g.orbs(57 + 2 * k, 72 - k - 1, 1, 0, 0);
    }
    g.orbs(60, 73, 1, 0, 0);
    g.orbs(63, 73, 4, 1, 0);
    g.orbs(161, 61, 4, 1, 0);
    g.orbs(170, 69, 4, 1, 0);
    g.orbs(176, 67, 3, 1, 0);
    g.orb_arc(186, 71, 8, 2.0);
    g.orbs(198, 72, 4, 1, 0);
    g.orb_arc(221, 71, 13, 3.0);
    g.orbs(232, 67, 3, 1, 0);
    g.orbs(238, 64, 4, 1, 0);
    g.orbs(259, 70, 6, 1, 0);
    g.orbs(268, 67, 6, 1, 0);
    g.orbs(259, 64, 6, 1, 0);
    g.orbs(268, 61, 2, 1, 0);
    g.orbs(287, 72, 3, 1, 0);
    g.orbs(294, 70, 4, 1, 0);
    g.orbs(303, 69, 3, 1, 0);
    g.orb_arc(314, 72, 10, 3.0);
    g.orb_arc(338, 72, 10, 3.0);
    g.orbs(362, 72, 3, 1, 0);

    for (c, r) in [(24, 70), (79, 60), (205, 66), (262, 57), (308, 67), (348, 70)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(16, 72), (61, 73), (162, 61), (208, 72), (247, 72), (358, 72)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(34, 72), (183, 73), (350, 72)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(184, G, 1);
    g.fishing_spot(218, G, 1);
    g.fishing_spot(236, G, -1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for (c, r) in [(200, G), (241, G), (262, G), (290, G), (366, G)] {
        g.enemy(EnemyKind::SwivelChair, c, r, -1.0);
    }
    for (c, r) in [(178, G), (258, G), (272, G), (302, G)] {
        g.enemy(EnemyKind::CautionHopper, c, r, -1.0);
    }
    for (c, r) in [(190, 68), (224, 64), (262, 62), (298, 68), (171, 60)] {
        g.enemy(EnemyKind::Buzzfly, c, r, -1.0);
    }
    // The tubes come last, so the first golden critter walks on the floor
    for (c, ceil) in [(173, 57), (196, 63), (228, 57), (266, 55), (296, 63)] {
        tube(&mut g, c, ceil);
    }

    g.finish(0)
}
