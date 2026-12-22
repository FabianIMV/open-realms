// ============================================================================
// R-34 BOOMERANG SAVANNA (380 x 100, new map in 3.49): golden grass under a
// wide sky, cut in two by a long gorge. You start in the middle, at the
// Waterhole Camp, and choose a side:
//  - West: the kopjes. Over them (steps, and a rope ladder to a feather) or
//    under them (a tunnel with two reed gates: one totem ahead, one overhead).
//    Behind them, the Thunder Rhino's plain and Sunset Rock with the portal.
//  - East: the gorge, 130 columns wide, crossed at three heights: drawbridges
//    from mesa to mesa, the dry riverbed under them with its arches and
//    thorns, and the acacia canopy up high, which leads back to the camp.
//    Past it, the ridge, the canyon behind it and a tunnel back to the gorge.
//  - X throws the boomerang forward, Y throws it straight up. It lights
//    totems, cuts ropes, fetches orbs... and flies home through solid rock.
// ============================================================================

use super::Gen;
use crate::sim::savanna::{ARENA_L, ARENA_R, G, LINK_BRIDGE, LINK_LOG, LINK_TOTEM, LOG_COLS, RHINO_H, RHINO_W};
use crate::types::*;

const COLS: usize = 380;
const ROWS: usize = 100;
/// The riverbed at the bottom of the gorge
const BED: i32 = 92;

/// Ground from c0 to c1 with its grass on row `top`. Red earth down to the
/// level of the camp, rock below
fn mesa(g: &mut Gen, c0: i32, c1: i32, top: i32) {
    let w = c1 - c0 + 1;
    let rock = (top + 6).max(G + 4);
    g.rect(c0, top, w, 1, tile::SAVANNA_GRASS);
    g.rect(c0, top + 1, w, rock - top - 1, tile::SAVANNA_DIRT);
    g.rect(c0, rock, w, ROWS as i32 - rock - 1, tile::STONE);
}

/// A mesa of the gorge: it stands on an arch, so the riverbed goes on under it
fn gorge_mesa(g: &mut Gen, c0: i32, c1: i32, top: i32) {
    let w = c1 - c0 + 1;
    g.rect(c0, top, w, 1, tile::SAVANNA_GRASS);
    g.rect(c0, top + 1, w, BED - 5 - top - 1, tile::SAVANNA_DIRT);
}

/// Sun totems at `at` that open the reed gate in c0..=c1 x r0..=r1
fn totems(g: &mut Gen, at: &[(i32, i32)], gate: (i32, i32, i32, i32)) {
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::REED_GATE);
    for &(c, r) in at {
        g.set(c, r, tile::TOTEM);
        g.w.links.push(Link { c, r, c0, r0, c1, r1, kind: LINK_TOTEM });
    }
}

/// A rope in column c from r0 to r1. Cutting it lets every deck
/// (first column, last column, row) down at once
fn drawbridge(g: &mut Gen, c: i32, r0: i32, r1: i32, decks: &[(i32, i32, i32)]) {
    g.rect(c, r0, 1, r1 - r0 + 1, tile::ROPE);
    for (k, &(c0, c1, r)) in decks.iter().enumerate() {
        g.w.links.push(Link { c, r: r0 + k as i32, c0, r0: r, c1, r1: r, kind: LINK_BRIDGE });
    }
}

