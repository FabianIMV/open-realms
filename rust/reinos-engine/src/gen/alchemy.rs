// ============================================================================
// R-38 ALCHEMIST'S CELLAR (360 x 90): emerald-lit stone cellar & copper stills.
// The Apothecary Vault, the Acid Basin (toss a Transmute Flask to crystallize
// acid into walkable Salt Crust), the Fizz Spire (use Fizz Boost Y in midair
// to reach high shelves), the Cauldron Halls (light bronze cauldrons with X to
// open rune gates), the Crucible Pit, the Grand Alembic's Laboratory, and
// Moonlight Well.
//  - X tosses an arcing Transmute Flask: turns ACID_POOL into solid walkable
//    SALT_CRUST, lights CAULDRON -> CAULDRON_LIT (opens linked RUNE_GATE for
//    good), splashes critters, and foams over the Grand Alembic!
//  - Y sips a Fizz Boost: an emerald effervescent burst that launches Rumbo
//    upward once per jump (resets on landing).
// ============================================================================

use super::Gen;
use crate::sim::alchemy::{ALEMBIC_H, ALEMBIC_W, G, LINK_CAULDRON};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;

/// A bronze cauldron at (c, r) that opens the rune gate in c0..=c1 x r0..=r1
fn cauldron(g: &mut Gen, c: i32, r: i32, gate: (i32, i32, i32, i32)) {
    g.set(c, r, tile::CAULDRON);
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::RUNE_GATE);
    g.w.links.push(Link {
        c,
        r,
        c0,
        r0,
        c1,
        r1,
        kind: LINK_CAULDRON,
    });
}

