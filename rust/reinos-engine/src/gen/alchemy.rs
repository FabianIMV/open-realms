// ============================================================================
// R-38 ALCHEMIST'S CELLAR (360 x 90): four cellars, one under the other.
//
//   Apothecary Yard (start)  | cliff                              | sky |
//        shaft -> ACID BASIN .............. drain pit             |     |
//   FIZZ SPIRE <- shelves and thorns .... <- |                    | the |
//        | CAULDRON HALLS -> cascade, vault, gallery -> CRUCIBLE  |well |
//                                                     PIT -> LAB -> MOONLIGHT
//
// The way down goes back and forth: east through the Acid Basin, west to the
// Fizz Spire, east again through the Cauldron Halls and down the Crucible Pit
// to the Grand Alembic's laboratory. Behind it a well opens to the night sky.
//  - X tosses an arcing Transmute Flask: turns ACID_POOL into solid walkable
//    SALT_CRUST, lights CAULDRON -> CAULDRON_LIT (opens linked RUNE_GATE for
//    good), splashes critters, and foams over the Grand Alembic! It falls far:
//    from a ledge it lands twelve tiles away and six rows down.
//  - Y sips a Fizz Boost: an emerald effervescent burst that launches Rumbo
//    upward once per jump (resets on landing).
// ============================================================================

use super::Gen;
use crate::sim::alchemy::{ALEMBIC_C, ALEMBIC_H, ALEMBIC_W, G, LINK_CAULDRON};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;
/// Floor rows, from the yard down (the deepest one, the laboratory, is `G`)
const YARD: i32 = 16;
const BASIN: i32 = 32;
const SPIRE: i32 = 47;
const HALLS: i32 = 62;
const FLOOR: u8 = tile::CELLAR_FLOOR;
const STONE: u8 = tile::CELLAR_STONE;

/// A bronze cauldron at (c, r) that opens the rune gate in c0..=c1 x r0..=r1
fn cauldron(g: &mut Gen, c: i32, r: i32, gate: (i32, i32, i32, i32)) {
    g.set(c, r, tile::CAULDRON);
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::RUNE_GATE);
    g.w.links.push(Link { c, r, c0, r0, c1, r1, kind: LINK_CAULDRON });
}

/// Digs c0..=c1 from row `top` down to a floor of flagstones
fn room(g: &mut Gen, c0: i32, top: i32, c1: i32, floor: i32) {
    g.rect(c0, top, c1 - c0 + 1, floor - top, tile::AIR);
    g.rect(c0, floor, c1 - c0 + 1, 1, FLOOR);
}

/// A block of masonry with flagstones on top, down to the floor row
fn block(g: &mut Gen, c0: i32, top: i32, c1: i32, floor: i32) {
    g.rect(c0, top, c1 - c0 + 1, floor - top + 1, STONE);
    g.rect(c0, top, c1 - c0 + 1, 1, FLOOR);
}

fn acid(g: &mut Gen, c0: i32, c1: i32, top: i32, depth: i32) {
    g.rect(c0, top, c1 - c0 + 1, depth, tile::ACID_POOL);
}

fn shelf(g: &mut Gen, c0: i32, c1: i32, r: i32) {
    g.rect(c0, r, c1 - c0 + 1, 1, FLOOR);
}

/// The yard under the open sky, between two cliffs
fn apothecary_yard(g: &mut Gen) {
    g.rect(1, YARD, 107, 1, FLOOR);
    g.rect(1, 6, 7, YARD - 6, STONE);
    g.rect(1, 2, 4, 4, STONE);
    g.rect(28, YARD, 4, 3, tile::WATER);
    // The drying shelf over the shaft: the first Fizz Boost
    shelf(g, 76, 80, 11);
    // The cliff steps up in two leaps of one boost each
    block(g, 96, 11, 101, YARD);
    block(g, 102, 6, 107, YARD);
    g.rect(108, 1, 252, YARD, STONE);
    // Down to the Acid Basin
    g.rect(84, YARD, 6, BASIN - YARD, tile::AIR);
    g.rect(84, 20, 3, 1, tile::PLANK);
    g.rect(87, 24, 3, 1, tile::PLANK);
    g.rect(84, 28, 3, 1, tile::PLANK);
}

