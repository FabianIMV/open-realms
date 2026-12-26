use std::collections::VecDeque;
use std::ffi::CStr;

use crate::gen::build_realm_world;
use crate::types::*;
use crate::*;

fn input(bits: u32) -> RealmInput {
    RealmInput::from_bits(bits)
}

const L: u32 = 1;
const R: u32 = 2;
const UP: u32 = 4;
const DOWN: u32 = 8;
const A: u32 = 16;
const B: u32 = 32;
const X: u32 = 64;
const Y: u32 = 128;

fn run(w: &mut RealmWorld, bits: u32, frames: usize) -> Vec<RealmEvent> {
    let mut all = Vec::new();
    for _ in 0..frames {
        all.extend(w.step(input(bits), 640.0, 360.0));
    }
    all
}

fn has_sfx(evs: &[RealmEvent], id: &str) -> bool {
    evs.iter()
        .any(|e| matches!(e, RealmEvent::Sfx(s) if *s == id))
}

fn place_on(w: &mut RealmWorld, x: f32, foot_y: f32) {
    w.player.x = x - w.player.w * 0.5;
    w.player.y = foot_y - w.player.h;
    w.player.vx = 0.0;
    w.player.vy = 0.0;
}

#[test]
fn ffi_lifecycle_and_valid_json_for_all_realms() {
    let ver = unsafe { CStr::from_ptr(reinos_engine_version()).to_str().unwrap() };
    assert!(ver.starts_with("reinos-abiertos-rust 3"));
    for lvl in 0..REALM_COUNT {
        let h = reinos_realm_create(lvl as u32);
        let p = reinos_realm_snapshot(h);
        let snap = unsafe { CStr::from_ptr(p).to_str().unwrap().to_string() };
        reinos_string_free(p);
        let v: serde_json::Value = serde_json::from_str(&snap).expect("valid snapshot JSON");
        let cols = v["cols"].as_u64().unwrap() as usize;
        let rows = v["rows"].as_u64().unwrap() as usize;
        // chr(48 + casilla): desde la casilla 80 ya no es ASCII
        assert_eq!(v["tiles"].as_str().unwrap().chars().count(), cols * rows);
        assert!(v["npcs"].as_array().unwrap().len() >= 3);
        assert!(v["trials"].as_array().unwrap().len() == 2);
        assert!(v["chests"].as_array().unwrap().len() >= 6);

        let mut last = String::new();
        for f in 0..120 {
            let bits = if f % 40 < 20 { R | B } else { L | A };
            let p = reinos_realm_step(h, bits, 640.0, 360.0);
            last = unsafe { CStr::from_ptr(p).to_str().unwrap().to_string() };
            reinos_string_free(p);
            let _: serde_json::Value = serde_json::from_str(&last).expect("valid step JSON");
        }
        let v: serde_json::Value = serde_json::from_str(&last).unwrap();
        assert_eq!(v["frame"].as_u64(), Some(120));
        assert!(v["guardian"].is_object());
        assert!(v["music"].as_str().is_some());
        reinos_realm_destroy(h);
    }
}

#[test]
fn js_api_out_buffer() {
    let h = pe_create(1);
    let n = pe_snapshot(h);
    assert_eq!(n, pe_out_len());
    assert!(pe_out_ptr() != 0);
    let n2 = pe_step(h, 0, 640.0, 360.0);
    assert!(n2 > 100);
    assert_eq!(pe_teleport(h, 99), 0);
    pe_destroy(h);
}

#[test]
fn json_numbers_are_formatted_correctly() {
    let mut j = json::Json::with_capacity(64);
    j.f1(-0.34);
    j.ch(' ');
    j.f1(12.25);
    j.ch(' ');
    j.f1(-15.0);
    j.ch(' ');
    j.int(-1234567);
    j.ch(' ');
    j.f1(0.04);
    assert_eq!(j.s, "-0.3 12.3 -15 -1234567 0");
}

#[test]
fn fuzz_inputs_never_panic_and_stay_in_bounds() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        let mut seed = 12345u32 + lvl as u32;
        for f in 0..6000 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let bits = if f % 90 < 45 {
                (seed >> 8) & 0xFF
            } else {
                R | (seed >> 12) & (A | B | X)
            };
            let evs = w.step(input(bits), 640.0, 360.0);
            let _ = w.to_step_json(&evs, 640.0, 360.0);
            assert!(w.player.x.is_finite() && w.player.y.is_finite());
            if f % 1500 == 0 {
                // Teletransporta a cada santuario para explorar más mapa
                let n = w.shrines.len();
                w.shrines[f / 1500 % n].active = true;
                w.teleport_to_shrine(f / 1500 % n);
            }
        }
        assert!(w.explored_pct() > 0);
    }
}

/// Inundación de celdas transitables desde el punto de inicio.
fn reachable(w: &RealmWorld) -> Vec<bool> {
    let passable = |t: u8| -> bool {
        if is_hazard_sea(t) || t == tile::BEDROCK {
            return false;
        }
        // Las compuertas del tiempo se abren con placas (y el eco)
        // Las vetas (3.11) se rompen con el Super Taladro en todos los reinos
        // Las espinas de pesadilla (R-16) se calman con la canción de cuna
        // Gift boxes (R-21) slide away when the globe is tilted
        // Temple walls (R-24) crumble when aged
        // Bamboo stalks (R-22) are felled with the sickle
        // Waking walls (R-25) fade away when you close your eyes
        // Seams (R-26) open when you chalk a door on them
        // Corrupted gates (R-27) open when a heavy byte presses their plate
        // Inflatables (R-29) go flat with the valve
        // Drop targets and lit gates (R-30) go down and open
        // Loose-knit walls (R-39) unravel, slots (R-40) are crossed by mail and
        // boulders (R-41) break; reach.rs plays all three for real
        if !is_solid(t) || t == tile::CRACKED || t == tile::VEIN || t == tile::GEM_VEIN || t == tile::GATE || t == tile::BEAT_RED || t == tile::BEAT_BLUE || t == tile::ICE_WALL || t == tile::BRAZIER || t == tile::UMBRA || t == tile::RATONERA || t == tile::GALLETA || t == tile::METEOR || t == tile::PAPER || t == tile::FOLD || t == tile::DUNE || t == tile::NIGHTMARE || t == tile::POWDER || t == tile::GIFT || t == tile::BAMBOO || t == tile::HAUNTED || t == tile::IRON_GATE || t == tile::RUIN || t == tile::WAKE_SOLID || t == tile::SEAM || t == tile::GLITCH_GATE || t == tile::SHUTTER || t == tile::PUFF_SOFT || t == tile::PUFF_TAUT || t == tile::DOME_SOFT || t == tile::DOME_TAUT || t == tile::TUBE_SOFT || t == tile::TUBE_TAUT || t == tile::DROP_TARGET || t == tile::FLIP_GATE || t == tile::SCREEN || t == tile::ARM || t == tile::REED_GATE || t == tile::WAX_GATE || t == tile::BRITTLE_CORAL || t == tile::REEF_GATE || t == tile::RUBY_ON || t == tile::EMERALD_ON || t == tile::SAPPHIRE_ON || t == tile::CRYSTAL_GATE || t == tile::RUNE_GATE || t == tile::LOCK_GATE || t == tile::LOOSE || t == tile::SLOT || t == tile::BOULDER {
            return true;
        }
        w.realm == RealmId::Roots && tile_hardness(t, true) < i32::MAX
    };
    let mut seen = vec![false; w.cols * w.rows];
    let sc = (w.pcx() / TS) as i32;
    let sr = (w.pcy() / TS) as i32;
    let mut q = VecDeque::new();
    q.push_back((sc, sr));
    seen[sr as usize * w.cols + sc as usize] = true;
    // R-9: frente a cualquier espejo se puede abrir un portal; se aproxima
    // uniendo todas las casillas libres junto a un espejo (sin mirar si el
    // rayo llega: eso lo prueban los tests de `sim/mirror.rs`)
    let tile_at = |c: i32, r: i32| -> u8 {
        if c < 0 || r < 0 || c >= w.cols as i32 || r >= w.rows as i32 {
            tile::BEDROCK
        } else {
            w.tiles[r as usize * w.cols + c as usize]
        }
    };
    let mut ports: Vec<(i32, i32)> = Vec::new();
    if w.realm == RealmId::Mirror {
        for r in 0..w.rows as i32 {
            for c in 0..w.cols as i32 {
                let t = tile_at(c, r);
                if !is_solid(t)
                    && !is_hazard_sea(t)
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|&(dc, dr)| tile_at(c + dc, r + dr) == tile::MIRROR)
                {
                    ports.push((c, r));
                }
            }
        }
    }
    let mut warped = false;
    while let Some((c, r)) = q.pop_front() {
        if !warped && ports.contains(&(c, r)) {
            warped = true;
            for &(pc, pr) in &ports {
                let i = pr as usize * w.cols + pc as usize;
                if !seen[i] {
                    seen[i] = true;
                    q.push_back((pc, pr));
                }
            }
        }
        // R-25 and R-26 (3.54): a wrong door leads to two others, and in the
        // halls you slip through ceilings up to SLIP_MAX thick (`sim/odd.rs`
        // plays both for real)
        let mut jumps: Vec<(i32, i32)> = Vec::new();
        let doors: &[crate::sim::odd::OddDoor] = match w.realm {
            RealmId::Reverie => &crate::sim::odd::REVERIE_DOORS,
            RealmId::Halls => &crate::sim::odd::HALLS_DOORS,
            _ => &[],
        };
        for d in doors.iter().filter(|d| (d.c, d.r - 1) == (c, r)) {
            jumps.extend([d.next, d.back].map(|i| (doors[i].c, doors[i].r - 1)));
        }
        if w.realm == RealmId::Halls && is_solid(tile_at(c, r - 1)) {
            let thick = (2..=crate::sim::odd::SLIP_MAX + 1).find(|&k| !is_solid(tile_at(c, r - k)));
            jumps.extend(thick.map(|k| (c, r - k)));
        }
        for (jc, jr) in jumps {
            let i = jr as usize * w.cols + jc as usize;
            if !seen[i] {
                seen[i] = true;
                q.push_back((jc, jr));
            }
        }
        for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nc, nr) = (c + dc, r + dr);
            if nc < 0 || nr < 0 || nc >= w.cols as i32 || nr >= w.rows as i32 {
                continue;
            }
            let i = nr as usize * w.cols + nc as usize;
            if !seen[i] && passable(w.tiles[i]) {
                seen[i] = true;
                q.push_back((nc, nr));
            }
        }
    }
    seen
}

#[test]
fn every_objective_and_treasure_is_reachable_and_not_buried() {
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        let seen = reachable(&w);
        let ok = |x: f32, y: f32| -> bool {
            let c = (x / TS) as i32;
            let r = (y / TS) as i32;
            if c < 0 || r < 0 || c >= w.cols as i32 || r >= w.rows as i32 {
                return false;
            }
            let i = r as usize * w.cols + c as usize;
            // Un muro de hielo se derrite con el fuego (R-7) y la sombra con
            // la luz de un farol (R-11)
            seen[i] && (!is_solid(w.tiles[i]) || w.tiles[i] == tile::ICE_WALL || w.tiles[i] == tile::UMBRA)
        };
        let realm = w.realm.as_str();
        for f in &w.fragments {
            assert!(ok(f.x, f.y), "{realm}: fragment '{}' unreachable", f.hint);
        }
        for b in &w.beacons {
            assert!(
                ok(b.x, b.y - 16.0),
                "{realm}: beacon unreachable at {},{}",
                b.x / TS,
                b.y / TS
            );
        }
        for s in &w.shrines {
            assert!(
                ok(s.x, s.y - 16.0),
                "{realm}: shrine {} unreachable",
                s.name
            );
            let c = (s.x / TS) as i32;
            let r = (s.y / TS) as i32;
            assert!(
                is_solid(w.tile_at(c, r)),
                "{realm}: shrine {} without ground",
                s.name
            );
        }
        for c in &w.chests {
            assert!(
                ok(c.x, c.y - 16.0),
                "{realm}: chest unreachable at {},{}",
                c.x / TS,
                c.y / TS
            );
        }
        for p in &w.pickups {
            if matches!(
                p.kind,
                PickupKind::Relic
                    | PickupKind::BigOrb
                    | PickupKind::QuestItem
                    | PickupKind::BlockCrate
            ) || p.kind.is_upgrade()
            {
                assert!(
                    ok(p.x, p.y),
                    "{realm}: {} unreachable at {},{}",
                    p.kind.as_str(),
                    p.x / TS,
                    p.y / TS
                );
            }
        }
        for t in &w.trials {
            assert!(
                ok(t.x, t.y - 16.0),
                "{realm}: totem {} unreachable",
                t.name
            );
            for (i, &(rx, ry)) in t.rings.iter().enumerate() {
                assert!(
                    ok(rx, ry),
                    "{realm}: ring {} of {} unreachable",
                    i,
                    t.name
                );
            }
        }
        for n in &w.npcs {
            assert!(ok(n.x, n.y - 16.0), "{realm}: NPC {} buried", n.name);
        }
        assert!(w.relics_total >= 5, "{realm}: at least 5 relics");
        assert_eq!(
            w.fragments.len() + w.beacons.len() + w.rods.iter().filter(|r| !r.arena).count(),
            w.fragments_needed as usize
        );
        for r in &w.rods {
            assert!(
                ok(r.x, r.y - 16.0),
                "{realm}: lightning rod unreachable at {},{}",
                r.x / TS,
                r.y / TS
            );
            assert!(
                is_solid(w.tile_at((r.x / TS) as i32, (r.y / TS) as i32)),
                "{realm}: lightning rod without a base"
            );
        }
        for f in &w.fishing_spots {
            assert!(
                ok(f.x, f.y - 16.0),
                "{realm}: fishing spot unreachable at {}",
                f.x / TS
            );
            let t = w.tile_at((f.bob_x / TS) as i32, (f.bob_y / TS) as i32);
            assert!(
                is_water(t) || is_hazard_sea(t),
                "{realm}: the bobber doesn't fall into the water at {}",
                f.bob_x / TS
            );
        }
        assert!(
            !w.fishing_spots.is_empty(),
            "{realm}: at least one fishing spot"
        );
        assert!(w.secrets.len() >= 3, "{realm}: at least 3 secrets");
    }
}

#[test]
fn spawn_lands_on_ground_in_every_realm() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 60);
        assert!(w.player.on_ground, "{} doesn't land", w.realm.as_str());
        assert!(w.player.hp == w.player.max_hp);
    }
}

#[test]
fn roots_drill_seed_dash_slam_cracked_and_secret() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 40);
    let pc = (w.pcx() / TS) as i32;
    let pr = ((w.player.y + w.player.h + 2.0) / TS) as i32;
    w.tiles[pr as usize * w.cols + pc as usize] = tile::DIRT;
    run(&mut w, DOWN | X, 30);
    assert_eq!(
        w.tile_at(pc, pr),
        tile::AIR,
        "the drill digs downward"
    );

    let mut w = build_realm_world(0);
    run(&mut w, 0, 40);
    let seeds = w.player.seeds;
    run(&mut w, Y, 1);
    assert_eq!(w.player.seeds, seeds - 1, "planting uses a seed");
    assert!(w.player.climbing);

    let mut w = build_realm_world(0);
    run(&mut w, 0, 40);
    run(&mut w, R | B, 1);
    assert!(w.player.dash_timer > 0, "dash with B");

    // Pisotón sobre el pozo agrietado de la aldea abre la sala secreta
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    place_on(&mut w, 76.0 * TS, 40.0 * TS);
    w.player.vy = 1.0;
    w.player.on_ground = false;
    run(&mut w, DOWN, 3);
    let evs = run(&mut w, DOWN, 40);
    assert_eq!(
        w.tile_at(75, 47),
        tile::AIR,
        "the slam breaks cracked ground"
    );
    let evs2 = run(&mut w, 0, 60);
    assert!(has_sfx(&evs, "crumble"));
    assert!(
        w.secrets_found >= 1 || has_sfx(&evs2, "secret"),
        "finds the secret room"
    );
}

#[test]
fn chest_merchant_npc_and_trial() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 30);
    // Cofre del hongo gigante
    let ch = w.chests[0].clone();
    place_on(&mut w, ch.x, ch.y);
    let evs = run(&mut w, 0, 2);
    assert!(w.chests[0].opened && has_sfx(&evs, "chest"));
    assert!(w.orbs >= 15);

    // Comprar en la tienda del Búho
    let mi = w
        .npcs
        .iter()
        .position(|n| n.kind == NpcKind::Merchant)
        .unwrap();
    let (mx, my) = (w.npcs[mi].x, w.npcs[mi].y);
    place_on(&mut w, mx + 10.0, my);
    w.orbs = 200;
    run(&mut w, 0, 2);
    assert_eq!(w.talk_npc, mi as i32);
    let evs = run(&mut w, UP, 1);
    assert!(has_sfx(&evs, "buy"));
    assert!(w.upgrades.treasure_map);
    assert!(w.orbs < 200);

    // Charla con el abuelo: ▲ avanza la línea
    let ei = w
        .npcs
        .iter()
        .position(|n| n.kind == NpcKind::Elder)
        .unwrap();
    let (ex, ey) = (w.npcs[ei].x, w.npcs[ei].y);
    place_on(&mut w, ex, ey);
    run(&mut w, 0, 2);
    run(&mut w, UP, 1);
    assert_eq!(w.npcs[ei].line, 1);

    // Desafío: tocar el tótem inicia; recolectar anillos lo completa
    let t = w.trials[0].clone();
    place_on(&mut w, t.x, t.y);
    run(&mut w, 0, 2);
    assert_eq!(w.trials[0].state, TrialState::Running);
    let relics = w.relics_collected;
    for &(rx, ry) in &t.rings {
        w.player.x = rx - w.player.w * 0.5;
        w.player.y = ry - w.player.h * 0.5;
        w.player.vy = 0.0;
        w.step(input(0), 640.0, 360.0);
    }
    assert_eq!(w.trials[0].state, TrialState::Done);
    assert_eq!(w.relics_collected, relics + 1);
}

#[test]
fn trial_times_out() {
    let mut w = build_realm_world(1);
    run(&mut w, 0, 30);
    let t = w.trials[0].clone();
    place_on(&mut w, t.x, t.y);
    run(&mut w, 0, 2);
    assert_eq!(w.trials[0].state, TrialState::Running);
    run(&mut w, L, t.time_limit as usize + 5);
    assert_eq!(w.trials[0].state, TrialState::Idle);
    assert!(w.active_trial.is_none());
}

#[test]
fn guardian_wakes_and_portal_clears_realm() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 20);
    for f in &mut w.fragments {
        f.taken = true;
    }
    w.fragments[0].taken = false;
    let (fx, fy) = (w.fragments[0].x, w.fragments[0].y);
    w.player.x = fx - 10.0;
    w.player.y = fy - 14.0;
    run(&mut w, 0, 1);
    assert!(w.guardian.as_ref().unwrap().active, "the King Mole wakes up");
    run(&mut w, 0, 2);
    assert_eq!(w.music, "boss");

    // 3.50: it can only be hurt while it's stuck in the ground
    for stuck in [false, true] {
        let g = w.guardian.as_mut().unwrap();
        g.hp = 1;
        if stuck {
            g.state = crate::sim::elders::MOLE_STUCK;
            g.stun = 60;
        }
        let (gx, gy) = (g.x, g.y);
        w.player.dash_timer = 0;
        w.player.x = gx + 10.0;
        w.player.y = gy - w.player.h - 2.0;
        w.player.vy = 6.0;
        w.player.invuln = 30;
        run(&mut w, 0, 1);
        assert_eq!(w.guardian.as_ref().unwrap().defeated, stuck, "a slam only counts while it's stuck");
    }
    assert!(w.portal_open);

    let (portal_x, portal_y) = (w.portal_x, w.portal_y);
    place_on(&mut w, portal_x, portal_y);
    run(&mut w, 0, 10);
    assert!(!w.cleared, "3.49: standing at the portal doesn't end the realm");
    let evs = run(&mut w, UP, 1);
    assert!(w.cleared);
    assert!(evs.iter().any(|e| matches!(e, RealmEvent::Cleared { .. })));
}

/// 3.49: a realm with its guardian beaten and the portal's shrine active
fn realm_with_open_portal(level: usize) -> (RealmWorld, usize) {
    let mut w = build_realm_world(level);
    run(&mut w, 0, 20);
    let g = w.guardian.as_mut().unwrap();
    g.defeated = true;
    g.active = false;
    g.hp = 0;
    w.portal_open = true;
    let shrine = w
        .shrines
        .iter()
        .position(|s| s.x == w.portal_x && s.y == w.portal_y)
        .expect("the portal stands on a shrine");
    w.shrines[shrine].active = true;
    (w, shrine)
}

fn exits(evs: &[RealmEvent]) -> Vec<(i32, i32, u64)> {
    evs.iter()
        .filter_map(|e| match e {
            RealmEvent::Cleared { score, new_orbs, time_frames, .. } => Some((*score, *new_orbs, *time_frames)),
            _ => None,
        })
        .collect()
}

#[test]
fn fast_travel_to_the_portal_shrine_never_clears_but_up_does_in_every_realm() {
    for level in 0..REALM_COUNT {
        let code = level + 1;
        let (mut w, shrine) = realm_with_open_portal(level);
        // Holding ▲ from before the trip is not a press at the portal
        run(&mut w, UP, 5);
        assert!(w.teleport_to_shrine(shrine));
        run(&mut w, UP, 30);
        assert!(!w.cleared, "R-{code}: a ▲ held from before doesn't go in");
        let evs = run(&mut w, 0, 90);
        assert!(!w.cleared && exits(&evs).is_empty(), "R-{code}: fast travel doesn't clear");
        assert!(w.at_portal(), "R-{code}: you land where ▲ goes in");
        let evs = run(&mut w, UP, 1);
        assert!(w.cleared, "R-{code}: ▲ goes in");
        assert_eq!(exits(&evs).len(), 1);
    }
}

#[test]
fn respawning_at_the_portal_shrine_never_clears() {
    for level in 0..REALM_COUNT {
        let (mut w, shrine) = realm_with_open_portal(level);
        assert!(w.teleport_to_shrine(shrine));
        run(&mut w, 0, 5);
        w.player.invuln = 0;
        w.player.hp = 1;
        w.hurt_player(&mut Vec::new(), 0.0);
        assert!(w.player.death_timer > 0);
        run(&mut w, UP, 200);
        assert_eq!(w.player.death_timer, 0);
        assert_eq!(w.respawn_shrine, shrine);
        assert!(!w.cleared, "R-{}: waking up at the portal doesn't clear", level + 1);
    }
}

#[test]
fn a_closed_portal_ignores_up() {
    let (mut w, shrine) = realm_with_open_portal(0);
    w.guardian.as_mut().unwrap().defeated = false;
    w.portal_open = false;
    assert!(w.teleport_to_shrine(shrine));
    run(&mut w, 0, 10);
    let evs = run(&mut w, UP, 1);
    assert!(!w.at_portal() && !w.cleared && exits(&evs).is_empty());
}

#[test]
fn up_at_the_portal_keeps_its_other_meanings() {
    let (mut w, shrine) = realm_with_open_portal(0);
    assert!(w.teleport_to_shrine(shrine));
    run(&mut w, 0, 10);
    // Aiming the drill, the vine or a block up, and the Super Drill (B + ▲)
    for bits in [UP | X, UP | Y, UP | B] {
        w.player.dash_cooldown = 0;
        w.player.invuln = 90;
        run(&mut w, bits, 1);
        assert!(!w.cleared, "▲ with another button ({bits}) doesn't go in");
        run(&mut w, 0, 90);
        let (x, y) = (w.portal_x, w.portal_y);
        place_on(&mut w, x, y);
        run(&mut w, 0, 5);
    }
    // In the air ▲ is no portal press
    run(&mut w, A, 6);
    assert!(!w.player.on_ground);
    run(&mut w, UP, 1);
    assert!(!w.cleared);
    // On a vine grown at the portal ▲ climbs
    let (x, y) = (w.portal_x, w.portal_y);
    place_on(&mut w, x, y);
    let (c, r) = ((x / TS) as i32, (y / TS) as i32);
    for k in 1..=4 {
        w.set_tile(c, r - k, tile::VINE);
    }
    run(&mut w, 0, 10);
    run(&mut w, UP, 2);
    assert!(w.player.climbing && !w.cleared, "▲ on a vine climbs");
}

#[test]
fn nothing_else_listens_to_up_at_the_portal() {
    // The portal reaches 36 px to each side: villagers, doors, totems and
    // gongs answer ▲ only outside of it, so one press does one thing
    for level in 0..REALM_COUNT {
        let w = build_realm_world(level);
        let far = |x: f32, y: f32, reach: f32| {
            assert!(
                (x - w.portal_x).abs() >= 36.0 + reach || (y - w.portal_y).abs() >= 96.0,
                "R-{}: something else answers ▲ at the portal ({x}, {y})",
                level + 1
            );
        };
        w.npcs.iter().for_each(|n| far(n.x, n.y, 52.0));
        w.home.doors.iter().filter(|d| d.0 > 0.0).for_each(|d| far(d.0, d.1, 20.0));
        w.brawls.iter().for_each(|b| far(b.x, b.y, 34.0));
        far(w.gong_x, w.gong_y, 34.0);
    }
}

#[test]
fn a_run_goes_on_after_the_portal_and_pays_only_once() {
    let (mut w, shrine) = realm_with_open_portal(0);
    let chest = 0;
    w.chests[chest].opened = true;
    w.chests_opened = 1;
    w.relics_collected = 2;
    w.secrets[0].found = true;
    w.secrets_found = 1;
    w.orbs = 80;
    w.quest.as_mut().unwrap().state = 1;
    assert!(w.teleport_to_shrine(shrine));
    run(&mut w, 0, 10);
    let score = w.score;
    let frame = w.frame + 1;
    let evs = run(&mut w, UP, 1);
    assert_eq!(exits(&evs), vec![(score + 5000 + 2000 + 500, 80, frame)]);

    // The save made on the clear screen comes back at the portal, not cleared
    run(&mut w, 0, 100);
    let mut w2 = build_realm_world(0);
    assert!(w2.apply_save(&w.to_save_string()));
    run(&mut w2, 0, 30);
    assert!(!w2.cleared && !w2.request_next && w2.portal_open && w2.gong_ready());
    assert!(w2.guardian.as_ref().unwrap().defeated);
    assert!(w2.chests[chest].opened && w2.secrets[0].found);
    assert_eq!((w2.chests_opened, w2.relics_collected, w2.secrets_found, w2.orbs), (1, 2, 1, 80));
    assert_eq!(w2.quest.as_ref().unwrap().state, 1);
    assert!(w2.at_portal());

    // Leaving again pays nothing, and the time is still the first exit's
    let before = w2.score;
    let evs = run(&mut w2, UP, 1);
    assert_eq!(exits(&evs), vec![(before, 0, frame)]);

    // Only what is new since then counts (and spent orbs don't count twice)
    let mut w3 = build_realm_world(0);
    assert!(w3.apply_save(&w2.to_save_string()));
    run(&mut w3, 0, 30);
    w3.orbs = 95;
    w3.relics_collected = 3;
    let evs = run(&mut w3, UP, 1);
    assert_eq!(exits(&evs), vec![(before + 1000, 15, frame)]);

    // A save from before 3.49 has no `exit` line: its first exit pays in full
    let old: String = w.to_save_string().lines().filter(|l| !l.starts_with("exit=")).map(|l| format!("{l}\n")).collect();
    let mut w4 = build_realm_world(0);
    assert!(w4.apply_save(&old));
    assert_eq!((w4.exit_paid, w4.exit_orbs, w4.exit_time), (0, 0, 0));
    run(&mut w4, 0, 30);
    assert_eq!(exits(&run(&mut w4, UP, 1))[0].1, 80);
}

