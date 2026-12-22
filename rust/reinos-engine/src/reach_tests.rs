// Reachability with real movement, for realms where a flood fill proves too
// little (R-37's glass is solid in one lens at a time, R-38's shelves need the
// Fizz Boost). An explorer starts at the first shrine and tries a set of short
// moves (hops, runs, drops and tool combos) from every spot it lands on, all
// played by the real engine at 60 Hz. Whatever it collects, a player can too.

use std::collections::HashMap;

use crate::gen::build_realm_world;
use crate::types::*;

/// Longest move, in frames (long falls included)
const MOVE_MAX: i32 = 200;

const GLASS: [u8; 6] = [
    tile::RUBY_ON,
    tile::RUBY_OFF,
    tile::EMERALD_ON,
    tile::EMERALD_OFF,
    tile::SAPPHIRE_ON,
    tile::SAPPHIRE_OFF,
];

/// One short move: a direction, and the frames when each button is pressed
#[derive(Clone, Copy, Debug, Default)]
struct Move {
    dir: i32,
    run: bool,
    /// Frames when the direction starts and stops
    from: i32,
    to: i32,
    jump: bool,
    down: bool,
    up: bool,
    /// Frames when X and Y are pressed (0 = never)
    x: [i32; 2],
    y: i32,
}

fn moves(realm: RealmId) -> Vec<Move> {
    let mut out = Vec::new();
    for dir in [-1, 1] {
        for to in [6, 40] {
            out.push(Move { dir, to, ..Default::default() });
        }
        for run in [false, true] {
            for (from, to) in [(0, 14), (0, 99), (12, 99)] {
                out.push(Move { dir, run, from, to, jump: true, ..Default::default() });
            }
        }
    }
    out.push(Move { jump: true, ..Default::default() });
    // Drop through a plank
    out.push(Move { down: true, jump: true, ..Default::default() });
    let mut tools = Vec::new();
    match realm {
        RealmId::Citadel => {
            tools.push(Move { x: [2, 0], ..Default::default() });
            for y in [2, 12, 18] {
                for x in [[0, 0], [6, 0], [y + 12, 0], [y + 20, 0]] {
                    tools.push(Move { jump: y > 2, up: true, x, y, ..Default::default() });
                    for dir in [-1, 1] {
                        tools.push(Move { dir, to: 2, jump: y > 2, x, y, ..Default::default() });
                    }
                }
            }
            for dir in [-1, 0, 1] {
                for (run, from, to) in [(false, 0, 99), (true, 0, 99), (false, 12, 99)] {
                    for x in [[8, 0], [20, 0], [8, 22]] {
                        tools.push(Move { dir, run, from, to, jump: true, x, ..Default::default() });
                    }
                }
            }
        }
        RealmId::Alchemy => {
            for dir in [-1, 1] {
                for jump in [false, true] {
                    for x in [2, 10, 18] {
                        tools.push(Move { dir, to: 2, jump, x: [x, 0], ..Default::default() });
                    }
                }
                for y in [12, 18, 26] {
                    for (run, from, to) in [(false, 0, 99), (true, 0, 99), (false, 14, 99), (false, 26, 99)] {
                        tools.push(Move { dir, run, from, to, jump: true, y, ..Default::default() });
                    }
                }
            }
            tools.push(Move { jump: true, y: 18, ..Default::default() });
            // A flask thrown from the top of a boost
            for dir in [-1, 1] {
                for x in [24, 30, 38] {
                    tools.push(Move { dir, to: 2, jump: true, x: [x, 0], y: 18, ..Default::default() });
                }
            }
        }
        _ => {}
    }
    out.extend(tools);
    out
}

fn input_at(m: &Move, t: i32) -> RealmInput {
    let on = t >= m.from && t < m.to;
    RealmInput {
        left: m.dir < 0 && on,
        right: m.dir > 0 && on,
        run: m.run,
        jump: m.jump && t < 24,
        down: m.down,
        up: m.up,
        fire: t > 0 && (t == m.x[0] || t == m.x[1]),
        spin: t > 0 && t == m.y,
        ..Default::default()
    }
}