/// First cellar, eastward: everything a flask can do, one thing at a time
fn acid_basin(g: &mut Gen) {
    room(g, 84, 22, 187, BASIN);
    // A vat to cure, with a shelf over it that the crust gives a foothold to
    acid(g, 101, 108, BASIN, 3);
    g.rect(102, 28, 6, 1, tile::PLANK);
    // The flask flies through the window and lights the cauldron behind it
    g.rect(118, 22, 2, 8, STONE);
    g.set(122, 31, STONE);
    cauldron(g, 122, 30, (118, 31, 119, 31));
    // A low ceiling: no leap over this one
    g.rect(127, 22, 12, 6, STONE);
    acid(g, 127, 138, BASIN, 2);
    // A raised basin: jump, throw over the rim and climb on its crust
    block(g, 145, 29, 152, BASIN);
    acid(g, 146, 151, 29, 2);
    shelf(g, 154, 159, 25);
    // The drain: acid at the bottom of a pit, and the way on through a door
    // in the wall under your feet. Throw first, then jump
    g.rect(176, BASIN, 12, 6, tile::AIR);
    g.rect(168, 35, 8, 3, tile::AIR);
    g.rect(168, 38, 8, 1, FLOOR);
    acid(g, 176, 187, 38, 2);
    // Across the pit, for a long leap with a boost
    g.rect(188, 27, 7, 5, tile::AIR);
    shelf(g, 188, 194, BASIN);
    g.rect(164, 35, 4, SPIRE - 35, tile::AIR);
    g.rect(164, 42, 2, 1, tile::PLANK);
}

/// Second cellar, westward: thorns and shelves, and the spire at its end
fn fizz_spire(g: &mut Gen) {
    room(g, 80, 37, 163, SPIRE);
    room(g, 164, 40, 170, SPIRE);
    // Two pits of thorns: each is one jump and one boost wide
    for (c, w) in [(135, 7), (145, 7)] {
        g.rect(c, SPIRE, w, 1, tile::AIR);
        g.rect(c, SPIRE + 1, w, 1, tile::SPIKES);
    }
    // The bookcase: five rows up, the boost carries you over
    block(g, 110, 42, 117, SPIRE);
    shelf(g, 121, 125, 41);
    // The cauldron hangs from the ceiling: jump, boost and throw
    g.rect(92, 37, 1, 3, STONE);
    g.rect(86, 37, 2, 6, STONE);
    cauldron(g, 92, 40, (86, 43, 87, 46));
    // The spire: up to the still room under the yard, down to the halls
    g.rect(66, 27, 14, HALLS - 27, tile::AIR);
    shelf(g, 66, 69, 42);
    shelf(g, 76, 79, 37);
    shelf(g, 66, 69, 32);
    shelf(g, 66, 69, SPIRE);
    shelf(g, 76, 79, SPIRE);
    g.rect(70, SPIRE, 6, 1, tile::PLANK);
    g.rect(66, 57, 4, 1, tile::PLANK);
    g.rect(76, 52, 4, 1, tile::PLANK);
    room(g, 77, 26, 81, 30);
}

/// Third cellar, eastward again: both tools together
fn cauldron_halls(g: &mut Gen) {
    room(g, 66, 52, 187, HALLS);
    g.rect(96, 50, 35, 2, tile::AIR);
    // The cascade: every basin's crust is the step to the next one
    block(g, 98, 59, 105, HALLS);
    acid(g, 99, 104, 59, 2);
    block(g, 106, 56, 113, HALLS);
    acid(g, 107, 112, 56, 2);
    // The walkway, and under it the rune vault
    g.rect(114, 56, 17, 1, FLOOR);
    g.rect(114, 57, 17, 1, STONE);
    g.rect(131, 50, 2, 12, STONE);
    // Another window, but this cauldron waits far below on the other side
    g.rect(131, 54, 2, 1, tile::AIR);
    g.set(140, 61, STONE);
    cauldron(g, 140, 60, (131, 55, 132, 55));
    // The vault's own cauldron hangs high: from the step, with a boost
    block(g, 147, 59, 150, HALLS);
    g.set(143, 52, STONE);
    cauldron(g, 143, 53, (131, 58, 132, 61));
    // The flask gallery over the great vat
    acid(g, 157, 170, HALLS, 3);
    g.rect(158, 59, 4, 1, tile::PLANK);
    g.rect(163, 55, 8, 1, tile::PLANK);
}

/// The shaft to the last cellar: two vats, each six rows under your feet
fn crucible_pit(g: &mut Gen) {
    g.rect(188, 52, 30, 26, tile::AIR);
    block(g, 188, 68, 216, G);
    acid(g, 189, 200, 68, 3);
    g.rect(206, 68, 11, 6, tile::AIR);
    acid(g, 206, 216, 74, 3);
    g.rect(201, 64, 5, 1, tile::PLANK);
    shelf(g, 210, 217, 59);
    room(g, 217, 66, 239, G);
    block(g, 217, 74, 218, G);
}

