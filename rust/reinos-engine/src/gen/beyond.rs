// ============================================================================
// Pieces shared by the maps of BEYOND THE MAP (R-39, R-40 and R-41). They all
// use the shared `REALM_*` and `LOCK*` tiles, drawn by the client in each
// realm's own way.
// ============================================================================

use super::Gen;
use crate::sim::beyond::LINK_LOCK;
use crate::types::*;

pub const TOP: u8 = tile::REALM_TOP;
pub const WALL: u8 = tile::REALM_WALL;

/// Solid ground from `top` down to the bottom of the map, all along it
pub fn ground(g: &mut Gen, top: i32) {
    let (cols, rows) = (g.cols(), g.rows());
    g.rect(1, top, cols - 2, rows - top - 1, WALL);
    g.rect(1, top, cols - 2, 1, TOP);
    g.frame();
}

/// Digs c0..=c1 from row `top` down to a floor
pub fn room(g: &mut Gen, c0: i32, top: i32, c1: i32, floor: i32) {
    g.rect(c0, top, c1 - c0 + 1, floor - top, tile::AIR);
    g.rect(c0, floor, c1 - c0 + 1, 1, TOP);
}

/// A solid block with the realm's ground on top, down to row `bottom`
pub fn block(g: &mut Gen, c0: i32, top: i32, c1: i32, bottom: i32) {
    g.rect(c0, top, c1 - c0 + 1, bottom - top + 1, WALL);
    g.rect(c0, top, c1 - c0 + 1, 1, TOP);
}

pub fn shelf(g: &mut Gen, c0: i32, c1: i32, r: i32) {
    g.rect(c0, r, c1 - c0 + 1, 1, TOP);
}

pub fn plank(g: &mut Gen, c0: i32, c1: i32, r: i32) {
    g.rect(c0, r, c1 - c0 + 1, 1, tile::PLANK);
}

pub fn sea(g: &mut Gen, c0: i32, c1: i32, top: i32, depth: i32) {
    g.rect(c0, top, c1 - c0 + 1, depth, tile::REALM_SEA);
}

/// A lock at (c, r) that opens the gate in c0..=c1 x r0..=r1 for good
pub fn lock(g: &mut Gen, c: i32, r: i32, gate: (i32, i32, i32, i32)) {
    g.set(c, r, tile::LOCK);
    let (c0, r0, c1, r1) = gate;
    g.rect(c0, r0, c1 - c0 + 1, r1 - r0 + 1, tile::LOCK_GATE);
    g.w.links.push(Link { c, r, c0, r0, c1, r1, kind: LINK_LOCK });
}

/// The guardian stands at column `c` with its feet on `floor`
pub fn guardian(g: &mut Gen, kind: GuardianKind, name: &'static str, c: i32, floor: i32, w: f32, h: f32) {
    g.guardian(kind, name, c, floor, w, 8);
    if let Some(gd) = g.w.guardian.as_mut() {
        gd.h = h;
        gd.y = floor as f32 * TS - h;
        gd.home_y = gd.y;
    }
}

/// The five things every merchant of these realms sells
pub const SHOP: [(ShopKind, i32); 5] = [
    (ShopKind::TreasureMap, 25),
    (ShopKind::BlockPack, 20),
    (ShopKind::DashTurbo, 70),
    (ShopKind::HeartContainer, 55),
    (ShopKind::OrbMagnet, 40),
];