#[test]
fn the_clear_screen_goes_on_with_a_and_stays_with_b() {
    let clear = || {
        let (mut w, shrine) = realm_with_open_portal(0);
        assert!(w.teleport_to_shrine(shrine));
        run(&mut w, 0, 10);
        run(&mut w, UP, 1);
        assert!(w.cleared);
        w
    };
    let mut w = clear();
    run(&mut w, A, 5);
    assert!(!w.request_next, "the button you were pressing doesn't skip the screen");
    run(&mut w, 0, 60);
    run(&mut w, A, 1);
    assert!(w.request_next);
    run(&mut w, A, 1);
    assert!(!w.request_next, "it asks for the next realm once");

    let mut w = clear();
    run(&mut w, 0, 60);
    run(&mut w, B, 1);
    assert!(!w.cleared && !w.request_next, "B keeps playing here");
    run(&mut w, 0, 700);
    assert!(!w.cleared && !w.request_next && w.at_portal());

    let mut w = clear();
    let asked = (0..700).filter(|_| {
        run(&mut w, 0, 1);
        w.request_next
    });
    assert_eq!(asked.count(), 1, "nobody touches anything: it goes on by itself");
}

#[test]
fn ink_paint_lights_beacon_and_bounces() {
    let mut w = build_realm_world(1);
    run(&mut w, 0, 30);
    let b = w.beacons[0].clone();
    assert_eq!(b.color, paint::BLUE);
    place_on(&mut w, b.x - 90.0, b.y);
    w.player.facing = 1.0;
    run(&mut w, X, 1);
    run(&mut w, 0, 30);
    assert!(w.beacons[0].lit, "blue ink lights the blue beacon");

    // Pintura azul tutorial en la isla 2 hace rebotar
    let mut w = build_realm_world(1);
    run(&mut w, 0, 10);
    place_on(&mut w, 84.0 * TS + 16.0, 50.0 * TS);
    w.player.on_ground = false;
    let evs = run(&mut w, 0, 40);
    assert!(has_sfx(&evs, "spring"), "bounce on blue ink");
}

#[test]
fn magnet_polarity_flip_and_launch() {
    let mut w = build_realm_world(2);
    run(&mut w, 0, 30);
    let pol = w.player.polarity;
    run(&mut w, Y, 1);
    assert_eq!(w.player.polarity, -pol);
    // Sobre el riel magnético rojo/azul: invertir al color igual lanza
    run(&mut w, 0, 12);
    place_on(&mut w, 76.0 * TS + 16.0, 36.0 * TS);
    w.player.polarity = -1;
    run(&mut w, 0, 2);
    w.player.polarity = -1;
    w.player.polarity_cooldown = 0;
    w.prev_spin = false;
    let evs = run(&mut w, Y, 1);
    assert!(
        has_sfx(&evs, "magnet_launch"),
        "equal polarity launches the player"
    );
    assert!(w.player.vy < -10.0);
}

#[test]
fn mushroom_bounces_player() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    // Seta rebotadora en la superficie (col 84)
    let c = 84;
    let r = (0..w.rows as i32)
        .find(|&r| w.tile_at(c, r) == tile::MUSHROOM)
        .unwrap();
    place_on(&mut w, c as f32 * TS + 16.0, r as f32 * TS - 40.0);
    w.player.on_ground = false;
    let evs = run(&mut w, 0, 20);
    assert!(has_sfx(&evs, "bounce"));
}

#[test]
fn music_changes_by_zone() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 5);
    assert_eq!(w.music, "roots_day");
    w.shrines[4].active = true;
    w.teleport_to_shrine(4);
    run(&mut w, 0, 60);
    assert_eq!(w.music, "caves");

    let mut w = build_realm_world(2);
    run(&mut w, 0, 5);
    assert_eq!(w.music, "magnet");
    w.shrines[5].active = true;
    w.teleport_to_shrine(5);
    w.player.y += 120.0;
    run(&mut w, 0, 60);
    assert_eq!(w.music, "abyss");
}

const BUILD: u32 = 256;

#[test]
fn build_under_feet_in_the_ocean_and_launch() {
    let mut w = build_realm_world(2);
    run(&mut w, 0, 20);
    // En pleno mar abisal
    w.player.x = 240.0 * TS;
    w.player.y = 75.0 * TS;
    w.player.vy = 0.0;
    run(&mut w, 0, 5);
    assert!(w.player.swimming);
    let blocks = w.player.blocks;
    let evs = run(&mut w, BUILD, 1);
    assert!(has_sfx(&evs, "build"), "builds under the feet in the water");
    assert_eq!(w.player.blocks, blocks - 1);
    let c = (w.pcx() / TS) as i32;
    let r = ((w.player.y + w.player.h + 2.0) / TS) as i32;
    assert!(
        magnet_polarity(w.tile_at(c, r)) != 0,
        "in R-3 the block is a magnet"
    );
    assert_ne!(
        magnet_polarity(w.tile_at(c, r)),
        w.player.polarity,
        "opposite polarity"
    );
}

#[test]
fn ink_bridge_and_dash_recovers_block() {
    let mut w = build_realm_world(1);
    run(&mut w, 0, 20);
    // Borde este del muelle de Puerto Tinta (tablones hasta c 67)
    place_on(&mut w, 67.0 * TS + 16.0, 60.0 * TS);
    w.player.facing = 1.0;
    run(&mut w, 0, 3);
    assert!(w.player.on_ground);
    let evs = run(&mut w, BUILD, 1);
    assert!(has_sfx(&evs, "build"));
    let fc = ((w.pcx() + w.player.facing * (w.player.w * 0.5 + 12.0)) / TS) as i32;
    assert_eq!(
        w.tile_at(fc, 60),
        tile::BUILT,
        "crate bridge ahead, at floor level"
    );
    // Caída salvada: construir en el aire
    let mut w2 = build_realm_world(1);
    run(&mut w2, 0, 20);
    w2.player.x = 70.0 * TS;
    w2.player.y = 75.0 * TS;
    w2.player.vy = 3.0;
    w2.player.on_ground = false;
    run(&mut w2, BUILD, 1);
    run(&mut w2, 0, 10);
    assert!(
        w2.player.on_ground,
        "lands on the freshly built crate"
    );
    // Pulsar de nuevo alarga el puente una casilla más
    run(&mut w, 0, 2);
    run(&mut w, BUILD, 1);
    assert_eq!(w.tile_at(fc + 1, 60), tile::BUILT, "the bridge gets longer");
    // Con ▲ la caja va a la altura del cuerpo (escalón/muro)
    run(&mut w, 0, 2);
    run(&mut w, UP | BUILD, 1);
    assert_eq!(
        w.tile_at(fc, 59),
        tile::BUILT,
        "crate wall at body height"
    );
    // El dash recupera el muro
    let blocks = w.player.blocks;
    run(&mut w, 0, 40);
    run(&mut w, R | B, 1);
    run(&mut w, 0, 6);
    assert_eq!(w.tile_at(fc, 59), tile::AIR, "the dash takes the crate back");
    assert_eq!(w.player.blocks, blocks + 1);
}

#[test]
fn roots_drilling_gives_blocks_and_builds_dirt() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 40);
    assert_eq!(w.player.blocks, 0);
    let pc = (w.pcx() / TS) as i32;
    let pr = ((w.player.y + w.player.h + 2.0) / TS) as i32;
    w.tiles[pr as usize * w.cols + pc as usize] = tile::DIRT;
    run(&mut w, DOWN | X, 30);
    assert!(w.player.blocks >= 1, "drilling dirt gives blocks");
    run(&mut w, 0, 30);
    // Salta y construye bajo los pies
    run(&mut w, A, 10);
    let before = w.player.blocks;
    run(&mut w, BUILD, 1);
    assert_eq!(w.player.blocks, before - 1);
}

#[test]
fn quest_accept_find_and_complete() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 20);
        let q = w.quest.clone().expect("every realm has a quest");
        let (nx, ny) = (w.npcs[q.npc].x, w.npcs[q.npc].y);
        place_on(&mut w, nx, ny);
        run(&mut w, 0, 2);
        run(&mut w, UP, 1);
        assert_eq!(w.quest.as_ref().unwrap().state, 1, "accepts the quest");
        let item = w
            .pickups
            .iter()
            .position(|p| p.kind == PickupKind::QuestItem)
            .unwrap();
        let (ix, iy) = (w.pickups[item].x, w.pickups[item].y);
        w.player.x = ix - w.player.w * 0.5;
        w.player.y = iy - w.player.h * 0.5;
        w.player.vy = 0.0;
        w.step(input(0), 640.0, 360.0);
        assert!(w.quest.as_ref().unwrap().found, "finds the item");
        let hp = w.player.max_hp;
        let orbs = w.orbs;
        place_on(&mut w, nx, ny);
        run(&mut w, 0, 2);
        let evs = run(&mut w, UP, 1);
        assert!(has_sfx(&evs, "quest"));
        assert_eq!(w.quest.as_ref().unwrap().state, 3);
        assert!(w.player.max_hp > hp || hp == MAX_HP_CAP);
        assert!(w.orbs >= orbs + 30);
    }
}

#[test]
fn bubble_elevator_lifts_fast() {
    let mut w = build_realm_world(2);
    run(&mut w, 0, 20);
    let z = w
        .zones
        .iter()
        .find(|z| z.kind == ZoneKind::Bubbles)
        .unwrap()
        .clone();
    w.player.x = z.x + 10.0;
    w.player.y = z.y + z.h * 0.5;
    w.player.vy = 0.0;
    run(&mut w, UP, 20);
    assert!(
        w.player.vy < -6.0,
        "bubbles rise fast ({})",
        w.player.vy
    );
}

#[test]
fn save_and_load_round_trip() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 20);
        // Progreso: abrir un cofre, tomar un fragmento/encender faro, cambiar mapa
        let ch = w.chests[0].clone();
        place_on(&mut w, ch.x, ch.y);
        run(&mut w, 0, 3);
        if let Some(f) = w.fragments.first_mut() {
            f.taken = true;
        }
        if let Some(b) = w.beacons.first_mut() {
            b.lit = true;
        }
        w.upgrades.double_jump = true;
        w.orbs = 77;
        w.star_kills = 4;
        w.golden_kills = 3;
        w.player.blocks = 9;
        w.shrines[2].active = true;
        let (c, r) = (40, 5);
        w.tiles[r * w.cols + c] = tile::BUILT;
        w.paint[(r + 1) * w.cols + c] = paint::GREEN;
        w.explored[3] = 1;
        let text = w.to_save_string();
        assert!(
            text.len() < 20_000,
            "compact save ({} bytes)",
            text.len()
        );

        let mut w2 = build_realm_world(lvl);
        assert!(w2.apply_save(&text), "loads the save");
        assert!(w2.chests[0].opened);
        assert_eq!(w2.fragments_collected(), w.fragments_collected());
        assert!(w2.upgrades.double_jump);
        assert_eq!(w2.orbs, 77);
        assert_eq!((w2.star_kills, w2.golden_kills), (4, 3));
        assert_eq!(w2.player.blocks, 9);
        assert!(w2.shrines[2].active);
        assert_eq!(w2.tiles[r * w2.cols + c], tile::BUILT);
        assert_eq!(w2.paint[(r + 1) * w2.cols + c], paint::GREEN);
        assert_eq!(w2.explored[3], 1);
        // Un guardado de otro reino no se aplica
        let mut other = build_realm_world((lvl + 1) % REALM_COUNT);
        assert!(!other.apply_save(&text));
        // Sigue funcionando tras cargar
        run(&mut w2, R, 30);
    }
    // API para JS: buffer de entrada
    let h = pe_create(0);
    let n = pe_save(h);
    assert!(n > 50);
    let text = save(h);
    let ptr = pe_in_alloc(text.len() as u32);
    assert!(ptr != 0);
    IN.lock().unwrap().copy_from_slice(text.as_bytes());
    assert_eq!(pe_load(h, text.len() as u32), 1);
    pe_destroy(h);
}

// ---------------------------------------------------------------------------
// Ronda 5: Cumbres del Trueno, pesca, enemigos nuevos y estrellas fugaces
// ---------------------------------------------------------------------------

/// 3.49: the maps of R-34 to R-38 were redrawn. Real saves made on the old
/// maps (engine 3.48) load on the new ones with everything the player earned
/// and nothing of the old terrain.
#[test]
fn saves_of_the_old_maps_of_r34_to_r38_keep_everything_earned() {
    let fx: serde_json::Value = serde_json::from_str(include_str!("../../../scripts/fixtures/saves-3.48.json")).unwrap();
    let realms = fx["realms"].as_array().unwrap();
    assert_eq!(realms.len(), 10);
    for r in realms {
        let lvl = r["realm"].as_u64().unwrap() as usize;
        let save = r["save"].as_str().unwrap();
        let name = format!("R-{} {}", lvl + 1, r["name"].as_str().unwrap());
        let old: std::collections::HashMap<&str, &str> = save.lines().filter_map(|l| l.split_once('=')).collect();
        assert!(!old.contains_key("layout") && old["tiles"].len() > 50, "{name}: made on the old map");
        let fresh = build_realm_world(lvl);
        let mut w = build_realm_world(lvl);
        assert!(w.apply_save(save), "{name}: loads");
        // Nothing of the old terrain
        assert!(w.tiles == fresh.tiles && w.paint == fresh.paint, "{name}: the new map is whole");
        assert!(w.explored.iter().all(|&e| e == 0), "{name}: unexplored");
        assert_eq!((w.player.x, w.player.y, w.respawn_shrine), (fresh.player.x, fresh.player.y, 0), "{name}: at the first shrine");
        run(&mut w, 0, 5);
        assert!(w.player.on_ground, "{name}: standing");
        let mut w = build_realm_world(lvl);
        assert!(w.apply_save(save));
        // Everything earned
        let n = |k: &str| old[k].parse::<i64>().unwrap();
        let fl = |v: Vec<bool>| v.iter().map(|&b| if b { '1' } else { '0' }).collect::<String>();
        assert_eq!(w.orbs as i64, n("orbs"), "{name}");
        assert_eq!(w.score as i64, n("score"), "{name}");
        assert_eq!(w.relics_collected as i64, n("relics"), "{name}");
        assert_eq!(w.secrets_found as i64, n("secrets"), "{name}");
        assert_eq!(w.chests_opened as i64, n("chests"), "{name}");
        assert_eq!(w.frame as i64, n("frame"), "{name}");
        assert_eq!(fl(w.shrines.iter().map(|s| s.active).collect()), old["shr"], "{name}: shrines");
        assert_eq!(fl(w.chests.iter().map(|c| c.opened).collect()), old["chs"], "{name}: chests");
        assert_eq!(fl(w.secrets.iter().map(|s| s.found).collect()), old["sec"], "{name}: secrets");
        assert_eq!(fl(w.fragments.iter().map(|f| f.taken).collect()), old["frag"], "{name}: goals");
        assert_eq!(fl(w.trials.iter().map(|t| t.state == TrialState::Done).collect()), old["trd"], "{name}: trials");
        assert_eq!(fl(w.brawls.iter().map(|b| b.wins > 0).collect()), old["brw"], "{name}: brawl");
        // Relics: as many gone from the map as the save had taken from it
        let taken = |k: PickupKind| w.pickups.iter().filter(|p| p.kind == k && p.taken).count();
        assert_eq!(taken(PickupKind::Relic), old["pk"][1..6].matches('1').count(), "{name}: relics");
        assert_eq!(taken(PickupKind::QuestItem) == 1, old["pk"].starts_with('1'), "{name}: quest item");
        assert_eq!(taken(PickupKind::UpTurboDrill) == 1, w.upgrades.turbo_drill, "{name}: Turbo Drill");
        assert_eq!(w.pickups.iter().filter(|p| p.kind == PickupKind::Orb && p.taken).count(), 0, "{name}: new orbs");
        let beaten = old["guardian"].starts_with('1');
        assert_eq!(w.guardian.as_ref().unwrap().defeated, beaten, "{name}: guardian");
        assert_eq!(w.portal_open, beaten, "{name}: portal");
        // Saved again it belongs to the new map: every other key is the same
        // and now the position and the terrain are kept
        let again = w.to_save_string();
        let new: std::collections::HashMap<&str, &str> = again.lines().filter_map(|l| l.split_once('=')).collect();
        assert_eq!(new["layout"], "2", "{name}");
        for (k, v) in &old {
            if !["tiles", "paint", "explored", "pk", "player", "respawn"].contains(k) {
                assert_eq!(new[k], *v, "{name}: key {k}");
            }
        }
        let tail = |v: &str| v.splitn(3, ',').nth(2).unwrap().to_string();
        assert_eq!(tail(new["player"]), tail(old["player"]), "{name}: health, blocks...");
        let (c, rr) = ((w.pcx() / TS) as i32 + 3, 20);
        w.set_tile(c, rr, tile::BUILT);
        w.explored[7] = 1;
        w.player.x += 40.0;
        w.respawn_shrine = 2;
        let mut w2 = build_realm_world(lvl);
        assert!(w2.apply_save(&w.to_save_string()));
        assert_eq!(w2.tile_at(c, rr), tile::BUILT, "{name}: today's saves keep the terrain");
        assert!((w2.player.x - w.player.x).abs() < 1.0 && w2.respawn_shrine == 2 && w2.explored[7] == 1, "{name}");
    }
}

/// 3.49: the odd cases of a save from an old map: the guardian awake and not
/// beaten yet, a rematch record, and the geysers left on
#[test]
fn an_old_map_save_keeps_the_guardian_awake_and_the_fury_record() {
    for lvl in 33..38 {
        let mut w = build_realm_world(lvl);
        for f in &mut w.fragments {
            f.taken = true;
        }
        w.on_fragment_collected(&mut Vec::new());
        w.pressure = true;
        w.fury_wins = 2;
        w.fury_best = 1500;
        let old: String = w.to_save_string().lines().filter(|l| !l.starts_with("layout=")).map(|l| format!("{l}\n")).collect();
        let mut w2 = build_realm_world(lvl);
        assert!(w2.apply_save(&old));
        let g = w2.guardian.as_ref().unwrap();
        assert!(g.active && !g.defeated && !w2.portal_open, "{:?}: the guardian still waits", w2.realm);
        assert!(w2.shrines[1].active, "{:?}: and you can travel next to it", w2.realm);
        assert_eq!((w2.fury_wins, w2.fury_best), (2, 1500));
        assert!(!w2.pressure && !w2.tiles.contains(&tile::GEYSER_PLUME), "{:?}: calm geysers", w2.realm);
    }
    // The realms whose map didn't change don't need the key
    assert!(!build_realm_world(0).to_save_string().contains("layout="));
}

/// 3.49: a save of today's map keeps every pickup you already took, in every
/// realm (only the saves of an older map go through `pickups_from_old_map`)
#[test]
fn every_realm_keeps_the_pickups_already_taken() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        for (i, p) in w.pickups.iter_mut().enumerate() {
            p.taken = p.respawn == 0 && i % 3 != 1;
        }
        let taken: Vec<bool> = w.pickups.iter().map(|p| p.taken).collect();
        assert!(taken.iter().filter(|&&t| t).count() > 5);
        let mut w2 = build_realm_world(lvl);
        assert!(w2.apply_save(&w.to_save_string()));
        assert_eq!(w2.pickups.iter().map(|p| p.taken).collect::<Vec<_>>(), taken, "{:?}", w.realm);
    }
}

#[test]
fn storm_hook_swings_and_releases_with_boost() {
    let mut w = build_realm_world(3);
    assert_eq!(w.realm, RealmId::Storm);
    run(&mut w, 0, 30);
    assert!(w.player.on_ground);
    // Un anillo arriba a la derecha
    let (c, r) = ((w.pcx() / TS) as i32 + 3, (w.pcy() / TS) as i32 - 4);
    for rr in r..(w.pcy() / TS) as i32 {
        for cc in c - 4..=c + 1 {
            w.tiles[rr as usize * w.cols + cc as usize] = tile::AIR;
        }
    }
    w.tiles[r as usize * w.cols + c as usize] = tile::ANCHOR;
    let evs = run(&mut w, X, 1);
    assert!(w.player.hooked, "X hooks the ring");
    assert!(has_sfx(&evs, "hook"));
    assert_eq!(w.hooks_used, 1);
    // Columpiarse: la distancia al anillo nunca supera la cuerda
    run(&mut w, 0, 1);
    w.player.on_ground = false;
    w.player.y -= 20.0;
    for _ in 0..50 {
        w.step(input(R), 640.0, 360.0);
        let d = (w.pcx() - w.player.hook_x).hypot(w.pcy() - w.player.hook_y);
        if w.player.hooked {
            assert!(
                d <= w.player.rope + 14.0,
                "the rope holds ({d} > {})",
                w.player.rope
            );
        }
    }
    w.player.hooked = true;
    w.player.on_ground = false;
    w.player.vy = 2.0;
    let evs = run(&mut w, A, 1);
    assert!(!w.player.hooked, "A releases the hook");
    assert!(
        w.player.vy < -5.0,
        "boost jump on release ({})",
        w.player.vy
    );
    assert!(has_sfx(&evs, "spin_jump"));

    // Sin anillos cerca: aviso
    let mut w = build_realm_world(3);
    run(&mut w, 0, 30);
    w.tiles
        .iter_mut()
        .filter(|t| **t == tile::ANCHOR)
        .for_each(|t| *t = tile::AIR);
    let evs = run(&mut w, X, 1);
    assert!(!w.player.hooked && has_sfx(&evs, "bump"));
}

#[test]
fn storm_gust_gives_air_jumps_and_hits_enemies() {
    let mut w = build_realm_world(3);
    run(&mut w, 0, 30);
    w.player.on_ground = false;
    w.player.y -= 80.0;
    w.player.vy = 3.0;
    assert_eq!(w.player.gusts, 1);
    let evs = run(&mut w, Y, 1);
    assert!(has_sfx(&evs, "gust"));
    assert!(w.player.vy < -8.0, "the gust pushes upward");
    assert_eq!(w.player.gusts, 0);
    run(&mut w, 0, 2);
    let evs = run(&mut w, Y, 1);
    assert!(has_sfx(&evs, "bump"), "no gusts left");
    // Al aterrizar se recarga; con la mejora son dos
    w.upgrades.double_gust = true;
    run(&mut w, 0, 120);
    assert!(w.player.on_ground);
    assert_eq!(w.player.gusts, 2);

    // Golpea enemigos cercanos
    let mut w = build_realm_world(3);
    run(&mut w, 0, 30);
    let (px, py) = (w.pcx(), w.pcy());
    let e = &mut w.enemies[0];
    e.x = px + 30.0;
    e.y = py - 40.0;
    e.home_x = e.x;
    e.home_y = e.y;
    let hp = e.hp;
    run(&mut w, Y, 1);
    assert!(
        w.enemies[0].hp < hp || !w.enemies[0].alive,
        "the gust deals damage"
    );
}

#[test]
fn storm_lightning_charges_rods_and_hurts_in_open() {
    let mut w = build_realm_world(3);
    run(&mut w, 0, 20);
    // Rayo sobre un pararrayos objetivo
    let rod = w.rods.iter().position(|r| !r.arena).unwrap();
    let (rx, ry) = (w.rods[rod].x, w.rods[rod].y);
    w.spawn_strike(rx + 40.0, ry - 12.0 * TS, false);
    let evs = run(&mut w, 0, 80);
    assert!(w.rods[rod].charged, "lightning charges the rod");
    assert!(has_sfx(&evs, "thunder") && has_sfx(&evs, "fragment"));
    assert_eq!(w.fragments_collected(), 1);

    // A cielo abierto, sin pararrayos: daña al jugador
    let mut w = build_realm_world(3);
    run(&mut w, 0, 20);
    let hp = w.player.hp;
    w.player.invuln = 0;
    let (px, top) = (w.pcx(), w.player.y - 6.0 * TS);
    w.spawn_strike(px, top, false);
    run(&mut w, 0, 72);
    assert!(w.player.hp < hp, "lightning hurts if you don't move");

    // La tormenta lanza rayos sola dentro de su zona
    let mut w = build_realm_world(3);
    run(&mut w, 0, 5);
    let z = w
        .zones
        .iter()
        .find(|z| z.kind == ZoneKind::Storm)
        .unwrap()
        .clone();
    let base = w
        .rods
        .iter()
        .find(|r| !r.arena && r.x > z.x && r.x < z.x + z.w)
        .unwrap()
        .clone();
    place_on(&mut w, base.x + 3.0 * TS, base.y);
    let mut warned = false;
    for _ in 0..400 {
        let evs = w.step(input(0), 640.0, 360.0);
        if has_sfx(&evs, "thunder_warn") {
            warned = true;
            break;
        }
        w.player.invuln = 60;
    }
    assert!(warned, "the storm warns and throws lightning");
}

#[test]
fn storm_crumble_clouds_fall_and_return() {
    let mut w = build_realm_world(3);
    run(&mut w, 0, 10);
    let idx = w.tiles.iter().position(|&t| t == tile::CRUMBLE).unwrap();
    let (c, r) = ((idx % w.cols) as i32, (idx / w.cols) as i32);
    place_on(&mut w, c as f32 * TS + 16.0, r as f32 * TS);
    w.player.on_ground = true;
    let evs = run(&mut w, 0, 40);
    assert!(has_sfx(&evs, "crumble"));
    assert_eq!(w.tile_at(c, r), tile::AIR, "the fragile cloud falls");
    // El guardado la conserva intacta
    assert!(!w.to_save_string().contains(&format!("{idx}:0")));
    place_on(&mut w, 20.0 * TS, 60.0 * TS);
    w.player.x = 14.0 * TS;
    run(&mut w, 0, 320);
    assert_eq!(w.tile_at(c, r), tile::CRUMBLE, "and reappears");
}

