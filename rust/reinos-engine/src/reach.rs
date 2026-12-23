// ============================================================================
// Reachability with real movement (tests only). `tests::reachable` floods the
// free cells, so a ledge too high to jump to still counts as reachable. This
// explorer plays instead: from every place where Rumbo can stand (or cling to
// honey, or float in a geyser) it tries short runs of real buttons with the
// real engine step, and keeps every new place it gets to. No upgrades, no
// blocks, no drill and no damage allowed: whatever it reaches, any player can.
//  - Critters, the guardian and the villagers are taken away; what's left is
//    the map and the tools of the realm.
//  - What the tools open stays open (gates, bridges, honey, broken coral), so
//    it goes over the known places again until nothing new opens.
// Made for R-34 to R-36, but any realm can add its tools in `moves`.
// ============================================================================

use crate::gen::{build_realm_world, Rng};
use crate::types::*;
use std::collections::{HashMap, HashSet};

const L: u32 = 1;
const R: u32 = 2;
const UP: u32 = 4;
const A: u32 = 16;
const B: u32 = 32;
const X: u32 = 64;
const Y: u32 = 128;

/// A run of buttons: (buttons, frames) one after the other
type Script = Vec<(u32, u16)>;

/// Where Rumbo can start a new run from: cell of the feet, how he holds on
/// (0 standing, 1 honey, 2 geyser, 3 swimming, 4 on a vine or a scarf, 5 on Pip, 6 on a
/// knitted bridge, 40 + k standing with the stamp on parcel k) and whether the geysers are on
type Key = (i16, i16, u8, bool);

struct Node {
    key: Key,
    player: Player,
    /// Where the moving platforms were, and the one he was on
    ferries: Vec<Ferry>,
    riding: Option<usize>,
    /// R-39: what was knitted at the time
    knit: Vec<(i32, i32, u8)>,
    scarf: Vec<(i32, i32)>,
}

pub struct Report {
    /// Things nobody can get to: "chest at 10,74"...
    pub missing: Vec<String>,
    /// Places you can get into but not walk out of to any shrine
    pub traps: Vec<(i16, i16)>,
    pub places: usize,
    /// The map as it is once everything the tools open is open
    pub world: RealmWorld,
    pub stand: HashSet<(i16, i16)>,
}

struct Goal {
    what: String,
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    /// `y` is the height of the feet instead of the center
    feet: bool,
    done: bool,
}

fn goals(w: &RealmWorld) -> Vec<Goal> {
    let mut out = Vec::new();
    let mut add = |what: String, x: f32, y: f32, rx: f32, ry: f32, feet: bool| {
        let what = format!("{what} at {},{}", (x / TS) as i32, (y / TS) as i32);
        out.push(Goal { what, x, y, rx, ry, feet, done: false });
    };
    for s in &w.shrines {
        add(format!("shrine {}", s.name), s.x, s.y, 28.0, 8.0, true);
    }
    for c in &w.chests {
        add("chest".into(), c.x, c.y, 22.0, 8.0, true);
    }
    for f in &w.fragments {
        add(format!("goal '{}'", f.hint), f.x, f.y, 20.0, 24.0, false);
    }
    for p in &w.pickups {
        if p.kind == PickupKind::UpTurboDrill {
            // In the Vein Cave: veins.rs checks that you can dig your way in
            continue;
        }
        add(p.kind.as_str().to_string(), p.x, p.y, 20.0, 24.0, false);
    }
    for t in &w.trials {
        add(format!("trial {}", t.name), t.x, t.y, 20.0, 8.0, true);
        for (k, &(x, y)) in t.rings.iter().enumerate() {
            add(format!("ring {k} of {}", t.name), x, y, 26.0, 30.0, false);
        }
    }
    for b in &w.brawls {
        add(format!("brawl {}", b.name), b.x, b.y, 24.0, 8.0, true);
    }
    for n in &w.npcs {
        add(format!("villager {}", n.name), n.x, n.y, 24.0, 8.0, true);
    }
    for f in &w.fishing_spots {
        add("fishing spot".into(), f.x, f.y, 16.0, 8.0, true);
    }
    for (i, &(x, y)) in w.home.doors.iter().enumerate() {
        add(format!("house door {i}"), x, y, 16.0, 8.0, true);
    }
    if w.gong_x > 0.0 {
        add("gong".into(), w.gong_x, w.gong_y, 24.0, 8.0, true);
    }
    // The cave of the veins is dug into: its chest and secret are the last ones
    let cave = w.chests.last().map(|c| format!("chest at {},{}", (c.x / TS) as i32, (c.y / TS) as i32));
    out.retain(|g| Some(&g.what) != cave.as_ref());
    for s in w.secrets.iter().take(w.secrets.len() - 1) {
        out.push(Goal {
            what: format!("secret at {},{}", (s.x / TS) as i32, (s.y / TS) as i32),
            x: s.x + s.w * 0.5,
            y: s.y + s.h * 0.5,
            rx: s.w * 0.5,
            ry: s.h * 0.5,
            feet: false,
            done: false,
        });
    }
    out
}