/// Behind the laboratory: a well open to the night sky
fn moonlight_well(g: &mut Gen) {
    room(g, 287, 66, 352, G);
    g.rect(320, 1, 13, 65, tile::AIR);
    for k in 0..3 {
        shelf(g, 330, 332, 73 - k * 10);
        shelf(g, 320, 322, 68 - k * 10);
    }
    // The alcove halfway up
    room(g, 312, 44, 319, 48);
    shelf(g, 320, 321, 48);
    shelf(g, 330, 332, 53);
    g.rect(341, G, 5, 3, tile::WATER);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Alchemy, COLS, ROWS, 3_838_383);
    g.w.hint = "Apothecary Vault • X tosses a Transmute Flask (cures acid & lights cauldrons), Y Fizz Boosts".to_string();

    g.rect(1, YARD, COLS as i32 - 2, ROWS as i32 - YARD - 1, STONE);
    g.frame();
    apothecary_yard(&mut g);
    acid_basin(&mut g);
    fizz_spire(&mut g);
    cauldron_halls(&mut g);
    crucible_pit(&mut g);
    // The Grand Alembic's laboratory
    room(&mut g, 240, 66, 286, G);
    g.rect(243, 73, 4, 1, tile::PLANK);
    g.rect(280, 73, 4, 1, tile::PLANK);
    moonlight_well(&mut g);

    g.secret(76, 8, 5, 3);
    g.secret(189, 27, 6, 5);
    g.secret(77, 26, 5, 4);
    g.secret(114, 58, 17, 4);
    g.secret(312, 44, 8, 4);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(38, YARD, "APOTHECARY VAULT", FLOOR);
    g.shrine(326, G, "MOONLIGHT WELL", FLOOR);
    g.shrine(94, BASIN, "ACID BASIN", FLOOR);
    g.shrine(158, SPIRE, "FIZZ SPIRE", FLOOR);
    g.shrine(84, HALLS, "CAULDRON HALLS", FLOOR);
    g.shrine(226, G, "CRUCIBLE PIT", FLOOR);
    g.portal_at_shrine(1);

    g.brawl(
        "CELLAR BRAWL",
        18,
        YARD,
        &[EnemyKind::FlaskSlime, EnemyKind::Homunculus, EnemyKind::FumeBat, EnemyKind::MortarGolem],
    );
    g.guardian(GuardianKind::GrandAlembic, "GRAND ALEMBIC", ALEMBIC_C, G, ALEMBIC_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = ALEMBIC_H;
        gd.y = G as f32 * TS - ALEMBIC_H;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Star Phials (goals)
    // ------------------------------------------------------------------
    g.fragment(78, 10, "On the drying shelf over the yard: jump, then Fizz Boost");
    g.fragment(104, 27, "Above the first vat of the Acid Basin");
    g.fragment(80, 29, "In the still room at the top of the Fizz Spire");
    g.fragment(118, 61, "Inside the rune vault of the Cauldron Halls");
    g.fragment(166, 54, "On the flask gallery above the great vat");
    g.fragment(203, 63, "Above the stone island of the Crucible Pit");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "MASTER PARACEL",
        46,
        YARD,
        &[
            "Welcome to the Alchemist's Cellar! Take my satchel of Transmute Flasks and a sip of Fizz Elixir.",
            "X tosses an arcing Transmute Flask. Splash emerald acid pools to turn them into solid sparkling Salt Crust!",
            "A flask also lights bronze cauldrons and unlocks their rune gates for good.",
            "Y triggers a Fizz Boost in mid-air — an emerald burst that lifts you to high shelves, refreshing whenever you land!",
            "The Grand Alembic keeps its lid shut. When it rattles, get ready: toss a Transmute Flask (X) in while the lid is open!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "TINCTURE",
        53,
        YARD,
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
        70,
        YARD,
        &[
            "Jump, then tap Y in mid-air! Pop! Straight up onto the high shelf!",
            "Toss X into green acid pools and watch the whole surface turn to white-gold salt!",
            "Bronze cauldrons glow gold when a flask lands on them — and their rune gate vanishes!",
            "A flask flies far when you throw it from a ledge. Cure the acid down there first, then jump!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE STAR ELIXIR",
        169,
        54,
        "LITTLE PIPETTE: My bottle of Star Elixir is stuck up on the flask gallery, three cellars down! Could you fetch it?",
        "LITTLE PIPETTE: Cure the great vat of the Cauldron Halls and Fizz Boost (Y) from its crust up to the gallery!",
        "LITTLE PIPETTE: My Star Elixir! It sparkles like fireflies in glass. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 80, YARD);
    g.decor(DecorKind::HouseA, 61, YARD);
    g.decor(DecorKind::CopperStill, 66, YARD);
    g.decor(DecorKind::AlchemyShelf, 34, YARD);
    g.decor(DecorKind::BookStack, 91, YARD);
    g.decor(DecorKind::CopperStill, 97, BASIN);
    g.decor(DecorKind::AlchemyShelf, 164, BASIN);
    g.decor(DecorKind::BookStack, 114, 42);
    g.decor(DecorKind::CopperStill, 154, SPIRE);
    g.decor(DecorKind::AlchemyShelf, 100, SPIRE);
    g.decor(DecorKind::BookStack, 90, HALLS);
    g.decor(DecorKind::CopperStill, 176, HALLS);
    g.decor(DecorKind::AlchemyShelf, 231, G);
    g.decor(DecorKind::BookStack, 306, G);
    g.decor(DecorKind::CopperStill, 349, G);

    // 2 ring trials
    g.trial(
        "CELLAR DASH",
        154,
        SPIRE,
        &[(149, 44), (143, 45), (138, 43), (131, 45), (127, 43), (121, 45)],
        20,
    );
    // Straight up the well
    g.trial(
        "FIZZ SPRINT",
        317,
        G,
        &[(321, 75), (331, 72), (321, 67), (331, 62), (321, 57), (331, 52)],
        25,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 105, 5, 0);
    g.pickup(PickupKind::Relic, 193, 31, 0);
    g.pickup(PickupKind::Relic, 79, 29, 0);
    g.pickup(PickupKind::Relic, 121, 61, 0);
    g.pickup(PickupKind::Relic, 313, 47, 0);

    g.chest(74, YARD, ChestLoot::Orbs(15), false);
    g.chest(157, 25, ChestLoot::Orbs(20), false);
    g.chest(123, 41, ChestLoot::Orbs(20), false);
    g.chest(127, 56, ChestLoot::Orbs(25), false);
    g.chest(180, HALLS, ChestLoot::Orbs(25), false);
    g.chest(214, 59, ChestLoot::HeartContainer, false);
    g.chest(300, G, ChestLoot::Orbs(25), false);
    g.chest(191, BASIN, ChestLoot::Orbs(30), true);
    g.chest(116, HALLS, ChestLoot::Orbs(30), true);

    g.orbs(97, 10, 4, 1, 0);
    g.orbs(101, 31, 8, 1, 0);
    g.orbs(129, 31, 8, 1, 0);
    g.orbs(146, 28, 6, 1, 0);
    g.orbs(178, 36, 8, 1, 0);
    g.orbs(112, 41, 4, 1, 0);
    g.orbs(99, 58, 6, 1, 0);
    g.orbs(107, 55, 6, 1, 0);
    g.orbs(191, 66, 7, 1, 0);
    g.orbs(208, 73, 4, 1, 0);

    for (c, r) in [(99, 9), (133, 30), (138, 44), (124, 60), (212, 58), (331, 62)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(92, 14), (112, 30), (130, 45), (92, 60), (184, 60), (234, 76)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(83, 14), (106, 45), (296, 76)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(26, YARD, 1);
    g.fishing_spot(339, G, 1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies (none near the laboratory: its fight is a duel)
    // ------------------------------------------------------------------
    for (c, r) in [(142, BASIN), (162, BASIN), (128, SPIRE), (126, 56), (349, G)] {
        g.enemy(EnemyKind::FlaskSlime, c, r, -1.0);
    }
    for (c, r) in [(123, 42), (104, SPIRE), (153, HALLS), (74, HALLS)] {
        g.enemy(EnemyKind::Homunculus, c, r, -1.0);
    }
    for (c, r) in [(172, 26), (140, 41), (73, 35), (166, 57), (208, 64)] {
        g.enemy(EnemyKind::FumeBat, c, r, -1.0);
    }
    for (c, r) in [(171, BASIN), (98, SPIRE), (136, HALLS), (183, HALLS)] {
        g.enemy(EnemyKind::MortarGolem, c, r, -1.0);
    }

    g.finish(0)
}