/// A spot where Rumbo can stand still
#[derive(Clone, Copy, Debug)]
struct Spot {
    x: f32,
    y: f32,
    lens: u8,
    from: usize,
    by: Move,
}

struct Explorer {
    w: RealmWorld,
    spots: Vec<Spot>,
    /// Times each spot was explored
    tried: Vec<i32>,
    seen: HashMap<(i32, i32, u8), usize>,
    /// Glass, gates and acid as they are now: tells when a move changed the map
    opened: usize,
}

impl Explorer {
    fn new(level: usize) -> Self {
        let mut w = build_realm_world(level);
        w.enemies.clear();
        w.brawls.clear();
        w.trials.clear();
        w.npcs.clear();
        w.fishing_spots.clear();
        w.guardian = None;
        let opened = Self::opened(&w);
        Explorer { w, spots: Vec::new(), tried: Vec::new(), seen: HashMap::new(), opened }
    }

    /// Gates open, pedestals lit and acid cured so far (they never go back)
    fn opened(w: &RealmWorld) -> usize {
        (w.prisms_lit + w.cauldrons_lit + w.acid_cured) as usize
    }

    fn stand(&mut self, s: Spot) {
        let w = &mut self.w;
        if w.realm == RealmId::Citadel && w.lens != s.lens {
            w.lens = s.lens;
        }
        w.prism_rays.clear();
        w.flasks.clear();
        w.lens_pending.clear();
        w.lens_cool = 0;
        w.prism_cool = 0;
        w.flask_cool = 0;
        w.fizz_used = false;
        let hp = w.player.max_hp;
        let p = &mut w.player;
        p.x = s.x;
        p.y = s.y;
        p.vx = 0.0;
        p.vy = 0.0;
        p.on_ground = true;
        p.jump_buffer = 0;
        p.air_jumps = 0;
        p.dash_timer = 0;
        p.dash_cooldown = 0;
        p.slamming = false;
        p.drill_up = 0;
        p.climbing = false;
        p.hp = hp;
        p.invuln = 0;
        p.star_timer = 0;
        p.death_timer = 0;
        p.oxygen = p.max_oxygen;
        p.last_safe_x = s.x;
        p.last_safe_y = s.y;
        // Collecting every goal opens the portal: stay in the realm
        w.portal_open = false;
        w.portal_y = -99.0 * TS;
        w.upgrades = Upgrades::default();
        w.apply_lens(false);
        w.step(RealmInput::default(), 780.0, 360.0);
    }

    fn key(s: &Spot) -> (i32, i32, u8) {
        ((s.x / 24.0).floor() as i32, (s.y / 8.0).round() as i32, s.lens)
    }

    fn play(&mut self, s: Spot, m: &Move) -> Option<Spot> {
        self.stand(s);
        let last = m.x[0].max(m.x[1]).max(m.y).max(if m.jump { 4 } else { m.to.min(40) });
        let mut still = 0;
        for t in 0..MOVE_MAX {
            let mut i = input_at(m, t);
            if t > last && self.w.player.on_ground {
                i = RealmInput::default();
                if self.w.prism_rays.is_empty() && self.w.flasks.is_empty() {
                    still += 1;
                }
            }
            self.w.step(i, 780.0, 360.0);
            if self.w.player.death_timer > 0 {
                return None;
            }
            if still > 3 {
                let p = &self.w.player;
                return Some(Spot { x: p.x, y: p.y, lens: self.w.lens, from: 0, by: *m });
            }
        }
        None
    }