/// An emerald acid vat spanning c0..=c1 on rows G..=G+2
fn acid_vat(g: &mut Gen, c0: i32, c1: i32) {
    g.rect(c0, G, c1 - c0 + 1, 3, tile::ACID_POOL);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Alchemy, COLS, ROWS, 3_838_383);
    g.w.hint = "Apothecary Vault • X tosses a Transmute Flask (cures acid & lights cauldrons), Y Fizz Boosts".to_string();

    let w = COLS as i32 - 2;
    g.rect(1, G, w, 1, tile::CELLAR_FLOOR);
    g.rect(1, G + 1, w, 4, tile::CELLAR_STONE);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Apothecary Vault: clear spring pond + high shelf reached with Fizz Boost (Y)
    // ------------------------------------------------------------------
    g.rect(40, G, 4, 3, tile::WATER);
    g.rect(48, 67, 5, 1, tile::CELLAR_FLOOR);
    g.secret(48, 64, 5, 3);

    // ------------------------------------------------------------------
    // 2. Acid Basin: crystallize the emerald vat with a Transmute Flask (X)
    // ------------------------------------------------------------------
    acid_vat(&mut g, 66, 79);
    g.rect(70, 68, 6, 1, tile::PLANK);
    cauldron(&mut g, 84, G - 1, (88, 64, 89, G - 1));
    g.secret(90, 69, 5, 5);

    // ------------------------------------------------------------------
    // 3. Fizz Spire: high cellar shelves climbed with Jump + Fizz Boost (Y)
    // ------------------------------------------------------------------
    g.rect(108, 68, 6, 1, tile::CELLAR_FLOOR);
    g.rect(116, 62, 7, 1, tile::CELLAR_FLOOR);
    g.rect(125, 66, 6, 1, tile::PLANK);
    g.secret(116, 59, 7, 3);

    // ------------------------------------------------------------------
    // 4. Cauldron Halls: terraced cellar vault with cauldron & acid trench
    // ------------------------------------------------------------------
    g.rect(154, 67, 26, 1, tile::CELLAR_FLOOR);
    g.rect(154, 68, 26, 6, tile::CELLAR_STONE);
    g.rect(164, 69, 16, 5, tile::AIR);
    cauldron(&mut g, 159, 66, (178, 69, 179, 73));
    g.secret(168, 69, 6, 4);
    // East flask gallery over acid
    acid_vat(&mut g, 184, 197);
    g.rect(187, 67, 10, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 5. Crucible Pit: wide twin acid vats with stone island between them
    // ------------------------------------------------------------------
    acid_vat(&mut g, 212, 222);
    g.rect(223, G, 4, 4, tile::CELLAR_STONE);
    g.rect(223, G, 4, 1, tile::CELLAR_FLOOR);
    acid_vat(&mut g, 227, 237);
    g.rect(222, 66, 6, 1, tile::PLANK);
    g.secret(222, 63, 6, 3);

    // ------------------------------------------------------------------
    // 6. Alembic Laboratory (Guardian Arena, cols 252..=298)
    // ------------------------------------------------------------------
    g.rect(256, 68, 4, 1, tile::PLANK);
    g.rect(290, 68, 4, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 7. Moonlight Well
    // ------------------------------------------------------------------
    g.rect(330, G, 5, 3, tile::WATER);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(6, G, "APOTHECARY VAULT", tile::CELLAR_FLOOR);
    g.shrine(315, G, "MOONLIGHT WELL", tile::CELLAR_FLOOR);
    g.shrine(58, G, "ACID BASIN", tile::CELLAR_FLOOR);
    g.shrine(100, G, "FIZZ SPIRE", tile::CELLAR_FLOOR);
    g.shrine(145, G, "CAULDRON HALLS", tile::CELLAR_FLOOR);
    g.shrine(205, G, "CRUCIBLE PIT", tile::CELLAR_FLOOR);
    g.portal_at_shrine(1);

    g.brawl(
        "CELLAR BRAWL",
        346,
        G,
        &[EnemyKind::FlaskSlime, EnemyKind::Homunculus, EnemyKind::FumeBat, EnemyKind::MortarGolem],
    );
    g.guardian(GuardianKind::GrandAlembic, "GRAND ALEMBIC", 275, G, ALEMBIC_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = ALEMBIC_H;
        gd.y = G as f32 * TS - ALEMBIC_H;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Star Phials (goals)
    // ------------------------------------------------------------------
    g.fragment(50, 66, "On the high apothecary shelf reached with Fizz Boost");
    g.fragment(73, 67, "Above the Acid Basin");
    g.fragment(119, 61, "At the top of the Fizz Spire");
    g.fragment(171, 72, "Inside the rune vault of the Cauldron Halls");
    g.fragment(191, 66, "On the flask gallery above the east acid vat");
    g.fragment(225, 65, "Above the stone island of the Crucible Pit");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "MASTER PARACEL",
        18,
        G,
        &[
            "Welcome to the Alchemist's Cellar! Take my satchel of Transmute Flasks and a sip of Fizz Elixir.",
            "X tosses an arcing Transmute Flask. Splash emerald acid pools to turn them into solid sparkling Salt Crust!",
            "A flask also lights bronze cauldrons and unlocks their rune gates for good.",
            "Y triggers a Fizz Boost in mid-air — an emerald burst that lifts you to high shelves, refreshing whenever you land!",
            "The Grand Alembic's boiling dome blocks stomps. Toss a Transmute Flask (X) into it to make it foam over dizzy!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "TINCTURE",
        26,
        G,
        &["Beakers, star dust and corked elixirs! ▲ to buy."],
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
        "LITTLE PIPETTE",
        33,
        G,
        &[
            "Jump, then tap Y in mid-air! Pop! Straight up onto the high shelf!",
            "Toss X into green acid pools and watch the whole surface turn to white-gold salt!",
            "Bronze cauldrons glow gold when a flask lands on them — and their rune gate vanishes!",
            "Hit the Grand Alembic with X and it bubbles right over onto its side!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE STAR ELIXIR",
        194,
        66,
        "LITTLE PIPETTE: My bottle of Star Elixir is stuck up on the east flask gallery! Could you fetch it?",
        "LITTLE PIPETTE: Head past the Cauldron Halls and Fizz Boost (Y) up onto the plank gallery!",
        "LITTLE PIPETTE: My Star Elixir! It sparkles like fireflies in glass. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 12, G);
    g.decor(DecorKind::CopperStill, 22, G);
    g.decor(DecorKind::AlchemyShelf, 37, G);
    g.decor(DecorKind::BookStack, 54, G);
    g.decor(DecorKind::CopperStill, 96, G);
    g.decor(DecorKind::AlchemyShelf, 104, G);
    g.decor(DecorKind::BookStack, 138, G);
    g.decor(DecorKind::CopperStill, 181, G);
    g.decor(DecorKind::AlchemyShelf, 209, G);
    g.decor(DecorKind::BookStack, 245, G);
    g.decor(DecorKind::CopperStill, 306, G);
    g.decor(DecorKind::AlchemyShelf, 323, G);
    g.decor(DecorKind::BookStack, 338, G);
    g.decor(DecorKind::CopperStill, 355, G);

    // 2 ring trials
    g.trial(
        "CELLAR DASH",
        3,
        G,
        &[(8, 71), (13, 70), (18, 71), (23, 69), (28, 70), (33, 71)],
        20,
    );
    g.trial(
        "FIZZ SPRINT",
        239,
        G,
        &[(241, 72), (243, 70), (245, 69), (247, 70), (249, 72), (251, 73)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 51, 66, 0);
    g.pickup(PickupKind::Relic, 92, 73, 0);
    g.pickup(PickupKind::Relic, 120, 61, 0);
    g.pickup(PickupKind::Relic, 170, 72, 0);
    g.pickup(PickupKind::Relic, 352, 73, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(94, G, ChestLoot::Orbs(20), false);
    g.chest(103, G, ChestLoot::Orbs(20), false);
    g.chest(157, 67, ChestLoot::Orbs(25), false);
    g.chest(201, G, ChestLoot::Orbs(25), false);
    g.chest(243, G, ChestLoot::HeartContainer, false);
    g.chest(311, G, ChestLoot::Orbs(25), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(173, 74, ChestLoot::Orbs(30), true);

    g.orbs(48, 66, 4, 1, 0);
    g.orbs(70, 67, 6, 1, 0);
    g.orbs(109, 67, 4, 1, 0);
    g.orbs(117, 61, 5, 1, 0);
    g.orbs(156, 66, 8, 1, 0);
    g.orbs(188, 66, 5, 1, 0);
    g.orbs(223, 65, 4, 1, 0);
    g.orb_arc(260, 72, 8, 2.0);
    g.orb_arc(280, 72, 8, 2.0);
    g.orbs(318, 73, 10, 1, 0);

    for (c, r) in [(24, 72), (73, 64), (119, 59), (171, 65), (225, 63), (326, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(54, 72), (96, 72), (136, 72), (148, 72), (203, 72), (318, 72)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(45, 72), (137, 72), (309, 72)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(38, G, 1);
    g.fishing_spot(328, G, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies
    // ------------------------------------------------------------------
    for (c, r) in [(62, G), (111, 68), (160, 67), (242, G), (321, G)] {
        g.enemy(EnemyKind::FlaskSlime, c, r, -1.0);
    }
    for (c, r) in [(97, G), (139, G), (199, G), (310, G)] {
        g.enemy(EnemyKind::Homunculus, c, r, -1.0);
    }
    for (c, r) in [(74, 62), (124, 60), (190, 61), (224, 60), (340, 64)] {
        g.enemy(EnemyKind::FumeBat, c, r, -1.0);
    }
    for (c, r) in [(105, G), (143, G), (202, G), (308, G)] {
        g.enemy(EnemyKind::MortarGolem, c, r, -1.0);
    }

    g.finish(0)
}