#[test]
fn storm_titan_needs_stun_from_arena_rod() {
    let mut w = build_realm_world(3);
    run(&mut w, 0, 10);
    for r in w.rods.iter_mut().filter(|r| !r.arena) {
        r.charged = true;
    }
    let mut evs = Vec::new();
    w.on_fragment_collected(&mut evs);
    assert!(w.guardian.as_ref().unwrap().active, "the Titan wakes up");
    assert_eq!(w.shrines[1].name, "CITADEL");
    let s1 = w.shrines[1].clone();
    place_on(&mut w, s1.x, s1.y);
    run(&mut w, 0, 3);
    assert_eq!(w.music, "boss");

    // Con escudo: el pisotón no hace daño
    let hp0 = w.guardian.as_ref().unwrap().hp;
    let (gx, gy) = {
        let g = w.guardian.as_ref().unwrap();
        (g.x + g.w * 0.5, g.y)
    };
    w.player.x = gx - w.player.w * 0.5;
    w.player.y = gy - w.player.h - 2.0;
    w.player.vy = 6.0;
    w.player.invuln = 60;
    run(&mut w, 0, 1);
    assert_eq!(w.guardian.as_ref().unwrap().hp, hp0, "thunder shield");

    // Rayo del Titán junto a un pararrayos de la arena → aturdido
    let arena = w.rods.iter().find(|r| r.arena).unwrap().clone();
    place_on(&mut w, arena.x + 20.0, arena.y);
    w.player.invuln = 600;
    let gy = w.guardian.as_ref().unwrap().y;
    w.spawn_strike(arena.x + 20.0, gy + 64.0, true);
    let mut stunned = false;
    for _ in 0..90 {
        w.step(input(0), 640.0, 360.0);
        if w.guardian.as_ref().unwrap().stun > 0 {
            stunned = true;
            break;
        }
    }
    assert!(stunned, "the lightning rod stuns the Titan");
    run(&mut w, 0, 80);
    let g = w.guardian.as_ref().unwrap().clone();
    assert!(g.y > g.home_y + 3.0 * TS, "stunned, it comes down to the ground");
    w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
    w.player.y = g.y - w.player.h - 2.0;
    w.player.vy = 6.0;
    run(&mut w, 0, 1);
    assert!(
        w.guardian.as_ref().unwrap().hp < hp0,
        "stunned, it does take damage"
    );
}

#[test]
fn fishing_cast_bite_and_catch_in_every_realm() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 10);
        let s = w.fishing_spots[0].clone();
        place_on(&mut w, s.x, s.y);
        w.player.invuln = 9999;
        for e in &mut w.enemies {
            e.alive = false;
            e.respawn_timer = 99_999;
        }
        run(&mut w, 0, 4);
        let evs = run(&mut w, X, 1);
        assert!(
            has_sfx(&evs, "cast"),
            "{}: X casts the line",
            w.realm.as_str()
        );
        assert!(matches!(w.fishing, Some((_, 1, _))));
        let mut bite = false;
        for _ in 0..300 {
            let evs = w.step(input(0), 640.0, 360.0);
            if has_sfx(&evs, "bite") {
                bite = true;
                break;
            }
        }
        assert!(bite, "{}: a fish bites", w.realm.as_str());
        let y0 = w.player.y;
        let evs = run(&mut w, A, 1);
        assert!(has_sfx(&evs, "catch") || has_sfx(&evs, "treasure"));
        assert!(!w.last_catch.is_empty());
        assert!(
            (w.player.y - y0).abs() < 1.0,
            "A reels in the line without jumping"
        );
        run(&mut w, 0, 100);
        assert!(w.fishing.is_none());
    }
}

#[test]
fn falling_stars_are_caught_for_orbs() {
    let mut w = build_realm_world(3);
    run(&mut w, 0, 5);
    w.frame = 0;
    w.star_timer = 0;
    let evs = run(&mut w, 0, 40);
    assert!(has_sfx(&evs, "star"), "star shower warning");
    assert!(w.projectiles.iter().any(|p| p.kind == ProjectileKind::Star));
    let orbs = w.orbs;
    let (px, py) = (w.pcx(), w.pcy());
    w.projectiles.push(Projectile {
        id: 9999,
        kind: ProjectileKind::Star,
        x: px + 30.0,
        y: py - 6.0,
        vx: -1.7,
        vy: 0.1,
        color: 0,
        life: 100,
        max_life: 100,
        player_owned: false,
        radius: 6.0,
    });
    let hp = w.player.hp;
    run(&mut w, 0, 4);
    assert!(w.stars_caught >= 1 && w.orbs >= orbs + 3);
    assert_eq!(w.player.hp, hp, "stars don't hurt");
}

#[test]
fn new_enemies_attack() {
    // Planta Mordisco (R-1) escupe semillas, Torreta (R-3) dispara,
    // Nubarrón (R-4) suelta rayitos y el Tiburón de Tinta (R-2) salta.
    for (lvl, kind, shot) in [
        (0, EnemyKind::Chomper, Some(ProjectileKind::Seed)),
        (2, EnemyKind::Turret, Some(ProjectileKind::BossOrb)),
        (3, EnemyKind::StormCloud, Some(ProjectileKind::Bolt)),
        (1, EnemyKind::InkShark, None),
        (3, EnemyKind::Hawk, None),
        (3, EnemyKind::Gargoyle, None),
        (2, EnemyKind::Eel, None),
    ] {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 10);
        let i = w
            .enemies
            .iter()
            .position(|e| e.kind == kind)
            .unwrap_or_else(|| panic!("{} has {}", w.realm.as_str(), kind.as_str()));
        let e = w.enemies[i].clone();
        // Jugador cerca (y encima para el tiburón y los voladores)
        let (tx, ty) = match kind {
            EnemyKind::Chomper | EnemyKind::Turret => (e.x - 160.0, e.y + e.h),
            EnemyKind::InkShark => (e.x + e.w * 0.5, e.y - 140.0),
            EnemyKind::Eel => (e.x - 120.0, e.y + e.h),
            _ => (e.x + e.w * 0.5 + 40.0, e.y + 200.0),
        };
        let mut moved = false;
        let mut fired = false;
        for _ in 0..260 {
            w.player.x = tx - w.player.w * 0.5;
            w.player.y = ty - w.player.h;
            w.player.vx = 0.0;
            w.player.vy = 0.0;
            w.player.invuln = 999;
            w.step(input(0), 640.0, 360.0);
            let en = &w.enemies[i];
            if (en.x - e.x).abs() > 8.0 || (en.y - e.y).abs() > 8.0 || en.state != 0 {
                moved = true;
            }
            if let Some(k) = shot {
                if w.projectiles.iter().any(|p| p.kind == k && !p.player_owned) {
                    fired = true;
                }
            }
        }
        assert!(moved, "{} reacts to the player", kind.as_str());
        if shot.is_some() {
            assert!(fired, "{} shoots", kind.as_str());
        }
    }
}

#[test]
fn vine_climb_assist_keeps_you_on_the_vine() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 30);
    assert!(w.player.on_ground);
    let c = (w.pcx() / TS) as i32;
    let g = ((w.player.y + w.player.h) / TS).round() as i32;
    for r in g - 14..g {
        for cc in c - 2..=c + 2 {
            w.tiles[r as usize * w.cols + cc as usize] =
                if cc == c { tile::VINE } else { tile::AIR };
        }
    }
    let vine_x = c as f32 * TS + TS * 0.5;
    place_on(&mut w, vine_x + 9.0, g as f32 * TS);
    run(&mut w, 0, 2);
    let y0 = w.player.y;
    run(&mut w, UP, 40);
    assert!(w.player.climbing, "▲ climbs");
    assert!(y0 - w.player.y > 3.0 * TS, "climbs the vine");
    assert!(
        (w.pcx() - vine_x).abs() < 4.0,
        "centers itself ({})",
        w.pcx() - vine_x
    );
    // El pulgar roza ▶ mientras sube: sigue en la enredadera
    run(&mut w, UP | R, 8);
    assert!(w.player.climbing, "brushing ▶ doesn't knock you off the vine");
}

fn clock_world() -> RealmWorld {
    let mut w = build_realm_world(4);
    assert_eq!(w.realm, RealmId::Clock);
    run(&mut w, 0, 10);
    w
}

#[test]
fn clock_freeze_stops_pendulums_enemies_and_shots() {
    let mut w = clock_world();
    let idx = w
        .enemies
        .iter()
        .position(|e| e.kind == EnemyKind::Pendulum)
        .unwrap();
    let (ex, ey) = (w.enemies[idx].x, w.enemies[idx].y);
    place_on(&mut w, ex - 40.0, GROUND_ROW_PX);
    w.player.invuln = 999;
    run(&mut w, 0, 5);
    let evs = run(&mut w, X, 1);
    assert!(w.time_freeze > 0, "X stops time");
    assert!(has_sfx(&evs, "time_stop"));
    let frozen_at = (w.enemies[idx].x, w.enemies[idx].y);
    run(&mut w, 0, 60);
    assert_eq!(
        (w.enemies[idx].x, w.enemies[idx].y),
        frozen_at,
        "the pendulum stays still"
    );
    let _ = (ex, ey);
    // Un disparo enemigo queda suspendido
    w.projectiles.push(Projectile {
        id: 9999,
        kind: ProjectileKind::Gear,
        x: w.pcx() + 200.0,
        y: w.pcy(),
        vx: -3.0,
        vy: 0.0,
        color: paint::ORANGE,
        life: 100,
        max_life: 100,
        player_owned: false,
        radius: 8.0,
    });
    let gx = w.pcx() + 200.0;
    run(&mut w, 0, 20);
    let gear = w.projectiles.iter().find(|p| p.id == 9999).unwrap();
    assert_eq!(gear.x, gx, "the gear doesn't move");
    // Al terminar: recarga, y X no vuelve a congelar hasta que se recargue
    run(&mut w, 0, 220);
    assert_eq!(w.time_freeze, 0);
    assert!(w.freeze_cool > 0);
    run(&mut w, X, 1);
    assert_eq!(w.time_freeze, 0, "while recharging it doesn't freeze");
    assert_ne!(
        (w.enemies[idx].x, w.enemies[idx].y),
        frozen_at,
        "the pendulum moves again"
    );
}

const GROUND_ROW_PX: f32 = 80.0 * TS;

#[test]
fn clock_echo_returns_two_seconds_and_holds_a_far_gate() {
    let mut w = clock_world();
    // Compuerta del eco simple del taller (placa a 9 casillas)
    let gi = w
        .time_gates
        .iter()
        .position(|g| g.gates[0].0 == 131)
        .unwrap();
    let (plate_c, _) = w.time_gates[gi].plates[0];
    let start_x = 129.0 * TS + 16.0;
    place_on(&mut w, start_x, GROUND_ROW_PX);
    w.player.invuln = 9999;
    run(&mut w, 0, 90);
    // Corre hasta la placa
    for _ in 0..200 {
        w.step(input(L), 640.0, 360.0);
        if ((w.pcx() / TS) as i32) <= plate_c {
            break;
        }
    }
    run(&mut w, 0, 4);
    assert!(w.time_gates[gi].open, "the plate opens the gate");
    let evs = run(&mut w, Y, 1);
    assert!(has_sfx(&evs, "echo"));
    assert!(w.echo.is_some(), "an echo stays on the plate");
    assert!(
        (w.pcx() - start_x).abs() < 40.0,
        "you go back next to the gate ({} vs {})",
        w.pcx(),
        start_x
    );
    run(&mut w, 0, 60);
    assert!(w.time_gates[gi].open, "the echo holds the gate");
    assert_eq!(w.echo_opens, 1);
    assert_eq!(w.tile_at(131, 78), tile::GATE_OPEN);
    // Cruza
    run(&mut w, R, 40);
    assert!(w.pcx() > 132.0 * TS, "goes through the gate");
    // Cuando el eco se desvanece, la compuerta se cierra
    run(&mut w, R, 260);
    assert!(w.echo.is_none());
    assert_eq!(w.tile_at(131, 78), tile::GATE);
    // Sin moverse no hay eco
    run(&mut w, 0, 200);
    run(&mut w, Y, 1);
    assert!(w.echo.is_none(), "standing still, no echo is made");
}

#[test]
fn clock_double_plate_needs_you_and_your_echo() {
    let mut w = clock_world();
    let gi = w.time_gates.iter().position(|g| g.need_all).unwrap();
    let a = w.time_gates[gi].plates[0];
    let b = w.time_gates[gi].plates[1];
    let foot = b.1 as f32 * TS;
    // Sólo una placa: no abre
    place_on(&mut w, a.0 as f32 * TS + 16.0, foot);
    w.player.invuln = 9999;
    run(&mut w, 0, 30);
    assert!(!w.time_gates[gi].open, "one plate isn't enough");
    // En B un rato, camina a A, eco → tú en B y tu eco en A
    place_on(&mut w, b.0 as f32 * TS + 16.0, foot);
    run(&mut w, 0, 90);
    for _ in 0..200 {
        w.step(input(L), 640.0, 360.0);
        if ((w.pcx() / TS) as i32) <= a.0 {
            break;
        }
    }
    run(&mut w, 0, 3);
    run(&mut w, Y, 1);
    run(&mut w, 0, 5);
    assert!(
        w.time_gates[gi].open,
        "you and your echo open the double gate"
    );
    run(&mut w, R, 45);
    assert!(
        w.pcx() > (w.time_gates[gi].gates[0].0 as f32 + 1.0) * TS,
        "you make it across"
    );
}

#[test]
fn clock_belts_carry_you_unless_time_is_frozen() {
    let mut w = clock_world();
    let i = w.tiles.iter().position(|&t| t == tile::BELT_R).unwrap();
    let (c, r) = ((i % w.cols) as i32, (i / w.cols) as i32);
    place_on(&mut w, (c + 2) as f32 * TS + 16.0, r as f32 * TS);
    w.player.invuln = 999;
    run(&mut w, 0, 3);
    let x0 = w.player.x;
    run(&mut w, 0, 20);
    assert!(w.player.x > x0 + 20.0, "the belt drags to the right");
    run(&mut w, X, 1);
    let x1 = w.player.x;
    run(&mut w, 0, 20);
    assert!((w.player.x - x1).abs() < 1.0, "frozen, the belt stops");
}

#[test]
fn clock_master_falls_and_takes_damage_only_when_frozen() {
    let mut w = clock_world();
    for f in &mut w.fragments {
        f.taken = true;
    }
    let mut evs = Vec::new();
    w.on_fragment_collected(&mut evs);
    assert!(w.guardian.as_ref().unwrap().active);
    assert_eq!(w.shrines[1].name, "BELL TOWER");
    let s1 = w.shrines[1].clone();
    place_on(&mut w, s1.x - 60.0, s1.y);
    w.player.invuln = 9999;
    run(&mut w, 0, 3);
    assert_eq!(w.music, "boss");
    // Sin congelar: protegido
    let hp0 = w.guardian.as_ref().unwrap().hp;
    w.damage_guardian(&mut evs, 2, None);
    assert_eq!(w.guardian.as_ref().unwrap().hp, hp0, "time protects it");
    // Congelado: cae al suelo y se le puede pisar
    run(&mut w, X, 1);
    run(&mut w, 0, 60);
    let g = w.guardian.as_ref().unwrap().clone();
    assert!(g.y + g.h > 78.0 * TS, "falls to the ground ({})", (g.y + g.h) / TS);
    w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
    w.player.y = g.y - w.player.h - 2.0;
    w.player.vy = 6.0;
    w.player.on_ground = false;
    run(&mut w, 0, 2);
    assert!(
        w.guardian.as_ref().unwrap().hp < hp0,
        "slam on the frozen Clockmaker"
    );
    assert!(w.time_freeze <= 24, "the hit sets it free");
}

#[test]
fn clock_enemies_attack() {
    let mut w = clock_world();
    let ci = w
        .enemies
        .iter()
        .position(|e| e.kind == EnemyKind::Cuckoo)
        .unwrap();
    let (cx, cy) = (w.enemies[ci].x, w.enemies[ci].y);
    w.player.x = cx + 150.0;
    w.player.y = cy;
    w.player.invuln = 9999;
    let mut shot = false;
    for _ in 0..200 {
        let evs = w.step(input(0), 640.0, 360.0);
        w.player.x = cx + 150.0;
        w.player.y = cy;
        w.player.vy = 0.0;
        if has_sfx(&evs, "cuckoo") {
            shot = true;
            assert!(w.projectiles.iter().any(|p| p.kind == ProjectileKind::Gear));
        }
    }
    assert!(shot, "the cuckoo shoots gears");
    let wi = w
        .enemies
        .iter()
        .position(|e| e.kind == EnemyKind::Windup)
        .unwrap();
    let x0 = w.enemies[wi].x;
    let pc = w.enemies[wi].x;
    w.player.x = pc + 300.0;
    for _ in 0..60 {
        w.step(input(0), 640.0, 360.0);
    }
    assert!((w.enemies[wi].x - x0).abs() > 10.0, "the little soldier marches");
}

// ---------------------------------------------------------------------------
// R-6 Sinfonía Celeste
// ---------------------------------------------------------------------------
fn music_world() -> RealmWorld {
    let mut w = build_realm_world(5);
    assert_eq!(w.realm, RealmId::Music);
    run(&mut w, 0, 10);
    w
}

fn tile_of(w: &RealmWorld, c: i32, r: i32) -> u8 {
    w.tiles[r as usize * w.cols + c as usize]
}

#[test]
fn music_beat_blocks_flip_each_bar_and_with_the_metronome() {
    let mut w = music_world();
    // Puente del teclado: rojo (89,78) y azul (93,78)
    assert_eq!(w.beat_phase, 0);
    assert_eq!(tile_of(&w, 89, 78), tile::BEAT_RED);
    assert_eq!(tile_of(&w, 93, 78), tile::BEAT_BLUE_OFF);
    let left = crate::sim::music::BAR - w.beat_timer;
    run(&mut w, 0, left as usize + 1);
    assert_eq!(w.beat_phase, 1, "switches at the end of the beat");
    assert_eq!(tile_of(&w, 89, 78), tile::BEAT_RED_OFF);
    assert_eq!(tile_of(&w, 93, 78), tile::BEAT_BLUE);
    // Y adelanta el cambio
    let evs = run(&mut w, Y, 1);
    assert!(has_sfx(&evs, "metronome"));
    assert_eq!(w.beat_phase, 0);
    assert_eq!(tile_of(&w, 89, 78), tile::BEAT_RED);
    assert_eq!(w.metro_used, 1);
    // Con espera: un segundo Y inmediato no cambia nada
    run(&mut w, 0, 1);
    run(&mut w, Y, 1);
    assert_eq!(w.beat_phase, 0);
}

#[test]
fn music_beat_blocks_never_trap_you() {
    let mut w = music_world();
    // Jugador dentro del bloque azul apagado (93,78) justo antes del cambio
    w.player.x = 93.0 * TS + 4.0;
    w.player.y = 78.0 * TS - 10.0;
    w.player.invuln = 999;
    w.beat_timer = 0;
    let mut evs = Vec::new();
    w.flip_beat(&mut evs, false);
    assert_eq!(w.beat_phase, 1);
    assert_eq!(tile_of(&w, 93, 78), tile::BEAT_BLUE_OFF, "waits for you to get off");
    assert!(!w.beat_pending.is_empty());
    w.player.x = 80.0 * TS;
    w.player.y = 70.0 * TS;
    run(&mut w, 0, 1);
    assert_eq!(tile_of(&w, 93, 78), tile::BEAT_BLUE, "turns on when you get off");
}

#[test]
fn music_drum_bounces_high_and_piano_plays_notes() {
    let mut w = music_world();
    // Tambor de la plaza (34,80)
    place_on(&mut w, 34.0 * TS + 32.0, 80.0 * TS);
    let y0 = w.player.y;
    let evs = run(&mut w, 0, 3);
    assert!(has_sfx(&evs, "drum"), "the drum sounds");
    let mut top = w.player.y;
    for _ in 0..40 {
        run(&mut w, 0, 1);
        top = top.min(w.player.y);
    }
    assert!(y0 - top > 5.5 * TS, "bounces very high ({})", (y0 - top) / TS);
    // Teclado gigante: correr suena varias notas distintas
    place_on(&mut w, 64.0 * TS, 80.0 * TS);
    run(&mut w, 0, 4);
    let n0 = w.piano_notes;
    let evs = run(&mut w, R, 40);
    let notes = evs
        .iter()
        .filter(|e| matches!(e, RealmEvent::Sfx(s) if s.starts_with("piano_")))
        .count();
    assert!(notes >= 3, "plays notes while running ({notes})");
    assert!(w.piano_notes >= n0 + 3);
}

#[test]
fn music_notes_ring_bells_and_the_chord_stuns_the_maestro() {
    let mut w = music_world();
    // Una campana del reino: premio la primera vez
    let b = w.bells.iter().find(|b| !b.arena).unwrap().clone();
    let orbs0 = w.orbs;
    let mut evs = Vec::new();
    w.ring_bell(&mut evs, b.c, b.r);
    assert!(has_sfx(&evs, "bell"));
    assert_eq!(w.orbs, orbs0 + 5);
    assert_eq!(w.bells_rung().0, 1);
    // X dispara una nota que viaja
    place_on(&mut w, 30.0 * TS, 80.0 * TS);
    run(&mut w, 0, 2);
    let evs = run(&mut w, X, 1);
    assert!(has_sfx(&evs, "note"));
    assert!(w
        .projectiles
        .iter()
        .any(|p| p.kind == ProjectileKind::Note && p.player_owned));
    // El Maestro: protegido hasta que suenan las tres campanas del escenario
    for f in &mut w.fragments {
        f.taken = true;
    }
    let mut evs = Vec::new();
    w.on_fragment_collected(&mut evs);
    assert!(w.guardian.as_ref().unwrap().active);
    assert_eq!(w.shrines[1].name, "STAGE");
    let s1 = w.shrines[1].clone();
    place_on(&mut w, s1.x - 60.0, s1.y);
    w.player.invuln = 9999;
    run(&mut w, 0, 3);
    let hp0 = w.guardian.as_ref().unwrap().hp;
    w.damage_guardian(&mut evs, 2, None);
    assert_eq!(w.guardian.as_ref().unwrap().hp, hp0, "protected without the chord");
    let arena: Vec<(i32, i32)> = w
        .bells
        .iter()
        .filter(|b| b.arena)
        .map(|b| (b.c, b.r))
        .collect();
    assert_eq!(arena.len(), 3);
    let mut evs = Vec::new();
    for (c, r) in arena {
        w.ring_bell(&mut evs, c, r);
    }
    assert!(has_sfx(&evs, "chord"), "perfect chord");
    assert!(w.guardian.as_ref().unwrap().stun > 0);
    run(&mut w, 0, 60);
    let g = w.guardian.as_ref().unwrap().clone();
    assert!(g.y + g.h > 78.0 * TS, "comes down to the ground ({})", (g.y + g.h) / TS);
    w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
    w.player.y = g.y - w.player.h - 2.0;
    w.player.vy = 6.0;
    w.player.on_ground = false;
    run(&mut w, 0, 2);
    assert!(w.guardian.as_ref().unwrap().hp < hp0, "slam on the stunned Maestro");
}

#[test]
fn music_enemies_hop_and_clash() {
    let mut w = music_world();
    let hi = w
        .enemies
        .iter()
        .position(|e| e.kind == EnemyKind::NoteHopper)
        .unwrap();
    let hx = w.enemies[hi].x;
    place_on(&mut w, hx - 160.0, 80.0 * TS);
    w.player.invuln = 9999;
    let mut airborne = false;
    for _ in 0..130 {
        run(&mut w, 0, 1);
        airborne |= w.enemies[hi].state == 1;
    }
    assert!(airborne, "the note hops to the beat");
    let ci = w
        .enemies
        .iter()
        .position(|e| e.kind == EnemyKind::Cymbal)
        .unwrap();
    let mut clash = false;
    for _ in 0..170 {
        let e = w.enemies[ci].clone();
        w.player.x = e.x + 40.0;
        w.player.y = e.y;
        w.player.invuln = 0;
        w.player.hp = w.player.max_hp;
        let evs = run(&mut w, 0, 1);
        clash |= has_sfx(&evs, "cymbal") && has_sfx(&evs, "power_down");
    }
    assert!(clash, "the cymbals crash and hurt");
}

#[test]
fn music_save_keeps_bells_and_restores_beat_blocks() {
    let mut w = music_world();
    let b = w.bells.iter().find(|b| !b.arena).unwrap().clone();
    let mut evs = Vec::new();
    w.ring_bell(&mut evs, b.c, b.r);
    w.flip_beat(&mut evs, true);
    let data = w.to_save_string();
    let mut w2 = build_realm_world(5);
    assert!(w2.apply_save(&data));
    assert_eq!(w2.bells_rung().0, 1);
    assert_eq!(tile_of(&w2, 89, 78), tile::BEAT_RED);
    assert_eq!(tile_of(&w2, 93, 78), tile::BEAT_BLUE_OFF);
}

// ---------------------------------------------------------------------------
// R-7 Glaciar Aurora
// ---------------------------------------------------------------------------
fn ice_world() -> RealmWorld {
    let mut w = build_realm_world(6);
    assert_eq!(w.realm, RealmId::Ice);
    run(&mut w, 0, 10);
    w
}

#[test]
fn ice_shard_freezes_the_lake_into_a_bridge() {
    let mut w = ice_world();
    assert_eq!(tile_of(&w, 76, 80), tile::WATER);
    // En la punta del primer témpano, mirando al agua
    place_on(&mut w, 73.0 * TS, 80.0 * TS);
    run(&mut w, 0, 4);
    w.player.facing = 1.0;
    let evs = run(&mut w, X, 1);
    assert!(has_sfx(&evs, "ice_shot"));
    let mut froze = false;
    for _ in 0..80 {
        let evs = run(&mut w, 0, 1);
        froze |= has_sfx(&evs, "freeze");
    }
    assert!(froze, "the shard freezes the water");
    let frozen: Vec<i32> = (74..88).filter(|&c| tile_of(&w, c, 80) == tile::FROZEN).collect();
    assert!(frozen.len() >= 5, "ice bridge ({frozen:?})");
    assert!(w.frozen_made >= 5);
    // El agua debajo sigue líquida
    assert!(is_water(tile_of(&w, frozen[0], 81)));
    // Se puede caminar sobre el hielo
    let c = frozen[2];
    place_on(&mut w, c as f32 * TS + 4.0, 80.0 * TS);
    run(&mut w, 0, 20);
    assert!(w.player.on_ground && !w.player.swimming, "walks on frozen water");
}

#[test]
fn ice_is_slippery() {
    let mut w = ice_world();
    // Corre sobre el hielo de la entrada de la arena y suelta: sigue deslizándose
    place_on(&mut w, 304.0 * TS, 80.0 * TS);
    run(&mut w, R, 30);
    let v_ice = w.player.vx;
    run(&mut w, 0, 10);
    assert!(w.player.vx > v_ice * 0.5, "it's hard to stop on ice ({})", w.player.vx);
    // En la nieve frena enseguida
    place_on(&mut w, 30.0 * TS, 80.0 * TS);
    run(&mut w, R, 30);
    run(&mut w, 0, 10);
    assert!(w.player.vx.abs() < 0.01, "on snow you stop ({})", w.player.vx);
}

