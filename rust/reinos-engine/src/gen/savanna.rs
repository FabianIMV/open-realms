// ============================================================================
// R-34 BOOMERANG SAVANNA (360 x 90): golden grass under a wide sky. The
// Waterhole Camp, the Totem Gates (one totem up high, one on the ground),
// the Drawbridge Gorge, the Termite Hills (a plateau shut by a reed gate),
// the Hornbill Ridge (a gorge with two drawbridges), the Thunder Rhino's
// plain with two logs hanging on ropes, and Sunset Rock with its pond.
//  - X throws the boomerang forward, Y throws it straight up.
//  - It lights totems (their reed gates open for good), cuts ropes
//    (drawbridges come down), fetches orbs and bonks critters.
// ============================================================================

use super::Gen;
use crate::sim::savanna::{G, LINK_BRIDGE, LINK_LOG, LINK_TOTEM, RHINO_H, RHINO_W};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;

/// A sun totem at (c, r) that opens the reed gates in c0..=c1 x r0..=r1
fn totem(g: &mut Gen, c: i32, r: i32, gate: (i32, i32, i32, i32)) {
    g.set(c, r, tile::TOTEM);
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::REED_GATE);
    g.w.links.push(Link { c, r, c0, r0, c1, r1, kind: LINK_TOTEM });
}

/// A rope in column c from r0 to r1 that holds up the drawbridge deck in
/// c0..=c1 on row `deck`
fn drawbridge(g: &mut Gen, c: i32, r0: i32, r1: i32, c0: i32, c1: i32, deck: i32) {
    g.rect(c, r0, 1, r1 - r0 + 1, tile::ROPE);
    g.w.links.push(Link { c, r: r0, c0, r0: deck, c1, r1: deck, kind: LINK_BRIDGE });
}

