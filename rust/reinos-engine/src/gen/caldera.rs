// ============================================================================
// R-36 CORAL CALDERA (352 x 130, new map in 3.49): one sunken crater. The
// village stands on its west rim; you go down into it terrace by terrace, and
// climb out on the other side on the geysers.
//  - West: the coral tunnel in the lip, the Brittle Arch, the Calm Well and the
//    Turbine Reef, each a terrace lower. A vent at the foot of every cliff
//    takes you back up.
//  - The floor: the Nautilus's arena, Tidepool Point with the portal and, under
//    them, the Boiling Hall.
//  - In the middle of the air, the islands of the Geyser Chasm.
//  - East: the Vent Chimneys. A coral lid stops a geyser: blow it off from
//    below and the geyser goes on up. At the top, the east rim.
//  - X fires a Thermal Jet burst (propels Rumbo forward or up, once per jump
//    or geyser; shatters BRITTLE_CORAL, and spins TURBINE -> TURBINE_ON to open
//    its linked REEF_GATE).
//  - Y toggles Caldera Pressure ON/OFF: every GEYSER_VENT erupts a rising
//    GEYSER_PLUME column that lifts Rumbo. With it off, you can drop down the
//    wells it blows out of. Both ways open different roads.
// ============================================================================

use super::Gen;
use crate::sim::caldera::{ARENA_L, ARENA_R, G, LINK_TURBINE, NAUT_H, NAUT_VENTS, NAUT_W};
use crate::types::*;

const COLS: usize = 352;
const ROWS: usize = 130;

/// The terraces from rim to rim: (first column, last column, ground row)
const TERRACES: [(i32, i32, i32); 9] = [
    (1, 68, WEST),
    (69, 92, 50),
    (93, 116, 64),
    (117, 136, 80),
    (137, 214, G),
    (215, 236, 94),
    (237, 262, 76),
    (263, 284, 60),
    (285, 350, EAST),
];
/// The ground of the two rims
const WEST: i32 = 40;
const EAST: i32 = 44;

/// A shell turbine at (c, r) that opens the reef gate in c0..=c1 x r0..=r1
fn turbine(g: &mut Gen, c: i32, r: i32, gate: (i32, i32, i32, i32)) {
    g.set(c, r, tile::TURBINE);
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::REEF_GATE);
    g.w.links.push(Link {
        c,
        r,
        c0,
        r0,
        c1,
        r1,
        kind: LINK_TURBINE,
    });
}

/// Places a geothermal vent grate at (c, r) that shoots up `h` tiles when pressure is ON
fn vent(g: &mut Gen, c: i32, r: i32, h: i32) {
    g.set(c, r, tile::GEYSER_VENT);
    g.w.geyser_vents.push((c, r, h));
}