#[test]
fn ice_flame_melts_walls_and_lights_braziers() {
    let mut w = ice_world();
    assert_eq!(tile_of(&w, 55, 79), tile::ICE_WALL);
    // Frente a la cascada congelada de la aldea
    place_on(&mut w, 53.0 * TS, 80.0 * TS);
    run(&mut w, 0, 4);
    w.player.facing = 1.0;
    let evs = run(&mut w, Y, 1);
    assert!(has_sfx(&evs, "flame"));
    assert!(has_sfx(&evs, "melt"), "melts the wall");
    assert_eq!(tile_of(&w, 55, 79), tile::AIR);
    assert_eq!(tile_of(&w, 55, 78), tile::AIR);
    assert_eq!(w.flames_used, 1);
    // Brasero de la aldea: premio y vida la primera vez
    place_on(&mut w, 23.0 * TS, 80.0 * TS);
    run(&mut w, 0, 30);
    w.player.facing = 1.0;
    w.player.hp = 1;
    let orbs0 = w.orbs;
    let evs = run(&mut w, Y, 1);
    assert!(has_sfx(&evs, "brazier"));
    assert_eq!(w.orbs, orbs0 + 5);
    assert_eq!(w.player.hp, w.player.max_hp);
    assert_eq!(w.bells_rung().0, 1);
    // Guardar y cargar conserva el brasero y el muro derretido
    let save = w.to_save_string();
    let mut w2 = build_realm_world(6);
    assert!(w2.apply_save(&save));
    assert_eq!(w2.bells_rung().0, 1);
    assert_eq!(tile_of(&w2, 55, 79), tile::AIR);
    assert_eq!(w2.flames_used, w.flames_used);
}

// ---------------------------------------------------------------------------
// Assist mode (input bit 512)
// ---------------------------------------------------------------------------

const ASSIST: u32 = 512;

/// A hit from the right once the mercy frames are over
fn hit(w: &mut RealmWorld) -> Vec<RealmEvent> {
    w.player.invuln = 0;
    let (mut ev, x) = (Vec::new(), w.pcx() + 40.0);
    w.hurt_player(&mut ev, x);
    ev
}

#[test]
fn without_assist_mode_hits_and_respawns_cost_the_same_as_always() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 5);
    assert!(!w.assist);
    let hp = w.player.hp;
    for n in 1..=3 {
        hit(&mut w);
        assert_eq!(w.player.hp, hp - n, "every hit costs a heart");
        assert_eq!(w.player.invuln, 75);
        assert!(!w.assist_half_lost());
    }
    w.orbs = 87;
    w.player.hp = 1;
    hit(&mut w);
    assert!(w.player.death_timer > 0);
    run(&mut w, 0, 81);
    assert_eq!(w.player.hp, w.player.max_hp);
    assert_eq!(w.orbs, 79, "a tenth of the orbs is lost");
    assert!(w.hint.contains("you lost 8 orbs"));
}

#[test]
fn assist_mode_halves_the_damage_and_keeps_the_orbs() {
    let mut w = build_realm_world(0);
    run(&mut w, ASSIST, 5);
    assert!(w.assist);
    let hp = w.player.hp;
    let ev = hit(&mut w);
    assert_eq!(w.player.hp, hp, "the first hit costs nothing");
    assert!(w.assist_half_lost() && has_sfx(&ev, "power_down") && w.player.vy < 0.0, "but you feel it");
    assert_eq!(w.player.invuln, 150, "and you get a longer break");
    let mut ev = Vec::new();
    w.hurt_player(&mut ev, 0.0);
    assert!(ev.is_empty(), "nothing hurts during it");
    hit(&mut w);
    assert_eq!(w.player.hp, hp - 1, "the second one costs a heart");
    assert!(!w.assist_half_lost());
    hit(&mut w);
    assert_eq!(w.player.hp, hp - 1);

    // Healing clears the half heart
    w.player.hp += 1;
    assert!(!w.assist_half_lost());
    hit(&mut w);
    hit(&mut w);
    assert_eq!(w.player.hp, hp - 1);

    // You can still fall, but the orbs stay with you
    w.orbs = 87;
    w.player.hp = 1;
    hit(&mut w);
    assert!(w.player.death_timer == 0 && w.player.hp == 1);
    hit(&mut w);
    assert!(w.player.death_timer > 0);
    assert_eq!(w.deaths, 1);
    run(&mut w, ASSIST, 81);
    assert_eq!((w.player.hp, w.orbs), (w.player.max_hp, 87));
    assert!(!w.assist_half_lost());
    assert!(w.hint.contains("your orbs are safe"));
}

#[test]
fn assist_mode_switches_at_once_in_the_middle_of_a_game() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 5);
    let hp = w.player.hp;
    hit(&mut w);
    assert_eq!(w.player.hp, hp - 1);
    run(&mut w, ASSIST, 1);
    hit(&mut w);
    assert_eq!(w.player.hp, hp - 1, "on: from the very next step");
    // Off: every hit costs again, and turning it back on starts over
    run(&mut w, 0, 1);
    hit(&mut w);
    assert_eq!((w.player.hp, w.player.invuln), (hp - 2, 75));
    run(&mut w, ASSIST, 1);
    hit(&mut w);
    assert_eq!(w.player.hp, hp - 2);
    // On when you fall and off when you wake up: the orbs follow the setting at that moment
    w.orbs = 50;
    w.player.hp = 1;
    hit(&mut w);
    hit(&mut w);
    assert!(w.player.death_timer > 0);
    run(&mut w, 0, 81);
    assert_eq!(w.orbs, 45);
}

#[test]
fn assist_mode_covers_the_dangers_that_ignore_the_mercy_frames() {
    // Lava, twice in a row: back to safe ground both times, no heart lost
    for (bits, lost) in [(0, 2), (ASSIST, 0)] {
        let mut w = build_realm_world(7);
        run(&mut w, bits, 60);
        let hp = w.player.hp;
        let (sx, sy) = (w.player.last_safe_x, w.player.last_safe_y);
        for _ in 0..2 {
            assert_eq!(w.tile_at(76, 83), tile::LAVA);
            place_on(&mut w, 77.0 * TS, 84.0 * TS);
            w.player.on_ground = false;
            run(&mut w, bits, 1);
            assert!((w.player.x - sx).abs() < 1.0 && (w.player.y - sy).abs() < 1.0);
        }
        assert_eq!(w.player.hp, hp - lost, "bits {bits}");
    }
    // Lightning during the mercy frames
    for (bits, lost) in [(0, 1), (ASSIST, 0)] {
        let mut w = build_realm_world(3);
        run(&mut w, bits, 20);
        let hp = w.player.hp;
        w.assist_half = hp;
        w.player.invuln = 140;
        let (px, top) = (w.pcx(), w.player.y - 6.0 * TS);
        w.spawn_strike(px, top, false);
        run(&mut w, bits, 72);
        assert_eq!(w.player.hp, hp - lost, "bits {bits}");
    }
    // Out of air: it still counts through the mercy frames, at half the pace
    for (bits, lost) in [(0, 4), (ASSIST, 2)] {
        let mut w = build_realm_world(2);
        run(&mut w, bits, 5);
        let hp = w.player.hp;
        let (c, r) = (0..w.rows as i32 - 3)
            .flat_map(|r| (2..w.cols as i32 - 2).map(move |c| (c, r)))
            .find(|&(c, r)| (r - 2..=r + 2).all(|rr| (c - 1..=c + 1).all(|cc| w.tile_at(cc, rr) == tile::WATER)))
            .expect("open water");
        w.enemies.clear();
        for _ in 0..320 {
            w.zones.clear();
            place_on(&mut w, c as f32 * TS + 16.0, r as f32 * TS + 20.0);
            w.player.oxygen = 0;
            run(&mut w, bits, 1);
        }
        assert_eq!(w.player.hp, hp - lost, "bits {bits}");
    }
}

#[test]
fn assist_mode_is_not_a_button_and_reaches_every_realm() {
    // While nothing hurts you, a realm plays the same with and without it
    for lvl in 0..REALM_COUNT {
        let (mut a, mut b) = (build_realm_world(lvl), build_realm_world(lvl));
        for f in 0..240 {
            let bits = [R, R | A, 0, L, X, DOWN, Y, UP][(f / 13) % 8];
            a.player.invuln = 600;
            b.player.invuln = 600;
            a.step(input(bits), 640.0, 360.0);
            b.step(input(bits | ASSIST), 640.0, 360.0);
            assert!(b.assist && !a.assist);
        }
        assert_eq!(
            (a.player.x, a.player.y, a.player.vx, a.player.vy, a.orbs, a.score, a.rng),
            (b.player.x, b.player.y, b.player.vx, b.player.vy, b.orbs, b.score, b.rng),
            "realm {lvl}"
        );
        assert_eq!(a.to_save_string(), b.to_save_string(), "the setting is not in the saved game");
    }
}

#[test]
fn assist_mode_is_in_the_frame_only_while_it_is_on() {
    let h = reinos_realm_create(0);
    let frame = |bits: u32| -> serde_json::Value {
        let p = reinos_realm_step(h, bits, 640.0, 360.0);
        let s = unsafe { CStr::from_ptr(p).to_str().unwrap().to_string() };
        reinos_string_free(p);
        serde_json::from_str(&s).unwrap()
    };
    assert!(frame(0)["player"].get("assist").is_none());
    let on = frame(ASSIST);
    assert_eq!(on["player"]["assist"], true);
    assert_eq!(on["player"]["halfHeart"], false);
    assert!(frame(0)["player"].get("assist").is_none());
    reinos_realm_destroy(h);
}

#[test]
fn ice_cold_water_hurts() {
    let mut w = ice_world();
    place_on(&mut w, 78.0 * TS, 84.0 * TS);
    w.player.invuln = 0;
    let hp0 = w.player.hp;
    let mut info = String::new();
    for f in 0..120 {
        run(&mut w, 0, 1);
        if f % 30 == 0 {
            info += &format!("[{} {} {} {}]", w.player.swimming, w.cold, w.player.y / TS, w.player.invuln);
        }
    }
    assert!(w.player.hp < hp0, "freezing water hurts {info}");
}

#[test]
fn ice_braziers_melt_the_yetis_armor() {
    let mut w = ice_world();
    for f in &mut w.fragments {
        f.taken = true;
    }
    let mut evs = Vec::new();
    w.on_fragment_collected(&mut evs);
    assert!(w.guardian.as_ref().unwrap().active);
    assert_eq!(w.guardian.as_ref().unwrap().kind, GuardianKind::Yeti);
    assert_eq!(w.shrines[1].name, "YETI'S CAVE");
    let s1 = w.shrines[1].clone();
    place_on(&mut w, s1.x - 60.0, s1.y);
    w.player.invuln = 9999;
    run(&mut w, 0, 3);
    let hp0 = w.guardian.as_ref().unwrap().hp;
    w.damage_guardian(&mut evs, 2, None);
    assert_eq!(w.guardian.as_ref().unwrap().hp, hp0, "the armor protects it");
    let arena: Vec<(i32, i32)> = w.bells.iter().filter(|b| b.arena).map(|b| (b.c, b.r)).collect();
    assert_eq!(arena.len(), 3);
    let mut evs = Vec::new();
    for (c, r) in arena {
        w.light_brazier(&mut evs, c, r);
    }
    assert!(w.guardian.as_ref().unwrap().stun > 0, "armor melted");
    run(&mut w, 0, 40);
    let g = w.guardian.as_ref().unwrap().clone();
    assert_eq!(g.state, 2, "mareado");
    w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
    w.player.y = g.y - w.player.h - 2.0;
    w.player.vy = 6.0;
    w.player.on_ground = false;
    run(&mut w, 0, 2);
    assert!(w.guardian.as_ref().unwrap().hp < hp0, "slam on the Yeti without armor");
}

#[test]
fn ice_enemies_slide_throw_and_fall() {
    let mut w = ice_world();
    w.player.invuln = 9999;
    // Carámbano: cae cuando pasas debajo
    let ii = w.enemies.iter().position(|e| e.kind == EnemyKind::Icicle).unwrap();
    let (ix, iy) = (w.enemies[ii].x, w.enemies[ii].y);
    place_on(&mut w, ix - 4.0, 96.0 * TS);
    let mut fell = false;
    for _ in 0..80 {
        w.player.invuln = 9999;
        run(&mut w, 0, 1);
        fell |= !w.enemies[ii].alive || w.enemies[ii].y > iy + 40.0;
    }
    assert!(fell, "the icicle falls");
    // Muñeco de nieve: lanza bolas de nieve
    let si = w.enemies.iter().position(|e| e.kind == EnemyKind::Snowman).unwrap();
    let sx = w.enemies[si].x;
    let sy = w.enemies[si].y + w.enemies[si].h;
    place_on(&mut w, sx - 180.0, sy);
    let mut threw = false;
    for _ in 0..170 {
        w.player.invuln = 9999;
        let evs = run(&mut w, 0, 1);
        threw |= has_sfx(&evs, "snow_throw");
    }
    assert!(threw, "the snowman throws snowballs");
    // Pingüino: se lanza deslizándose
    let pi = w.enemies.iter().position(|e| e.kind == EnemyKind::Penguin).unwrap();
    let px = w.enemies[pi].x;
    let py = w.enemies[pi].y + w.enemies[pi].h;
    place_on(&mut w, px - 200.0, py);
    let mut slid = false;
    for _ in 0..260 {
        w.player.invuln = 9999;
        run(&mut w, 0, 1);
        slid |= w.enemies[pi].state == 1;
    }
    assert!(slid, "the penguin belly-slides");
}

// ---------------------------------------------------------------------------
// 3.6: Estrella Prisma y enemigos dorados en todos los reinos
// ---------------------------------------------------------------------------

#[test]
fn every_realm_has_prisma_stars_and_golden_enemies() {
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        let stars: Vec<_> = w
            .pickups
            .iter()
            .filter(|p| p.kind == PickupKind::SuperStar)
            .collect();
        assert_eq!(stars.len(), 2, "realm {} with two stars", lvl);
        for s in stars {
            let (c, r) = ((s.x / TS) as i32, (s.y / TS) as i32);
            assert!(!w.solid_at(c, r), "free star in realm {} ({},{})", lvl, c, r);
            assert!(s.respawn > 0, "the star reappears");
        }
        let golden = w.enemies.iter().filter(|e| e.golden).count();
        assert!(golden >= 2, "realm {} with {} golden ones", lvl, golden);
        assert!(w
            .enemies
            .iter()
            .all(|e| !e.golden || e.kind.can_be_golden()));
        assert!(w
            .enemies
            .iter()
            .filter(|e| e.golden)
            .all(|e| e.hp == e.kind.stats().2 + 1));
    }
}

#[test]
fn prisma_star_makes_you_invincible_and_flattens_enemies() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    let si = w
        .pickups
        .iter()
        .position(|p| p.kind == PickupKind::SuperStar)
        .unwrap();
    let (sx, sy) = (w.pickups[si].x, w.pickups[si].y);
    w.player.x = sx - w.player.w * 0.5;
    w.player.y = sy - w.player.h * 0.5;
    w.player.vy = 0.0;
    let evs = run(&mut w, 0, 1);
    assert!(has_sfx(&evs, "power_star"), "the star sounds");
    assert!(w.pickups[si].taken);
    assert!(w.player.star_timer > 500, "star active");
    run(&mut w, 0, 2);
    assert_eq!(w.music, "power", "star music");

    // Invencible: el daño no hace efecto
    let hp = w.player.hp;
    w.player.invuln = 0;
    let mut evs = Vec::new();
    let px = w.pcx();
    w.hurt_player(&mut evs, px + 10.0);
    assert_eq!(w.player.hp, hp, "takes no damage");

    // Arrolla a un enemigo al tocarlo (aunque no lo pise)
    let ei = w
        .enemies
        .iter()
        .position(|e| e.kind != EnemyKind::Shade && e.kind.can_be_golden())
        .unwrap();
    let orbs = w.orbs;
    for _ in 0..3 {
        let e = &w.enemies[ei];
        let (ex, ey, eh) = (e.x + e.w * 0.5, e.y, e.h);
        place_on(&mut w, ex, ey + eh);
        run(&mut w, 0, 1);
        if !w.enemies[ei].alive {
            break;
        }
    }
    assert!(!w.enemies[ei].alive, "the enemy gets run over");
    assert_eq!(w.star_kills, 1);
    assert!(w.orbs > orbs);
    assert_eq!(w.player.hp, hp);

    // Se apaga a los 10 segundos y vuelve la música del reino
    run(&mut w, 0, 620);
    assert_eq!(w.player.star_timer, 0);
    run(&mut w, 0, 3);
    assert_ne!(w.music, "power");
    // La estrella reaparece al minuto
    run(&mut w, 0, 3000);
    assert!(!w.pickups[si].taken, "the star appears again");
}

#[test]
fn golden_enemies_are_tougher_and_drop_ten_orbs() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 5);
        let gi = w.enemies.iter().position(|e| e.golden).unwrap();
        let hp = w.enemies[gi].hp;
        let orbs = w.orbs;
        let mut evs = Vec::new();
        w.damage_enemy(&mut evs, gi, hp - 1, 1.0);
        assert!(w.enemies[gi].alive, "withstands one more hit");
        w.enemies[gi].hurt_timer = 0;
        w.damage_enemy(&mut evs, gi, 1, 1.0);
        assert!(!w.enemies[gi].alive);
        assert_eq!(w.orbs, orbs + 1 + 10, "drops +10 orbs in realm {}", lvl);
        assert_eq!(w.golden_kills, 1);
        assert!(has_sfx(&evs, "treasure"));
        // Al reaparecer sigue siendo dorado
        assert!(w.enemies[gi].golden);
    }
}

// ---------------------------------------------------------------------------
// 3.7: Desafío de Combate en todos los reinos
// ---------------------------------------------------------------------------

#[test]
fn every_realm_has_a_combat_arena() {
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        assert_eq!(w.brawls.len(), 1, "realm {} with a combat challenge", lvl);
        let b = &w.brawls[0];
        assert_eq!(b.enemies.len(), crate::gen::BRAWL_SLOTS);
        for &i in &b.enemies {
            assert!(w.enemies[i].arena && !w.enemies[i].alive, "reserved and asleep");
        }
        for dc in -7..=7 {
            let c = b.c + dc;
            let ground = w.tile_at(c, b.foot_row);
            assert!(is_stable_ground(ground), "solid ground {} ({},{}) = {}", lvl, c, b.foot_row, ground);
            for k in 1..=5 {
                let t = w.tile_at(c, b.foot_row - k);
                assert!(!is_solid(t) && !is_water(t), "air above the arena {} ({},{})", lvl, c, b.foot_row - k);
            }
        }
        for n in &w.npcs {
            assert!(
                (n.x - b.x).abs() > 6.0 * TS || (n.y - b.y).abs() > 4.0 * TS,
                "the totem doesn't overlap a villager in {}",
                lvl
            );
        }
        for kind in &b.kinds {
            assert!(kind.can_be_golden(), "enemy defeatable in the arena");
        }
        for e in w.enemies.iter().filter(|e| !e.arena) {
            let (ec, er) = (((e.home_x + e.w * 0.5) / TS) as i32, ((e.home_y + e.h - 1.0) / TS) as i32);
            assert!(
                (ec - b.c).abs() > 2 || (er - b.foot_row).abs() > 3,
                "{:?} on top of the totem in {}",
                e.kind,
                lvl
            );
        }
    }
}

fn start_brawl_at_totem(w: &mut RealmWorld) -> Vec<RealmEvent> {
    let (bx, by) = (w.brawls[0].x, w.brawls[0].y);
    place_on(w, bx, by);
    w.player.invuln = 9999;
    run(w, 0, 3);
    w.player.invuln = 9999;
    run(w, UP, 1)
}

#[test]
fn combat_challenge_three_waves_and_reward() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 10);
        let evs = start_brawl_at_totem(&mut w);
        assert!(has_sfx(&evs, "arena_wave"), "the wave starts in {}", lvl);
        assert_eq!(w.active_brawl, Some(0));
        assert_eq!(crate::sim::music_for(&w), "boss");
        let orbs = w.orbs;
        let mut waves_seen = vec![];
        let mut golden_seen = false;
        let mut won = false;
        for _ in 0..2000 {
            w.player.invuln = 9999;
            // Golpea a todo enemigo vivo de la oleada
            let slots = w.brawls[0].enemies.clone();
            let mut evs = Vec::new();
            for &i in &slots {
                if w.enemies[i].alive {
                    golden_seen |= w.enemies[i].golden;
                    w.enemies[i].hurt_timer = 0;
                    w.damage_enemy(&mut evs, i, 99, 1.0);
                }
            }
            let wave = w.brawls[0].wave;
            if waves_seen.last() != Some(&wave) {
                waves_seen.push(wave);
            }
            let evs = run(&mut w, 0, 1);
            if has_sfx(&evs, "boss_defeat") {
                won = true;
                break;
            }
        }
        assert!(won, "beats the 3 waves in {}", lvl);
        assert_eq!(waves_seen, vec![1, 2, 3], "three waves in {}", lvl);
        assert!(golden_seen, "the last wave brings a golden one");
        assert_eq!(w.brawls[0].wins, 1);
        assert_eq!(w.brawl_wins, 1);
        assert!(w.active_brawl.is_none());
        assert!(w.orbs >= orbs + 30, "+30 orbs reward");
        assert!(w.brawls[0].enemies.iter().all(|&i| !w.enemies[i].alive));
        // Recién superado: descanso antes de repetir
        let _ = start_brawl_at_totem(&mut w);
        assert!(w.active_brawl.is_none(), "waits before repeating");
        // El progreso se guarda
        let text = w.to_save_string();
        let mut w2 = build_realm_world(lvl);
        assert!(w2.apply_save(&text));
        assert_eq!((w2.brawls[0].wins, w2.brawl_wins), (1, 1));
    }
}

#[test]
fn combat_challenge_fails_on_timeout_or_leaving() {
    let mut w = build_realm_world(6);
    run(&mut w, 0, 10);
    start_brawl_at_totem(&mut w);
    assert!(w.active_brawl.is_some());
    // Se acaba el tiempo
    w.brawls[0].timer = 2;
    w.brawls[0].pause = 0;
    let mut failed = false;
    for _ in 0..5 {
        w.player.invuln = 9999;
        let evs = run(&mut w, 0, 1);
        failed |= has_sfx(&evs, "goal_locked");
    }
    assert!(failed && w.active_brawl.is_none(), "lost when time runs out");
    assert!(w.brawls[0].enemies.iter().all(|&i| !w.enemies[i].alive), "the enemies retreat");
    assert_eq!(w.brawls[0].wins, 0);
    // Reintento tras el descanso, y salir de la arena lo cancela
    run(&mut w, 0, 130);
    start_brawl_at_totem(&mut w);
    assert!(w.active_brawl.is_some());
    let bx = w.brawls[0].x;
    let by = w.brawls[0].y;
    place_on(&mut w, bx + 25.0 * TS, by);
    w.player.invuln = 9999;
    run(&mut w, 0, 2);
    assert!(w.active_brawl.is_none(), "leaving the arena cancels the challenge");
    // Los enemigos de la arena no reaparecen solos
    run(&mut w, 0, 2500);
    assert!(w.brawls[0].enemies.iter().all(|&i| !w.enemies[i].alive));
}

#[test]
fn combat_challenge_enemies_stay_in_the_arena() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 10);
        start_brawl_at_totem(&mut w);
        let (bx, by) = (w.brawls[0].x, w.brawls[0].y);
        for _ in 0..180 {
            w.player.invuln = 9999;
            run(&mut w, 0, 1);
        }
        assert_eq!(w.active_brawl, Some(0), "the challenge continues in {}", lvl);
        assert_eq!(w.brawl_left(0), 3, "the first wave is still standing in {}", lvl);
        for &i in &w.brawls[0].enemies[..3] {
            let e = &w.enemies[i];
            assert!(
                (e.x + e.w * 0.5 - bx).abs() < 11.0 * TS && (e.y + e.h - by).abs() < 7.0 * TS,
                "{:?} stays in the arena of {} ({:.0},{:.0})",
                e.kind,
                lvl,
                (e.x - bx) / TS,
                (e.y - by) / TS
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Super Taladro (3.8)
// ---------------------------------------------------------------------------

/// Sala de pruebas: macizo de `fill` con una cámara de aire [c0..=c1] x [r0..=r1]
/// sobre un suelo de lecho de roca. Sin enemigos cerca.
fn drill_room(w: &mut RealmWorld, c0: i32, c1: i32, r0: i32, r1: i32, fill: u8) {
    for r in (r0 - 10)..=(r1 + 2) {
        for c in (c0 - 5)..=(c1 + 5) {
            let t = if r > r1 {
                tile::BEDROCK
            } else if (c0..=c1).contains(&c) && r >= r0 {
                tile::AIR
            } else {
                fill
            };
            let i = r as usize * w.cols + c as usize;
            w.tiles[i] = t;
            w.paint[i] = paint::NONE;
        }
    }
    for e in &mut w.enemies {
        e.alive = false;
        e.respawn_timer = 1_000_000;
    }
    w.guardian = None;
    w.player.invuln = 9999;
}

#[test]
fn super_drill_up_breaks_the_ceiling_in_roots() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    // Cámara de 5x2 casillas bajo un techo de tierra de 10 casillas
    drill_room(&mut w, 30, 34, 40, 41, tile::DIRT);
    place_on(&mut w, 32.0 * TS + 16.0, 42.0 * TS);
    run(&mut w, 0, 4);
    assert!(w.player.on_ground);
    let (y0, blocks0) = (w.player.y, w.player.blocks);
    let evs = run(&mut w, UP | B, 1);
    assert!(w.player.drill_up > 0, "B + ▲ launches the Super Drill");
    assert!(has_sfx(&evs, "drill"));
    let mut top = w.player.y;
    for _ in 0..20 {
        run(&mut w, UP, 1);
        top = top.min(w.player.y);
    }
    for dc in -1..=1 {
        for r in 37..40 {
            assert_eq!(w.tile_at(32 + dc, r), tile::AIR, "drills the ceiling at ({}, {})", 32 + dc, r);
        }
    }
    assert_eq!(w.tile_at(30, 38), tile::DIRT, "only 3 tiles wide");
    assert!(top < y0 - 4.0 * TS, "rises drilling ({:.1} tiles)", (y0 - top) / TS);
    assert!(w.player.blocks > blocks0, "drilled dirt gives blocks");
    assert!(w.drill_breaks >= 9, "3 wide x 3 tall");
    // Una vez por salto: en el aire no se repite hasta tocar suelo
    run(&mut w, 0, 2);
    run(&mut w, UP | B, 1);
    assert_eq!(w.player.drill_up, 0, "once per jump");
    run(&mut w, 0, 120);
    assert!(w.player.on_ground);
    run(&mut w, UP | B, 1);
    assert!(w.player.drill_up > 0, "recharges when touching the ground");
}

#[test]
fn super_drill_up_stops_at_hard_rock_and_hits_enemies() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    drill_room(&mut w, 30, 34, 40, 41, tile::STONE);
    place_on(&mut w, 32.0 * TS + 16.0, 42.0 * TS);
    run(&mut w, 0, 4);
    // Un enemigo justo encima del jugador, en la cámara
    let idx = 0;
    {
        let e = &mut w.enemies[idx];
        e.kind = EnemyKind::Bat;
        e.alive = true;
        e.hp = 2;
        e.max_hp = 2;
        e.x = 32.0 * TS + 16.0 - e.w * 0.5;
        e.y = 40.0 * TS;
        e.home_x = e.x;
        e.home_y = e.y;
        e.respawn_timer = 0;
        e.arena = false;
    }
    let evs = run(&mut w, UP | B, 12);
    assert_eq!(w.tile_at(32, 39), tile::STONE, "rock doesn't break without diamond");
    assert!(has_sfx(&evs, "slam"), "crashes into the rock ceiling");
    assert_eq!(w.player.drill_up, 0, "the crash ends the drill");
    assert!(!w.enemies[idx].alive, "the drill defeats the enemy above");
    assert!(w.player.hp == w.player.max_hp, "no damage while drilling");
}