/// The runs to try: moves (they end in a new place) and tools (only what they
/// open counts)
fn moves(realm: RealmId, mode: u8) -> (Vec<Script>, Vec<Script>) {
    let mut m: Vec<Script> = Vec::new();
    let mut tools: Vec<Script> = Vec::new();
    for d in [L, R] {
        // Off a wall: up, across and down
        if mode == 1 {
            m.push(vec![(d | A, 50)]);
            m.push(vec![(A, 20), (d, 45)]);
            m.push(vec![(d, 10), (0, 50)]);
            continue;
        }
        m.push(vec![(d, 14)]);
        // Walking jumps, long and short
        m.push(vec![(d | A, 50)]);
        m.push(vec![(d | A, 6), (d, 40)]);
        // Straight up, then to the side (ledges overhead)
        m.push(vec![(A, 12), (A | d, 45)]);
        m.push(vec![(A, 20), (d, 45)]);
        // Forward, then back (round the edge of a ledge)
        m.push(vec![(d | A, 14), (A | (L + R - d), 45)]);
        // B: a dash, and a running jump out of it
        m.push(vec![(d | B, 14), (d | B | A, 60)]);
        // Straight down off an edge
        m.push(vec![(d, 10), (0, 50)]);
    }
    m.push(vec![(A, 55)]);
    if mode == 3 {
        // Swimming: up, down and out of the water
        m.push(vec![(UP, 30)]);
        m.push(vec![(8, 30)]);
        for d in [L, R] {
            m.push(vec![(UP | d, 20), (UP | d | A, 45)]);
            m.push(vec![(d | A, 40)]);
        }
    }
    match realm {
        RealmId::Roots | RealmId::Ink | RealmId::Magnet | RealmId::Storm | RealmId::Clock => {
            // Down through a one-way ledge, and up and down the vines
            m.push(vec![(8 | A, 4), (8, 20), (0, 40)]);
            m.push(vec![(UP, 30)]);
            m.push(vec![(8, 30)]);
            for d in [L, R] {
                m.push(vec![(UP, 6), (UP | d, 30)]);
                m.push(vec![(d, 30), (0, 110)]);
            }
            if realm == RealmId::Ink {
                // Blue ink on the floor ahead, and a bounce on it
                for d in [L, R] {
                    m.push(vec![(d, 1), (8 | X, 1), (0, 14), (d, 90)]);
                    m.push(vec![(d, 1), (8 | X, 1), (0, 14), (d, 22), (0, 24), (d, 50)]);
                }
            }
            if realm == RealmId::Storm {
                for d in [L, R] {
                    // A gust at the top of the jump
                    m.push(vec![(d | A, 18), (d | Y, 1), (d, 70)]);
                    m.push(vec![(A, 18), (Y, 1), (d, 60)]);
                    m.push(vec![(d, 14), (0, 130)]);
                    // Hook a ring, swing, let go and gust
                    for (air, swing) in [(1, 25), (14, 18), (14, 30), (14, 45), (30, 25), (30, 40)] {
                        m.push(vec![(d | A, air), (d | X, 1), (d, swing), (d | A, 20), (d | Y, 1), (d, 70)]);
                        // ...or on to the next ring
                        m.push(vec![
                            (d | A, air),
                            (d | X, 1),
                            (d, swing),
                            (d | A, 12),
                            (d | X, 1),
                            (d, 28),
                            (d | A, 20),
                            (d | Y, 1),
                            (d, 70),
                        ]);
                    }
                    m.push(vec![(d | A, 14), (d | X, 1), (UP, 50), (A, 20), (Y, 1), (d, 60)]);
                }
            }
            if realm == RealmId::Magnet {
                // The other pole: it calls the trolleys
                m.push(vec![(Y, 1), (0, 150)]);
                for d in [L, R] {
                    m.push(vec![(Y, 1), (d | A, 50)]);
                    m.push(vec![(Y, 1), (0, 100), (d | A, 50)]);
                    m.push(vec![(Y, 1), (0, 400), (d | A, 50)]);
                }
            }
        }
        RealmId::Savanna => {
            for d in [L, R] {
                tools.push(vec![(d, 1), (X, 1), (0, 75)]);
                tools.push(vec![(d, 1), (A, 12), (A | X, 1), (0, 80)]);
                // Throw one way and jump down the other: it flies home to you
                tools.push(vec![(d, 1), (X, 1), (L + R - d, 90)]);
            }
            tools.push(vec![(Y, 1), (0, 80)]);
            tools.push(vec![(A, 14), (A | Y, 1), (0, 80)]);
        }
        RealmId::Apiary => {
            for d in [L, R] {
                tools.push(vec![(d, 1), (X, 1), (0, 66)]);
                tools.push(vec![(d, 1), (UP | X, 1), (0, 66)]);
                tools.push(vec![(d, 1), (A, 12), (A | X, 1), (0, 66)]);
                tools.push(vec![(d, 1), (A, 12), (A | UP | X, 1), (0, 66)]);
                // Smoke, then through the bees
                m.push(vec![(Y, 1), (d, 100)]);
                m.push(vec![(Y, 1), (d | A, 50), (d, 30)]);
                if mode == 1 {
                    m.push(vec![(Y, 1), (d | UP, 110)]);
                    // In the middle of the bees: smoke, more honey and on
                    m.push(vec![(Y, 1), (d | UP | X, 1), (d | UP, 70)]);
                    m.push(vec![(d | UP, 80)]);
                    m.push(vec![(UP, 8), (d | UP | X, 1), (d | UP, 40)]);
                    m.push(vec![(A | d, 40)]);
                }
            }
        }
        RealmId::Caldera => {
            m.push(vec![(Y, 1), (0, 30)]);
            for d in [L, R] {
                m.push(vec![(d, 1), (X, 1), (d, 40)]);
                // Off an island, all the way down to the floor of the crater
                m.push(vec![(d, 14), (0, 130)]);
                m.push(vec![(d, 1), (A, 12), (X | A, 1), (d, 40)]);
                // Jump and jet up at the top of the jump
                m.push(vec![(d | A, 18), (d | UP | X, 1), (d, 50)]);
                m.push(vec![(A, 18), (UP | X, 1), (0, 8), (d, 50)]);
                if mode == 2 {
                    m.push(vec![(d, 50)]);
                    m.push(vec![(d, 1), (X, 1), (d, 50)]);
                    m.push(vec![(d, 1), (UP | X, 1), (0, 10), (d, 50)]);
                    m.push(vec![(d, 30), (Y, 1), (d, 50)]);
                }
            }
            if mode == 2 {
                m.push(vec![(0, 40)]);
            }
        }
        RealmId::Yarn | RealmId::Post | RealmId::Fossil => {
            // Down through a plank, up and down a scarf
            m.push(vec![(8 | A, 4), (8, 20), (0, 40)]);
            if mode == 4 {
                m.push(vec![(UP, 40)]);
                m.push(vec![(8, 30)]);
                for d in [L, R] {
                    m.push(vec![(UP, 6), (UP | d, 30)]);
                }
            }
            for d in [L, R] {
                m.push(vec![(d, 14), (0, 130)]);
                // A long way down, steering a little
                m.push(vec![(d | A, 60), (d, 20), (0, 180)]);
                m.push(vec![(d, 50), (0, 200)]);
                match realm {
                    RealmId::Yarn => {
                        m.push(vec![(d, 1), (X, 1), (d, 50)]);
                        m.push(vec![(d | A, 20), (d | UP | X, 1), (UP, 60)]);
                        for up in [0, UP] {
                            tools.push(vec![(d, 1), (up | Y, 1), (0, 4)]);
                            tools.push(vec![(d, 1), (A, 14), (A | up | Y, 1), (0, 4)]);
                        }
                    }
                    RealmId::Post => {
                        m.push(vec![(d, 1), (X, 1), (0, 56)]);
                        m.push(vec![(d, 1), (A, 14), (A | X, 1), (0, 56)]);
                        if mode >= 40 {
                            m.push(vec![(d | A, 16), (d | Y, 1), (d, 60)]);
                            m.push(vec![(d, 12), (Y, 1), (d, 40)]);
                        }
                    }
                    _ if mode == 5 => {
                        m.push(vec![(d, 1), (X, 1), (d, 40)]);
                        // Hop off at the top of the jump, before and after
                        for n in [10, 18, 24] {
                            m.push(vec![(d | A, n), (d | Y, 1), (d, 80)]);
                            m.push(vec![(A, n), (Y, 1), (0, 14), (d, 70)]);
                        }
                        m.push(vec![(d | B, 14), (d | B | A, 20), (d | Y, 1), (d, 80)]);
                    }
                    _ => {
                        tools.push(vec![(d, 1), (X, 1), (0, 90)]);
                        tools.push(vec![(d, 1), (A, 14), (A | X, 1), (0, 90)]);
                    }
                }
            }
            match realm {
                RealmId::Yarn => m.push(vec![(UP | X, 1), (UP, 60)]),
                RealmId::Post => {
                    m.push(vec![(UP | X, 1), (0, 56)]);
                    m.push(vec![(Y, 1), (0, 40)]);
                }
                _ => {
                    m.push(vec![(Y, 1), (0, 60)]);
                    tools.push(vec![(UP | X, 1), (0, 90)]);
                }
            }
        }
        _ => {}
    }
    (m, tools)
}