/// Ledges up a wall of the gorge, three rows apart, on columns a and b in turn
fn ledges(g: &mut Gen, a: i32, b: i32, top: i32) {
    let mut r = BED - 3;
    let mut k = 0;
    while r > top {
        g.rect(if k % 2 == 0 { a } else { b }, r, 3, 1, tile::PLANK);
        r -= 3;
        k += 1;
    }
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Savanna, COLS, ROWS, 3_434_343);
    g.w.hint = "Waterhole Camp • X throws the boomerang forward, Y throws it up".to_string();

    // ------------------------------------------------------------------
    // 1. Sunset Rock and the Thunder Rhino's plain, far to the west: two logs
    //    hang on ropes
    // ------------------------------------------------------------------
    mesa(&mut g, 1, 12, 70);
    mesa(&mut g, 13, 15, 72);
    mesa(&mut g, ARENA_L - 1, ARENA_R, G);
    for c in LOG_COLS {
        g.rect(c, G - 14, 1, 8, tile::ROPE);
        g.w.links.push(Link { c, r: G - 14, c0: c, r0: G - 6, c1: c, r1: G - 6, kind: LINK_LOG });
    }

    // ------------------------------------------------------------------
    // 2. The kopjes: over them (three rows a step) or under them
    // ------------------------------------------------------------------
    mesa(&mut g, 65, 67, G);
    mesa(&mut g, 68, 70, 68);
    mesa(&mut g, 71, 80, 65);
    mesa(&mut g, 81, 85, G);
    mesa(&mut g, 86, 98, 62);
    mesa(&mut g, 99, 102, 65);
    mesa(&mut g, 103, 106, 68);
    mesa(&mut g, 107, 110, G);
    // The tunnel under all of them, three rows high
    g.rect(65, G - 3, 46, 3, tile::AIR);
    // A branch at each mouth is the first step over them
    g.rect(65, 71, 3, 1, tile::PLANK);
    g.rect(107, 71, 3, 1, tile::PLANK);
    // First gate: its totem stands ahead, on the floor (throw forward)
    totems(&mut g, &[(104, G - 1)], (99, G - 3, 100, G - 1));
    // An arch over the well between the two big kopjes. The totem of the
    // second gate hangs from it (throw up)
    g.rect(81, 66, 5, 1, tile::SAVANNA_DIRT);
    g.rect(84, 64, 2, 2, tile::SAVANNA_DIRT);
    totems(&mut g, &[(83, 67)], (72, G - 3, 73, G - 1));
    // A nook in the ceiling of the tunnel
    g.rect(76, G - 6, 3, 3, tile::AIR);
    // The rope ladder on the high kopje: one rope, two decks
    drawbridge(&mut g, 97, 50, 57, &[(92, 95, 59), (87, 90, 56)]);

    // ------------------------------------------------------------------
    // 3. The Waterhole Camp, in the middle
    // ------------------------------------------------------------------
    mesa(&mut g, 111, 158, G);
    g.rect(148, G, 4, 3, tile::WATER);

    // ------------------------------------------------------------------
    // 4. The gorge. The riverbed goes all the way at the bottom
    // ------------------------------------------------------------------
    mesa(&mut g, 159, 288, BED);
    ledges(&mut g, 163, 159, G);
    // First mesa, and the first drawbridge: its rope is right ahead
    gorge_mesa(&mut g, 168, 174, 74);
    drawbridge(&mut g, 163, 64, 73, &[(159, 167, 74)]);
    // Second mesa, higher: the rope ends above your head, so jump and throw
    gorge_mesa(&mut g, 184, 192, 70);
    g.rect(182, 72, 2, 3, tile::SAVANNA_DIRT);
    drawbridge(&mut g, 179, 62, 71, &[(175, 181, 74)]);
    // Its hollow heart. The totems are sealed in the rock: throw from the top
    // and jump down on this side; it flies home to you through the rock
    g.rect(184, 79, 7, 4, tile::AIR);
    g.rect(180, 83, 4, 1, tile::PLANK);
    g.rect(177, 80, 2, 1, tile::PLANK);
    g.rect(175, 77, 2, 1, tile::PLANK);
    totems(&mut g, &[(185, 71), (186, 71), (185, 72)], (184, 79, 184, 82));
    g.secret(186, 79, 5, 4);
    // Third mesa, lower
    gorge_mesa(&mut g, 203, 209, 76);
    drawbridge(&mut g, 197, 62, 69, &[(193, 202, 74)]);
    gorge_mesa(&mut g, 213, 215, 75);
    g.rect(217, 74, 2, 1, tile::PLANK);
    // The big mesa of the termites, with their nest inside: you climb into it
    // from the riverbed, once the totem in the arch opens its gate
    gorge_mesa(&mut g, 220, 233, 72);
    g.rect(222, 78, 10, 5, tile::AIR);
    g.rect(226, 83, 2, 4, tile::AIR);
    // (half a shaft each, so you can also drop back down)
    g.set(226, 83, tile::PLANK);
    g.set(227, 86, tile::PLANK);
    g.rect(225, 89, 4, 1, tile::PLANK);
    totems(&mut g, &[(222, 87)], (226, 84, 227, 85));
    // The spire: a deck to its foot, and a rope ladder up to the ledge
    gorge_mesa(&mut g, 243, 247, 68);
    g.rect(241, 70, 2, 3, tile::SAVANNA_DIRT);
    drawbridge(&mut g, 237, 62, 71, &[(234, 240, 72)]);
    drawbridge(&mut g, 247, 54, 61, &[(243, 245, 65)]);
    g.rect(240, 62, 6, 1, tile::PLANK);
    // The last two mesas
    gorge_mesa(&mut g, 257, 264, 74);
    drawbridge(&mut g, 252, 61, 67, &[(248, 256, 72)]);
    g.rect(268, 72, 3, 1, tile::PLANK);
    gorge_mesa(&mut g, 274, 279, 71);
    drawbridge(&mut g, 284, 63, 70, &[(280, 288, 71)]);
    ledges(&mut g, 283, 286, 71);
    // The riverbed: a pond, thorns with a branch over them, and a reed gate
    // whose totem stands across the thorns
    g.rect(195, BED, 6, 2, tile::WATER);
    g.rect(210, BED - 1, 4, 1, tile::SPIKES);
    g.rect(211, 88, 2, 1, tile::PLANK);
    g.rect(249, BED - 1, 6, 1, tile::SPIKES);
    g.rect(251, 88, 2, 1, tile::PLANK);
    totems(&mut g, &[(255, BED - 1)], (257, 87, 258, BED - 1));
    g.rect(268, BED - 1, 5, 1, tile::SPIKES);
    g.rect(270, 88, 2, 1, tile::PLANK);
    // A shelf under the last mesa
    g.rect(273, 85, 1, 1, tile::PLANK);
    g.rect(274, 82, 4, 3, tile::AIR);

    // ------------------------------------------------------------------
    // 5. The acacia canopy: from the ledge of the spire back to the camp
    // ------------------------------------------------------------------
    for (c, r, w) in [
        (231, 60, 6),
        (222, 60, 5),
        (212, 60, 6),
        (194, 60, 8),
        (184, 58, 6),
        (174, 60, 6),
        (164, 61, 6),
        (150, 63, 6),
    ] {
        g.rect(c, r, w, 1, tile::PLANK);
    }
    drawbridge(&mut g, 207, 51, 59, &[(202, 211, 60)]);
    drawbridge(&mut g, 160, 52, 60, &[(156, 163, 62)]);
    // The lookout over the camp
    g.secret(150, 60, 5, 3);

    // ------------------------------------------------------------------
    // 6. The ridge: steps, a rope ladder up the cliff and the high plateau
    // ------------------------------------------------------------------
    mesa(&mut g, 289, 302, 71);
    mesa(&mut g, 303, 306, 68);
    mesa(&mut g, 307, 310, 65);
    mesa(&mut g, 311, 353, 56);
    drawbridge(&mut g, 306, 55, 61, &[(304, 306, 62), (308, 310, 59)]);

    // ------------------------------------------------------------------
    // 7. The canyon behind the ridge, and the tunnel from it to the gorge:
    //    its gate opens from this side only
    // ------------------------------------------------------------------
    mesa(&mut g, 354, 366, 80);
    mesa(&mut g, 367, 370, 77);
    mesa(&mut g, 371, 378, 74);
    g.rect(354, 61, 3, 1, tile::PLANK);
    g.rect(360, 66, 3, 1, tile::PLANK);
    g.rect(355, 72, 3, 1, tile::PLANK);
    g.rect(289, 77, 65, 3, tile::AIR);
    totems(&mut g, &[(304, 79)], (300, 77, 301, 79));
    // A pen over the far bank: its totem is up in the air
    g.rect(371, 67, 8, 1, tile::SAVANNA_DIRT);
    g.rect(371, 68, 1, 1, tile::SAVANNA_DIRT);
    totems(&mut g, &[(368, 71)], (371, 69, 371, 73));
    g.secret(372, 68, 6, 6);

    g.frame();
    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(118, G, "WATERHOLE CAMP", tile::SAVANNA_GRASS);
    g.shrine(6, 70, "SUNSET ROCK", tile::SAVANNA_GRASS);
    g.shrine(90, 62, "TOTEM GATES", tile::SAVANNA_GRASS);
    g.shrine(154, G, "DRAWBRIDGE GORGE", tile::SAVANNA_GRASS);
    g.shrine(225, 72, "TERMITE HILLS", tile::SAVANNA_GRASS);
    g.shrine(316, 56, "HORNBILL RIDGE", tile::SAVANNA_GRASS);
    g.portal_at_shrine(1);
    // Combat Challenge: firm grass on the plateau with open air above
    g.brawl(
        "WATERHOLE BRAWL",
        342,
        56,
        &[EnemyKind::Meerkat, EnemyKind::Warthog, EnemyKind::Hornbill, EnemyKind::Bat],
    );
    g.guardian(GuardianKind::ThunderRhino, "THUNDER RHINO", (ARENA_L + ARENA_R) / 2, G, RHINO_W, 12);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = RHINO_H;
        gd.y = G as f32 * TS - RHINO_H;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Sun Feathers (goals)
    // ------------------------------------------------------------------
    g.fragment(88, 55, "Up the rope ladder of the high kopje, at the Totem Gates");
    g.fragment(152, 62, "On the lookout over the camp, at the end of the acacia canopy");
    g.fragment(230, 81, "In the termite nest, inside the big mesa of the gorge");
    g.fragment(261, 91, "Down in the riverbed, behind the gate past the thorns");
    g.fragment(190, 69, "On the second mesa of the gorge");
    g.fragment(362, 79, "Down in the canyon behind the Hornbill Ridge");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "GRANNY BAOBAB",
        127,
        G,
        &[
            "Welcome to the savanna, little one! Take this boomerang: carved from acacia, and it always comes home.",
            "X throws it straight ahead, Y throws it straight up. It flies out, turns and comes back to your hand.",
            "The sun totems wake when the boomerang strikes them, and their reed gates open for good.",
            "A rope holds up each drawbridge. Cut it with the boomerang and down comes the bridge!",
            "The Thunder Rhino charges across its plain. Its hide is too thick to stomp... unless a log falls on its head first.",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "DUSTY",
        132,
        G,
        &["Gourds, beads and the coolest water on the savanna! ▲ to buy."],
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
        "LITTLE ZEPHYR",
        137,
        G,
        &[
            "Stand right under the high totem and throw up (Y). Bonk!",
            "The boomerang grabs orbs on the way and brings them back. Like a dog with a stick!",
            "Meerkats stand up to look around. That's when you bonk them!",
            "On the Rhino's plain, cut a rope when it charges under the log. Thunk!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE CARVED BEAD",
        241,
        61,
        "LITTLE ZEPHYR: My carved bead rolled up onto the ledge above the high drawbridge! Can you get it?",
        "LITTLE ZEPHYR: The ledge is past the Termite Hills. Throw up at the rope and the deck comes down!",
        "LITTLE ZEPHYR: My carved bead! Now my necklace is whole again. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 114, G);
    g.decor(DecorKind::HouseA, 123, G);
    g.decor(DecorKind::Acacia, 130, G);
    g.decor(DecorKind::TalkingDrum, 135, G);
    g.decor(DecorKind::Acacia, 143, G);
    g.decor(DecorKind::Acacia, 10, 70);
    g.decor(DecorKind::TalkingDrum, 20, G);
    g.decor(DecorKind::Acacia, 60, G);
    g.decor(DecorKind::Acacia, 78, 65);
    g.decor(DecorKind::TermiteMound, 95, 62);
    g.decor(DecorKind::Acacia, 172, 74);
    g.decor(DecorKind::Acacia, 187, 70);
    g.decor(DecorKind::Acacia, 208, 76);
    g.decor(DecorKind::TermiteMound, 221, 72);
    g.decor(DecorKind::TermiteMound, 233, 72);
    g.decor(DecorKind::TermiteMound, 236, BED);
    g.decor(DecorKind::Acacia, 263, 74);
    g.decor(DecorKind::TermiteMound, 293, 71);
    g.decor(DecorKind::TalkingDrum, 298, 71);
    g.decor(DecorKind::Acacia, 326, 56);
    g.decor(DecorKind::Acacia, 352, 56);
    g.decor(DecorKind::Acacia, 368, 77);

    // 2 ring trials
    g.trial(
        "WATERHOLE DASH",
        112,
        G,
        &[(108, 69), (104, 66), (99, 63), (91, 60), (84, 62), (75, 63)],
        20,
    );
    g.trial(
        "RIDGE RUN",
        322,
        56,
        &[(328, 53), (333, 54), (340, 53), (347, 54), (355, 58), (361, 64)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 77, 69, 0);
    g.pickup(PickupKind::Relic, 151, 62, 0);
    g.pickup(PickupKind::Relic, 189, 81, 0);
    g.pickup(PickupKind::Relic, 276, 83, 0);
    g.pickup(PickupKind::Relic, 376, 73, 0);

    g.chest(139, G, ChestLoot::Orbs(15), false);
    g.chest(74, 65, ChestLoot::Orbs(20), false);
    g.chest(170, 74, ChestLoot::Orbs(20), false);
    g.chest(205, 76, ChestLoot::Orbs(25), false);
    g.chest(230, 72, ChestLoot::Orbs(25), false);
    g.chest(364, 80, ChestLoot::HeartContainer, false);
    g.chest(277, 71, ChestLoot::Orbs(25), false);
    g.chest(161, BED, ChestLoot::Orbs(30), true);
    g.chest(187, 83, ChestLoot::Orbs(30), true);

    // Orbs show the way
    g.orbs(101, 73, 3, 1, 0);
    g.orbs(88, 73, 6, 1, 0);
    g.orbs(83, 69, 3, 0, 1);
    g.orbs(93, 58, 2, 1, 0);
    g.orbs(160, 73, 7, 1, 0);
    g.orbs(175, 73, 6, 1, 0);
    g.orbs(194, 73, 8, 1, 0);
    g.orbs(223, 80, 7, 1, 0);
    g.orbs(235, 71, 5, 1, 0);
    g.orbs(249, 71, 7, 1, 0);
    g.orbs(281, 70, 7, 1, 0);
    g.orbs(178, 91, 5, 1, 0);
    g.orbs(238, 91, 5, 1, 0);
    g.orbs(204, 59, 6, 1, 0);
    g.orbs(185, 57, 4, 1, 0);
    g.orbs(165, 60, 4, 1, 0);
    g.orbs(320, 79, 8, 1, 0);
    g.orb_arc(22, 72, 8, 2.0);
    g.orb_arc(48, 72, 8, 2.0);

    for (c, r) in [(83, 73), (197, 93), (224, 59), (252, 87), (361, 65), (373, 73)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(112, 72), (86, 73), (173, 72), (207, 75), (262, 73), (296, 70)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(141, 73), (164, 91), (291, 70)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(146, G, 1);
    g.fishing_spot(193, BED, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for (c, r) in [(94, G), (188, 70), (217, BED), (262, 74), (300, 71), (345, 80)] {
        g.enemy(EnemyKind::Meerkat, c, r, -1.0);
    }
    for (c, r) in [(103, 60), (181, 65), (253, 64), (333, 50)] {
        g.enemy(EnemyKind::Hornbill, c, r, -1.0);
    }
    for (c, r) in [(181, BED), (240, BED), (327, 80)] {
        g.enemy(EnemyKind::Warthog, c, r, -1.0);
    }
    for (c, r) in [(225, 83), (278, BED), (358, 80)] {
        g.enemy(EnemyKind::TermiteSoldier, c, r, -1.0);
    }

    g.finish(0)
}