#[test]
fn super_drill_dash_tunnels_sideways() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    drill_room(&mut w, 30, 31, 40, 41, tile::DIRT);
    // Una veta de mena y una de roca más adelante
    w.tiles[40 * w.cols + 34] = tile::ORE;
    w.upgrades.diamond_drill = true;
    w.tiles[41 * w.cols + 36] = tile::BEDROCK;
    w.tiles[40 * w.cols + 36] = tile::BEDROCK;
    place_on(&mut w, 30.0 * TS + 16.0, 42.0 * TS);
    run(&mut w, 0, 4);
    let (x0, orbs0) = (w.pcx(), w.orbs);
    let evs = run(&mut w, R | B, 1);
    assert!(w.player.dash_timer > 0);
    run(&mut w, R, 14);
    assert!(has_sfx(&evs, "cape_spin"));
    for c in 32..35 {
        assert_eq!(w.tile_at(c, 41), tile::AIR, "body-height tunnel in {}", c);
        assert_eq!(w.tile_at(c, 40), tile::AIR, "2-tall tunnel in {}", c);
    }
    assert_eq!(w.tile_at(32, 39), tile::DIRT, "doesn't break higher up");
    assert_eq!(w.tile_at(32, 42), tile::BEDROCK, "nor the floor");
    assert!(w.pcx() > x0 + 3.0 * TS, "goes through the dirt");
    assert!(w.orbs > orbs0, "with diamond it breaks the ore and gives orbs");
    // Otro dash: el lecho de roca resiste y te detiene
    run(&mut w, 0, 40);
    run(&mut w, R | B, 1);
    run(&mut w, R, 20);
    assert_eq!(w.tile_at(36, 41), tile::BEDROCK, "the bedrock resists");
    assert!(w.player.x + w.player.w <= 36.0 * TS + 0.1, "stops at the rock");
}

#[test]
fn super_drill_outside_roots_only_breaks_cracks_and_your_blocks() {
    for lvl in 1..7 {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 10);
        drill_room(&mut w, 30, 34, 40, 41, tile::DIRT);
        // Techo: grieta en el centro, tu bloque a la izquierda, tierra a la derecha
        w.tiles[39 * w.cols + 32] = tile::CRACKED;
        w.tiles[38 * w.cols + 32] = tile::CRACKED;
        w.tiles[37 * w.cols + 32] = tile::BEDROCK;
        w.tiles[39 * w.cols + 31] = tile::BUILT;
        place_on(&mut w, 32.0 * TS + 16.0, 42.0 * TS);
        run(&mut w, 0, 4);
        let blocks = w.player.blocks;
        run(&mut w, UP | B, 1);
        assert!(w.player.drill_up > 0, "Super Drill in {}", w.realm.as_str());
        run(&mut w, 0, 14);
        assert_eq!(w.tile_at(32, 39), tile::AIR, "breaks the crack in {}", w.realm.as_str());
        assert_eq!(w.tile_at(32, 38), tile::AIR);
        assert_eq!(w.tile_at(31, 39), tile::AIR, "gets your block back in {}", w.realm.as_str());
        assert!(w.player.blocks >= blocks + 1);
        assert_eq!(w.tile_at(33, 39), tile::DIRT, "dirt from other realms doesn't break");
        assert_eq!(w.tile_at(32, 37), tile::BEDROCK);
    }
}

#[test]
fn super_drill_never_breaks_mushrooms_or_mechanisms() {
    let w = build_realm_world(0);
    for t in [
        tile::MUSHROOM,
        tile::BEDROCK,
        tile::STONE,
        tile::METAL,
        tile::VINE,
        tile::LEAVES,
        tile::WATER,
        tile::AIR,
    ] {
        assert!(!w.super_breakable(t), "doesn't break tile {}", t);
    }
    for t in [tile::DIRT, tile::GRASS, tile::ROOT, tile::SAND, tile::CRACKED, tile::BUILT] {
        assert!(w.super_breakable(t), "breaks tile {}", t);
    }
}

// ---------------------------------------------------------------------------
// Taladro de Diamante rápido (3.8.1)
// ---------------------------------------------------------------------------

#[test]
fn diamond_drill_breaks_stone_in_one_hit() {
    // Sin diamante la piedra no cede; con diamante cae de un golpe, como la tierra
    for diamond in [false, true] {
        let mut w = build_realm_world(0);
        run(&mut w, 0, 10);
        drill_room(&mut w, 30, 31, 40, 41, tile::STONE);
        w.upgrades.diamond_drill = diamond;
        place_on(&mut w, 31.0 * TS + 16.0, 42.0 * TS);
        w.player.facing = 1.0;
        run(&mut w, 0, 4);
        run(&mut w, X, 2);
        let t = w.tile_at(32, 41);
        if diamond {
            assert_eq!(t, tile::AIR, "with diamond the stone falls in one hit");
        } else {
            run(&mut w, X, 60);
            assert_eq!(w.tile_at(32, 41), tile::STONE, "without diamond the stone resists");
        }
    }
    assert_eq!(tile_hardness(tile::STONE, true), 1);
    assert_eq!(tile_hardness(tile::BRICK, true), 1);
    assert_eq!(tile_hardness(tile::ORE, true), 1);
    assert_eq!(tile_hardness(tile::CRYSTAL, true), 1);
    assert_eq!(tile_hardness(tile::DIRT, true), 1);
    assert_eq!(tile_hardness(tile::BEDROCK, true), i32::MAX);
}

#[test]
fn diamond_super_drill_tunnels_through_stone() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    drill_room(&mut w, 30, 34, 40, 41, tile::STONE);
    w.upgrades.diamond_drill = true;
    place_on(&mut w, 32.0 * TS + 16.0, 42.0 * TS);
    run(&mut w, 0, 4);
    // Hacia arriba: 3 de ancho a través de la piedra
    run(&mut w, UP | B, 1);
    run(&mut w, 0, 16);
    for dc in -1..=1 {
        for r in 37..40 {
            assert_eq!(w.tile_at(32 + dc, r), tile::AIR, "drills stone at ({}, {})", 32 + dc, r);
        }
    }
    // A los lados: el dash abre túnel en la pared de piedra
    run(&mut w, 0, 90);
    assert!(w.player.on_ground);
    let x0 = w.pcx();
    run(&mut w, R | B, 1);
    run(&mut w, R, 14);
    assert_eq!(w.tile_at(35, 41), tile::AIR, "the dash drills the stone");
    assert_eq!(w.tile_at(35, 40), tile::AIR);
    assert!(w.pcx() > x0 + 2.0 * TS, "goes through the stone wall");
    assert_eq!(w.tile_at(35, 42), tile::BEDROCK, "the bedrock resists");
}

#[test]
fn shrine_floors_are_never_drilled() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    w.upgrades.diamond_drill = true;
    let s = &w.shrines[0];
    let (sc, sr) = ((s.x / TS).floor() as i32, (s.y / TS).round() as i32);
    let before: Vec<u8> = (-2..=2).map(|dc| w.tile_at(sc + dc, sr)).collect();
    assert!(before.iter().all(|&t| is_solid(t)), "the shrine has ground");
    // Pisotón sobre el santuario, con diamante
    place_on(&mut w, sc as f32 * TS + 16.0, sr as f32 * TS - 3.0 * TS);
    w.player.on_ground = false;
    w.player.vy = 1.0;
    let evs = run(&mut w, DOWN, 30);
    assert!(has_sfx(&evs, "slam"), "the slam hits the ground");
    let after: Vec<u8> = (-2..=2).map(|dc| w.tile_at(sc + dc, sr)).collect();
    assert_eq!(before, after, "the slam doesn't break the shrine's ground");
    assert!(!w.super_breakable(tile::BEDROCK));
}

// ---------------------------------------------------------------------------
// 3.9: Enredadera Relámpago (R-1)
// ---------------------------------------------------------------------------

fn vine_cols(w: &RealmWorld, c: i32, r0: i32, r1: i32) -> i32 {
    (r0..=r1).filter(|&r| w.tile_at(c, r) == tile::VINE).count() as i32
}

/// Sala de 11x12 casillas con suelo de lecho de roca en la fila 42 y el
/// jugador parado en la columna 35, con 3 semillas.
fn vine_room(burst: bool) -> RealmWorld {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    drill_room(&mut w, 30, 40, 30, 41, tile::DIRT);
    w.upgrades.vine_burst = burst;
    w.player.seeds = 3;
    place_on(&mut w, 35.0 * TS + 16.0, 42.0 * TS);
    run(&mut w, 0, 4);
    w
}

#[test]
fn seed_without_vine_burst_plants_a_single_vine() {
    let mut w = vine_room(false);
    run(&mut w, Y, 1);
    run(&mut w, 0, 2);
    assert!(vine_cols(&w, 35, 30, 41) >= 10, "the vine grows in your column");
    assert_eq!(vine_cols(&w, 33, 30, 41), 0);
    assert_eq!(vine_cols(&w, 37, 30, 41), 0);
    assert_eq!(w.player.seeds, 2);
}

#[test]
fn vine_burst_plants_three_vines_for_one_seed() {
    let mut w = vine_room(true);
    let evs = run(&mut w, Y, 1);
    run(&mut w, 0, 2);
    for c in [33, 35, 37] {
        assert!(vine_cols(&w, c, 30, 41) >= 10, "sprout in column {c}");
    }
    assert_eq!(vine_cols(&w, 34, 30, 41), 0, "the sprouts stay apart");
    assert_eq!(w.player.seeds, 2, "the fan costs a single seed");
    assert!(has_sfx(&evs, "grow"));
}

#[test]
fn vine_burst_sprouts_launch_and_hurt_enemies() {
    let mut w = vine_room(true);
    let idx = w
        .enemies
        .iter()
        .position(|e| !e.night_only && e.kind == EnemyKind::Beetle)
        .expect("there are beetles in R-1");
    {
        let e = &mut w.enemies[idx];
        e.alive = true;
        e.respawn_timer = 0;
        e.hurt_timer = 0;
        e.hp = 3;
        e.max_hp = 3;
        e.x = 37.0 * TS + 16.0 - e.w * 0.5;
        e.y = 42.0 * TS - e.h;
        e.vx = 0.0;
        e.vy = 0.0;
    }
    run(&mut w, Y, 1);
    let e = &w.enemies[idx];
    assert_eq!(e.hp, 2, "the sprout hits the enemy");
    assert!(e.vy < -4.0, "and launches it into the air (vy = {})", e.vy);
}

#[test]
fn vine_burst_pickup_is_in_the_giant_tree_and_keeps_old_save_indices() {
    let mut w = build_realm_world(0);
    let idx = w
        .pickups
        .iter()
        .position(|p| p.kind == PickupKind::UpVineBurst)
        .expect("the Lightning Vine is in R-1");
    // Va después de todos los objetos que se guardan, para que las partidas
    // viejas sigan marcando bien lo que ya recogiste.
    // Everything after the Turbo Drill (3.11, also at the end for the same
    // reason) came in 3.50: old saves know nothing about it
    let turbo = w.pickups.iter().position(|p| p.kind == PickupKind::UpTurboDrill).expect("the Turbo Drill is in R-1");
    assert!(idx < turbo);
    for (i, p) in w.pickups.iter().enumerate().take(turbo + 1) {
        if p.respawn == 0 && p.kind != PickupKind::UpVineBurst && p.kind != PickupKind::UpTurboDrill {
            assert!(i < idx, "{} was left after the upgrade", p.kind.as_str());
        }
    }
    let (x, y) = (w.pickups[idx].x, w.pickups[idx].y);
    assert_eq!(((x / TS) as i32, (y / TS) as i32), (129, 11));
    run(&mut w, 0, 10);
    for e in &mut w.enemies {
        e.alive = false;
        e.respawn_timer = 1_000_000;
    }
    place_on(&mut w, x, 12.0 * TS);
    run(&mut w, 0, 6);
    assert!(w.upgrades.vine_burst, "picking it up activates the upgrade");
}

#[test]
fn vine_burst_is_saved_and_old_saves_load_without_it() {
    let mut w = build_realm_world(0);
    w.upgrades.vine_burst = true;
    let text = w.to_save_string();
    let mut w2 = build_realm_world(0);
    assert!(w2.apply_save(&text));
    assert!(w2.upgrades.vine_burst);

    // Una partida de antes de la 3.9 trae 13 bits de mejoras
    let old: String = text
        .lines()
        .map(|l| match l.strip_prefix("up=") {
            Some(bits) => format!("up={}", &bits[..13]),
            None => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut w3 = build_realm_world(0);
    assert!(w3.apply_save(&old));
    assert!(!w3.upgrades.vine_burst);
}

// ---------------------------------------------------------------------------
// R-8 Forja de Magma (3.10): lava, salamandras y el Coloso de Magma
// ---------------------------------------------------------------------------

fn volcano_world() -> RealmWorld {
    let mut w = build_realm_world(7);
    assert_eq!(w.realm, RealmId::Volcano);
    run(&mut w, 0, 10);
    w
}

#[test]
fn volcano_lava_burns_and_returns_to_safe_ground() {
    let mut w = volcano_world();
    // El río de lava bajo el Puente de Basalto y los pozos de la aldea y del cráter
    assert_eq!(w.tile_at(76, 83), tile::LAVA);
    assert_eq!(w.tile_at(46, 80), tile::LAVA);
    assert_eq!(w.tile_at(246, 80), tile::LAVA);
    assert_eq!(w.tile_at(70, 84), tile::ROCK, "basalt columns rise out of the lava");
    let hp0 = w.player.hp;
    let (sx, sy) = (w.player.last_safe_x, w.player.last_safe_y);
    place_on(&mut w, 77.0 * TS, 84.0 * TS);
    w.player.on_ground = false;
    w.player.invuln = 0;
    run(&mut w, 0, 1);
    assert!(w.player.hp < hp0, "lava burns");
    assert!(
        (w.player.x - sx).abs() < 1.0 && (w.player.y - sy).abs() < 1.0,
        "goes back to the last safe ground"
    );
}

#[test]
fn volcano_lava_can_be_bridged_with_blocks_and_fished() {
    let w = volcano_world();
    assert!(
        w.fishing_spots
            .iter()
            .all(|f| w.tile_at((f.bob_x / TS) as i32, (f.bob_y / TS) as i32) == tile::LAVA),
        "in the Forge you fish in lava"
    );
    let mut w = volcano_world();
    // Al borde del pozo de lava de la aldea, una caja tiende un puente
    place_on(&mut w, 43.0 * TS + 16.0, 80.0 * TS);
    w.player.facing = 1.0;
    run(&mut w, 0, 3);
    assert!(w.player.on_ground);
    let blocks0 = w.player.blocks;
    let evs = run(&mut w, BUILD, 1);
    assert!(has_sfx(&evs, "build"));
    assert!(w.player.blocks < blocks0, "a crate was used");
    assert!(
        (44..48).any(|c| w.tile_at(c, 80) == tile::BUILT),
        "the crate stays on the lava"
    );
}

#[test]
fn volcano_salamander_spits_magma() {
    let mut w = volcano_world();
    w.player.invuln = 9999;
    let si = w
        .enemies
        .iter()
        .position(|e| e.kind == EnemyKind::Salamander && e.x > 270.0 * TS)
        .unwrap();
    let (ex, foot) = (w.enemies[si].x, w.enemies[si].y + w.enemies[si].h);
    place_on(&mut w, ex + 150.0, foot);
    let mut spat = false;
    for _ in 0..240 {
        let evs = w.step(input(0), 640.0, 360.0);
        if w
            .projectiles
            .iter()
            .any(|p| p.kind == ProjectileKind::Magma && !p.player_owned)
        {
            assert!(has_sfx(&evs, "flame"));
            spat = true;
            break;
        }
    }
    assert!(spat, "the salamander spits a magma ball");
    // La Lanza de Magma (X) la derrota
    let hp0 = w.enemies[si].hp;
    let e = w.enemies[si].clone();
    place_on(&mut w, e.x - 30.0, e.y + e.h);
    w.player.facing = 1.0;
    w.player.tool_cooldown = 0;
    run(&mut w, X, 1);
    assert!(
        !w.enemies[si].alive || w.enemies[si].hp < hp0,
        "magma damages the salamander"
    );
}

#[test]
fn volcano_colossus_only_hurts_after_eruption_knockdown() {
    let mut w = volcano_world();
    for f in &mut w.fragments {
        f.taken = true;
    }
    let mut evs = Vec::new();
    w.on_fragment_collected(&mut evs);
    let g = w.guardian.as_ref().unwrap().clone();
    assert!(g.active);
    assert_eq!(g.kind, GuardianKind::MagmaColossus);
    assert_eq!(g.name, "MAGMA COLOSSUS");
    let hp0 = g.hp;
    w.damage_guardian(&mut evs, 2, None);
    assert_eq!(w.guardian.as_ref().unwrap().hp, hp0, "the shell protects it");

    // Espera a que salte y lánzale una Erupción (Y) desde abajo
    place_on(&mut w, g.x + g.w * 0.5 - 60.0, g.home_y + g.h);
    w.player.invuln = 9999;
    let mut knocked = false;
    for _ in 0..600 {
        w.player.hp = w.player.max_hp;
        let gs = w.guardian.as_ref().unwrap().clone();
        if gs.state == 1 && gs.vy > 0.0 && w.player.on_ground && w.metro_cool == 0 {
            w.player.x = gs.x + gs.w * 0.5 - w.player.w * 0.5;
            let evs = run(&mut w, Y, 1);
            assert!(has_sfx(&evs, "flame"));
            if w.guardian.as_ref().unwrap().stun > 0 {
                knocked = true;
                break;
            }
        } else {
            run(&mut w, 0, 1);
        }
    }
    assert!(knocked, "the Eruption topples the Colossus in the air");
    assert_eq!(w.knockdowns, 1);
    assert!(w.eruptions >= 1);
    run(&mut w, 0, 40);
    let g = w.guardian.as_ref().unwrap().clone();
    assert_eq!(g.state, 2, "stays stunned on the ground");
    assert!((g.y - g.home_y).abs() < 1.0);
    w.player.x = g.x + g.w * 0.5 - w.player.w * 0.5;
    w.player.y = g.y - w.player.h - 2.0;
    w.player.vy = 6.0;
    w.player.on_ground = false;
    run(&mut w, 0, 2);
    assert!(w.guardian.as_ref().unwrap().hp < hp0, "slam on the toppled Colossus");

    // Guardar y cargar conserva los contadores de la Forja
    let save = w.to_save_string();
    let mut w2 = build_realm_world(7);
    assert!(w2.apply_save(&save));
    assert_eq!(w2.eruptions, w.eruptions);
    assert_eq!(w2.knockdowns, 1);
}

// ---------------------------------------------------------------------------
// Vetas y mejoras del taladro (3.11): en todos los reinos
// ---------------------------------------------------------------------------

fn turbo_pickup(w: &RealmWorld) -> Pickup {
    w.pickups
        .iter()
        .find(|p| p.kind == PickupKind::UpTurboDrill)
        .cloned()
        .expect("Turbo Drill in the Vein Cave")
}

/// Cueva de Vetas: (columna central, fila de arriba del tapón, fila del piso)
fn vein_cave(w: &RealmWorld) -> (i32, i32, i32) {
    let p = turbo_pickup(w);
    let c = (p.x / TS) as i32 + 2;
    let floor = (p.y / TS) as i32 + 1;
    let mut r = floor - 1;
    while w.tile_at(c, r) != tile::VEIN {
        r -= 1;
    }
    while w.tile_at(c, r - 1) == tile::VEIN {
        r -= 1;
    }
    (c, r, floor)
}

fn calm(w: &mut RealmWorld) {
    for e in &mut w.enemies {
        e.alive = false;
        e.respawn_timer = 1_000_000;
    }
    w.player.invuln = 9999;
}

#[test]
fn every_realm_has_veins_a_miner_and_a_vein_cave() {
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        let realm = w.realm.as_str();
        let veins = w.tiles.iter().filter(|&&t| t == tile::VEIN).count();
        let gems = w.tiles.iter().filter(|&&t| t == tile::GEM_VEIN).count();
        assert!(veins >= 8, "{realm}: veins ({veins})");
        // R-3 casi no tiene roca seca: allí hay menos
        assert!(gems >= 6, "{realm}: gem veins ({gems})");
        let miners: Vec<&Npc> = w.npcs.iter().filter(|n| n.kind == NpcKind::Miner).collect();
        assert_eq!(miners.len(), 1, "{realm}: a Miner");
        let kinds: Vec<ShopKind> = miners[0].shop.iter().map(|s| s.kind).collect();
        assert_eq!(kinds, vec![ShopKind::VeinSense, ShopKind::WideDrill], "{realm}");
        assert_eq!(
            w.pickups.iter().filter(|p| p.kind == PickupKind::UpTurboDrill).count(),
            1,
            "{realm}: a Turbo Drill"
        );
        let (c, top, floor) = vein_cave(&w);
        for dc in -1..=1 {
            assert_eq!(w.tile_at(c + dc, top), tile::VEIN, "{realm}: vein plug");
            assert!(!is_solid(w.tile_at(c + dc, top - 1)), "{realm}: air above the plug");
        }
        assert!(is_solid(w.tile_at(c, floor)), "{realm}: cave floor");
        let p = turbo_pickup(&w);
        assert!(
            w.secrets
                .iter()
                .any(|s| p.x >= s.x && p.x <= s.x + s.w && p.y >= s.y && p.y <= s.y + s.h),
            "{realm}: the cave counts as a secret room"
        );
        // La Minera está cerca del inicio
        let m = miners[0];
        assert!((m.x - w.pcx()).abs() < 50.0 * TS, "{realm}: Miner near the start");
    }
}

#[test]
fn veins_never_open_new_paths() {
    use crate::gen::veins::flood_from_player;
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        let realm = w.realm.as_str();
        let before = flood_from_player(&w);
        let mut open = build_realm_world(lvl);
        for t in open.tiles.iter_mut() {
            if *t == tile::VEIN || *t == tile::GEM_VEIN {
                *t = tile::AIR;
            }
        }
        let after = flood_from_player(&open);
        let p = turbo_pickup(&w);
        let cave = w
            .secrets
            .iter()
            .find(|s| p.x >= s.x && p.x <= s.x + s.w && p.y >= s.y && p.y <= s.y + s.h)
            .cloned()
            .expect("cave room");
        let mut newly = 0;
        for i in 0..w.tiles.len() {
            if after[i] && !before[i] {
                newly += 1;
                let (c, r) = ((i % w.cols) as f32, (i / w.cols) as f32);
                let (x, y) = (c * TS + 16.0, r * TS + 16.0);
                let vein = matches!(w.tiles[i], tile::VEIN | tile::GEM_VEIN);
                let in_cave = x >= cave.x && x <= cave.x + cave.w && y >= cave.y && y <= cave.y + cave.h;
                assert!(
                    vein || in_cave,
                    "{realm}: breaking veins opens the way to ({c}, {r}), tile {}",
                    w.tiles[i]
                );
            }
        }
        assert!(newly > 0, "{realm}: veins can be opened");
    }
}

#[test]
fn stomp_opens_the_vein_cave_and_turbo_drill_works() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        let realm = w.realm.as_str().to_string();
        run(&mut w, 0, 5);
        calm(&mut w);
        let (c, top, floor) = vein_cave(&w);
        let secrets = w.secrets_found;
        // Desde el aire, sobre el tapón: pisotón
        place_on(&mut w, c as f32 * TS + 16.0, (top - 2) as f32 * TS);
        run(&mut w, 0, 1);
        run(&mut w, DOWN, 1);
        assert!(w.player.slamming, "{realm}: slam");
        // Hasta tocar algo firme (en R-2 la tinta azul del pisotón luego rebota)
        for _ in 0..60 {
            run(&mut w, 0, 1);
            if w.player.on_ground {
                break;
            }
        }
        for dc in -1..=1 {
            assert!(!is_solid(w.tile_at(c + dc, top)), "{realm}: breaks the plug");
            assert!(!is_solid(w.tile_at(c + dc, top + 1)), "{realm}: goes through both rows of the plug");
        }
        let feet = ((w.player.y + w.player.h) / TS).round() as i32;
        // En R-1 el pisotón además hunde la tierra del piso una casilla
        let deepest = if lvl == 0 { floor + 1 } else { floor };
        assert!(feet == floor || feet == deepest, "{realm}: falls to the cave floor ({feet} / {floor})");
        assert!(w.veins_broken >= 6, "{realm}: counts the veins ({})", w.veins_broken);
        assert_eq!(w.secrets_found, secrets + 1, "{realm}: the cave is a secret");

        // El Turbotaladro
        let p = turbo_pickup(&w);
        place_on(&mut w, p.x, floor as f32 * TS);
        let evs = run(&mut w, 0, 3);
        assert!(w.upgrades.turbo_drill, "{realm}: picks up the Turbo Drill");
        assert!(has_sfx(&evs, "powerup"));

        // En R-1 todo se perfora: no hay forma de quedar atrapado en la cueva
        if lvl == 0 {
            continue;
        }
        // Sin la tinta del pisotón (en R-2 el azul rebota y te saca solo)
        for cc in (c - 3)..=(c + 3) {
            w.paint[floor as usize * w.cols + cc as usize] = paint::NONE;
        }
        let out = |w: &RealmWorld| (w.player.y + w.player.h) / TS <= top as f32 + 0.05 && w.player.on_ground;
        // Salida 1: trepar la enredadera hasta la superficie
        {
            for r in (top - 1)..top + 2 {
                assert_eq!(w.tile_at(c, r), tile::VINE, "{realm}: the vine grows through the gap");
            }
            place_on(&mut w, c as f32 * TS + 16.0, floor as f32 * TS);
            run(&mut w, 0, 2);
            run(&mut w, UP, 60);
            run(&mut w, UP | A | R, 1);
            run(&mut w, A | R, 16);
            run(&mut w, R, 40);
            let feet = (w.player.y + w.player.h) / TS;
            assert!(out(&w), "{realm}: climbs out (feet at {feet:.2}, plug at {top})");
        }
        // Salida 2: Super Taladro hacia arriba por el hueco
        place_on(&mut w, (c - 1) as f32 * TS + 16.0, floor as f32 * TS);
        run(&mut w, 0, 20);
        run(&mut w, UP | B, 1);
        run(&mut w, 0, 14);
        run(&mut w, L, 30);
        let feet = (w.player.y + w.player.h) / TS;
        assert!(out(&w), "{realm}: gets out with the Super Drill (feet at {feet:.2}, plug at {top})");
    }
}