    /// Where the things still to collect are
    fn goals(&self) -> Vec<(f32, f32)> {
        let w = &self.w;
        let mut out: Vec<(f32, f32)> = w.fragments.iter().filter(|f| !f.taken).map(|f| (f.x, f.y)).collect();
        out.extend(w.pickups.iter().filter(|p| !p.taken && p.respawn == 0).map(|p| (p.x, p.y)));
        out.extend(w.chests.iter().filter(|c| !c.opened).map(|c| (c.x, c.y)));
        out.extend(w.shrines.iter().filter(|s| !s.active).map(|s| (s.x, s.y)));
        out.extend(w.secrets.iter().filter(|s| !s.found).map(|s| (s.x + s.w * 0.5, s.y + s.h * 0.5)));
        out
    }

    /// Is any of these tiles around? (saves trying the tools where they do nothing)
    fn near(&self, s: &Spot, reach: i32, tiles: &[u8]) -> bool {
        let (c, r) = ((s.x / TS) as i32, (s.y / TS) as i32);
        (-reach..=4).any(|dr| (-reach..=reach).any(|dc| tiles.contains(&self.w.tile_at(c + dc, r + dr))))
    }

    /// Explores until nothing new turns up, or everything has been collected
    /// if `stop`. The spots closest to something still to collect go first
    fn run(&mut self, stop: bool) {
        let all = moves(self.w.realm);
        for _ in 0..30 {
            self.w.step(RealmInput::default(), 780.0, 360.0);
        }
        let (x, y, lens) = (self.w.player.x, self.w.player.y, self.w.lens);
        let start = Spot { x, y, lens, from: 0, by: Move::default() };
        self.spots.push(start);
        self.tried.push(0);
        self.seen.insert(Self::key(&start), 0);
        let mut queue = vec![0usize];
        while !queue.is_empty() {
            let goals = self.goals();
            let far = |i: usize| {
                let s = &self.spots[i];
                goals.iter().map(|g| (g.0 - s.x).abs() + (g.1 - s.y).abs()).fold(1e9, f32::min) + self.tried[i] as f32 * 400.0
            };
            let at = (0..queue.len()).min_by(|&a, &b| far(queue[a]).total_cmp(&far(queue[b]))).unwrap();
            let i = queue.swap_remove(at);
            self.tried[i] += 1;
            let (s, citadel) = (self.spots[i], self.w.realm == RealmId::Citadel);
            let glass = !citadel || self.near(&s, 7, &GLASS);
            let lock = !citadel || self.near(&s, 13, &[tile::PRISM_LOCK]);
            for m in &all {
                if m.y > 0 && !lock || m.y == 0 && m.x[0] > 0 && !glass {
                    continue;
                }
                let Some(mut s) = self.play(self.spots[i], m) else {
                    continue;
                };
                s.from = i;
                let k = Self::key(&s);
                if !self.seen.contains_key(&k) {
                    self.seen.insert(k, self.spots.len());
                    queue.push(self.spots.len());
                    self.spots.push(s);
                    self.tried.push(0);
                }
                // The map changed: whatever stands nearby may lead further now
                let opened = Self::opened(&self.w);
                if opened != self.opened {
                    self.opened = opened;
                    let near = self.spots[i];
                    let again: Vec<usize> = (0..self.spots.len())
                        .filter(|&j| (self.spots[j].x - near.x).abs() < 26.0 * TS && !queue.contains(&j))
                        .collect();
                    queue.extend(again);
                }
            }
            if stop && self.missing().is_empty() {
                return;
            }
        }
    }

    /// Everything the explorer didn't get, by name
    fn missing(&self) -> Vec<String> {
        let w = &self.w;
        let mut out = Vec::new();
        let at = |x: f32, y: f32| ((x / TS).floor() as i32, ((y - 1.0) / TS).floor() as i32);
        out.extend(w.fragments.iter().filter(|f| !f.taken).map(|f| format!("fragment {:?}", at(f.x, f.y))));
        out.extend(
            w.pickups
                .iter()
                .filter(|p| !p.taken && p.kind != PickupKind::UpTurboDrill && p.respawn == 0)
                .map(|p| format!("{} {:?}", p.kind.as_str(), at(p.x, p.y))),
        );
        let cave = |x: f32, y: f32| {
            w.pickups.iter().any(|p| p.kind == PickupKind::UpTurboDrill && (p.x - x).abs() < 5.0 * TS && (p.y - y).abs() < 4.0 * TS)
        };
        out.extend(w.chests.iter().filter(|c| !c.opened && !cave(c.x, c.y)).map(|c| format!("chest {:?}", at(c.x, c.y))));
        out.extend(w.shrines.iter().filter(|s| !s.active).map(|s| format!("shrine {}", s.name)));
        out.extend(
            w.secrets
                .iter()
                .filter(|s| !s.found && !cave(s.x + s.w * 0.5, s.y + s.h * 0.5))
                .map(|s| format!("secret {:?}", at(s.x, s.y))),
        );
        out
    }
}