fn place(w: &RealmWorld) -> Option<Key> {
    let p = &w.player;
    let c = (w.pcx() / TS).floor() as i16;
    let r = ((p.y + p.h - 2.0) / TS).floor() as i16 + 1;
    if w.tile_at(c as i32, r as i32 - 1) == tile::SPIKES {
        // (the dash goes through thorns without a scratch)
        return None;
    }
    if w.realm == RealmId::Post {
        // Every parcel that is away goes home if you wait: places only count
        // with all of them there
        if let Some(b) = w.riding_parcel.map(|i| w.parcels[i]) {
            if (b.x - b.home_x).abs() > 1.0 || (b.y - b.home_y).abs() > 1.0 {
                return None;
            }
        }
        if let (true, Stamped::Parcel(k)) = (p.on_ground, w.stamped) {
            let b = &w.parcels[k];
            if (b.home_x - w.pcx()).hypot(b.home_y - p.y) < 20.0 * TS {
                return Some((c, r, 40 + k as u8, w.pressure));
            }
        }
    }
    if p.on_ground && w.pip_on {
        return Some((c, r, 5, false));
    }
    if p.on_ground {
        if w.tile_at(c as i32, r as i32) == tile::KNIT {
            return Some((c, r, 6, w.pressure));
        }
        // The cell that holds him up (at an edge the center may be over air)
        return Some((c, r, 0, w.pressure));
    }
    if p.swimming {
        return Some((c, r, 3, w.pressure));
    }
    if p.climbing {
        return Some((c, r, 4, w.pressure));
    }
    if w.honey_cling {
        return Some((c, r, 1, w.pressure));
    }
    let (pc, pr) = ((w.pcx() / TS) as i32, (w.pcy() / TS) as i32);
    if w.tile_at(pc, pr) == tile::GEYSER_PLUME {
        return Some((c, r, 2, w.pressure));
    }
    None
}