#[test]
fn turbo_drill_gives_a_second_super_drill_per_jump() {
    for turbo in [false, true] {
        let mut w = build_realm_world(4);
        run(&mut w, 0, 10);
        drill_room(&mut w, 30, 34, 30, 41, tile::BRICK);
        w.upgrades.turbo_drill = turbo;
        place_on(&mut w, 32.0 * TS + 16.0, 42.0 * TS);
        run(&mut w, 0, 4);
        run(&mut w, UP | B, 1);
        assert!(w.player.drill_up > 0);
        run(&mut w, 0, 15);
        let evs = run(&mut w, UP | B, 1);
        assert_eq!(w.player.drill_up > 0, turbo, "second Super Drill only with the Turbo Drill");
        if turbo {
            assert!(has_sfx(&evs, "drill"));
            run(&mut w, 0, 15);
            run(&mut w, UP | B, 1);
            assert_eq!(w.player.drill_up, 0, "no third charge");
        }
        run(&mut w, 0, 160);
        assert!(w.player.on_ground);
        run(&mut w, UP | B, 1);
        assert!(w.player.drill_up > 0, "recharges when touching the ground");
    }
}

#[test]
fn veins_break_with_the_super_drill_and_wide_drill_opens_five() {
    for wide in [false, true] {
        let mut w = build_realm_world(6);
        run(&mut w, 0, 10);
        drill_room(&mut w, 30, 34, 40, 41, tile::STONE);
        for c in 30..=34 {
            w.tiles[39 * w.cols + c] = tile::VEIN;
        }
        w.upgrades.wide_drill = wide;
        place_on(&mut w, 32.0 * TS + 16.0, 42.0 * TS);
        run(&mut w, 0, 4);
        let blocks = w.player.blocks;
        run(&mut w, UP | B, 1);
        run(&mut w, 0, 14);
        for c in 31..=33 {
            assert_eq!(w.tile_at(c, 39), tile::AIR, "breaks the vein at {c}");
        }
        let edge = if wide { tile::AIR } else { tile::VEIN };
        assert_eq!(w.tile_at(30, 39), edge, "Wide Bit: 5 wide");
        assert_eq!(w.tile_at(34, 39), edge);
        assert_eq!(w.tile_at(32, 38), tile::STONE, "R-7 stone still doesn't break");
        assert_eq!(w.veins_broken, if wide { 5 } else { 3 });
        assert!(w.player.blocks > blocks, "veins give blocks");
    }
}

#[test]
fn gem_veins_give_orbs_and_double_with_the_vein_sense() {
    for sense in [false, true] {
        let mut w = build_realm_world(2);
        run(&mut w, 0, 10);
        drill_room(&mut w, 30, 34, 40, 41, tile::STONE);
        w.tiles[39 * w.cols + 32] = tile::GEM_VEIN;
        w.tiles[38 * w.cols + 32] = tile::GEM_VEIN;
        w.upgrades.vein_sense = sense;
        place_on(&mut w, 32.0 * TS + 16.0, 42.0 * TS);
        run(&mut w, 0, 4);
        let orbs = w.orbs;
        run(&mut w, UP | B, 1);
        let evs = run(&mut w, 0, 14);
        assert!(has_sfx(&evs, "gem"));
        assert_eq!(w.gems_broken, 2);
        assert_eq!(w.orbs - orbs, if sense { 8 } else { 4 });
    }
}

#[test]
fn roots_hand_drill_breaks_veins_in_one_hit() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 10);
    drill_room(&mut w, 30, 34, 40, 41, tile::STONE);
    w.tiles[41 * w.cols + 34] = tile::GEM_VEIN;
    place_on(&mut w, 33.0 * TS + 16.0, 42.0 * TS);
    w.player.facing = 1.0;
    run(&mut w, 0, 4);
    let orbs = w.orbs;
    run(&mut w, R | X, 1);
    run(&mut w, 0, 2);
    // El taladro de mano alcanza la casilla de delante
    for _ in 0..30 {
        if w.tile_at(34, 41) != tile::GEM_VEIN {
            break;
        }
        run(&mut w, X, 1);
    }
    assert_eq!(w.tile_at(34, 41), tile::AIR);
    assert_eq!(w.gems_broken, 1);
    assert_eq!(w.orbs - orbs, 2);
}

#[test]
fn miner_sells_vein_sense_and_wide_drill_in_every_realm() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        let realm = w.realm.as_str().to_string();
        run(&mut w, 0, 10);
        calm(&mut w);
        let mi = w.npcs.iter().position(|n| n.kind == NpcKind::Miner).unwrap();
        let (mx, my) = (w.npcs[mi].x, w.npcs[mi].y);
        place_on(&mut w, mx + 10.0, my);
        w.orbs = 200;
        run(&mut w, 0, 2);
        assert_eq!(w.talk_npc, mi as i32, "{realm}: talks to the Miner");
        let evs = run(&mut w, UP, 1);
        assert!(has_sfx(&evs, "buy"));
        assert!(w.upgrades.vein_sense, "{realm}: Vein Sense");
        run(&mut w, 0, 1);
        run(&mut w, UP, 1);
        assert!(w.upgrades.wide_drill, "{realm}: Wide Bit");
        assert_eq!(w.orbs, 200 - 30 - 60);
        // Ya sin nada que vender, vuelve a dar sus consejos
        let line = w.npcs[mi].line;
        run(&mut w, 0, 1);
        let evs = run(&mut w, UP, 1);
        assert!(has_sfx(&evs, "talk") && !has_sfx(&evs, "goal_locked"), "{realm}: tip");
        assert_eq!(w.npcs[mi].line, (line + 1) % w.npcs[mi].lines.len());
        assert_eq!(w.orbs, 200 - 30 - 60);
    }
}

#[test]
fn veins_and_drill_upgrades_are_saved_and_old_saves_load() {
    let mut w = build_realm_world(5);
    run(&mut w, 0, 5);
    w.upgrades.wide_drill = true;
    w.upgrades.vein_sense = true;
    w.upgrades.turbo_drill = true;
    w.veins_broken = 7;
    w.gems_broken = 3;
    let (c, top, _) = vein_cave(&w);
    w.set_tile(c, top, tile::AIR);
    let text = w.to_save_string();
    let mut w2 = build_realm_world(5);
    assert!(w2.apply_save(&text));
    assert!(w2.upgrades.wide_drill && w2.upgrades.vein_sense && w2.upgrades.turbo_drill);
    assert_eq!((w2.veins_broken, w2.gems_broken), (7, 3));
    assert_eq!(w2.tile_at(c, top), tile::AIR, "the broken vein stays broken");

    // Una partida de la 3.10 trae 14 bits de mejoras y no tiene «vetas»
    let old: String = text
        .lines()
        .filter(|l| !l.starts_with("vetas="))
        .map(|l| match l.strip_prefix("up=") {
            Some(bits) => format!("up={}", &bits[..14]),
            None => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut w3 = build_realm_world(5);
    assert!(w3.apply_save(&old));
    assert!(!w3.upgrades.wide_drill && !w3.upgrades.turbo_drill);
    assert_eq!(w3.veins_broken, 0);
}






// ---------------------------------------------------------------------------
// Correcciones 3.11.1 (revisión de los reinos R-2 a R-8)
// ---------------------------------------------------------------------------

#[test]
fn every_realm_has_a_bedrock_frame() {
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        let realm = w.realm.as_str();
        let (cols, rows) = (w.cols as i32, w.rows as i32);
        for c in 0..cols {
            assert_eq!(w.tile_at(c, rows - 1), tile::BEDROCK, "{realm}: bottom in column {c}");
        }
        // Los bordes son roca madre (en R-2 y R-4 el mar de tinta o de nubes
        // llega al borde: te devuelve a tierra firme, no te deja caer)
        for r in 0..rows {
            for c in [0, cols - 1] {
                let t = w.tile_at(c, r);
                assert!(
                    t == tile::BEDROCK || t == tile::INK_SEA || t == tile::CLOUD_SEA,
                    "{realm}: edge ({c},{r}) = {t}"
                );
            }
        }
    }
}

#[test]
fn walking_to_the_edge_does_not_drop_you_out_of_the_map() {
    for lvl in 4..8 {
        let mut w = build_realm_world(lvl);
        let realm = w.realm.as_str().to_string();
        run(&mut w, 0, 5);
        calm(&mut w);
        run(&mut w, L, 400);
        let feet = (w.player.y + w.player.h) / TS;
        assert!(feet < w.rows as f32 - 1.0, "{realm}: doesn't fall off the map ({feet})");
        assert!(w.player.x >= TS - 1.0, "{realm}: the edge stops it ({})", w.player.x);
    }
}

#[test]
fn no_two_pickups_share_a_tile() {
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        let realm = w.realm.as_str();
        for (i, a) in w.pickups.iter().enumerate() {
            for b in w.pickups.iter().skip(i + 1) {
                assert!(
                    (a.x - b.x).abs() >= 12.0 || (a.y - b.y).abs() >= 12.0,
                    "{realm}: {:?} and {:?} overlapping at ({}, {})",
                    a.kind,
                    b.kind,
                    a.x / TS,
                    a.y / TS
                );
            }
        }
    }
}

#[test]
fn shrines_are_safe_after_travelling() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        let realm = w.realm.as_str().to_string();
        run(&mut w, 0, 5);
        for s in &mut w.shrines {
            s.active = true;
        }
        for idx in 0..w.shrines.len() {
            assert!(w.teleport_to_shrine(idx), "{realm}: travels to shrine {idx}");
            assert!(w.player.invuln > 0, "{realm}: arrives with a breather");
            let hp = w.player.hp;
            run(&mut w, 0, 150);
            assert_eq!(w.player.hp, hp, "{realm}: nobody hits you at shrine {idx}");
        }
    }
}

#[test]
fn enemies_turn_around_at_shrines() {
    // Un cangrejo que camina hacia el santuario da media vuelta en el borde
    let mut w = build_realm_world(3);
    run(&mut w, 0, 5);
    let s = w.shrines[1].clone();
    let e = w.enemies.iter().position(|e| !e.arena).unwrap();
    let zx = s.x + 13.0;
    {
        let en = &mut w.enemies[e];
        en.home_x = zx - 12.0 * TS;
        en.home_y = s.y - en.h;
        en.x = zx - 4.0 * TS - en.w;
        en.y = s.y - en.h;
        en.dir = 1.0;
        en.alive = true;
    }
    w.player.x = zx + 40.0 * TS;
    for _ in 0..120 {
        run(&mut w, 0, 1);
        let en = &w.enemies[e];
        assert!(
            en.x + en.w <= zx - 3.5 * TS + 1.0 || (en.y - s.y).abs() > 4.0 * TS,
            "the enemy doesn't enter the shrine"
        );
    }
}

#[test]
fn stomping_into_the_ink_vein_cave_does_not_paint_the_floor() {
    let mut w = build_realm_world(1);
    run(&mut w, 0, 5);
    calm(&mut w);
    assert_eq!(w.player.paint_color, paint::BLUE);
    let (c, top, floor) = vein_cave(&w);
    place_on(&mut w, c as f32 * TS + 16.0, (top - 2) as f32 * TS);
    run(&mut w, 0, 1);
    run(&mut w, DOWN, 1);
    for _ in 0..60 {
        run(&mut w, 0, 1);
        if w.player.on_ground {
            break;
        }
    }
    for cc in (c - 2)..=(c + 2) {
        assert_eq!(w.paint[floor as usize * w.cols + cc as usize], paint::NONE, "no ink on the floor ({cc})");
    }
    run(&mut w, 0, 60);
    let feet = ((w.player.y + w.player.h) / TS).round() as i32;
    assert_eq!(feet, floor, "stays inside the cave");
}

#[test]
fn quest_message_names_the_item_and_its_owner() {
    // R-4: THE KITE belongs to BREEZY
    let mut w = build_realm_world(3);
    run(&mut w, 0, 5);
    calm(&mut w);
    let q = w.pickups.iter().position(|p| p.kind == PickupKind::QuestItem).unwrap();
    let (x, y) = (w.pickups[q].x, w.pickups[q].y);
    if let Some(quest) = w.quest.as_mut() {
        quest.state = 1;
    }
    place_on(&mut w, x, y + 16.0);
    run(&mut w, 0, 3);
    assert!(w.hint.contains("You found THE KITE! Take it to BREEZY"), "{}", w.hint);
}

#[test]
fn the_miner_has_room_around_her() {
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        let realm = w.realm.as_str();
        let m = w.npcs.iter().find(|n| n.kind == NpcKind::Miner).unwrap();
        assert!(m.name.starts_with("MINER "), "{realm}: {}", m.name);
        for n in w.npcs.iter().filter(|n| n.kind != NpcKind::Miner) {
            assert!(
                (n.x - m.x).abs() >= 3.0 * TS || (n.y - m.y).abs() >= 4.0 * TS,
                "{realm}: {} too close to {}",
                n.name,
                m.name
            );
        }
        for d in &w.decor {
            assert!(
                (d.x - m.x).abs() >= 2.0 * TS || (d.y - m.y).abs() >= 4.0 * TS,
                "{realm}: decoration {:?} on top of the Miner",
                d.kind
            );
        }
    }
}

#[test]
fn vein_pockets_are_not_always_in_the_same_spot() {
    // En R-2 cada isla tenía su bolsa en la misma columna (la segunda desde el
    // borde). Ahora la distancia al borde de la isla cambia de una a otra.
    let w = build_realm_world(1);
    let (cave_c, _, _) = vein_cave(&w);
    let mut offsets: Vec<i32> = Vec::new();
    let mut seen: Vec<i32> = Vec::new();
    for c in 1..w.cols as i32 - 1 {
        if (c - cave_c).abs() < 8 || seen.iter().any(|&p| (p - c).abs() < 5) {
            continue;
        }
        if let Some(r) = (0..w.rows as i32).find(|&r| w.tile_at(c, r) == tile::VEIN) {
            seen.push(c);
            let mut edge = c;
            while is_solid(w.tile_at(edge - 1, r)) {
                edge -= 1;
            }
            offsets.push(c - edge);
        }
    }
    assert!(offsets.len() >= 5, "R-2: vein pockets ({offsets:?})");
    let mut distinct = offsets.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert!(distinct.len() >= 3, "R-2: the pockets aren't always at the same distance from the edge ({offsets:?})");
}

#[test]
fn magnet_vein_cave_floor_is_a_beam_between_the_pillars() {
    // En R-3 la cueva va dentro de una losa del muelle y necesita un piso nuevo
    // debajo: ese piso sigue como viga hasta los pilares (o el borde de la losa)
    let w = build_realm_world(2);
    let (c, _, floor) = vein_cave(&w);
    for dir in [-1i32, 1] {
        let mut cc = c;
        while is_solid(w.tile_at(cc, floor)) && w.tile_at(cc, floor) != tile::PIPE {
            cc += dir;
        }
        let end = w.tile_at(cc, floor);
        let slab_edge = !is_solid(w.tile_at(cc, floor - 1));
        assert!(
            end == tile::PIPE || slab_edge,
            "R-3: the beam reaches a pillar or the edge of the slab (col {cc}, tile {end})"
        );
        assert!((cc - c).abs() > crate::gen::veins::CAVE_HALF + 2, "R-3: the beam is wider than the cave");
    }
}



/// 3.19: al derrotar a un enemigo, el motor avisa su especie (Bestiario)
#[test]
fn defeating_an_enemy_reports_its_kind_for_the_bestiary() {
    for level in 0..REALM_COUNT {
        let mut w = build_realm_world(level);
        let idx = w.enemies.iter().position(|e| e.kind != EnemyKind::Pendulum && e.kind != EnemyKind::Snail && e.kind != EnemyKind::Shadeling).unwrap();
        let kind = w.enemies[idx].kind;
        let golden = w.enemies[idx].golden;
        let mut evs = Vec::new();
        w.damage_enemy(&mut evs, idx, 99, 1.0);
        assert!(!w.enemies[idx].alive, "level {level}: {:?} falls", kind);
        let got: Vec<_> = evs
            .iter()
            .filter_map(|e| match e {
                RealmEvent::Kill { kind, golden } => Some((*kind, *golden)),
                _ => None,
            })
            .collect();
        assert_eq!(got, vec![(kind.as_str(), golden)], "level {level}: defeat event");
        // Un golpe a un enemigo que ya cayó no cuenta dos veces
        let mut again = Vec::new();
        w.damage_enemy(&mut again, idx, 99, 1.0);
        assert!(!again.iter().any(|e| matches!(e, RealmEvent::Kill { .. })));
    }
}

// ---------------------------------------------------------------------------
// 3.32: the houses of Root Village
// ---------------------------------------------------------------------------

use crate::sim::home::{self as home, FLOOR_I, WALL_I, BOOK_I};

/// Stands at the door of house `i` and presses ▲
fn walk_in(w: &mut RealmWorld, i: usize) -> Vec<RealmEvent> {
    let (dx, dy) = w.home.doors[i];
    place_on(w, dx, dy);
    run(w, 0, 2);
    let mut ev = run(w, UP, 1);
    ev.extend(run(w, 0, 2));
    ev
}

/// Stands on spot `i` (cells from the left wall) of the room you're in
fn stand_at(w: &mut RealmWorld, i: i32) {
    let room = w.home.inside as usize;
    let (x, y) = (w.home_x(room, i), w.home_floor_y(room));
    place_on(w, x, y);
    run(w, 0, 2);
}

fn tap(w: &mut RealmWorld, bits: u32) -> Vec<RealmEvent> {
    let mut ev = run(w, bits, 1);
    ev.extend(run(w, 0, 1));
    ev
}

#[test]
fn home_rooms_of_root_village_are_sealed() {
    let w = build_realm_world(0);
    assert!(w.home.enabled);
    assert_eq!(w.home.base_rows, 112);
    assert_eq!(w.rows, 112 + home::EXTRA_ROWS);
    assert_eq!(w.explored_rows * EXPLORE_CELL, 112, "explored % ignores the rooms");
    for i in 0..2 {
        assert!(w.home.doors[i].0 > 0.0, "house {} has a door", i);
        let (oc, or) = w.home.origin[i];
        // Shell of bedrock around a hollow room
        for c in oc..oc + home::ROOM_W {
            assert_eq!(w.tile_at(c, or), tile::BEDROCK);
            assert_eq!(w.tile_at(c, or + home::ROOM_H - 1), tile::BEDROCK);
        }
        for r in or..or + home::ROOM_H {
            assert_eq!(w.tile_at(oc, r), tile::BEDROCK);
            assert_eq!(w.tile_at(oc + home::ROOM_W - 1, r), tile::BEDROCK);
        }
        assert_eq!(w.tile_at(oc + 5, or + 5), tile::AIR);
        // Nothing in the room: no enemies, pickups or chests
        let inside = |x: f32, y: f32| w.home_room_at(x, y) == i as i8;
        assert!(!w.enemies.iter().any(|e| inside(e.x, e.y)));
        assert!(!w.pickups.iter().any(|p| inside(p.x, p.y)));
    }
}

#[test]
fn home_enter_and_exit_through_the_doors() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 5);
    for i in 0..2 {
        let ev = walk_in(&mut w, i);
        assert_eq!(w.home.inside, i as i8, "walked into house {}", i);
        assert!(has_sfx(&ev, "gate_open"));
        assert!(w.hint.contains(if i == 0 { "YOUR HOUSE" } else { "GUEST COTTAGE" }));
        // Stands on the floor and the camera shows the room
        run(&mut w, 0, 40);
        assert!(w.player.on_ground);
        assert_eq!(w.home.inside, i as i8);
        assert_eq!(w.music, "roots_night");
        let (ox, oy) = (w.home.origin[i].0 as f32 * TS, w.home.origin[i].1 as f32 * TS);
        assert!(w.camera_y >= oy - 360.0 && w.camera_y <= oy + 100.0);
        assert!(w.camera_x >= ox - 640.0 && w.camera_x <= ox + home::ROOM_W as f32 * TS);
        // Holding Y does not send you back to a shrine from inside
        run(&mut w, Y, 120);
        assert_eq!(w.home.inside, i as i8);
        // The door inside takes you back out
        stand_at(&mut w, home::EXIT_I);
        let ev = tap(&mut w, UP);
        assert_eq!(w.home.inside, -1, "back outside");
        assert!(has_sfx(&ev, "gate_open"));
        let (dx, _) = w.home.doors[i];
        assert!((w.pcx() - dx).abs() < 8.0);
        run(&mut w, 0, 60);
        assert!(w.camera_y < 112.0 * TS);
    }
    // Not in the middle of a fight
    w.fury = true;
    let mut ev = Vec::new();
    w.home_enter(&mut ev, 0);
    assert!(has_sfx(&ev, "goal_locked"));
    assert!(w.home_room_at(w.pcx(), w.pcy()) < 0, "stays outside");
}

#[test]
fn home_cycle_skips_locked_and_previews_what_is_for_sale() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 5);
    walk_in(&mut w, 0);
    stand_at(&mut w, FLOOR_I[0]);
    let mut seen = vec![];
    for _ in 0..12 {
        let ev = tap(&mut w, X);
        assert!(has_sfx(&ev, "switch_toggle"));
        seen.push(w.home.rooms[0].floor[0]);
    }
    // Free ones, then the ones for sale; locked ones never show
    assert_eq!(&seen[..9], &[1, 2, 3, 4, 5, 7, 8, 9, 0]);
    for locked in [6, 10, 11, 12] {
        assert!(!seen.contains(&locked));
    }
    assert!(w.hint.contains("locked"), "the hint explains locked things: {}", w.hint);
    // Y goes back
    w.home.rooms[0].floor[0] = 0;
    tap(&mut w, Y);
    assert_eq!(w.home.rooms[0].floor[0], 9);
    assert_ne!(w.home.ghosts(0), 0, "the stove is only a preview");
    // Progress unlocks more
    w.home.prog = [5, 3, 5, 10];
    w.home.rooms[0].floor[0] = 5;
    tap(&mut w, X);
    assert_eq!(w.home.rooms[0].floor[0], 6, "bookshelf after 5 chests");
    // Wall spots only take wall things
    stand_at(&mut w, WALL_I[1]);
    for _ in 0..6 {
        tap(&mut w, X);
        let id = w.home.rooms[0].wall[1];
        assert!(id == 0 || home::furniture(id).unwrap().wall);
    }
    // The pattern book changes the wallpaper (X) and the floor (Y)
    w.home.prog = [0; 4];
    stand_at(&mut w, BOOK_I);
    let ev = tap(&mut w, X);
    assert!(has_sfx(&ev, "paint"));
    assert_eq!(w.home.rooms[0].paper, 1);
    tap(&mut w, X);
    assert_eq!(w.home.rooms[0].paper, 0, "the locked wallpapers are skipped");
    tap(&mut w, Y);
    assert_eq!(w.home.rooms[0].flooring, 1);
    w.home.prog = [8, 5, 5, 5];
    for want in [2, 3, 0] {
        tap(&mut w, Y);
        assert_eq!(w.home.rooms[0].flooring, want);
    }
}

#[test]
fn home_buy_and_previews_go_back_on_exit() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 5);
    walk_in(&mut w, 0);
    stand_at(&mut w, FLOOR_I[1]);
    w.home.rooms[0].floor[1] = 5;
    tap(&mut w, X);
    assert_eq!(w.home.rooms[0].floor[1], 7, "floor lamp for sale");
    w.orbs = 5;
    let ev = tap(&mut w, UP);
    assert!(has_sfx(&ev, "goal_locked"), "not enough orbs");
    assert_eq!(w.home.owned, 0);
    w.orbs = 100;
    let ev = tap(&mut w, UP);
    assert!(has_sfx(&ev, "buy"));
    assert_eq!(w.orbs, 85);
    assert_ne!(w.home.owned & (1 << 7), 0);
    assert_eq!(w.home.ghosts(0), 0);
    // A preview left on another spot goes back when you walk out
    stand_at(&mut w, FLOOR_I[2]);
    w.home.rooms[0].floor[2] = 9;
    stand_at(&mut w, home::EXIT_I);
    tap(&mut w, UP);
    assert_eq!(w.home.inside, -1);
    assert_eq!(w.home.rooms[0].floor[2], 0);
    assert_eq!(w.home.rooms[0].floor[1], 7, "what you bought stays");
}

#[test]
fn home_tools_cannot_break_the_rooms() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 5);
    walk_in(&mut w, 1);
    let (oc, or) = w.home.origin[1];
    let before = w.tiles.clone();
    for c in oc..oc + home::ROOM_W {
        for r in or..or + home::ROOM_H {
            w.set_tile(c, r, tile::AIR);
            w.set_tile(c, r, tile::BUILT);
            w.set_paint(c, r, paint::BLUE);
        }
    }
    // Tools, slams and building inside: nothing changes (away from the door)
    stand_at(&mut w, 2);
    w.upgrades.diamond_drill = true;
    w.upgrades.turbo_drill = true;
    for bits in [X, Y, X | DOWN, B | UP, DOWN | A] {
        run(&mut w, bits, 30);
        run(&mut w, 0, 10);
    }
    w.player.blocks = 9;
    for _ in 0..4 {
        run(&mut w, 256, 1);
        run(&mut w, 0, 2);
    }
    let changed = (or..or + home::ROOM_H)
        .flat_map(|r| (oc..oc + home::ROOM_W).map(move |c| (c, r)))
        .filter(|&(c, r)| {
            let i = r as usize * w.cols + c as usize;
            w.tiles[i] != before[i] || w.paint[i] != paint::NONE
        })
        .count();
    assert_eq!(changed, 0, "the room is untouched");
    assert_eq!(w.home.inside, 1, "still home");
}

