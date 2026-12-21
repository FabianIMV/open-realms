// ============================================================================
// R-32 SHADOW PLAYHOUSE (360 x 90): an old theatre after closing time.
// The Foyer (a fountain, the box seat and the Dressing Room), Stage One (an
// orchestra pit and a paper screen), the Rigging Loft (a shaft you climb on
// the shadows of the hanging flats), the Catwalk high over a pit of spikes
// (a screen and two gaps), the fly ladder down to Stage Two (two screens and
// a ledge only a shadow reaches), the Grand Marionette's stage between two
// tall flats, Prop Storage (climb three flats' shadows over a wall) and the
// Green Room with its goldfish pond.
//  - X lights the left lamp, Y the right one (the same again: house lights).
//  - Every cardboard prop casts its shadow away from the lamp: you stand on
//    the top edge of a shadow, and a paper screen in shadow lets you through.
// ============================================================================

use super::Gen;
use crate::sim::theater::{ARENA_L, ARENA_R, G, PUPPET_H, PUPPET_W};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;
/// The catwalk of the Rigging Loft
const CAT: i32 = 41;

/// A cardboard prop: a block of `w` x `h` cells at (c, r) whose shadow
/// reaches `len` cells
fn prop(g: &mut Gen, c: i32, r: i32, w: i32, h: i32, len: i32) {
    g.rect(c, r, w, h, tile::PROP);
    g.w.casters.push(Caster { c, r, w, h, len, cur: 0 });
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Theater, COLS, ROWS, 3_232_323);
    g.w.hint = "The Foyer • X lights the left lamp, Y the right one • stand on the shadows".to_string();

    let w = COLS as i32 - 2;
    // The boards and the old walls under them
    g.rect(1, G, w, 1, tile::STAGE_FLOOR);
    g.rect(1, G + 1, w, 4, tile::STAGE_WALL);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. The Foyer: a fountain and the box seat (a secret above it)
    // ------------------------------------------------------------------
    g.rect(40, G, 4, 3, tile::WATER);
    g.rect(46, 72, 2, 2, tile::STAGE_FLOOR);
    g.rect(48, 69, 4, 1, tile::PLANK);
    g.secret(48, 66, 4, 3);

    // ------------------------------------------------------------------
    // 2. Stage One: the orchestra pit (a wave flat bridges it under the left
    //    lamp) and a paper screen (a moon flat darkens it under the right one)
    // ------------------------------------------------------------------
    prop(&mut g, 62, 72, 2, 3, 12);
    g.rect(64, G, 11, 4, tile::AIR);
    g.rect(64, G + 4, 11, 1, tile::SPIKES);
    g.rect(84, 66, 1, 8, tile::SCREEN);
    prop(&mut g, 88, 71, 2, 4, 6);

    // ------------------------------------------------------------------
    // 3. The Rigging Loft: a shaft with flats on both walls. Left flats cast
    //    their shadows right, right flats cast theirs left: switch lamps and
    //    climb. The catwalk runs over the top
    // ------------------------------------------------------------------
    g.rect(112, CAT + 1, 2, 70 - CAT, tile::STAGE_WALL);
    g.rect(130, CAT + 1, 2, G - CAT - 1, tile::STAGE_WALL);
    for r in [71, 65, 59, 53, 47] {
        prop(&mut g, 114, r, 2, 1, 7);
    }
    for r in [68, 62, 56, 50, 44] {
        prop(&mut g, 128, r, 2, 1, 7);
    }
    g.rect(112, CAT, 95, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 4. The Catwalk, over a pit of spikes: a screen opened by a low flat
    //    (left lamp), a gap bridged from the west (left lamp) and one
    //    bridged from the east (right lamp)
    // ------------------------------------------------------------------
    g.rect(132, G, 68, 1, tile::SPIKES);
    g.rect(133, 38, 4, 1, tile::PLANK);
    g.secret(133, 35, 4, 3);
    prop(&mut g, 140, CAT - 1, 2, 1, 5);
    g.rect(144, CAT - 6, 1, 6, tile::SCREEN);
    prop(&mut g, 158, CAT - 2, 2, 3, 13);
    g.rect(160, CAT, 12, 1, tile::AIR);
    g.rect(180, CAT, 11, 1, tile::AIR);
    prop(&mut g, 191, CAT - 2, 2, 3, 11);

    // ------------------------------------------------------------------
    // 5. The fly ladder down to Stage Two
    // ------------------------------------------------------------------
    for (k, r) in [71, 68, 65, 62, 59, 56, 53, 50, 47, 44].into_iter().enumerate() {
        let c = if k % 2 == 0 { 201 } else { 204 };
        g.rect(c, r, 3, 1, tile::PLANK);
    }

    // ------------------------------------------------------------------
    // 6. Stage Two: two screens (the first under the left lamp, the second
    //    under the right one) and a ledge only a shadow reaches
    // ------------------------------------------------------------------
    prop(&mut g, 208, 71, 2, 4, 7);
    g.rect(213, 66, 1, 8, tile::SCREEN);
    g.rect(217, 68, 4, 1, tile::PLANK);
    g.secret(217, 65, 4, 3);
    g.rect(225, 66, 1, 8, tile::SCREEN);
    prop(&mut g, 229, 71, 2, 4, 7);

    // ------------------------------------------------------------------
    // 7. The Grand Marionette's stage, between two tall hanging flats (you
    //    walk under them). Their shadows each cover half of the stage
    // ------------------------------------------------------------------
    prop(&mut g, ARENA_L, 62, 2, 9, 22);
    prop(&mut g, ARENA_R - 1, 62, 2, 9, 22);

    // ------------------------------------------------------------------
    // 8. Prop Storage: a wall too tall to jump. A flat on the floor, then a
    //    hanging flat casting left (right lamp) and one casting right (left
    //    lamp) make a staircase of shadows up to its top; planks lead back
    // ------------------------------------------------------------------
    prop(&mut g, 288, 71, 2, 4, 6);
    prop(&mut g, 297, 68, 2, 1, 6);
    prop(&mut g, 288, 65, 2, 1, 10);
    g.rect(299, 64, 2, G - 64, tile::STAGE_WALL);
    g.rect(302, 70, 3, 1, tile::PLANK);
    g.rect(302, 67, 2, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 9. The Green Room: a goldfish pond
    // ------------------------------------------------------------------
    g.rect(330, G, 5, 3, tile::WATER);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(6, G, "THE FOYER", tile::STAGE_FLOOR);
    g.shrine(315, G, "THE GREEN ROOM", tile::STAGE_FLOOR);
    g.shrine(57, G, "STAGE ONE", tile::STAGE_FLOOR);
    g.shrine(154, CAT, "THE FLIES", tile::STAGE_FLOOR);
    g.shrine(219, G, "STAGE TWO", tile::STAGE_FLOOR);
    g.shrine(233, G, "THE WINGS", tile::STAGE_FLOOR);
    g.portal_at_shrine(1);
    // Combat Challenge: firm boards in 339..=353 with open air above
    g.brawl(
        "CURTAIN BRAWL",
        346,
        G,
        &[EnemyKind::StageRat, EnemyKind::ShadowHound, EnemyKind::SpotlightMoth, EnemyKind::Bat],
    );
    g.guardian(GuardianKind::GrandMarionette, "GRAND MARIONETTE", 259, G, PUPPET_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = PUPPET_H;
        gd.y = G as f32 * TS - PUPPET_H;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Theatre Masks (goals)
    // ------------------------------------------------------------------
    g.fragment(50, 68, "In the box seat above the Foyer");
    g.fragment(69, 71, "Over the orchestra pit of Stage One");
    g.fragment(121, 43, "At the top of the Rigging Loft");
    g.fragment(166, 38, "Over the gap in the Catwalk");
    g.fragment(219, 67, "On the ledge only a shadow reaches, in Stage Two");
    g.fragment(300, 62, "On top of the wall in Prop Storage");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "MADAME VELOUR",
        18,
        G,
        &[
            "Welcome to the Playhouse, darling! The show ended long ago, but the shadows still rehearse every night.",
            "X lights the lamp in the left wing, Y the one in the right wing. Press the same one again and the house lights come up.",
            "Every cardboard flat casts its shadow away from the lamp. Stand on the top edge of a shadow: it holds you like a plank.",
            "The paper screens are walls while they're lit. Drop a shadow on one and it goes dark: you walk right through.",
            "The Grand Marionette dances on its stage. While it's lit, stomps bounce off it. Put it in a shadow and its strings go slack!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "TICKET TABBY",
        26,
        G,
        &["Programmes, opera glasses and toffees! ▲ to buy."],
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
        "LITTLE LIMELIGHT",
        33,
        G,
        &[
            "Light the left lamp (X) next to the orchestra pit: the wave's shadow makes a bridge!",
            "Shadows grow one bit at a time. When you switch lamps, the old ones shrink first... so don't stand on the end!",
            "The shadow hounds are only there while a lamp burns. House lights, and poof!",
            "In the Rigging Loft you climb on shadows: left, right, left, right. Switch the lamp and jump!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE PROMPTER'S SCRIPT",
        196,
        40,
        "LITTLE LIMELIGHT: I left the prompter's script up on the Catwalk, and the show can't go on without it! Can you fetch it?",
        "LITTLE LIMELIGHT: The Catwalk is at the top of the Rigging Loft. Climb on the shadows!",
        "LITTLE LIMELIGHT: The script! Now everyone will remember their lines. Bravo!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 12, G);
    g.decor(DecorKind::Curtain, 22, G);
    g.decor(DecorKind::CostumeRack, 50, G);
    g.decor(DecorKind::Footlights, 37, G);
    g.decor(DecorKind::PromptBox, 53, G);
    g.decor(DecorKind::Curtain, 60, G);
    g.decor(DecorKind::Footlights, 79, G);
    g.decor(DecorKind::Footlights, 96, G);
    g.decor(DecorKind::Curtain, 108, G);
    g.decor(DecorKind::Footlights, 216, G);
    g.decor(DecorKind::Curtain, 235, G);
    g.decor(DecorKind::CostumeRack, 284, G);
    g.decor(DecorKind::PromptBox, 294, G);
    g.decor(DecorKind::Curtain, 308, G);
    g.decor(DecorKind::Footlights, 322, G);
    g.decor(DecorKind::CostumeRack, 338, G);
    g.decor(DecorKind::Curtain, 356, G);

    // 2 ring trials
    g.trial(
        "CURTAIN CALL",
        3,
        G,
        &[(8, 71), (13, 70), (18, 71), (23, 69), (28, 70), (33, 71)],
        20,
    );
    g.trial(
        "ENCORE",
        205,
        G,
        &[(204, 72), (206, 70), (208, 69), (210, 69), (211, 71), (212, 73)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 49, 68, 0);
    g.pickup(PickupKind::Relic, 134, 37, 0);
    g.pickup(PickupKind::Relic, 218, 67, 0);
    g.pickup(PickupKind::Relic, 104, 73, 0);
    g.pickup(PickupKind::Relic, 303, 69, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(77, G, ChestLoot::Orbs(20), false);
    g.chest(100, G, ChestLoot::Orbs(20), false);
    g.chest(126, CAT, ChestLoot::Orbs(25), false);
    g.chest(175, CAT, ChestLoot::Orbs(25), false);
    g.chest(222, G, ChestLoot::HeartContainer, false);
    g.chest(312, G, ChestLoot::Orbs(25), false);
    g.chest(286, G, ChestLoot::Orbs(20), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(135, 38, ChestLoot::Orbs(30), true);

    g.orbs(46, 71, 2, 1, 0);
    g.orbs(48, 68, 4, 1, 0);
    g.orbs(62, 71, 2, 1, 0);
    g.orbs(65, 71, 4, 1, 0);
    g.orbs(71, 71, 3, 1, 0);
    g.orb_arc(78, 72, 5, 1.5);
    g.orbs(86, 72, 2, 1, 0);
    g.orbs(92, 73, 6, 1, 0);
    g.orbs(116, 70, 4, 1, 0);
    g.orbs(122, 67, 4, 1, 0);
    g.orbs(116, 64, 4, 1, 0);
    g.orbs(122, 61, 4, 1, 0);
    g.orbs(116, 58, 4, 1, 0);
    g.orbs(122, 55, 4, 1, 0);
    g.orbs(116, 52, 4, 1, 0);
    g.orbs(122, 49, 4, 1, 0);
    g.orbs(133, 40, 4, 1, 0);
    g.orbs(152, 40, 4, 1, 0);
    g.orbs(161, 37, 10, 1, 0);
    g.orbs(181, 37, 9, 1, 0);
    g.orbs(202, 70, 2, 1, 0);
    g.orbs(205, 67, 2, 1, 0);
    g.orbs(202, 64, 2, 1, 0);
    g.orbs(205, 61, 2, 1, 0);
    g.orbs(214, 73, 10, 1, 0);
    g.orbs(240, 73, 6, 1, 0);
    g.orbs(272, 73, 6, 1, 0);
    g.orbs(290, 70, 5, 1, 0);
    g.orbs(291, 67, 5, 1, 0);
    g.orbs(291, 64, 7, 1, 0);
    g.orbs(318, 73, 10, 1, 0);
    g.orb_arc(330, 72, 5, 1.5);

    for (c, r) in [(24, 72), (70, 70), (120, 42), (170, 38), (227, 72), (326, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(52, 72), (58, 72), (93, 72), (135, 40), (198, 40), (318, 72)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(45, 72), (99, 72), (310, 72)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(38, G, 1);
    g.fishing_spot(328, G, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (all of them can be beaten)
    // ------------------------------------------------------------------
    for (c, r) in [(52, G), (95, G), (105, G), (215, G), (231, G)] {
        g.enemy(EnemyKind::StageRat, c, r, -1.0);
    }
    for (c, r) in [(97, G), (102, G), (222, G), (322, G)] {
        g.enemy(EnemyKind::ShadowHound, c, r, -1.0);
    }
    for (c, r) in [(92, 68), (176, 36), (195, 36), (220, 66)] {
        g.enemy(EnemyKind::Marionette, c, r, 1.0);
    }
    for (c, r) in [(121, 58), (166, 32), (210, 62), (336, 66), (293, 60)] {
        g.enemy(EnemyKind::SpotlightMoth, c, r, -1.0);
    }

    g.finish(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_playhouse_is_dark_until_a_lamp_burns() {
        let w = build();
        assert!(w.casters.len() >= 16);
        assert!(!w.tiles.iter().any(|&t| matches!(t, tile::SHADOW | tile::SHADOW_FILL | tile::SCREEN_DARK)));
        // The arena flats stand at both ends of the stage
        assert!(w.casters.iter().any(|c| c.c == ARENA_L));
        assert!(w.casters.iter().any(|c| c.c + c.w - 1 == ARENA_R));
    }
}