pub fn explore(level: usize) -> Report {
    explore_from(level, None)
}

/// The same from another place (column and row of the feet)
pub fn explore_from(level: usize, start: Option<(i32, i32)>) -> Report {
    let mut w = build_realm_world(level);
    let mut goals = goals(&w);
    w.enemies.clear();
    w.brawls.clear();
    w.guardian = None;
    w.npcs.clear();
    w.pickups.clear();
    w.chests.clear();
    w.fragments.clear();
    w.trials.clear();
    w.secrets.clear();
    w.fishing_spots.clear();
    w.decor.clear();
    w.quest = None;
    w.home.enabled = false;
    w.gong_x = -9999.0;
    w.wonder_wait = i32::MAX;
    w.vein_hinted = true;
    w.player.blocks = 0;
    // R-5: its gates open with your echo, which the explorer can't use
    w.time_gates.clear();
    for t in w.tiles.iter_mut().filter(|t| **t == tile::GATE) {
        *t = tile::AIR;
    }
    if let Some((c, r)) = start {
        w.player.x = c as f32 * TS + 6.0;
        w.player.y = r as f32 * TS - w.player.h;
    }
    for _ in 0..3 {
        w.step(RealmInput::default(), 640.0, 360.0);
    }
    let start = place(&w).expect("standing at the start");
    let shrine_cells: Vec<(i16, i16)> =
        w.shrines.iter().map(|s| ((s.x / TS) as i16, (s.y / TS) as i16)).collect();

    let mut nodes: Vec<Node> = vec![Node { key: start, player: w.player.clone(), ferries: w.ferries.clone(), riding: w.riding_ferry, knit: w.knit.clone(), scarf: w.scarf.clone() }];
    let mut index: HashMap<Key, usize> = HashMap::from([(start, 0)]);
    let mut edges: Vec<HashSet<usize>> = vec![HashSet::new()];
    let mut done_at: Vec<u32> = vec![u32::MAX];
    // Which way the tools have opened the map so far: grows with every change
    let mut opened = 0u32;
    let mut tiles = w.tiles.clone();
    let paint = w.paint.clone();
    let mut changed: Vec<(usize, u32)> = Vec::new();

    loop {
        // Places never tried, and then the ones near something that opened later
        let mut next = None;
        for i in 0..nodes.len() {
            if done_at[i] == u32::MAX {
                next = Some(i);
                break;
            }
        }
        if next.is_none() {
            next = (0..nodes.len()).find(|&i| {
                let (c, r) = (nodes[i].key.0 as i32, nodes[i].key.1 as i32);
                changed.iter().any(|&(k, n)| {
                    let (cc, rr) = ((k % w.cols) as i32, (k / w.cols) as i32);
                    n > done_at[i] && (cc - c).abs() <= 9 && (rr - r).abs() <= 13
                })
            });
        }
        let Some(i) = next else { break };
        done_at[i] = opened;
        let key = nodes[i].key;
        let (mut mv, tools) = moves(w.realm, key.2);
        // Rings, gusts, ink and currents: too many ways to combine them by
        // hand, so it also improvises (always the same way)
        if matches!(w.realm, RealmId::Ink | RealmId::Storm) {
            let mut rng = Rng::new(0x5EED ^ (key.0 as u32) << 12 ^ key.1 as u32);
            let mut dice = |n: u32| ((rng.next_f32() * n as f32) as u32).min(n - 1);
            for _ in 0..120 {
                let d = if dice(2) == 0 { L } else { R };
                let mut s: Script = vec![(d, 1)];
                for _ in 0..4 + dice(5) {
                    let d = if dice(6) == 0 { 0 } else { d };
                    let n = 4 + dice(40) as u16;
                    s.push(match dice(8) {
                        0..=2 => (d | A, n),
                        3 | 4 => (d, n),
                        5 => (UP | d, n),
                        6 => (d | X, 1),
                        _ => (d | Y, 1),
                    });
                }
                s.push((if dice(2) == 0 { d } else { d | A }, 90));
                mv.push(s);
            }
            for d in [L, R] {
                // Up a current, and off it at the top
                for n in [20, 45, 80, 140] {
                    mv.push(vec![(d | A, 30), (A, n), (d | A, 90)]);
                    mv.push(vec![(d, 40), (A, n), (d | A, 90)]);
                }
            }
        }
        // Moving platforms: ride on, or wait nearby for each moment of theirs
        let mut phases = vec![0.0f32; mv.len()];
        if nodes[i].riding.is_some() {
            for n in [30, 90, 200] {
                mv.push(vec![(0, n)]);
                phases.push(0.0);
            }
        } else if nodes[i].ferries.iter().any(|f| {
            let (x0, y0, x1, y1) = f.bounds();
            let (x, y) = (key.0 as f32 * TS, key.1 as f32 * TS);
            x > x0 - 8.0 * TS && x < x1 + 8.0 * TS && y > y0 - 4.0 * TS && y < y1 + 8.0 * TS
        }) {
            let base = mv.clone();
            for k in 1..8 {
                mv.extend(base.iter().cloned());
                phases.extend(base.iter().map(|_| k as f32 / 8.0));
            }
        }
        let n_moves = mv.len();
        for (si, script) in mv.into_iter().chain(tools).enumerate() {
            w.ferries.clone_from(&nodes[i].ferries);
            w.riding_ferry = nodes[i].riding;
            let phase = phases.get(si).copied().unwrap_or(0.0);
            if phase > 0.0 {
                for f in w.ferries.iter_mut().filter(|f| !matches!(f.path, FerryPath::Pole { .. })) {
                    f.t = (f.t + phase).fract();
                    f.settle();
                }
            }
            // Back to the place, with the map as opened so far
            w.rope_regrow.clear();
            w.logs.clear();
            w.player = nodes[i].player.clone();
            w.pressure = key.3;
            w.pressure_cool = 0;
            w.jet_cool = 0;
            w.jet_timer = 0;
            w.jet_air = false;
            w.honey_cool = 0;
            w.smoke_cool = 0;
            w.honey_shots.clear();
            w.swarm_calm.clear();
            w.boomerang = None;
            w.boom_cool = 0;
            w.honey_cling = key.2 == 1;
            w.player.invuln = 0;
            w.player.tool_cooldown = 0;
            w.player.polarity_cooldown = 0;
            w.paint.copy_from_slice(&paint);
            w.return_hold = 0;
            w.projectiles.clear();
            w.prev_jump = false;
            w.prev_fire = false;
            w.prev_spin = false;
            w.prev_run = false;
            w.prev_up = false;
            w.tiles.copy_from_slice(&tiles);
            match w.realm {
                RealmId::Yarn => {
                    w.knit.clone_from(&nodes[i].knit);
                    w.scarf.clone_from(&nodes[i].scarf);
                    for k in 0..w.knit.len() {
                        w.set_tile(w.knit[k].0, w.knit[k].1, tile::KNIT);
                    }
                    for k in 0..w.scarf.len() {
                        w.set_tile(w.scarf[k].0, w.scarf[k].1, tile::SCARF);
                    }
                    w.yarn_cool = 0;
                    w.thread_timer = 0;
                }
                RealmId::Post => {
                    w.post_reset();
                    if key.2 >= 40 {
                        w.stamped = Stamped::Parcel(key.2 as usize - 40);
                    }
                }
                RealmId::Fossil => {
                    w.pip_on = false;
                    w.fossil_reset();
                    w.pip_on = key.2 == 5;
                }
                _ => {}
            }
            if key.3 {
                w.set_geysers_now();
            }
            w.camera_x = w.pcx() - 320.0;
            w.camera_y = w.pcy() - 180.0;
            let hp = w.player.hp;
            let mut hurt = false;
            'run: for &(bits, frames) in &script {
                for _ in 0..frames {
                    w.step(RealmInput::from_bits(bits), 640.0, 360.0);
                    if w.player.hp < hp || w.player.death_timer > 0 || w.pip_cool > 40 {
                        hurt = true;
                        break 'run;
                    }
                    let (px, py, feet) = (w.pcx(), w.pcy(), w.player.y + w.player.h);
                    for g in goals.iter_mut().filter(|g| !g.done) {
                        let y = if g.feet { feet } else { py };
                        if (px - g.x).abs() <= g.rx && (y - g.y).abs() <= g.ry {
                            g.done = true;
                        }
                    }
                    if si >= n_moves {
                        continue;
                    }
                    if let Some(k) = place(&w) {
                        // In a geyser every second row is enough
                        if k.2 == 2 && k.1 % 2 != 0 {
                            continue;
                        }
                        let j = *index.entry(k).or_insert_with(|| {
                            let mut player = w.player.clone();
                            player.hp = hp;
                            nodes.push(Node { key: k, player, ferries: w.ferries.clone(), riding: w.riding_ferry, knit: w.knit.clone(), scarf: w.scarf.clone() });
                            edges.push(HashSet::new());
                            done_at.push(u32::MAX);
                            nodes.len() - 1
                        });
                        if j != i {
                            edges[i].insert(j);
                        }
                    }
                }
            }
            if hurt && si < n_moves {
                continue;
            }
            // What the tools opened for good
            if tiles == w.tiles {
                continue;
            }
            for k in 0..tiles.len() {
                let (old, new) = (tiles[k], w.tiles[k]);
                // In R-1 to R-5 only the gates stay open: loose stones grow back
                let early = matches!(
                    w.realm,
                    RealmId::Roots | RealmId::Ink | RealmId::Magnet | RealmId::Storm | RealmId::Clock
                );
                if old == new
                    || (early && old != tile::GATE)
                    || matches!(new, tile::GEYSER_PLUME | tile::SWARM_CALM | tile::SWARM | tile::KNIT | tile::SCARF)
                    || matches!(old, tile::KNIT | tile::SCARF)
                    || matches!(old, tile::GEYSER_PLUME)
                    || w.rope_regrow.iter().any(|&(c, r0, r1, _)| {
                        k % w.cols == c as usize && (r0..=r1).contains(&((k / w.cols) as i32))
                    })
                {
                    continue;
                }
                tiles[k] = new;
                opened += 1;
                changed.push((k, opened));
            }
        }
    }

    // Traps: places from which no shrine can be walked back to
    let mut back: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    for (i, e) in edges.iter().enumerate() {
        for &j in e {
            back[j].push(i);
        }
    }
    let mut safe = vec![false; nodes.len()];
    let mut stack: Vec<usize> = (0..nodes.len())
        .filter(|&i| {
            shrine_cells.iter().any(|&(c, r)| (nodes[i].key.0 - c).abs() <= 1 && nodes[i].key.1 == r)
        })
        .collect();
    while let Some(i) = stack.pop() {
        if !std::mem::replace(&mut safe[i], true) {
            stack.extend(back[i].iter().copied());
        }
    }
    let mut traps: Vec<(i16, i16)> =
        (0..nodes.len()).filter(|&i| !safe[i] && !(1..=4).contains(&nodes[i].key.2)).map(|i| (nodes[i].key.0, nodes[i].key.1)).collect();
    traps.sort();
    traps.dedup();
    w.tiles.copy_from_slice(&tiles);
    Report {
        missing: goals.iter().filter(|g| !g.done).map(|g| g.what.clone()).collect(),
        traps,
        places: nodes.len(),
        stand: nodes.iter().filter(|n| !(1..=4).contains(&n.key.2)).map(|n| (n.key.0, n.key.1)).collect(),
        world: w,
    }
}