#[test]
fn home_save_load_round_trip_and_old_saves() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 5);
    walk_in(&mut w, 0);
    assert_eq!(w.home_debug(4 << 8 | (14 + 1) << 16), 1, "clock on wall spot 0");
    assert_eq!(w.home_debug(0 << 8 | (1 + 1) << 16), 1);
    assert_eq!(w.home_debug(1 | 3 << 8 | (8 + 1) << 16), 1);
    assert_eq!(w.home_debug(1 | 7 << 8 | (4 + 1) << 16), 1);
    assert_eq!(w.home_debug(1 | 8 << 8 | (3 + 1) << 16), 1);
    assert_eq!(w.home_debug(0 | 0 << 8 | (13 + 1) << 16), 0, "a painting is not floor furniture");
    w.home.rooms[0].floor[3] = 9; // a preview: not saved
    let text = w.to_save_string();
    assert!(text.contains("homea=") && text.contains("homeown="));

    let mut w2 = build_realm_world(0);
    assert!(w2.apply_save(&text));
    assert_eq!(w2.home.rooms[0].wall[0], 14);
    assert_eq!(w2.home.rooms[0].floor[0], 1);
    assert_eq!(w2.home.rooms[0].floor[3], 0, "previews aren't saved");
    assert_eq!(w2.home.rooms[1].floor[3], 8);
    assert_eq!((w2.home.rooms[1].paper, w2.home.rooms[1].flooring), (4, 3));
    assert_eq!(w2.home.owned, w.home.owned);
    assert_eq!(w2.home.inside, 0, "saved inside, loads inside");

    // Only the houses (what the client keeps across realm clears)
    let mut w3 = build_realm_world(0);
    let only = format!("homeonly=1\nhomeprog=2,3,4,5\n{}", w.home.to_text());
    assert!(w3.apply_save(&only));
    assert_eq!(w3.home.rooms, w2.home.rooms);
    assert_eq!(w3.home.prog, [2, 3, 4, 5]);
    assert_eq!(w3.player.x, build_realm_world(0).player.x, "the player doesn't move");
    // Another realm only takes the furniture you own from R-1's keys
    let mut ink = build_realm_world(1);
    assert!(ink.apply_save(&only));
    assert_eq!(ink.home.rooms, vec![HomeRoom { paper: 0, flooring: 1, ..HomeRoom::default() }]);
    assert_eq!(ink.home.owned, w.home.owned);

    // An old save without the houses loads with empty starter rooms
    let old: String = text.lines().filter(|l| !l.starts_with("home")).map(|l| format!("{}\n", l)).collect();
    let mut w4 = build_realm_world(0);
    assert!(w4.apply_save(&old));
    assert_eq!(w4.home.rooms, [HomeRoom::default(); 2]);
    assert_eq!(w4.home.owned, 0);
    // Junk in the keys is ignored
    let mut w5 = build_realm_world(0);
    assert!(w5.apply_save("homeonly=1\nhomea=99.13.1.x.1.2.3.77.9\nhomeown=4294967295\n"));
    assert_eq!(w5.home.rooms[0].floor, [0, 0, 1, 0]);
    assert_eq!(w5.home.rooms[0].wall, [0, 0, 0]);
    assert_eq!((w5.home.rooms[0].paper, w5.home.rooms[0].flooring), (0, 0));

    // pe_debug 19 walks in and out
    let mut w6 = build_realm_world(0);
    run(&mut w6, 0, 3);
    assert_eq!(w6.home_debug(1), 1);
    assert_eq!(w6.home.inside, 1);
    assert_eq!(w6.home_debug(2), 1);
    assert_eq!(w6.home.inside, -1);
    let mut magnet = build_realm_world(2);
    run(&mut magnet, 0, 3);
    assert_eq!(magnet.home_debug(0), 1, "3.33: every realm has a house");
    assert_eq!(magnet.home.inside, 0);
    assert_eq!(magnet.home_debug(1), 1);
    assert_eq!(magnet.home.inside, -1);
}

#[test]
fn home_json_reports_rooms_and_layout() {
    let mut w = build_realm_world(0);
    let snap: serde_json::Value = serde_json::from_str(&w.to_snapshot_json()).unwrap();
    assert_eq!(snap["mapRows"].as_u64(), Some(112));
    assert_eq!(snap["homeRooms"].as_array().unwrap().len(), 2);
    assert_eq!(snap["homeRooms"][0].as_array().unwrap().len(), 15);
    assert_eq!(snap["homeDoors"].as_array().unwrap().len(), 2);
    w.home_debug(0);
    w.home_debug(5 << 8 | (15 + 1) << 16);
    let step: serde_json::Value = serde_json::from_str(&w.to_step_json(&[], 640.0, 360.0)).unwrap();
    let h = step["home"].as_array().unwrap();
    assert_eq!(h.len(), 3 + 18 + 2);
    assert_eq!(h[0].as_i64(), Some(0));
    assert_eq!(h[3 + 5].as_i64(), Some(15));
    assert!(step["homeText"].as_str().unwrap().contains("homea="));
    let again: serde_json::Value = serde_json::from_str(&w.to_step_json(&[], 640.0, 360.0)).unwrap();
    assert!(again.get("homeText").is_none(), "sent once per change");
    // 3.33: one room in the other realms
    let mut storm = build_realm_world(3);
    let other: serde_json::Value = serde_json::from_str(&storm.to_snapshot_json()).unwrap();
    assert_eq!(other["homeRooms"].as_array().unwrap().len(), 1);
    assert_eq!(other["homeDoors"].as_array().unwrap().len(), 1);
    assert_eq!(other["mapRows"].as_u64(), Some(storm.play_rows() as u64));
    let step: serde_json::Value = serde_json::from_str(&storm.to_step_json(&[], 640.0, 360.0)).unwrap();
    assert_eq!(step["home"].as_array().unwrap().len(), 3 + 9 + 1);
}

// ---------------------------------------------------------------------------
// 3.33: a house in every realm
// ---------------------------------------------------------------------------

#[test]
fn every_realm_has_its_houses_sealed_under_the_map() {
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        let realm = w.realm.as_str();
        assert!(w.home.enabled, "{realm}: has a house");
        assert_eq!(w.home.rooms.len(), home::houses_in(lvl), "{realm}: number of houses");
        assert_eq!(w.home.doors.len(), w.home.rooms.len());
        assert_eq!(w.rows, w.home.base_rows + home::EXTRA_ROWS, "{realm}: rooms under the map");
        assert_eq!(w.explored_rows * EXPLORE_CELL >= w.home.base_rows, true);
        assert!(w.explored_rows * EXPLORE_CELL < w.rows, "{realm}: explored % ignores the rooms");
        for i in 0..w.home.rooms.len() {
            let (oc, or) = w.home.origin[i];
            assert_eq!(oc, home::room_col(i));
            assert!(or >= w.home.base_rows as i32, "{realm}: room under the map");
            for c in oc..oc + home::ROOM_W {
                assert_eq!(w.tile_at(c, or), tile::BEDROCK);
                assert_eq!(w.tile_at(c, or + home::ROOM_H - 1), tile::BEDROCK);
            }
            for r in or..or + home::ROOM_H {
                assert_eq!(w.tile_at(oc, r), tile::BEDROCK);
                assert_eq!(w.tile_at(oc + home::ROOM_W - 1, r), tile::BEDROCK);
            }
            for r in or + 1..or + home::ROOM_H - 1 {
                for c in oc + 1..oc + home::ROOM_W - 1 {
                    assert_eq!(w.tile_at(c, r), tile::AIR, "{realm}: hollow room");
                }
            }
            let inside = |x: f32, y: f32| w.home_room_at(x, y) == i as i8;
            assert!(!w.enemies.iter().any(|e| inside(e.x, e.y)), "{realm}: no enemies inside");
            assert!(!w.pickups.iter().any(|p| inside(p.x, p.y)));
            assert!(!w.chests.iter().any(|p| inside(p.x, p.y)));
        }
        // The starter look of the realm
        let (paper, flooring) = home::starter_look(lvl);
        assert!((paper as usize) < home::WALLPAPERS.len() && (flooring as usize) < home::FLOORS.len());
        for r in &w.home.rooms {
            assert_eq!((r.paper, r.flooring), (paper, flooring), "{realm}: starter look");
            assert_eq!((r.floor, r.wall), ([0; HOME_FLOOR_SLOTS], [0; HOME_WALL_SLOTS]), "{realm}: empty rooms");
        }
    }
}

#[test]
fn every_house_door_is_on_safe_reachable_ground_away_from_things() {
    for lvl in 0..REALM_COUNT {
        let w = build_realm_world(lvl);
        let realm = w.realm.as_str();
        let seen = reachable(&w);
        for (i, &(dx, dy)) in w.home.doors.iter().enumerate() {
            let (c, r) = ((dx / TS) as i32, (dy / TS) as i32);
            // A house decor of the realm stands there
            assert!(
                w.decor.iter().any(|d| matches!(d.kind, DecorKind::HouseA | DecorKind::HouseB) && d.x == dx && d.y == dy),
                "{realm}: house {i} is a house decor"
            );
            for cc in c - 1..=c + 1 {
                let g = w.tile_at(cc, r);
                assert!(is_solid(g) && !is_hazard_sea(g), "{realm}: solid ground under door {i} ({cc},{r})");
                for rr in r - 3..r {
                    let t = w.tile_at(cc, rr);
                    assert!(!is_solid(t) && t != tile::WATER && !is_hazard_sea(t), "{realm}: room to stand at door {i} ({cc},{rr})");
                }
            }
            assert!(seen[(r - 1) as usize * w.cols + c as usize], "{realm}: door {i} reachable from the start");
            // Not on top of villagers, shrines, challenges or fishing spots
            let clear = |x: f32, y: f32, what: &str, min: f32| {
                assert!(
                    (x - dx).abs() >= min || (y - dy).abs() >= 40.0,
                    "{realm}: door {i} too close to {what} ({} px)",
                    (x - dx).abs()
                );
            };
            for n in &w.npcs {
                clear(n.x, n.y, "a villager", 63.0);
            }
            for s in &w.shrines {
                clear(s.x + 13.0, s.y, "a shrine", 63.0);
            }
            for t in &w.trials {
                clear(t.x, t.y, "a trial", 63.0);
            }
            for b in &w.brawls {
                clear(b.x, b.y, "a combat challenge", 96.0);
            }
            for f in &w.fishing_spots {
                clear(f.x, f.y, "a fishing spot", 63.0);
            }
            clear(w.gong_x, w.gong_y, "the gong", 96.0);
        }
    }
}

#[test]
fn every_realm_walk_in_decorate_and_walk_out() {
    for lvl in 0..REALM_COUNT {
        let mut w = build_realm_world(lvl);
        let realm = w.realm.as_str().to_string();
        run(&mut w, 0, 5);
        let hp = w.player.hp;
        for i in 0..w.home.rooms.len() {
            let (dx, dy) = w.home.doors[i];
            place_on(&mut w, dx, dy);
            run(&mut w, 0, 40);
            assert_eq!(w.home.near, i as i8, "{realm}: at door {i}");
            // (a nearby vein's first-time hint waits until you leave the door)
            assert!(w.hint.contains("▲ ENTER"), "{realm}: door hint ({})", w.hint);
            let ev = tap(&mut w, UP);
            assert_eq!(w.home.inside, i as i8, "{realm}: walked into house {i}");
            assert!(has_sfx(&ev, "gate_open"));
            assert!(w.hint.contains(home::house_name(lvl, i)), "{realm}: {}", w.hint);
            // Calm inside: you stand on the floor and nothing hurts you
            run(&mut w, 0, 90);
            assert!(w.player.on_ground, "{realm}: stands on the floor");
            assert_eq!(w.home.inside, i as i8);
            assert_eq!(w.player.hp, hp, "{realm}: nothing hurts you inside");
            assert_eq!(w.music, "roots_night");
            // Decorate
            stand_at(&mut w, FLOOR_I[0]);
            tap(&mut w, X);
            assert_eq!(w.home.rooms[i].floor[0], 1, "{realm}: X puts a bed");
            stand_at(&mut w, WALL_I[0]);
            tap(&mut w, X);
            assert_eq!(w.home.rooms[i].wall[0], 13, "{realm}: X hangs a painting");
            let paper = w.home.rooms[i].paper;
            stand_at(&mut w, BOOK_I);
            tap(&mut w, X);
            assert_ne!(w.home.rooms[i].paper, paper, "{realm}: the pattern book works");
            // Out through the door
            stand_at(&mut w, home::EXIT_I);
            let ev = tap(&mut w, UP);
            assert_eq!(w.home.inside, -1, "{realm}: back outside");
            assert!(has_sfx(&ev, "gate_open"));
            assert!((w.pcx() - dx).abs() < 8.0, "{realm}: in front of the door");
            run(&mut w, 0, 30);
            assert!(w.camera_y < w.play_rows() as f32 * TS, "{realm}: the camera is back on the map");
        }
        // The layout goes in the realm's own key and comes back with its save
        let text = w.to_save_string();
        for i in 0..w.home.rooms.len() {
            assert!(text.contains(&format!("{}=1.", home::save_key(lvl, i))), "{realm}: saved ({text})");
        }
        let mut w2 = build_realm_world(lvl);
        assert!(w2.apply_save(&text), "{realm}: loads");
        assert_eq!(w2.home.rooms, w.home.rooms, "{realm}: same layout");
        // An old save without the houses' keys loads with the starter look
        let old: String = text.lines().filter(|l| !l.starts_with("home")).map(|l| format!("{}\n", l)).collect();
        let mut w3 = build_realm_world(lvl);
        assert!(w3.apply_save(&old), "{realm}: old save loads");
        assert_eq!(w3.home.rooms, build_realm_world(lvl).home.rooms, "{realm}: starter rooms");
    }
}

#[test]
fn root_village_houses_are_unchanged_in_3_33() {
    let w = build_realm_world(0);
    assert_eq!(home::houses_in(0), 2);
    assert_eq!(w.home.rooms, vec![HomeRoom::default(); 2], "same empty starter rooms");
    assert_eq!(w.home.origin, vec![(20, 114), (80, 114)], "rooms where 3.32 put them");
    let doors: Vec<(f32, f32)> = [DecorKind::HouseA, DecorKind::HouseB]
        .iter()
        .map(|k| w.decor.iter().find(|d| d.kind == *k).map(|d| (d.x, d.y)).unwrap())
        .collect();
    assert_eq!(w.home.doors, doors, "your house is House A, the cottage House B");
    assert_eq!((home::save_key(0, 0), home::save_key(0, 1)), ("homea".to_string(), "homeb".to_string()));
    assert_eq!((home::house_name(0, 0), home::house_name(0, 1)), ("YOUR HOUSE", "GUEST COTTAGE"));
    let text = w.home.to_text();
    assert_eq!(text, "homea=0.0.0.0.0.0.0.0.0\nhomeb=0.0.0.0.0.0.0.0.0\nhomeown=0\n");
    assert_eq!(home::save_key(1, 0), "home2");
    assert_eq!(home::save_key(23, 0), "home24");
    assert_eq!(home::save_key(24, 1), "home25b");
    assert_eq!(home::houses_in(24), 1, "a future realm gets one house");
}

#[test]
fn furniture_you_own_is_shared_and_each_realm_keeps_its_own_layout() {
    // What the client keeps: every realm's lines in one text
    let all = "homea=1.0.0.0.13.0.0.1.1\nhomeb=0.0.0.0.0.0.0.0.0\nhome2=3.0.0.0.0.0.0.2.0\nhome5=4.0.0.0.0.0.0.0.1\nhomeown=128\n";
    let mut ink = build_realm_world(1);
    assert!(ink.apply_save(&format!("homeonly=1\nhomeprog=1,0,0,0\n{all}")));
    assert_eq!(ink.home.rooms[0].floor[0], 3, "R-2 reads home2");
    assert_eq!(ink.home.rooms[0].paper, 2);
    assert_eq!(ink.home.owned, 128, "furniture you own is shared");
    assert_eq!(ink.home.prog, [1, 0, 0, 0]);
    let mut clock = build_realm_world(4);
    assert!(clock.apply_save(&format!("homeonly=1\n{all}")));
    assert_eq!(clock.home.rooms[0].floor[0], 4, "R-5 reads home5");
    let mut ice = build_realm_world(6);
    assert!(ice.apply_save(&format!("homeonly=1\n{all}")));
    assert_eq!(ice.home.rooms, build_realm_world(6).home.rooms, "no line for R-7: starter look");
    assert_eq!(ice.home.owned, 128);
    // Buying in one realm: the text the client gets has that realm's line
    // and the shared ownership
    ice.home_debug(0);
    ice.home.rooms[0].floor[1] = 7;
    ice.orbs = 50;
    stand_at(&mut ice, FLOOR_I[1]);
    tap(&mut ice, UP);
    assert_ne!(ice.home.owned & (1 << 7), 0);
    let text = ice.home.to_text();
    assert!(text.starts_with("home7=0.7.0.0.0.0.0.2.3\n"), "{text}");
    assert!(text.contains(&format!("homeown={}", 128 | (1 << 7))));
    assert!(!text.contains("homea") && !text.contains("home2="), "only its own lines");
}

#[test]
fn you_go_in_only_in_your_normal_form() {
    for (lvl, set) in [
        (11usize, (|w: &mut RealmWorld| w.size_state = 1) as fn(&mut RealmWorld)),
        (12, |w: &mut RealmWorld| w.grav_inv = true),
        (17, |w: &mut RealmWorld| w.cart_on = true),
        (22, |w: &mut RealmWorld| w.ghost_timer = 100),
    ] {
        let mut w = build_realm_world(lvl);
        run(&mut w, 0, 3);
        set(&mut w);
        let mut ev = Vec::new();
        w.home_enter(&mut ev, 0);
        assert!(has_sfx(&ev, "goal_locked"), "{}: refused", w.realm.as_str());
        assert_eq!(w.home.inside, -1);
        assert!(w.home_room_at(w.pcx(), w.pcy()) < 0);
    }
}

#[test]
fn tile_encoding_roundtrips_all_u8_values() {
    let mut w = build_realm_world(35);
    for t in 0u8..=255 {
        if t == 44 {
            continue;
        }
        w.tiles[t as usize] = t;
    }
    let snap = w.to_snapshot_json();
    let v: serde_json::Value = serde_json::from_str(&snap).expect("valid snapshot JSON with high tile IDs");
    let chars: Vec<char> = v["tiles"].as_str().unwrap().chars().collect();
    for t in 0u8..=255 {
        if t == 44 {
            continue;
        }
        assert_eq!(
            chars[t as usize] as u32 - 48,
            t as u32,
            "tile ID {t} should roundtrip cleanly through UTF-8 JSON"
        );
    }
}

#[test]
fn realms_35_to_38_core_mechanics_and_saves() {
    // R-35 Honeycomb Apiary
    {
        let mut w = build_realm_world(34);
        assert_eq!(w.realm, RealmId::Apiary);
        // The bee curtain of the brood cell
        place_on(&mut w, 151.0 * TS + 16.0, 88.0 * TS);
        assert_eq!(w.tile_at(153, 86), tile::SWARM);
        w.debug_apiary(0);
        assert_eq!(w.tile_at(153, 86), tile::SWARM_CALM);
        assert!(w.apiary_puffs >= 1);
        // The wax stump
        place_on(&mut w, 98.0 * TS + 16.0, 110.0 * TS);
        w.player.facing = 1.0;
        w.debug_apiary(1);
        run(&mut w, 0, 20);
        assert!(w.apiary_shots >= 1);
        assert_eq!(w.tile_at(101, 109), tile::HONEY_WALL);
        let save = w.to_save_string();
        assert!(save.contains("colmena="));
        let mut w2 = build_realm_world(34);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.apiary_shots, w.apiary_shots);
        assert_eq!(w2.apiary_puffs, w.apiary_puffs);
    }
    // R-36 Coral Caldera
    {
        let mut w = build_realm_world(35);
        assert_eq!(w.realm, RealmId::Caldera);
        assert!(!w.pressure);
        // The village geyser
        assert_eq!(w.tile_at(36, 39), tile::AIR);
        w.debug_caldera(1);
        assert!(w.pressure);
        assert_eq!(w.tile_at(36, 39), tile::GEYSER_PLUME);
        let save = w.to_save_string();
        assert!(save.contains("caldera="));
        let mut w2 = build_realm_world(35);
        assert!(w2.apply_save(&save));
        assert!(w2.pressure);
        assert_eq!(w2.tile_at(36, 39), tile::GEYSER_PLUME);
    }
    // R-37 Prism Citadel
    {
        let mut w = build_realm_world(36);
        assert_eq!(w.realm, RealmId::Citadel);
        assert_eq!(w.lens, 1);
        assert_eq!(w.tile_at(65, 71), tile::RUBY_ON);
        assert_eq!(w.tile_at(60, 68), tile::EMERALD_OFF);
        w.debug_citadel(2);
        assert_eq!(w.lens, 2);
        assert_eq!(w.tile_at(65, 71), tile::RUBY_OFF);
        assert_eq!(w.tile_at(60, 68), tile::EMERALD_ON);
        let save = w.to_save_string();
        assert!(save.contains("ciudadela="));
        let mut w2 = build_realm_world(36);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.lens, 2);
        assert_eq!(w2.tile_at(60, 68), tile::EMERALD_ON);
    }
    // R-38 Alchemist's Cellar
    {
        let mut w = build_realm_world(37);
        assert_eq!(w.realm, RealmId::Alchemy);
        assert_eq!(w.tile_at(104, 32), tile::ACID_POOL);
        place_on(&mut w, 99.0 * TS + 16.0, 32.0 * TS);
        w.player.facing = 1.0;
        w.debug_alchemy(0);
        run(&mut w, 0, 55);
        assert_eq!(w.tile_at(104, 32), tile::SALT_CRUST);
        assert!(w.acid_cured >= 1);
        w.debug_alchemy(1);
        assert!(w.fizz_used);
        let save = w.to_save_string();
        assert!(save.contains("alquimia="));
        let mut w2 = build_realm_world(37);
        assert!(w2.apply_save(&save));
        assert_eq!(w2.acid_cured, w.acid_cured);
        assert_eq!(w2.tile_at(104, 32), tile::SALT_CRUST);
    }
}


// ----------------------------------------------------------------------------
// 3.50: the first five realms
// ----------------------------------------------------------------------------

/// Puts the player on the first moving platform that `ok` accepts
fn ride(w: &mut RealmWorld, ok: impl Fn(&Ferry) -> bool) -> usize {
    let i = w.ferries.iter().position(ok).expect("the realm has that platform");
    for e in &mut w.enemies {
        e.alive = false;
        e.respawn_timer = 1_000_000;
    }
    let f = w.ferries[i];
    place_on(w, f.x + f.w * 0.5, f.y);
    run(w, 0, 3);
    assert_eq!(w.riding_ferry, Some(i), "standing on it");
    i
}

#[test]
fn every_early_realm_has_moving_platforms_and_they_carry_you() {
    for level in 0..5 {
        let mut w = build_realm_world(level);
        assert!(!w.ferries.is_empty(), "R-{}", level + 1);
        if level == 2 {
            continue; // they wait for your pole: see the next test
        }
        let i = ride(&mut w, |f| matches!(f.path, FerryPath::Line { .. }));
        let (x0, y0) = (w.player.x, w.player.y);
        run(&mut w, 0, 120);
        assert_eq!(w.riding_ferry, Some(i), "R-{}: still on it after two seconds", level + 1);
        assert!((w.player.x - x0).hypot(w.player.y - y0) > 24.0, "R-{}: it carries you", level + 1);
    }
    assert!((5..REALM_COUNT).all(|l| build_realm_world(l).ferries.is_empty()), "only the first five have them");
}

#[test]
fn pole_trolleys_answer_to_your_pole() {
    let mut w = build_realm_world(2);
    w.player.polarity = -1;
    run(&mut w, 0, 600);
    assert!(w.ferries.iter().all(|f| f.t == 0.0), "blue: all of them at their blue end");
    let i = ride(&mut w, |f| matches!(f.path, FerryPath::Pole { .. }));
    let y0 = w.player.y;
    run(&mut w, Y, 1);
    assert_eq!(w.player.polarity, 1);
    run(&mut w, 0, 400);
    assert_eq!(w.ferries[i].t, 1.0, "red: at the red end");
    assert_eq!(w.riding_ferry, Some(i));
    assert!(w.player.y < y0 - 10.0 * TS, "and it took you up with it");
}

#[test]
fn clock_hands_stop_with_time() {
    let mut w = build_realm_world(4);
    let i = ride(&mut w, |f| matches!(f.path, FerryPath::Dial { .. }));
    run(&mut w, X, 1);
    assert!(w.time_freeze > 0);
    run(&mut w, 0, 2);
    let (t, x) = (w.ferries[i].t, w.player.x);
    run(&mut w, 0, 60);
    assert_eq!(w.ferries[i].t, t, "frozen");
    assert_eq!(w.player.x, x);
    run(&mut w, 0, 300);
    assert_ne!(w.ferries[i].t, t, "and it goes on afterwards");
}

/// Wakes the guardian up, takes the player out of its way and waits until it
/// gets to `state` on its own
fn wait_for_state(level: usize, state: u8) -> RealmWorld {
    let mut w = build_realm_world(level);
    run(&mut w, 0, 5);
    for e in &mut w.enemies {
        e.alive = false;
        e.respawn_timer = 1_000_000;
    }
    let g = w.guardian.as_mut().unwrap();
    g.active = true;
    let (x, y) = (g.home_x + 150.0, g.home_y + g.h);
    place_on(&mut w, x, y);
    for _ in 0..3000 {
        w.player.invuln = 60;
        w.player.hp = w.player.max_hp;
        run(&mut w, 0, 1);
        if w.guardian.as_ref().unwrap().state == state {
            return w;
        }
    }
    panic!("R-{}: it never gets to state {state}", level + 1);
}

#[test]
fn the_first_guardians_open_up_after_their_big_attack() {
    use crate::sim::elders::*;
    for (level, state) in [(0, MOLE_STUCK), (1, KRAKEN_TIRED), (2, LEV_DAZED)] {
        let mut w = wait_for_state(level, state);
        let pole = w.guardian.as_ref().unwrap().polarity;
        w.player.polarity = -pole;
        let g = w.guardian.as_ref().unwrap();
        assert!(g.stun >= 100, "R-{}: time enough to get there", level + 1);
        let (hp, gx, gy) = (g.hp, g.x + g.w * 0.5, g.y);
        // Touching it now doesn't hurt
        w.player.invuln = 0;
        w.player.x = gx - 10.0;
        w.player.y = gy - w.player.h - 4.0;
        w.player.vx = 0.0;
        w.player.vy = 6.0;
        let life = w.player.hp;
        run(&mut w, 0, 2);
        let g = w.guardian.as_ref().unwrap();
        assert!(g.hp <= hp - 3, "R-{}: a stomp counts ({} -> {})", level + 1, hp, g.hp);
        assert_ne!(g.state, state, "R-{}: one hit per opening", level + 1);
        assert_eq!(w.player.hp, life, "R-{}: and it doesn't hurt you", level + 1);
    }
}

#[test]
fn the_buried_mole_cannot_be_touched() {
    use crate::sim::elders::*;
    let mut w = wait_for_state(0, MOLE_UNDER);
    let g = w.guardian.as_ref().unwrap();
    let (hp, x, y) = (g.hp, g.x + 10.0, g.home_y);
    w.player.invuln = 0;
    w.player.x = x;
    w.player.y = y;
    let life = w.player.hp;
    run(&mut w, 0, 2);
    assert_eq!(w.player.hp, life);
    assert_eq!(w.guardian.as_ref().unwrap().hp, hp);
}

