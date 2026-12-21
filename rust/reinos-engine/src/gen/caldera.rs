// ============================================================================
// R-36 CORAL CALDERA (360 x 90): sunlit turquoise reef over volcanic vents.
// The Reef Basin, the Brittle Arch (shatter pink coral walls with Thermal Jet),
// the Geyser Chasm (toggle geothermal pressure ON to ride thermal plumes),
// the Shell Turbines (spin turbines with Thermal Jet to open reef gates),
// the Vent Chimneys, the Steam Nautilus's Caldera Arena, and Tidepool Point.
//  - X fires a Thermal Jet burst (propels Rumbo forward or up, shatters
//    BRITTLE_CORAL, and spins TURBINE -> TURBINE_ON to open linked REEF_GATE).
//  - Y toggles Caldera Pressure ON/OFF: every GEYSER_VENT erupts a rising
//    GEYSER_PLUME column that lifts Rumbo and flips the Steam Nautilus!
// ============================================================================

use super::Gen;
use crate::sim::caldera::{G, LINK_TURBINE, NAUT_H, NAUT_W};
use crate::types::*;

const COLS: usize = 360;
const ROWS: usize = 90;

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

pub fn build() -> RealmWorld {
    let mut g = Gen::new(RealmId::Caldera, COLS, ROWS, 3_636_363);
    g.w.hint = "Reef Basin • X blasts a Thermal Jet (breaks coral & spins turbines), Y toggles Geysers".to_string();

    let w = COLS as i32 - 2;
    g.rect(1, G, w, 1, tile::REEF_SAND);
    g.rect(1, G + 1, w, 4, tile::CORAL_ROCK);
    g.rect(1, G + 5, w, ROWS as i32 - G - 6, tile::STONE);
    g.frame();

    // ------------------------------------------------------------------
    // 1. Reef Basin: lagoon pond + lookout reached by a village geyser
    // ------------------------------------------------------------------
    g.rect(40, G, 4, 3, tile::WATER);
    vent(&mut g, 46, G, 8);
    g.rect(49, 67, 5, 1, tile::REEF_SAND);
    g.secret(49, 64, 5, 3);

    // ------------------------------------------------------------------
    // 2. Brittle Arch: pink porous coral walls shattered by Thermal Jet (X)
    // ------------------------------------------------------------------
    g.rect(65, 66, 20, 2, tile::CORAL_ROCK);
    g.rect(68, 68, 2, 6, tile::BRITTLE_CORAL);
    g.rect(80, 68, 2, 6, tile::BRITTLE_CORAL);
    g.secret(72, 68, 6, 6);

    // ------------------------------------------------------------------
    // 3. Geyser Chasm: ride twin rising geysers across a boiling rift
    // ------------------------------------------------------------------
    g.rect(106, G, 26, 6, tile::AIR);
    g.rect(106, G + 6, 26, 1, tile::LAVA);
    g.rect(112, G + 2, 2, 4, tile::CORAL_ROCK);
    vent(&mut g, 112, G + 2, 10);
    g.rect(123, G + 2, 2, 4, tile::CORAL_ROCK);
    vent(&mut g, 123, G + 2, 10);
    g.rect(116, 67, 5, 1, tile::PLANK);

    // ------------------------------------------------------------------
    // 4. Shell Turbine Reef: spin turbines with Thermal Jet (X) to open gates
    // ------------------------------------------------------------------
    g.rect(154, 67, 26, 1, tile::REEF_SAND);
    g.rect(154, 68, 26, 6, tile::CORAL_ROCK);
    g.rect(164, 69, 16, 5, tile::AIR);
    vent(&mut g, 151, G, 9);
    turbine(&mut g, 160, 66, (178, 69, 179, 73));
    g.secret(168, 69, 6, 4);
    // Second brittle coral wall & turbine on the east rim
    g.rect(185, 68, 12, 1, tile::PLANK);
    g.rect(189, 64, 2, 4, tile::BRITTLE_CORAL);
    turbine(&mut g, 195, 67, (198, 66, 199, 73));

    // ------------------------------------------------------------------
    // 5. Vent Chimneys: tiered thermal elevator shafts
    // ------------------------------------------------------------------
    g.rect(214, G, 24, 5, tile::AIR);
    g.rect(214, G + 5, 24, 1, tile::SPIKES);
    g.rect(218, G + 1, 2, 4, tile::CORAL_ROCK);
    vent(&mut g, 218, G + 1, 11);
    g.rect(222, 65, 6, 1, tile::REEF_SAND);
    g.rect(230, G + 1, 2, 4, tile::CORAL_ROCK);
    vent(&mut g, 230, G + 1, 12);
    g.rect(225, 61, 6, 1, tile::PLANK);
    g.secret(225, 58, 6, 3);

    // ------------------------------------------------------------------
    // 6. Caldera Basin (Guardian Arena, cols 252..=298): two floor vents
    //    that blast the Steam Nautilus upside-down when pressure turns ON!
    // ------------------------------------------------------------------
    vent(&mut g, 264, G, 10);
    vent(&mut g, 286, G, 10);

    // ------------------------------------------------------------------
    // 7. Tidepool Point
    // ------------------------------------------------------------------
    g.rect(330, G, 5, 3, tile::WATER);

    g.compute_surface();

    // ------------------------------------------------------------------
    // Shrines, portal, Combat Challenge and guardian
    // ------------------------------------------------------------------
    g.shrine(6, G, "REEF BASIN", tile::REEF_SAND);
    g.shrine(315, G, "TIDEPOOL POINT", tile::REEF_SAND);
    g.shrine(58, G, "BRITTLE ARCH", tile::REEF_SAND);
    g.shrine(99, G, "GEYSER CHASM", tile::REEF_SAND);
    g.shrine(144, G, "TURBINE REEF", tile::REEF_SAND);
    g.shrine(206, G, "VENT CHIMNEYS", tile::REEF_SAND);
    g.portal_at_shrine(1);

    g.brawl(
        "CALDERA BRAWL",
        346,
        G,
        &[EnemyKind::PufferOrb, EnemyKind::ReefShrimp, EnemyKind::VentCrab, EnemyKind::AnemoneJelly],
    );
    g.guardian(GuardianKind::SteamNautilus, "STEAM NAUTILUS", 275, G, NAUT_W, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = NAUT_H;
        gd.y = (G as f32 - 5.0) * TS;
        gd.home_y = gd.y;
    }

    // ------------------------------------------------------------------
    // 6 Thermal Pearls (goals)
    // ------------------------------------------------------------------
    g.fragment(51, 66, "On the Reef Basin lookout above the village geyser");
    g.fragment(75, 72, "Inside the Brittle Arch behind the pink coral");
    g.fragment(118, 66, "High above the middle of the Geyser Chasm");
    g.fragment(171, 72, "In the vault opened by the Turbine Reef wheel");
    g.fragment(192, 67, "Past the brittle coral on the east turbine walkway");
    g.fragment(228, 60, "At the top of the Vent Chimneys");
    g.w.fragments_needed = 6;

    // ------------------------------------------------------------------
    // Villagers, quest, shop and ring trials
    // ------------------------------------------------------------------
    g.npc(
        NpcKind::Elder,
        "CAPTAIN CORALIE",
        18,
        G,
        &[
            "Ahoy, explorer! Welcome to Coral Caldera, where warm sea meets volcanic steam.",
            "X fires your Thermal Jet: dash forward (or hold ▲ to jet up!), shatter pink brittle coral and spin shell turbines.",
            "Y flips the Caldera Pressure Valve. Every basalt vent erupts a warm geyser you can ride straight up!",
            "Each spinning turbine unlocks its coral reef gate for good.",
            "The Steam Nautilus wears a shell stomps can't dent. Flip the geysers ON (Y) when it drifts over a vent!",
        ],
        &[],
    );
    g.npc(
        NpcKind::Merchant,
        "KELP",
        26,
        G,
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
        33,
        G,
        &[
            "Flip Y by the village pond and ride that geyser right onto the lookout!",
            "Hold ▲ and press X to jet straight up with your Thermal Jet!",
            "Blast pink brittle coral with X — it shatters like sea biscuit!",
            "Watch the Steam Nautilus float over one of the two arena vents, then hit Y!",
        ],
        &[],
    );
    g.quest(
        2,
        "THE PEARL COMPASS",
        193,
        67,
        "LITTLE FIN: My Pearl Compass got wedged past the brittle coral on the east turbine walkway! Can you get it?",
        "LITTLE FIN: Ride up the Turbine Reef geyser and blast the pink coral wall with X!",
        "LITTLE FIN: My Pearl Compass! Now it always points to warm water. Thank you!",
    );

    // World decoration (>= 12)
    g.decor(DecorKind::Sign, 3, G);
    g.decor(DecorKind::HouseA, 12, G);
    g.decor(DecorKind::CoralArch, 22, G);
    g.decor(DecorKind::SeaFan, 37, G);
    g.decor(DecorKind::AnchorPost, 54, G);
    g.decor(DecorKind::SeaFan, 90, G);
    g.decor(DecorKind::CoralArch, 102, G);
    g.decor(DecorKind::AnchorPost, 138, G);
    g.decor(DecorKind::SeaFan, 181, G);
    g.decor(DecorKind::CoralArch, 210, G);
    g.decor(DecorKind::AnchorPost, 245, G);
    g.decor(DecorKind::CoralArch, 306, G);
    g.decor(DecorKind::SeaFan, 323, G);
    g.decor(DecorKind::AnchorPost, 338, G);
    g.decor(DecorKind::CoralArch, 355, G);

    // 2 ring trials
    g.trial(
        "REEF DASH",
        3,
        G,
        &[(8, 71), (13, 70), (18, 71), (23, 69), (28, 70), (33, 71)],
        20,
    );
    g.trial(
        "THERMAL RUN",
        239,
        G,
        &[(241, 72), (243, 70), (245, 69), (247, 70), (249, 72), (251, 73)],
        20,
    );

    // ------------------------------------------------------------------
    // Relics, chests, orbs, blocks and fishing
    // ------------------------------------------------------------------
    g.pickup(PickupKind::Relic, 52, 66, 0);
    g.pickup(PickupKind::Relic, 74, 72, 0);
    g.pickup(PickupKind::Relic, 170, 72, 0);
    g.pickup(PickupKind::Relic, 227, 60, 0);
    g.pickup(PickupKind::Relic, 352, 73, 0);

    g.chest(36, G, ChestLoot::Orbs(15), false);
    g.chest(86, G, ChestLoot::Orbs(20), false);
    g.chest(103, G, ChestLoot::Orbs(20), false);
    g.chest(157, 67, ChestLoot::Orbs(25), false);
    g.chest(202, G, ChestLoot::Orbs(25), false);
    g.chest(243, G, ChestLoot::HeartContainer, false);
    g.chest(311, G, ChestLoot::Orbs(25), false);
    g.chest(10, G, ChestLoot::Orbs(30), true);
    g.chest(173, 74, ChestLoot::Orbs(30), true);

    g.orbs(49, 66, 4, 1, 0);
    g.orbs(71, 72, 6, 1, 0);
    g.orbs(116, 66, 5, 1, 0);
    g.orbs(156, 66, 8, 1, 0);
    g.orbs(186, 67, 5, 1, 0);
    g.orbs(223, 64, 4, 1, 0);
    g.orbs(226, 60, 4, 1, 0);
    g.orb_arc(260, 72, 8, 2.0);
    g.orb_arc(280, 72, 8, 2.0);
    g.orbs(318, 73, 10, 1, 0);

    for (c, r) in [(24, 72), (75, 64), (118, 63), (171, 65), (229, 58), (326, 72)] {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    for (c, r) in [(54, 72), (92, 72), (136, 72), (147, 72), (204, 72), (318, 72)] {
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
    for (c, r) in [(62, 63), (110, 62), (165, 61), (224, 59), (308, 64)] {
        g.enemy(EnemyKind::PufferOrb, c, r, -1.0);
    }
    for (c, r) in [(88, G), (139, G), (159, 67), (242, G), (321, G)] {
        g.enemy(EnemyKind::ReefShrimp, c, r, -1.0);
    }
    for (c, r) in [(94, G), (141, G), (200, G), (310, G)] {
        g.enemy(EnemyKind::VentCrab, c, r, -1.0);
    }
    for (c, r) in [(76, 62), (128, 62), (188, 61), (340, 64)] {
        g.enemy(EnemyKind::AnemoneJelly, c, r, -1.0);
    }

    g.finish(0)
}