/// An island of the Geyser Chasm: a slab of reef, thinner at the ends
fn island(g: &mut Gen, c0: i32, c1: i32, top: i32) {
    g.rect(c0, top, c1 - c0 + 1, 1, tile::REEF_SAND);
    g.rect(c0 + 1, top + 1, c1 - c0 - 1, 1, tile::CORAL_ROCK);
    g.rect(c0 + 2, top + 2, c1 - c0 - 3, 1, tile::CORAL_ROCK);
}

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Caldera, COLS, ROWS, 3_636_363);
    g.w.hint = "Reef Basin • X blasts a Thermal Jet (breaks coral & spins turbines), Y toggles Geysers".to_string();

    for (c0, c1, top) in TERRACES {
        g.rect(c0, top, c1 - c0 + 1, 1, tile::REEF_SAND);
        g.rect(c0, top + 1, c1 - c0 + 1, ROWS as i32 - top - 2, tile::CORAL_ROCK);
    }
    g.rect(1, G + 18, COLS as i32 - 2, 3, tile::STONE);

    // ------------------------------------------------------------------
    // 1. Reef Basin, on the west rim: the lagoon pond, and a lookout you ride
    //    the village geyser to (Y in a safe place)
    // ------------------------------------------------------------------
    g.rect(2, WEST, 5, 3, tile::WATER);
    vent(&mut g, 36, WEST, 8);
    g.rect(38, 33, 6, 1, tile::REEF_SAND);
    // The lip of the crater: the only way is through its pink coral (X)
    g.rect(58, 33, 11, 1, tile::REEF_SAND);
    g.rect(58, 34, 11, 6, tile::CORAL_ROCK);
    g.rect(58, 36, 11, 4, tile::AIR);
    g.rect(62, 36, 2, 4, tile::BRITTLE_CORAL);

    // ------------------------------------------------------------------
    // 2. First terrace: the Brittle Arch, a grotto behind coral in the cliff
    // ------------------------------------------------------------------
    vent(&mut g, 70, 50, 11);
    g.rect(52, 45, 17, 5, tile::AIR);
    g.rect(66, 45, 3, 1, tile::CORAL_ROCK);
    g.rect(66, 46, 2, 4, tile::BRITTLE_CORAL);
    g.secret(52, 45, 14, 5);

    // ------------------------------------------------------------------
    // 3. Second terrace: the Calm Well. While the geysers blow, it throws you
    //    out; calm them (Y) and you can drop to the room at the bottom
    // ------------------------------------------------------------------
    vent(&mut g, 94, 64, 15);
    g.rect(74, 59, 19, 5, tile::AIR);
    g.rect(76, 64, 2, 12, tile::AIR);
    vent(&mut g, 76, 76, 15);
    vent(&mut g, 77, 76, 15);
    g.rect(78, 71, 11, 5, tile::AIR);
    g.secret(79, 71, 10, 5);

    // ------------------------------------------------------------------
    // 4. Third terrace, the Turbine Reef: the wheel is up on the cliff, next to
    //    the geyser. Ride it and jet at the wheel; it opens the vault below
    // ------------------------------------------------------------------
    vent(&mut g, 118, 80, 17);
    g.rect(98, 74, 19, 6, tile::AIR);
    turbine(&mut g, 116, 69, (114, 74, 115, 79));
    g.secret(98, 74, 15, 6);
    vent(&mut g, 135, 80, 18);

    // ------------------------------------------------------------------
    // 5. The Geyser Chasm: islands over the middle of the crater. Out of the
    //    geyser at its top, and the jet to the next one
    // ------------------------------------------------------------------
    island(&mut g, 142, 148, 72);
    vent(&mut g, 148, 72, 10);
    island(&mut g, 156, 166, 66);
    island(&mut g, 173, 179, 72);
    vent(&mut g, 179, 72, 10);
    island(&mut g, 187, 193, 68);

    // ------------------------------------------------------------------
    // 6. The floor of the crater: the arena with its three vents, and Tidepool
    //    Point with the portal
    // ------------------------------------------------------------------
    vent(&mut g, 138, G, 29);
    for c in NAUT_VENTS {
        vent(&mut g, c, G, 9);
    }
    g.rect(209, G, 4, 3, tile::WATER);
    vent(&mut g, 214, G, 15);

    // Under it, the Boiling Hall: a well at the east end, and lava to cross
    g.rect(197, G, 2, 10, tile::AIR);
    g.rect(155, G + 4, 44, 6, tile::AIR);
    vent(&mut g, 197, G + 10, 11);
    g.rect(169, G + 10, 21, 5, tile::AIR);
    g.rect(169, G + 14, 21, 2, tile::LAVA);
    g.rect(180, G + 10, 3, 5, tile::CORAL_ROCK);
    vent(&mut g, 181, G + 10, 4);
    g.rect(173, G + 10, 3, 5, tile::CORAL_ROCK);
    g.secret(155, G + 4, 13, 6);

    // ------------------------------------------------------------------
    // 7. The Vent Chimneys, up the east wall
    // ------------------------------------------------------------------
    // The first one has a coral lid: the geyser stops there until you jet it
    g.rect(229, 78, 5, 13, tile::CORAL_ROCK);
    g.rect(230, 78, 3, 13, tile::AIR);
    g.rect(230, 83, 3, 2, tile::BRITTLE_CORAL);
    vent(&mut g, 231, 94, 18);
    // The east turbine walkway: coral, the wheel behind it, and the gate it
    // opens to the next geyser
    g.rect(244, 68, 16, 1, tile::REEF_SAND);
    g.rect(244, 69, 16, 1, tile::CORAL_ROCK);
    g.rect(246, 70, 2, 6, tile::BRITTLE_CORAL);
    turbine(&mut g, 256, 73, (258, 70, 259, 75));
    vent(&mut g, 261, 76, 17);
    // The twin geysers, one over the other
    vent(&mut g, 268, 60, 9);
    g.rect(271, 53, 6, 1, tile::REEF_SAND);
    g.rect(272, 54, 5, 1, tile::CORAL_ROCK);
    vent(&mut g, 276, 53, 12);
    g.rect(279, 40, 3, 1, tile::REEF_SAND);

    // ------------------------------------------------------------------
    // 8. The east rim: a pond, and a coral stack with a geyser beside it
    // ------------------------------------------------------------------
    g.rect(322, EAST, 6, 3, tile::WATER);
    g.rect(301, 35, 5, 1, tile::REEF_SAND);
    // (an arch: you walk under it)
    g.rect(302, 36, 3, 2, tile::CORAL_ROCK);
    g.rect(303, 38, 1, 2, tile::CORAL_ROCK);
    vent(&mut g, 299, EAST, 10);

    g.frame();
    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(26, WEST, "REEF BASIN", tile::REEF_SAND);
    g.shrine(205, G, "TIDEPOOL POINT", tile::REEF_SAND);
    g.shrine(84, 50, "BRITTLE ARCH", tile::REEF_SAND);
    g.shrine(161, 66, "GEYSER CHASM", tile::REEF_SAND);
    g.shrine(128, 80, "TURBINE REEF", tile::REEF_SAND);
    g.shrine(240, 76, "VENT CHIMNEYS", tile::REEF_SAND);
    g.portal_at_shrine(1);

    g.brawl(
        "CALDERA BRAWL",
        340,
        EAST,
        &[EnemyKind::PufferOrb, EnemyKind::ReefShrimp, EnemyKind::VentCrab, EnemyKind::AnemoneJelly],
    );
    g.guardian(GuardianKind::SteamNautilus, "STEAM NAUTILUS", (ARENA_L + ARENA_R) / 2, G, NAUT_W, 12);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = NAUT_H;
        gd.y = (G as f32 - 5.0) * TS;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Thermal Pearls (goals)
    // ------------------------------------------------------------------
    g.fragment(41, 32, "On the Reef Basin lookout above the village geyser");
    g.fragment(56, 48, "Inside the Brittle Arch behind the pink coral");
    g.fragment(164, 64, "High above the middle of the Geyser Chasm");
    g.fragment(102, 78, "In the vault opened by the Turbine Reef wheel");
    g.fragment(252, 74, "Past the brittle coral on the east turbine walkway");
    g.fragment(280, 38, "At the top of the Vent Chimneys");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "CAPTAIN CORALIE",
        20,
        WEST,
        &[
            "Ahoy, explorer! Welcome to Coral Caldera, where warm sea meets volcanic steam.",
            "X fires your Thermal Jet: dash forward (or hold ▲ to jet up!), shatter pink brittle coral and spin shell turbines.",
            "Y flips the Caldera Pressure Valve. Every basalt vent erupts a warm geyser you can ride straight up!",
            "Each spinning turbine unlocks its coral reef gate for good.",
            "The Steam Nautilus wears a shell stomps can't dent. Let the steam build up, and erupt (Y) right when it drifts over a vent!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "KELP",
        31,
        WEST,
        &["Sea shells, reef pearls and waterproof snacks! ▲ to buy."],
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
        "LITTLE FIN",
        53,
        WEST,
        &[
            "Press Y next to the village vent and ride that geyser right onto the lookout!",
            "Hold ▲ and press X to jet straight up! One jet per jump, but a geyser gives it back.",
            "Blast pink brittle coral with X — it shatters like sea biscuit!",
            "Is a well blowing you out? Calm the geysers (Y) and you can drop right in!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE PEARL COMPASS",
        250,
        74,
        "LITTLE FIN: My Pearl Compass got wedged past the brittle coral on the east turbine walkway! Can you get it?",
        "LITTLE FIN: Climb the first Vent Chimney, on the far side of the crater, and blast the pink coral wall with X!",
        "LITTLE FIN: My Pearl Compass! Now it always points to warm water. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 23, WEST);
    g.decor(DecorKind::HouseA, 12, WEST);
    g.decor(DecorKind::CoralArch, 17, WEST);
    g.decor(DecorKind::SeaFan, 34, WEST);
    g.decor(DecorKind::AnchorPost, 56, WEST);
    g.decor(DecorKind::SeaFan, 45, WEST);
    g.decor(DecorKind::CoralArch, 78, 50);
    g.decor(DecorKind::SeaFan, 90, 50);
    g.decor(DecorKind::AnchorPost, 104, 64);
    g.decor(DecorKind::SeaFan, 84, 64);
    g.decor(DecorKind::CoralArch, 124, 80);
    g.decor(DecorKind::SeaFan, 131, 80);
    g.decor(DecorKind::AnchorPost, 142, G);
    g.decor(DecorKind::CoralArch, 201, G);
    g.decor(DecorKind::SeaFan, 220, 94);
    g.decor(DecorKind::CoralArch, 252, 68);
    g.decor(DecorKind::AnchorPost, 281, 60);
    g.decor(DecorKind::CoralArch, 310, EAST);
    g.decor(DecorKind::AnchorPost, 320, EAST);

    // 2 ring trials: through the village, and off the east rim to the floor
    g.trial(
        "REEF DASH",
        55,
        WEST,
        &[(44, 38), (36, 36), (28, 37), (20, 36), (12, 37), (5, 38)],
        20,
    );
    g.trial(
        "THERMAL RUN",
        288,
        EAST,
        &[(282, 48), (275, 57), (265, 57), (254, 65), (241, 73), (234, 88), (219, 91), (211, 104)],
        25,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 54, 48, 0);
    g.pickup(PickupKind::Relic, 87, 74, 0);
    g.pickup(PickupKind::Relic, 158, 116, 0);
    g.pickup(PickupKind::Relic, 191, 66, 0);
    g.pickup(PickupKind::Relic, 303, 34, 0);

    g.chest(43, WEST, ChestLoot::Orbs(15), false);
    g.chest(88, 50, ChestLoot::Orbs(20), false);
    g.chest(112, 64, ChestLoot::Orbs(20), false);
    g.chest(176, 72, ChestLoot::Orbs(25), false);
    g.chest(219, 94, ChestLoot::Orbs(25), false);
    g.chest(248, 68, ChestLoot::HeartContainer, false);
    g.chest(348, EAST, ChestLoot::Orbs(25), false);
    g.chest(83, 76, ChestLoot::Orbs(30), true);
    g.chest(162, G + 10, ChestLoot::Orbs(30), true);

    // Orbs show the way
    g.orbs(39, 32, 5, 1, 0);
    g.orbs(59, 38, 3, 1, 0);
    g.orbs(70, 41, 4, 0, 2);
    g.orbs(76, 66, 4, 0, 2);
    g.orbs(94, 52, 5, 0, 2);
    g.orbs(118, 66, 6, 0, 2);
    g.orbs(144, 70, 4, 1, 0);
    g.orbs(149, 62, 4, 2, 0);
    g.orbs(168, 65, 3, 2, 1);
    g.orbs(138, 82, 6, 0, 4);
    g.orbs(214, 95, 6, 0, 2);
    g.orbs(231, 79, 6, 0, 2);
    g.orbs(261, 61, 6, 0, 2);
    g.orbs(276, 44, 4, 0, 2);
    g.orbs(173, 116, 6, 2, 0);
    g.orb_arc(ARENA_L + 5, 106, 8, 2.0);
    g.orb_arc(ARENA_R - 13, 106, 8, 2.0);
    g.orbs(290, 43, 7, 1, 0);

    for (c, r) in [(4, 42), (107, 77), (181, 112), (272, 51), (324, 46), (211, 110)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(74, 49), (100, 63), (140, 107), (200, 107), (224, 93), (315, 43)] {
        g.pickup(PickupKind::Heart, c, r, 420);
    }
    for (c, r) in [(33, 39), (122, 79), (307, 43)] {
        g.pickup(PickupKind::BlockCrate, c, r, 900);
    }
    g.fishing_spot(8, WEST, -1);
    g.fishing_spot(329, EAST, -1);
    g.w.player.blocks = 10;

    // ------------------------------------------------------------------
    // Enemies
    // ------------------------------------------------------------------
    for (c, r) in [(80, 44), (110, 56), (152, 58), (224, 84), (318, 36)] {
        g.enemy(EnemyKind::PufferOrb, c, r, -1.0);
    }
    for (c, r) in [(86, 50), (104, 64), (176, G + 9), (242, 76), (312, EAST)] {
        g.enemy(EnemyKind::ReefShrimp, c, r, -1.0);
    }
    for (c, r) in [(114, 64), (124, 80), (218, 94), (296, EAST)] {
        g.enemy(EnemyKind::VentCrab, c, r, -1.0);
    }
    for (c, r) in [(128, 72), (170, 60), (208, 98), (270, 44)] {
        g.enemy(EnemyKind::AnemoneJelly, c, r, -1.0);
    }

    g.finish(0)
}