/// Saves keep the pickups by index: what 3.50 added has to come after
/// everything there was, in the same order
#[test]
fn new_orbs_of_the_first_realms_come_after_the_old_pickups() {
    for (level, before) in [198usize, 207, 203, 141, 164].into_iter().enumerate() {
        let w = build_realm_world(level);
        assert!(w.pickups.len() > before + 30, "R-{}: there is more to find", level + 1);
        assert_eq!(w.pickups[before - 1].kind, PickupKind::UpTurboDrill, "R-{}: the old list ended with it", level + 1);
        assert!(
            w.pickups[before..].iter().all(|p| matches!(p.kind, PickupKind::Orb | PickupKind::BigOrb)),
            "R-{}: only orbs after it",
            level + 1
        );
    }
}

// ----------------------------------------------------------------------------
// 3.51: the Block Magnet of R-1
// ----------------------------------------------------------------------------

const SMASH: u32 = 1024;
const REBUILD: u32 = 2048;

fn tap_smash(w: &mut RealmWorld) {
    run(w, SMASH, 3);
    run(w, 0, 1);
}

fn breakable_left(w: &RealmWorld) -> usize {
    (0..w.home.base_rows * w.cols).filter(|&i| tile_hardness(w.tiles[i], true) != i32::MAX).count()
}

#[test]
fn the_block_magnet_smashes_the_realm_on_its_own_and_can_rebuild_it() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 30);
    let before = breakable_left(&w);
    let hp = w.player.hp;
    tap_smash(&mut w);
    assert!(w.smash.on);
    run(&mut w, 0, 600);
    assert!(w.smash.count > 400, "ten seconds without touching anything: {}", w.smash.count);
    let mut frames = 600;
    while w.smash.on && frames < 40_000 {
        run(&mut w, 0, 1);
        frames += 1;
    }
    println!("{} blocks in {} s, {} stay", w.smash.count, frames / 60, breakable_left(&w));
    assert!(!w.smash.on, "it stops when there is nothing left");
    for i in 0..w.home.base_rows * w.cols {
        if tile_hardness(w.tiles[i], true) != i32::MAX {
            assert!(w.smash.keep[i], "cell {} {} could be broken", i % w.cols, i / w.cols);
        }
    }
    assert!(before > 20_000 && breakable_left(&w) < 200 && w.player.hp >= hp);

    // Everything needed to finish the realm still has its ground
    let ground = |w: &RealmWorld, x: f32, y: f32| w.solid_at((x / TS).floor() as i32, (y / TS).round() as i32);
    assert!(w.shrines.iter().all(|s| ground(&w, s.x, s.y)), "shrines");
    assert!(w.npcs.iter().all(|s| ground(&w, s.x, s.y)), "villagers");
    assert!(w.chests.iter().all(|s| ground(&w, s.x, s.y)), "chests");
    assert!(w.home.doors.iter().all(|&(x, y)| ground(&w, x, y)), "doors");
    assert!(ground(&w, w.portal_x, w.portal_y) && ground(&w, w.gong_x, w.gong_y));

    // The save stays small and loads the same holes
    let save = w.to_save_string();
    assert!(save.len() < 60_000, "{} bytes", save.len());
    let mut back = build_realm_world(0);
    assert!(back.apply_save(&save));
    assert_eq!(back.tiles, w.tiles);

    // The button of the pause menu puts everything back
    run(&mut w, REBUILD, 1);
    run(&mut w, 0, 60);
    assert!(!w.smash.on);
    for i in 0..w.tiles.len() {
        if tile_hardness(w.pristine_tiles[i], true) != i32::MAX {
            assert_eq!(w.tiles[i], w.pristine_tiles[i], "cell {} {}", i % w.cols, i / w.cols);
        }
    }
    let (c, r) = ((w.player.x / TS) as i32, (w.player.y / TS) as i32);
    assert!(!w.solid_at(c, r) && w.player.on_ground, "the player stands on the shrine");
}

#[test]
fn the_block_magnet_stops_with_a_tap_or_with_a_and_leaves_you_free() {
    for button in [SMASH, A] {
        for wait in [40, 333, 1200, 2500] {
            let mut w = build_realm_world(0);
            tap_smash(&mut w);
            run(&mut w, 0, wait);
            run(&mut w, button, 2);
            run(&mut w, 0, 2);
            assert!(!w.smash.on, "off as soon as you let go");
            run(&mut w, 0, 60);
            assert!(!w.smash.on, "and it stays off");
            let p = &w.player;
            for (x, y) in [(p.x, p.y), (p.x + p.w - 1.0, p.y), (p.x, p.y + p.h - 1.0), (p.x + p.w - 1.0, p.y + p.h - 1.0)] {
                assert!(!w.solid_at((x / TS) as i32, (y / TS) as i32), "not inside a block after {wait}");
            }
        }
    }
}

#[test]
fn the_arrows_steer_the_block_magnet_and_hard_blocks_pull_more() {
    for (bits, sign) in [(L, -1.0), (R, 1.0)] {
        let mut w = build_realm_world(0);
        place_on(&mut w, 200.0 * TS, 30.0 * TS);
        tap_smash(&mut w);
        let x = w.player.x;
        run(&mut w, bits, 240);
        assert!((w.player.x - x) * sign > 20.0 * TS, "{} tiles", (w.player.x - x) / TS);
    }
    let mut w = build_realm_world(0);
    for i in 0..w.tiles.len() {
        w.tiles[i] = tile::AIR;
    }
    place_on(&mut w, 100.0 * TS, 50.0 * TS);
    w.set_tile(97, 49, tile::DIRT);
    w.set_tile(105, 49, tile::CRYSTAL);
    tap_smash(&mut w);
    run(&mut w, 0, 1);
    assert!(w.tile_at(105, 49) == tile::AIR || w.smash.target == Some((105, 49)), "the crystal first");
}

#[test]
fn the_block_magnet_is_only_for_the_first_realm() {
    for level in 1..REALM_COUNT {
        let mut w = build_realm_world(level);
        tap_smash(&mut w);
        assert!(!w.smash.on, "R-{}", level + 1);
        run(&mut w, SMASH, 90);
        assert!(!w.smash.on);
        run(&mut w, REBUILD, 1);
        assert_eq!(w.smash.rebuild, -1);
    }
}

/// 3.52: held, it smashes while you hold it and every block shakes the phone
#[test]
fn holding_the_block_magnet_smashes_and_shakes_until_you_let_go() {
    let buzzes = |w: &mut RealmWorld, bits: u32, frames: usize| {
        let mut v = Vec::new();
        for _ in 0..frames {
            v.extend(w.step(RealmInput::from_bits(bits), 640.0, 360.0).into_iter().filter_map(|e| match e {
                RealmEvent::Haptic(k) => Some(k),
                _ => None,
            }));
        }
        v
    };
    let mut w = build_realm_world(0);
    run(&mut w, 0, 30);
    let held = buzzes(&mut w, SMASH, 600);
    assert!(w.smash.on && w.smash.held && w.smash.count > 400, "{} blocks", w.smash.count);
    assert!(held.len() > 60, "{} vibrations in 10 s", held.len());
    for kind in ["medium", "rigid", "heavy"] {
        assert!(held.contains(&kind), "dirt, stone and gems feel different: no {kind}");
    }
    run(&mut w, 0, 1);
    assert!(!w.smash.on, "letting go stops it");

    // Pressed again right away, the streak (and the size of the hole) goes on
    let streak = w.smash.count;
    run(&mut w, 0, 60);
    run(&mut w, SMASH, 30);
    assert!(w.smash.count >= streak);
    run(&mut w, 0, 400);
    run(&mut w, SMASH, 1);
    assert!(w.smash.count < 100, "much later it starts over");
    run(&mut w, 0, 600);
    assert!(w.smash.on && !w.smash.held, "a tap goes on by itself");

    // On by itself: hold the button to feel it, let go and it stops
    run(&mut w, SMASH, 60);
    assert!(w.smash.on && w.smash.held);
    run(&mut w, 0, 1);
    assert!(!w.smash.on);

    // A stops it even with the button down, until it is pressed again
    run(&mut w, SMASH, 40);
    run(&mut w, SMASH | A, 2);
    run(&mut w, SMASH, 60);
    assert!(!w.smash.on);
    run(&mut w, 0, 5);
    assert!(!w.smash.on);
}

/// 3.52: a phone can't keep up with a sound and a burst of sparks per block
#[test]
fn a_long_streak_doesnt_flood_the_phone() {
    let mut w = build_realm_world(0);
    run(&mut w, 0, 30);
    tap_smash(&mut w);
    let (mut songs, mut song) = (0, w.music);
    for second in 0..120 {
        let (mut sounds, mut sparks) = (0, 0);
        for _ in 0..60 {
            let ev = w.step(RealmInput::default(), 640.0, 360.0);
            sounds += ev.iter().filter(|e| matches!(e, RealmEvent::Sfx("gem" | "break_block"))).count();
            // One by one: the trails of the Prism Star and the wonders, not the magnet
            sparks += w.fx.iter().filter(|f| (f.kind == fxk::DEBRIS || f.kind == fxk::SPARKLE) && f.n > 1).map(|f| f.n as usize).sum::<usize>();
            w.fx.clear();
            w.texts.clear();
            songs += (w.music != song) as usize;
            song = w.music;
        }
        assert!(sounds <= 7, "{sounds} sounds in second {second}");
        assert!(sparks < 300, "{sparks} sparks in second {second}");
    }
    assert!(songs <= 6, "the song changed {songs} times in two minutes");
}

/// 3.52: the save of R-1 skips the clean-up of the tiles of other realms
#[test]
fn the_first_realm_has_no_tiles_that_need_cleaning_in_its_save() {
    use tile::*;
    let w = build_realm_world(0);
    let cleaned = [
        FOSSIL, DREAM_SOLID, WAKE_FAINT, FUSE_LIT, EMBER, LAID_RAIL, SWITCH_UP, SWITCH, SWARM_CALM, GEYSER_PLUME, BRITTLE_CORAL,
        RUBY_ON, RUBY_OFF, EMERALD_ON, EMERALD_OFF, SAPPHIRE_ON, SAPPHIRE_OFF,
    ];
    assert!(w.pristine_tiles.iter().all(|t| !cleaned.contains(t) && !crate::sim::fair::is_inflatable(*t)));
}

// ----------------------------------------------------------------------------
// 3.53: BEYOND THE MAP (R-39 to R-41)
// ----------------------------------------------------------------------------

/// The realm without its critters
fn quiet(level: usize) -> RealmWorld {
    let mut w = build_realm_world(level);
    for e in &mut w.enemies {
        e.alive = false;
        e.respawn_timer = 1_000_000;
    }
    w.projectiles.clear();
    w
}

fn face(w: &mut RealmWorld, dir: f32) {
    w.player.facing = dir;
}

#[test]
fn yarn_bridges_scarves_and_threads() {
    let mut w = quiet(38);
    assert_eq!(w.realm, RealmId::Yarn);
    // Five stitches over the dye, and what was under them comes back
    place_on(&mut w, 82.0 * TS + 16.0, 50.0 * TS);
    run(&mut w, 0, 3);
    face(&mut w, 1.0);
    run(&mut w, X, 1);
    run(&mut w, 0, 14);
    assert_eq!((84..=88).filter(|&c| w.tile_at(c, 50) == tile::KNIT).count(), 5);
    assert_eq!(w.tile_at(89, 50), tile::REALM_SEA);
    // Not saved: the save has the dye there
    let mut w2 = build_realm_world(38);
    assert!(w2.apply_save(&w.to_save_string()));
    assert_eq!(w2.tile_at(86, 50), tile::REALM_SEA);
    assert_eq!(w2.stitches, 5);
    // No knitting from a bridge
    place_on(&mut w, 87.0 * TS + 16.0, 50.0 * TS);
    run(&mut w, 0, 3);
    face(&mut w, 1.0);
    run(&mut w, X, 1);
    run(&mut w, 0, 14);
    assert_eq!(w.tile_at(89, 50), tile::REALM_SEA);
    assert!(w.player.on_ground, "it holds you");
    // Only fifteen stitches at once
    for (c, r) in [(98, 50), (133, 50)] {
        place_on(&mut w, c as f32 * TS - 40.0, r as f32 * TS);
        run(&mut w, 0, 3);
        for _ in 0..2 {
            face(&mut w, if c == 98 { -1.0 } else { 1.0 });
            run(&mut w, X, 1);
            run(&mut w, 0, 14);
        }
    }
    assert!(w.knit.len() <= crate::sim::yarn::KNIT_MAX);
    // The scarf: up to the peg of the village
    place_on(&mut w, 75.0 * TS + 16.0, 50.0 * TS);
    run(&mut w, UP | X, 1);
    assert_eq!(w.tile_at(75, 45), tile::SCARF);
    run(&mut w, UP, 60);
    assert!(w.player.climbing && w.player.y < 46.0 * TS);
    // Loose knit comes apart for good
    place_on(&mut w, 111.0 * TS, 41.0 * TS);
    face(&mut w, 1.0);
    assert_eq!(w.tile_at(113, 38), tile::LOOSE);
    run(&mut w, Y, 1);
    assert!((37..41).all(|r| w.tile_at(113, r) == tile::AIR && w.tile_at(114, r) == tile::AIR));
    // The knob of the tower
    place_on(&mut w, 145.0 * TS + 16.0, 50.0 * TS);
    run(&mut w, 0, 14);
    run(&mut w, UP | Y, 1);
    assert_eq!(w.tile_at(145, 45), tile::LOCK_LIT);
    assert_eq!(w.tile_at(147, 48), tile::AIR);
    let mut w2 = build_realm_world(38);
    assert!(w2.apply_save(&w.to_save_string()));
    assert_eq!(w2.tile_at(147, 48), tile::AIR);
    assert_eq!(w2.tile_at(113, 38), tile::AIR);
    assert_eq!(w2.tile_at(75, 45), tile::AIR, "scarves aren't saved");
    assert_eq!((w2.unravels, w2.knobs_pulled, w2.scarves), (1, 1, 1));
}

#[test]
fn stamps_swaps_and_scales() {
    let mut w = quiet(39);
    assert_eq!(w.realm, RealmId::Post);
    // Across the glue, and back
    place_on(&mut w, 90.0 * TS + 16.0, 84.0 * TS);
    w.parcels[0].x = 86.0 * TS; // (out of the way: this is the one on this side)
    face(&mut w, 1.0);
    run(&mut w, X, 1);
    run(&mut w, 0, 56);
    assert_eq!(w.stamped, Stamped::Parcel(1));
    run(&mut w, Y, 1);
    run(&mut w, 0, 30);
    assert!(w.pcx() > 104.0 * TS && w.player.on_ground, "across");
    assert!(w.parcels[1].x < 92.0 * TS, "the parcel is where you were");
    run(&mut w, Y, 1);
    run(&mut w, 0, 5);
    assert!(w.pcx() < 92.0 * TS, "and back");
    // You can stand on a parcel
    let b = w.parcels[1];
    place_on(&mut w, b.x, b.y - 80.0);
    run(&mut w, 0, 40);
    assert_eq!(w.riding_parcel, Some(1));
    // A scale only opens with a parcel on it
    place_on(&mut w, 141.0 * TS + 16.0, 84.0 * TS);
    run(&mut w, 0, 20);
    assert_eq!(w.tile_at(132, 81), tile::LOCK_GATE);
    face(&mut w, -1.0);
    run(&mut w, X, 1);
    run(&mut w, 0, 40);
    assert!(matches!(w.stamped, Stamped::Parcel(_)));
    run(&mut w, Y, 1);
    run(&mut w, 0, 20);
    assert_eq!(w.tile_at(132, 81), tile::AIR);
    assert_eq!(w.scales_tipped, 1);
    let mut w2 = build_realm_world(39);
    assert!(w2.apply_save(&w.to_save_string()));
    assert_eq!(w2.tile_at(132, 81), tile::AIR);
    assert_eq!((w2.swaps, w2.scales_tipped), (w.swaps, 1));
    // Parcels far away come back on their own
    run(&mut w, 0, crate::sim::post::PARCEL_AWAY as usize + 60);
    assert!(w.parcels.iter().all(|p| (p.x - p.home_x).abs() < 1.0 && (p.y - p.home_y).abs() < 1.0));
}

#[test]
fn you_trade_places_with_a_critter_and_it_never_leaves_you_in_a_wall() {
    let mut w = build_realm_world(39);
    let k = w.enemies.iter().position(|e| e.kind == EnemyKind::StampRoller).unwrap();
    for (i, e) in w.enemies.iter_mut().enumerate() {
        e.alive = i == k;
    }
    let (ex, ey) = (w.enemies[k].x, w.enemies[k].y + w.enemies[k].h);
    place_on(&mut w, ex - 100.0, ey);
    face(&mut w, 1.0);
    let x0 = w.player.x;
    run(&mut w, X, 1);
    run(&mut w, 0, 12);
    assert_eq!(w.stamped, Stamped::Critter(k));
    run(&mut w, Y, 1);
    assert!(w.player.x > x0 + 60.0);
    assert!((w.enemies[k].x - x0).abs() < 20.0);
    assert!(w.box_free(w.player.x, w.player.y, w.player.w, w.player.h - 1.0));
}

#[test]
fn nub_carries_you_through_tar_and_boulders_and_takes_a_blow() {
    let mut w = quiet(40);
    assert_eq!(w.realm, RealmId::Fossil);
    place_on(&mut w, 80.0 * TS, 40.0 * TS);
    run(&mut w, 0, 5);
    run(&mut w, Y, 1);
    assert!(w.nub_on);
    let hp = w.player.hp;
    run(&mut w, R, 220);
    run(&mut w, R | A, 40);
    assert!(w.pcx() > 98.0 * TS && w.player.hp == hp, "through the tar: {}", w.pcx() / TS);
    // Through the mound
    place_on(&mut w, 111.0 * TS, 40.0 * TS);
    face(&mut w, 1.0);
    run(&mut w, X, 1);
    run(&mut w, 0, 30);
    assert_eq!(w.tile_at(114, 38), tile::AIR);
    assert_eq!(w.boulders_smashed, 1);
    // A blow only scares Nub
    let mut ev = Vec::new();
    w.player.invuln = 0;
    w.hurt_player(&mut ev, w.pcx() + 10.0);
    assert!(!w.nub_on && w.player.hp == hp && w.player.h == 28.0);
    assert!(w.nub_cool > 100);
    // On foot the tar burns
    let mut w = quiet(40);
    place_on(&mut w, 81.0 * TS, 40.0 * TS);
    let hp = w.player.hp;
    run(&mut w, R, 80);
    assert!(w.player.hp < hp);
    // A pebble rings the chime over your head
    let mut w = quiet(40);
    place_on(&mut w, 146.0 * TS + 16.0, 40.0 * TS);
    run(&mut w, 0, 4);
    run(&mut w, UP | X, 1);
    run(&mut w, 0, 60);
    assert_eq!(w.tile_at(146, 33), tile::LOCK_LIT);
    assert_eq!(w.tile_at(150, 35), tile::AIR);
    // You load on foot
    run(&mut w, Y, 1);
    assert!(w.nub_on);
    let mut w2 = build_realm_world(40);
    assert!(w2.apply_save(&w.to_save_string()));
    assert!(!w2.nub_on && w2.player.h == 28.0);
    assert_eq!((w2.chimes_rung, w2.nub_rides), (1, 1));
}

/// Plays a whole fight with buttons only and the reflexes of a person (it
/// sees everything twelve frames late). Returns seconds, blows and moments
fn duel(level: usize, fury: bool, brain: impl Fn(&RealmWorld, &Guardian, bool, usize) -> u32) -> (f32, usize, Vec<(u8, u8)>) {
    let mut w = quiet(level);
    let g = w.guardian.as_ref().unwrap();
    let (gx, floor) = (g.x + g.w * 0.5, match level {
        38 => 53.0,
        39 => 20.0,
        _ => 43.0,
    });
    place_on(&mut w, gx - 9.0 * TS, floor * TS);
    w.fury = fury;
    {
        let g = w.guardian.as_mut().unwrap();
        g.active = true;
        if fury {
            g.phase = 2;
        }
    }
    let mut seen: VecDeque<(Guardian, bool)> = VecDeque::new();
    let (mut hits, mut hp) = (0, w.player.hp);
    let mut moments: Vec<(u8, u8)> = Vec::new();
    let mut jump = 0;
    let mut was_nub = false;
    for f in 0..60 * 150 {
        let g = w.guardian.clone().unwrap();
        if g.defeated {
            return (f as f32 / 60.0, hits, moments);
        }
        if !moments.contains(&(g.phase, g.state)) {
            moments.push((g.phase, g.state));
        }
        let (px, py) = (w.pcx(), w.player.y + w.player.h);
        let danger = w.projectiles.iter().any(|p| {
            // About a third of a second before it gets here
            let closing = (p.vx - w.player.vx).hypot(p.vy);
            !p.player_owned && (p.x - px).hypot(p.y - py) < 36.0 + closing * 18.0 && p.vx * (px - p.x) + p.vy * (py - p.y) > 0.0
        });
        seen.push_back((g, danger));
        if seen.len() > 12 {
            seen.pop_front();
        }
        let (g, danger) = seen[0].clone();
        let mut b = brain(&w, &g, danger, f);
        // A jump is held for a while, and let go in between
        if b & A != 0 && w.player.on_ground && jump == 0 {
            jump = 18;
        }
        b = if jump > 1 { b | A } else { b & !A };
        jump = (jump - 1).max(0);
        w.step(RealmInput::from_bits(b), 640.0, 360.0);
        let blow = w.player.hp < hp || (was_nub && !w.nub_on && w.nub_cool > 60);
        if blow && std::env::var("DUEL").is_ok() {
            let g = w.guardian.as_ref().unwrap();
            println!("  {f}: blow in {}:{} at {:.0} ({:.0} over), shots {}", g.phase, g.state, g.x + g.w * 0.5 - w.pcx(), g.y - w.player.y - w.player.h, w.projectiles.len());
        }
        hits += blow as usize;
        was_nub = w.nub_on;
        hp = w.player.hp;
        assert!(w.player.death_timer == 0 && w.player.hp > 0, "R-{}: beaten after {} s", level + 1, f / 60);
    }
    let g = w.guardian.as_ref().unwrap();
    panic!("R-{}: still fighting: phase {} hp {} state {} at {}, you at {}", level + 1, g.phase, g.hp, g.state, g.x / TS, w.pcx() / TS);
}

fn go(dx: f32) -> u32 {
    if dx > 6.0 {
        R
    } else if dx < -6.0 {
        L
    } else {
        0
    }
}

fn check_duel(name: &str, (s, hits, moments): (f32, usize, Vec<(u8, u8)>), must: &[(u8, u8)]) {
    println!("{name}: {s:.1} s, {hits} blows, {moments:?}");
    assert!((20.0..120.0).contains(&s), "{name}: {s} s");
    assert!(must.iter().all(|m| moments.contains(m)), "{name}: {moments:?}");
}

#[test]
fn king_tangle_falls_to_real_buttons() {
    for fury in [false, true] {
        let r = duel(38, fury, |w, g, danger, f| {
            let dx = g.x + g.w * 0.5 - w.pcx();
            let near = dx.abs() < 120.0;
            match g.state {
                3 => go(dx) | if dx.abs() < 90.0 { A } else { 0 },
                1 if dx.abs() > 165.0 && !danger => go(dx),
                1 if danger => A,
                1 if dx.abs() < 60.0 => go(-dx),
                1 if (dx > 0.0) != (w.player.facing > 0.0) => go(dx),
                1 => if f % 2 == 0 { Y } else { 0 },
                // Over it when it comes: towards it, at the last moment
                6 if dx.abs() < if g.phase == 2 { 190.0 } else { 175.0 } && w.tangle_dir * dx < 0.0 => go(dx) | A,
                6 => 0,
                2 | 4 | 5 => if danger { A } else if dx.abs() < 170.0 { go(-dx) } else { 0 },
                _ if danger => A,
                _ => if near { go(-dx) } else { 0 },
            }
        });
        check_duel("King Tangle", r, &[(2, 0), (2, 1), (2, 2), (2, 3), (2, 4), (2, 5), (2, 6)]);
    }
}

#[test]
fn the_grand_franker_falls_to_real_buttons() {
    for fury in [false, true] {
        let r = duel(39, fury, |w, g, danger, f| {
            let dx = g.x + g.w * 0.5 - w.pcx();
            let hop = if danger { A } else { 0 };
            if g.state == 3 {
                return go(dx) | if dx.abs() < 90.0 { A } else { 0 };
            }
            let Stamped::Parcel(k) = w.stamped else {
                // Stamp the nearest one that is home
                let Some(b) = w
                    .parcels
                    .iter()
                    .filter(|p| p.lost == 0 && p.y < 21.0 * TS && p.x > 128.0 * TS)
                    .min_by(|a, b| (a.x - w.pcx()).abs().total_cmp(&(b.x - w.pcx()).abs()))
                else {
                    return go(-dx) | hop;
                };
                let d = b.x - w.pcx();
                if d.abs() < 40.0 {
                    return go(-d) | hop;
                }
                return if (d > 0.0) != (w.player.facing > 0.0) || d.abs() > 400.0 { go(d) } else if f % 3 == 0 { X } else { 0 } | hop;
            };
            let far = (w.parcels[k].x - w.pcx()).abs();
            match g.state {
                // It comes down where you are: trade places
                2 if dx.abs() < 60.0 && far > 90.0 => (if f % 2 == 0 { Y } else { 0 }) | hop,
                2 | 1 if far <= 90.0 => go(-dx),
                0 | 4 | 5 if far < 130.0 => go(w.pcx() - w.parcels[k].x) | hop,
                _ => hop,
            }
        });
        check_duel("Grand Franker", r, &[(2, 0), (2, 1), (2, 2), (2, 3), (2, 4), (2, 5)]);
    }
}

#[test]
fn old_bonehorn_falls_to_real_buttons() {
    for fury in [false, true] {
        let r = duel(40, fury, |w, g, danger, f| {
            let dx = g.x + g.w * 0.5 - w.pcx();
            let hop = if danger { A } else { 0 };
            if g.state == 3 {
                return go(dx) | if dx.abs() < 110.0 { A } else { 0 };
            }
            if !w.nub_on && w.nub_cool == 0 && g.state != 2 {
                return if f % 2 == 0 { Y } else { 0 };
            }
            // Out from under the rocks
            if let Some(q) = w.projectiles.iter().find(|q| q.y > 35.0 * TS && (q.x - w.pcx()).abs() < 44.0) {
                return if q.x > w.pcx() { L } else { R };
            }
            match g.state {
                5 if !w.nub_on => 0,
                5 if dx.abs() > 200.0 => go(dx),
                5 if (dx > 0.0) != (w.player.facing > 0.0) => go(dx),
                5 => if f % 2 == 0 { X } else { 0 },
                // Over it, off Nub's back if it takes one more leap
                2 if dx.abs() < 170.0 => go(dx) | A | if w.nub_on && !w.player.on_ground && w.player.vy > -4.0 { Y } else { 0 },
                2 => 0,
                _ => (if dx.abs() < 220.0 { go(-dx) } else { 0 }) | hop,
            }
        });
        check_duel("Old Bonehorn", r, &[(2, 0), (2, 1), (2, 2), (2, 3), (2, 4), (2, 5)]);
    }
}