/// Plays the realm from its first shrine until everything is collected
fn everything_can_be_reached(level: usize) {
    let mut e = Explorer::new(level);
    e.run(true);
    let left = e.missing();
    assert!(left.is_empty(), "R-{}: not reached with real moves: {left:?}", level + 1);
}

#[test]
fn every_treasure_of_the_citadel_is_reached_with_real_moves() {
    everything_can_be_reached(36);
}

#[test]
fn every_treasure_of_the_cellar_is_reached_with_real_moves() {
    everything_can_be_reached(37);
}

/// An old save may come back to the first shrine of the new layout with
/// everything collected and the guardian beaten: with every gate still shut,
/// each shrine and the portal can be walked to, and nothing else answers ▲ there
#[test]
fn a_finished_save_can_still_walk_the_new_layouts() {
    for level in [36, 37] {
        let mut e = Explorer::new(level);
        e.w.fragments.iter_mut().for_each(|f| f.taken = true);
        e.w.pickups.iter_mut().for_each(|p| p.taken = true);
        e.w.chests.iter_mut().for_each(|c| c.opened = true);
        e.w.secrets.iter_mut().for_each(|s| s.found = true);
        e.run(true);
        let left = e.missing();
        assert!(left.is_empty(), "R-{}: {left:?}", level + 1);

        let w = build_realm_world(level);
        let apart = |x: f32, y: f32, d: f32| (x - w.portal_x).abs() >= 36.0 + d || (y - w.portal_y).abs() >= 96.0;
        assert!(w.npcs.iter().all(|n| apart(n.x, n.y, 52.0)), "R-{}: villager at the portal", level + 1);
        assert!(w.home.doors.iter().all(|d| apart(d.0, d.1, 20.0)), "R-{}: door at the portal", level + 1);
        assert!(w.brawls.iter().all(|b| apart(b.x, b.y, 34.0)), "R-{}: brawl at the portal", level + 1);
        assert!(apart(w.gong_x, w.gong_y, 34.0), "R-{}: gong at the portal", level + 1);
    }
}

/// Saves point at treasures by index: a new layout keeps how many of each
/// there are, and in which order
#[test]
fn the_new_layouts_keep_what_saves_point_at() {
    for (level, orbs, secrets) in [(36, 71, 5), (37, 61, 6)] {
        let w = build_realm_world(level);
        let realm = w.realm.as_str();
        let mut runs: Vec<(PickupKind, usize)> = Vec::new();
        for p in &w.pickups {
            match runs.last_mut() {
                Some(r) if r.0 == p.kind => r.1 += 1,
                _ => runs.push((p.kind, 1)),
            }
        }
        let want = vec![
            (PickupKind::QuestItem, 1),
            (PickupKind::Relic, 5),
            (PickupKind::Orb, orbs),
            (PickupKind::BigOrb, 6),
            (PickupKind::Heart, 6),
            (PickupKind::BlockCrate, 3),
            (PickupKind::SuperStar, 2),
            (PickupKind::UpTurboDrill, 1),
        ];
        assert_eq!(runs, want, "{realm}: pickups");
        assert_eq!((w.fragments.len(), w.fragments_needed), (6, 6), "{realm}");
        assert_eq!((w.shrines.len(), w.secrets.len(), w.trials.len(), w.brawls.len()), (6, secrets, 2, 1), "{realm}");
        let chests: Vec<bool> = w.chests.iter().map(|c| c.hidden).collect();
        assert_eq!(chests[..9], [false, false, false, false, false, false, false, true, true], "{realm}: chests");
        assert_eq!(w.chests.len(), 10, "{realm}: chests and the Vein Cave's");
        assert!(matches!(w.chests[5].loot, ChestLoot::HeartContainer), "{realm}");
        assert_eq!(w.quest.as_ref().unwrap().npc, 2, "{realm}: the kid gives the quest");
        assert_eq!(w.portal_x, w.shrines[1].x, "{realm}: the portal stands on the second shrine");
    }
}