/// A gorge from c0 to c1, deep, with thorns at the bottom
fn gorge(g: &mut Gen, c0: i32, c1: i32) {
    g.rect(c0, G, c1 - c0 + 1, 6, tile::AIR);
    g.rect(c0, G + 6, c1 - c0 + 1, 1, tile::SPIKES);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Savanna, COLS, ROWS, 3_434_343);
    g.w.hint = "Waterhole Camp • X throws the boomerang forward, Y throws it up".to_string();

    let w = COLS as i32 - 2;
    // Golden grass, red earth and rock
    g.rect(1, G, w, 1, tile::SAVANNA_GRASS);
    g.rect(1, G + 1, w, 4, tile::SAVANNA_DIRT);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Waterhole Camp: the waterhole and the lookout (a secret above it)
    // ------------------------------------------------------------------
    g.rect(40, G, 4, 3, tile::WATER);
    g.rect(46, 72, 2, 2, tile::SAVANNA_DIRT);
    g.rect(48, 69, 4, 1, tile::PLANK);
    g.secret(48, 66, 4, 3);

    // ------------------------------------------------------------------
    // 2. The Totem Gates: one totem up high (throw up), one on the ground
    //    (throw forward)
    // ------------------------------------------------------------------
    totem(&mut g, 64, 67, (68, 62, 69, G - 1));
    totem(&mut g, 87, G - 1, (90, 62, 91, G - 1));

    // ------------------------------------------------------------------
    // 3. The Drawbridge Gorge: cut the rope and the deck comes down
    // ------------------------------------------------------------------
    gorge(&mut g, 108, 123);
    drawbridge(&mut g, 111, 64, G - 1, 108, 123, G);

    // ------------------------------------------------------------------
    // 4. The Termite Hills: a plateau shut by a reed gate (its totem is up
    //    high) with a pocket behind it, and a drawbridge up to a ledge
    // ------------------------------------------------------------------
    g.rect(150, 72, 3, 2, tile::SAVANNA_DIRT);
    g.rect(153, 70, 3, 4, tile::SAVANNA_DIRT);
    g.rect(156, 68, 24, 6, tile::SAVANNA_DIRT);
    g.rect(156, 68, 24, 1, tile::SAVANNA_GRASS);
    totem(&mut g, 166, 61, (172, 58, 173, 67));
    g.secret(174, 64, 5, 4);
    drawbridge(&mut g, 197, 62, 69, 186, 198, 71);
    g.rect(189, 68, 7, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 5. The Hornbill Ridge: a wide gorge with two drawbridges
    // ------------------------------------------------------------------
    gorge(&mut g, 214, 235);
    drawbridge(&mut g, 218, 64, G - 1, 214, 225, G);
    drawbridge(&mut g, 230, 64, G - 1, 226, 235, G);
    g.secret(226, 66, 6, 3);

    // ------------------------------------------------------------------
    // 6. The Thunder Rhino's plain: two logs hang on ropes
    // ------------------------------------------------------------------
    for c in [262, 288] {
        g.rect(c, 60, 1, 8, tile::ROPE);
        g.w.links.push(Link { c, r: 60, c0: c, r0: 68, c1: c, r1: 68, kind: LINK_LOG });
    }

    // ------------------------------------------------------------------
    // 7. Sunset Rock: a pond
    // ------------------------------------------------------------------
    g.rect(330, G, 5, 3, tile::WATER);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(6, G, "WATERHOLE CAMP", tile::SAVANNA_GRASS);
    g.shrine(315, G, "SUNSET ROCK", tile::SAVANNA_GRASS);
    g.shrine(58, G, "TOTEM GATES", tile::SAVANNA_GRASS);
    g.shrine(100, G, "DRAWBRIDGE GORGE", tile::SAVANNA_GRASS);
    g.shrine(145, G, "TERMITE HILLS", tile::SAVANNA_GRASS);
    g.shrine(206, G, "HORNBILL RIDGE", tile::SAVANNA_GRASS);
    g.portal_at_shrine(1);
    // Combat Challenge: firm grass in 339..=353 with open air above
    g.brawl(
        "WATERHOLE BRAWL",
        346,
        G,
        &[EnemyKind::Meerkat, EnemyKind::Warthog, EnemyKind::Hornbill, EnemyKind::Bat],
    );
    g.guardian(GuardianKind::ThunderRhino, "THUNDER RHINO", 275, G, RHINO_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = RHINO_H;
        gd.y = G as f32 * TS - RHINO_H;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Sun Feathers (goals)
    // ------------------------------------------------------------------
    g.fragment(50, 68, "On the lookout above the Waterhole Camp");
    g.fragment(76, 72, "Past the first reed gate");
    g.fragment(115, 72, "Over the Drawbridge Gorge");
    g.fragment(177, 66, "In the pocket behind the reed gate of the Termite Hills");
    g.fragment(192, 67, "On the ledge above the high drawbridge");
    g.fragment(230, 72, "Over the far side of the Hornbill Ridge");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "GRANNY BAOBAB",
        18,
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
        26,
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
        33,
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
        195,
        67,
        "LITTLE ZEPHYR: My carved bead rolled up onto the ledge above the high drawbridge! Can you get it?",
        "LITTLE ZEPHYR: The ledge is past the Termite Hills. Throw up at the rope and the deck comes down!",
        "LITTLE ZEPHYR: My carved bead! Now my necklace is whole again. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 12, G);
    g.decor(DecorKind::Acacia, 22, G);
    g.decor(DecorKind::TalkingDrum, 37, G);
    g.decor(DecorKind::TermiteMound, 51, G);
    g.decor(DecorKind::Acacia, 79, G);
    g.decor(DecorKind::Acacia, 96, G);
    g.decor(DecorKind::TermiteMound, 136, G);
    g.decor(DecorKind::Acacia, 184, G);
    g.decor(DecorKind::TalkingDrum, 210, G);
    g.decor(DecorKind::Acacia, 246, G);
    g.decor(DecorKind::TermiteMound, 306, G);
    g.decor(DecorKind::Acacia, 322, G);
    g.decor(DecorKind::TalkingDrum, 338, G);
    g.decor(DecorKind::Acacia, 356, G);

    // 2 ring trials
    g.trial(
        "WATERHOLE DASH",
        3,
        G,
        &[(8, 71), (13, 70), (18, 71), (23, 69), (28, 70), (33, 71)],
        20,
    );
    g.trial(
        "RIDGE RUN",
        238,
        G,
        &[(240, 72), (242, 70), (244, 69), (246, 70), (248, 72), (250, 73)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 49, 68, 0);
    g.pickup(PickupKind::Relic, 191, 67, 0);
    g.pickup(PickupKind::Relic, 175, 66, 0);
    g.pickup(PickupKind::Relic, 104, 73, 0);
    g.pickup(PickupKind::Relic, 352, 73, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(84, G, ChestLoot::Orbs(20), false);
    g.chest(103, G, ChestLoot::Orbs(20), false);
    g.chest(160, 68, ChestLoot::Orbs(25), false);
    g.chest(201, G, ChestLoot::Orbs(25), false);
    g.chest(242, G, ChestLoot::HeartContainer, false);
    g.chest(312, G, ChestLoot::Orbs(25), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(194, 68, ChestLoot::Orbs(30), true);

    g.orbs(46, 71, 2, 1, 0);
    g.orbs(48, 68, 4, 1, 0);
    g.orbs(63, 70, 1, 0, -1);
    g.orbs(72, 72, 4, 1, 0);
    g.orbs(93, 72, 5, 1, 0);
    g.orbs(110, 72, 4, 1, 0);
    g.orbs(117, 72, 5, 1, 0);
    g.orbs(157, 66, 8, 1, 0);
    g.orbs(186, 70, 4, 1, 0);
    g.orbs(195, 70, 4, 1, 0);
    g.orbs(215, 72, 5, 1, 0);
    g.orbs(227, 72, 3, 1, 0);
    g.orbs(232, 72, 3, 1, 0);
    g.orb_arc(258, 72, 8, 2.0);
    g.orb_arc(282, 72, 8, 2.0);
    g.orbs(318, 73, 10, 1, 0);
    g.orb_arc(330, 72, 5, 1.5);

    for (c, r) in [(24, 72), (64, 64), (120, 71), (178, 65), (220, 71), (326, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(52, 72), (86, 71), (106, 72), (147, 72), (203, 72), (318, 72)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(45, 72), (132, 72), (310, 72)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(38, G, 1);
    g.fishing_spot(328, G, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for (c, r) in [(74, G), (97, G), (140, G), (199, G), (244, G), (320, G)] {
        g.enemy(EnemyKind::Meerkat, c, r, -1.0);
    }
    for (c, r) in [(92, 62), (150, 60), (224, 62), (340, 64)] {
        g.enemy(EnemyKind::Hornbill, c, r, -1.0);
    }
    for (c, r) in [(128, G), (196, G), (309, G)] {
        g.enemy(EnemyKind::Warthog, c, r, -1.0);
    }
    for (c, r) in [(159, 68), (168, 68), (240, G)] {
        g.enemy(EnemyKind::TermiteSoldier, c, r, -1.0);
    }

    g.finish(0)
}