/// The map around some cells, with the places reached marked: `·` for reached
pub fn show(rep: &Report, c0: i32, r0: i32, c1: i32, r1: i32) -> String {
    let mut s = String::new();
    for r in r0..=r1 {
        s.push_str(&format!("{r:3} "));
        for c in c0..=c1 {
            let t = rep.world.tile_at(c, r);
            s.push(if rep.stand.contains(&(c as i16, r as i16 + 1)) {
                '.'
            } else if is_solid(t) {
                '#'
            } else if t == tile::AIR {
                ' '
            } else {
                '~'
            });
        }
        s.push('\n');
    }
    s
}

#[test]
fn savanna_reach() {
    check(33);
}

#[test]
fn apiary_reach() {
    check(34);
}

#[test]
fn caldera_reach() {
    check(35);
}

#[test]
fn yarn_reach() {
    check(38);
}

#[test]
fn post_reach() {
    check(39);
}

#[test]
fn fossil_reach() {
    check(40);
}

/// To look at one of the first five realms by hand (the drill, the double
/// jump and the vines are left out, so it lists what needs them):
/// R=4 cargo test --release first_realms -- --nocapture --ignored
/// (FROM=col,row starts there; REACH_SHOW=c0,r0,c1,r1 draws a piece of the map)
#[test]
#[ignore]
fn first_realms() {
    let level = std::env::var("R").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
    let start = std::env::var("FROM").ok().map(|v| {
        let n: Vec<i32> = v.split(',').map(|x| x.parse().unwrap()).collect();
        (n[0], n[1])
    });
    let rep = explore_from(level, start);
    let orbs: Vec<&str> = rep.missing.iter().filter_map(|m| m.strip_prefix("orb at ")).collect();
    println!("{} places\ntraps {:?}\nmissing orbs {}", rep.places, rep.traps, orbs.join(" "));
    for m in rep.missing.iter().filter(|m| !m.starts_with("orb at ")) {
        println!("missing {m}");
    }
    if let Ok(v) = std::env::var("REACH_SHOW") {
        let n: Vec<i32> = v.split(',').map(|x| x.parse().unwrap()).collect();
        println!("{}", show(&rep, n[0], n[1], n[2], n[3]));
    }
}

/// Every chest, relic, goal, shrine, secret, ring, villager and quest item of
/// a realm can be got to by playing, and there is a way out of every place
fn check(level: usize) {
    let rep = explore(level);
    println!("R-{}: {} places", level + 1, rep.places);
    if let Ok(v) = std::env::var("REACH_SHOW") {
        let n: Vec<i32> = v.split(',').map(|x| x.parse().unwrap()).collect();
        println!("{}", show(&rep, n[0], n[1], n[2], n[3]));
    }
    assert!(rep.missing.is_empty(), "R-{}: nobody can get to {:#?}", level + 1, rep.missing);
    assert!(rep.traps.is_empty(), "R-{}: no way out of {:?}", level + 1, rep.traps);
}
