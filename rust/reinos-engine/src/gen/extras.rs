// ============================================================================
// 3.50: what the first five realms gained on top of what they had: more orbs
// along the new paths. They go in after everything else, at the end of the
// list of pickups, because saves keep the pickups by index: a save from an
// older version simply finds these ones still there to be picked up.
// ============================================================================

use super::{Gen, Rng};
use crate::types::*;

/// (column, row, amount, step in columns, step in rows)
type Trail = (i32, i32, i32, i32, i32);

const ROOTS: [Trail; 9] = [
    (80, 42, 4, 1, 0),    // the burrow
    (129, 34, 8, 0, -2),  // inside the tree
    (118, 28, 6, 1, 0),   // its branches
    (135, 23, 7, 1, 0),   //
    (119, 18, 5, 1, 0),   //
    (46, 51, 6, 2, 0),    // tunnels
    (116, 50, 7, 2, 0),   //
    (208, 51, 10, 2, 0),  //
    (305, 51, 12, 2, 0),  //
];
const INK: [Trail; 9] = [
    (123, 74, 9, 1, 0),   // the ink bottle
    (307, 11, 12, 1, 0),  // the new sky island
    (46, 84, 5, 2, 0),    // the road of paper boats
    (82, 84, 6, 2, 0),    //
    (103, 84, 6, 2, 0),   //
    (147, 84, 6, 2, 0),   //
    (256, 84, 14, 2, 0),  //
    (319, 84, 8, 2, 0),   //
    (362, 84, 7, 2, 0),   //
];
const MAGNET: [Trail; 7] = [
    (60, 34, 5, 2, -4),   // along the rails of the trolleys
    (83, 10, 10, 3, -1),  //
    (210, 32, 5, 3, -6),  //
    (287, 35, 6, 3, -2),  //
    (182, 80, 9, 1, 0),   // the submarine
    (196, 80, 8, 1, 0),   //
    (320, 14, 9, 1, 0),   //
];
const STORM: [Trail; 7] = [
    (52, 54, 8, 3, -1),   // the high road
    (79, 47, 9, 1, 0),    //
    (92, 45, 6, 3, -1),   //
    (113, 40, 10, 1, 0),  //
    (127, 42, 6, 3, 1),   //
    (249, 95, 6, 3, -1),  // the low road
    (269, 89, 11, 1, 0),  //
];
const CLOCK: [Trail; 10] = [
    (150, 92, 5, 2, 0),   // the Mainspring
    (124, 92, 7, 2, 0),   //
    (107, 94, 6, 1, 0),   //
    (45, 59, 8, 1, 0),    // the old belfry
    (102, 58, 9, 2, 0),   // on the roof of the pendulum hallway
    (182, 42, 10, 1, 0),  // rooftops
    (197, 48, 8, 1, 0),   //
    (210, 49, 8, 2, 0),   // along the gondola
    (232, 54, 9, 1, 0),   //
    (250, 62, 3, 3, 2),   // down to the garden
];

pub fn add(w: RealmWorld) -> RealmWorld {
    let (trails, big): (&[Trail], &[(i32, i32)]) = match w.realm {
        RealmId::Roots => (&ROOTS, &[(83, 42), (116, 27), (143, 22), (117, 17)]),
        RealmId::Ink => (&INK, &[(133, 69), (134, 69), (191, 60), (309, 6), (315, 6), (228, 52), (261, 52)]),
        RealmId::Magnet => (&MAGNET, &[(182, 79), (203, 79), (312, 17), (328, 14), (99, 82), (291, 88)]),
        RealmId::Storm => (&STORM, &[(84, 46), (118, 39), (152, 70), (278, 88), (277, 57)]),
        RealmId::Clock => (&CLOCK, &[(53, 59), (119, 58), (192, 42), (168, 34), (107, 90), (109, 90), (217, 87), (242, 87)]),
        _ => return w,
    };
    let mut g = Gen { w, rng: Rng::new(0x3500) };
    for &(c, r, n, dc, dr) in trails {
        g.orbs(c, r, n, dc, dr);
    }
    for &(c, r) in big {
        g.pickup(PickupKind::BigOrb, c, r, 0);
    }
    g.w
}