/// Solid glass never closes on Rumbo, whatever he does with the lens
#[test]
fn shifting_the_lens_never_buries_you() {
    let mut rng = 12_345u32;
    let mut next = |n: u32| {
        rng = rng.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (rng >> 16) % n
    };
    // Between steps, inside curtains, on trapdoors and in the shaft of glass
    for (c, r) in [(65, 74), (61, 74), (62, 50), (118, 25), (161, 26), (166, 26), (158, 50), (190, 74), (213, 74), (241, 68), (285, 58), (303, 66)] {
        let mut w = build_realm_world(36);
        w.enemies.clear();
        w.player.x = c as f32 * TS + 6.0;
        w.player.y = r as f32 * TS - w.player.h;
        // Start with a lens that leaves this spot open
        let lens = (1..=3).find(|&l| {
            w.debug_citadel(l);
            !is_solid(w.tile_at(c, r - 1))
        });
        assert!(lens.is_some(), "({c},{r}) is never open");
        for t in 0..900 {
            let k = next(6);
            let hold = RealmInput {
                left: k == 0,
                right: k == 1 || k == 2,
                jump: k > 2,
                down: k == 5,
                fire: t % 2 == 0 && next(3) == 0,
                ..Default::default()
            };
            w.step(hold, 780.0, 360.0);
            let p = &w.player;
            // (one pixel of slack: standing against a wall is fine)
            for (x, y) in [(p.x + 1.0, p.y + 1.0), (p.x + p.w - 1.0, p.y + 1.0), (p.x + 1.0, p.y + p.h - 1.0), (p.x + p.w - 1.0, p.y + p.h - 1.0)] {
                let (tc, tr) = ((x / TS).floor() as i32, (y / TS).floor() as i32);
                let tile = w.tile_at(tc, tr);
                assert!(!GLASS.contains(&tile) || !is_solid(tile), "from ({c},{r}), frame {t}: inside solid glass at ({tc},{tr})");
            }
        }
    }
}

/// `R=36 cargo test --release explore -- --nocapture --ignored` prints what
/// can't be reached yet while a map is being drawn
#[test]
#[ignore]
fn explore() {
    let level: usize = std::env::var("R").unwrap().parse().unwrap();
    let mut e = Explorer::new(level);
    let t = std::time::Instant::now();
    e.run(std::env::var("STOP").is_ok());
    println!("{} spots, {} explored in {:?}", e.spots.len(), e.tried.iter().sum::<i32>(), t.elapsed());
    for m in e.missing() {
        println!("  missing {m}");
    }
    if let Ok(s) = std::env::var("AT") {
        let v: Vec<i32> = s.split(',').map(|x| x.parse().unwrap()).collect();
        let i = (0..e.spots.len())
            .filter(|&i| {
                let s = e.spots[i];
                ((s.x + 10.0) / TS).floor() as i32 == v[0] && ((s.y + 28.0) / TS).round() as i32 == v[1]
            })
            .min();
        let mut at = i;
        while let Some(i) = at {
            let s = e.spots[i];
            println!("{i}: col {:.1} foot {:.1} lens {} {:?}", (s.x + 10.0) / TS, (s.y + 28.0) / TS, s.lens, s.by);
            at = (i != 0).then_some(s.from);
        }
    }
}
