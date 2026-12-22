// ============================================================================
// The first five guardians (3.50): Drill King Mole (R-1), Chromatic Kraken
// (R-2), Leviathan Core (R-3), Thunder Titan (R-4) and Grand Clockmaker (R-5).
//
// They all follow the same three rules, so each fight teaches one thing:
//  1. every attack is announced: the guardian stops and winds up first;
//  2. there is a clear moment to hit it, and one stomp per moment;
//  3. in phase 2 it does something new, not just the same thing faster.
//
// Everything here only moves the guardian and writes down what it does in
// `Acts`; `step_guardian` (actors.rs) turns that into shots, quakes and bolts.
// ============================================================================

use crate::types::*;

/// What a guardian did in this frame
#[derive(Default)]
pub(super) struct Acts {
    pub shots: Vec<(ProjectileKind, f32, f32, f32, f32, u8)>,
    pub bolts: Vec<(f32, f32)>,
    /// It landed hard: how far the quake reaches (0 = no quake)
    pub quake: f32,
    pub sfx: Vec<&'static str>,
    /// (effect, x, y, color, amount)
    pub fx: Vec<(u8, f32, f32, u8, u8)>,
    pub hint: Option<&'static str>,
}

/// Where the player is, as the guardians see it
#[derive(Clone, Copy)]
pub(super) struct Target {
    pub x: f32,
    pub y: f32,
    pub frame: u64,
}

fn go(g: &mut Guardian, state: u8) {
    g.state = state;
    g.state_timer = 0;
}

fn toward(g: &Guardian, x: f32) -> f32 {
    if x < g.x + g.w * 0.5 {
        -1.0
    } else {
        1.0
    }
}

// ----------------------------------------------------------------------------
// R-1: the Drill King Mole
// ----------------------------------------------------------------------------
pub const MOLE_WALK: u8 = 0;
pub const MOLE_JUMP: u8 = 1;
/// Crouching before the jump (warning)
pub const MOLE_CROUCH: u8 = 2;
/// Drilling its way into the ground
pub const MOLE_DIG: u8 = 3;
/// Under the ground: only its mound can be seen, and nothing can touch it
pub const MOLE_UNDER: u8 = 4;
/// The mound stops and shakes: it comes out right there (warning)
pub const MOLE_RUMBLE: u8 = 5;
/// Shooting up out of the ground
pub const MOLE_BURST: u8 = 6;
/// Head first in the ground, legs in the air: the moment to stomp it
pub const MOLE_STUCK: u8 = 7;
/// Shaking the dirt off after a hit: harmless
pub const MOLE_SHAKE: u8 = 8;

const MOLE_STUCK_TIME: [i32; 2] = [130, 105];
const MOLE_REACH: f32 = 220.0;

/// The guardian is under the ground: it can't be touched and doesn't touch
pub(super) fn mole_hidden(g: &Guardian) -> bool {
    g.kind == GuardianKind::KingMole && matches!(g.state, MOLE_UNDER | MOLE_RUMBLE)
}

pub(super) fn step_mole(g: &mut Guardian, t: Target, a: &mut Acts) {
    let ph = usize::from(g.phase == 2);
    let gx = g.x + g.w * 0.5;
    let floor = g.home_y + g.h;
    let (lo, hi) = (g.home_x - MOLE_REACH, g.home_x + MOLE_REACH);
    match g.state {
        MOLE_WALK => {
            g.y = g.home_y;
            g.stun = 0;
            g.vx = toward(g, t.x) * [1.5, 2.1][ph];
            g.x = (g.x + g.vx).clamp(lo, hi);
            // One jump, then one dig: `polarity` remembers which one is next
            if g.state_timer >= [60, 45][ph] {
                go(g, if g.polarity > 0 { MOLE_CROUCH } else { MOLE_DIG });
                g.polarity = -g.polarity;
                g.vx = 0.0;
                a.sfx.push(if g.state == MOLE_DIG { "drill" } else { "thunder_warn" });
            }
        }
        MOLE_CROUCH => {
            if g.state_timer >= [32, 24][ph] {
                go(g, MOLE_JUMP);
                g.vy = -11.5;
                g.vx = ((t.x - gx) / 46.0).clamp(-4.5, 4.5);
                g.on_ground = false;
                if ph == 1 {
                    // Phase 2: it throws the stones it had under its feet
                    for vx in [-3.6, 0.0, 3.6] {
                        a.shots.push((ProjectileKind::Rock, gx, g.y + 8.0, vx, -7.0, paint::ORANGE));
                    }
                }
            }
        }
        MOLE_JUMP => {
            g.vy = (g.vy + 0.5).min(12.0);
            g.x = (g.x + g.vx).clamp(lo, hi);
            g.y += g.vy;
            if g.vy > 0.0 && g.y >= g.home_y {
                g.y = g.home_y;
                g.vy = 0.0;
                g.on_ground = true;
                a.quake = 170.0;
                go(g, MOLE_WALK);
            }
        }
        MOLE_DIG => {
            // It sinks little by little
            g.y = g.home_y + g.h * 1.2 * (g.state_timer as f32 / 30.0).min(1.0);
            if g.state_timer % 5 == 0 {
                a.fx.push((fxk::DEBRIS, gx, floor - 4.0, fxc::BROWN, 4));
            }
            if g.state_timer >= 30 {
                // `needed_color` counts the times it still comes out before
                // it gets stuck: phase 2 comes out twice in a row
                g.needed_color = ph as u8;
                go(g, MOLE_UNDER);
            }
        }
        MOLE_UNDER => {
            g.y = g.home_y;
            let dx = t.x - gx;
            let speed = [3.0, 3.7][ph];
            g.vx = dx.clamp(-speed, speed);
            g.x = (g.x + g.vx).clamp(lo, hi);
            if g.state_timer % 6 == 0 {
                a.fx.push((fxk::DUST, gx, floor - 2.0, fxc::BROWN, 2));
            }
            let close = dx.abs() < 14.0 && g.state_timer >= 40;
            if close || g.state_timer >= 95 {
                go(g, MOLE_RUMBLE);
                a.sfx.push("thunder_warn");
            }
        }
        MOLE_RUMBLE => {
            if g.state_timer % 4 == 0 {
                a.fx.push((fxk::DEBRIS, gx, floor - 6.0, fxc::BROWN, 3));
            }
            if g.state_timer >= [42, 32][ph] {
                go(g, MOLE_BURST);
                g.vy = -12.0;
                g.vx = 0.0;
                a.fx.push((fxk::DEBRIS, gx, floor - 8.0, fxc::BROWN, 18));
                a.fx.push((fxk::RING, gx, floor - 8.0, fxc::ORANGE, 14));
                a.sfx.push("slam");
            }
        }
        MOLE_BURST => {
            g.vy = (g.vy + 0.5).min(12.0);
            g.y += g.vy;
            if g.vy > 0.0 && g.y >= g.home_y {
                g.y = g.home_y;
                g.vy = 0.0;
                if g.needed_color > 0 {
                    g.needed_color -= 1;
                    go(g, MOLE_UNDER);
                    a.sfx.push("drill");
                } else {
                    go(g, MOLE_STUCK);
                    g.stun = MOLE_STUCK_TIME[ph];
                    a.fx.push((fxk::DUST, gx, floor, fxc::BROWN, 14));
                    a.sfx.push("log_thud");
                    a.hint = Some("The Mole King is stuck! Stomp it before it gets out");
                }
            }
        }
        MOLE_STUCK => {
            g.stun -= 1;
            if g.stun <= 0 {
                g.stun = 0;
                go(g, MOLE_WALK);
            }
        }
        MOLE_SHAKE => {
            // It hops back towards the middle of the altar, harmless
            g.stun = 0;
            let away = if gx > g.home_x + g.w * 0.5 { -1.0 } else { 1.0 };
            g.x = (g.x + away * 2.2).clamp(lo, hi);
            g.y = g.home_y - (g.state_timer as f32 * 0.21).sin().abs() * 16.0;
            if g.state_timer >= 45 {
                g.y = g.home_y;
                go(g, MOLE_WALK);
            }
        }
        _ => go(g, MOLE_WALK),
    }
}

// ----------------------------------------------------------------------------
// R-2: the Chromatic Kraken
// ----------------------------------------------------------------------------
pub const KRAKEN_SWIM: u8 = 0;
/// Its aura swells before the ink shot (warning)
pub const KRAKEN_INK: u8 = 1;
/// Over your head, about to drop (warning)
pub const KRAKEN_HOVER: u8 = 2;
pub const KRAKEN_DROP: u8 = 3;
/// Flat on the island, out of breath: stomp it, whatever its color
pub const KRAKEN_TIRED: u8 = 4;
/// Back up into the air, harmless
pub const KRAKEN_RISE: u8 = 5;
/// Phase 2: drops of ink fall from the sky with one gap to stand in
pub const KRAKEN_RAIN: u8 = 6;

const KRAKEN_REACH: f32 = 190.0;

pub(super) fn step_kraken(g: &mut Guardian, t: Target, a: &mut Acts) {
    let ph = usize::from(g.phase == 2);
    let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
    let floor = g.home_y + 2.0 * TS;
    // `vx` is its swimming clock, so it doesn't jump when it goes back to swim
    match g.state {
        KRAKEN_SWIM => {
            g.stun = 0;
            g.vx += [0.026, 0.034][ph];
            let tx = g.home_x + g.vx.sin() * KRAKEN_REACH;
            let ty = g.home_y - 40.0 + (g.vx * 2.0).cos() * 34.0;
            g.x += (tx - g.x) * 0.08;
            g.y += (ty - g.y) * 0.08;
            if g.state_timer >= [70, 52][ph] {
                // Shot, shot, dive (phase 2: shot, rain, dive)
                g.polarity = (g.polarity.max(0) + 1) % 3;
                go(
                    g,
                    match g.polarity {
                        0 => KRAKEN_HOVER,
                        2 if ph == 1 => KRAKEN_RAIN,
                        _ => KRAKEN_INK,
                    },
                );
                a.sfx.push("thunder_warn");
            }
        }
        KRAKEN_INK => {
            if g.state_timer >= [34, 26][ph] {
                let d = (t.x - gx).hypot(t.y - gy).max(1.0);
                let (ux, uy) = ((t.x - gx) / d, (t.y - gy) / d);
                let fan: &[f32] = if ph == 1 { &[-0.38, 0.0, 0.38] } else { &[0.0] };
                for k in fan {
                    let (s, c) = k.sin_cos();
                    a.shots.push((
                        ProjectileKind::BossOrb,
                        gx,
                        gy,
                        (ux * c - uy * s) * 3.6,
                        (ux * s + uy * c) * 3.6,
                        g.needed_color,
                    ));
                }
                go(g, KRAKEN_SWIM);
            }
        }
        KRAKEN_RAIN => {
            // Seven columns; the gap is never under the same one twice
            if g.state_timer == 45 {
                let gap = (t.frame / 7 % 5) as i32 - 2;
                for k in -3..=3 {
                    if k != gap {
                        let x = g.home_x + g.w * 0.5 + k as f32 * 76.0;
                        a.shots.push((ProjectileKind::BossOrb, x, g.home_y - 190.0, 0.0, 3.0, g.needed_color));
                    }
                }
            }
            if g.state_timer >= 110 {
                go(g, KRAKEN_SWIM);
            }
        }
        KRAKEN_HOVER => {
            // It follows you, then stops: that's where it falls
            let up = g.home_y - 96.0;
            g.y += (up - g.y) * 0.12;
            let (follow, wait) = ([46, 34][ph], [40, 32][ph]);
            if g.state_timer < follow {
                let tx = (t.x - g.w * 0.5).clamp(g.home_x - KRAKEN_REACH, g.home_x + KRAKEN_REACH);
                g.x += (tx - g.x).clamp(-6.0, 6.0);
            }
            if g.state_timer >= follow + wait {
                go(g, KRAKEN_DROP);
                g.vy = 2.0;
            }
        }
        KRAKEN_DROP => {
            g.vy = (g.vy + 0.9).min(14.0);
            g.y += g.vy;
            if g.y >= floor {
                g.y = floor;
                g.vy = 0.0;
                a.quake = 90.0;
                go(g, KRAKEN_TIRED);
                g.stun = [130, 105][ph];
                a.hint = Some("The Kraken is out of breath! Stomp it, any color works");
            }
        }
        KRAKEN_TIRED => {
            g.stun -= 1;
            if g.stun <= 0 {
                g.stun = 0;
                go(g, KRAKEN_RISE);
            }
        }
        KRAKEN_RISE => {
            g.stun = 0;
            g.y -= 4.0;
            if g.y <= g.home_y - 40.0 || g.state_timer >= 70 {
                go(g, KRAKEN_SWIM);
            }
        }
        _ => go(g, KRAKEN_SWIM),
    }
}

// ----------------------------------------------------------------------------
// R-3: the Leviathan Core
// ----------------------------------------------------------------------------
pub const LEV_ORBIT: u8 = 0;
/// Spinning up before its ring of orbs (warning)
pub const LEV_RING: u8 = 1;
/// Lined up with the platform, about to roll (warning)
pub const LEV_AIM: u8 = 2;
pub const LEV_ROLL: u8 = 3;
/// It hit the end of the platform and its magnets went out: hit it with the
/// opposite pole
pub const LEV_DAZED: u8 = 4;
pub const LEV_RISE: u8 = 5;

const LEV_REACH: f32 = 230.0;

pub(super) fn step_leviathan(g: &mut Guardian, t: Target, a: &mut Acts) {
    let ph = usize::from(g.phase == 2);
    let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
    let floor = g.home_y + TS;
    let col = if g.polarity == 1 { paint::ORANGE } else { paint::BLUE };
    match g.state {
        LEV_ORBIT => {
            g.stun = 0;
            g.vy += [0.026, 0.036][ph];
            let tx = g.home_x + g.vy.cos() * 200.0;
            let ty = g.home_y - 120.0 + (g.vy * 1.5).sin() * 34.0;
            g.x += (tx - g.x) * 0.07;
            g.y += (ty - g.y) * 0.07;
            // Phase 2: a shot of its own on top of the rings
            if ph == 1 && g.state_timer == 40 {
                let d = (t.x - gx).hypot(t.y - gy).max(1.0);
                a.shots.push((ProjectileKind::BossOrb, gx, gy, (t.x - gx) / d * 3.6, (t.y - gy) / d * 3.6, col));
            }
            if g.state_timer >= [100, 78][ph] {
                // Ring, roll, ring, roll...
                g.needed_color = 1 - g.needed_color.min(1);
                go(g, if g.needed_color == 0 { LEV_AIM } else { LEV_RING });
                a.sfx.push("thunder_warn");
            }
        }
        LEV_RING => {
            if g.state_timer >= [44, 34][ph] {
                let n = [5, 7][ph];
                for k in 0..n {
                    let ang = (k as f32 + 0.5) * std::f32::consts::TAU / n as f32;
                    a.shots.push((ProjectileKind::BossOrb, gx, gy, ang.cos() * 2.6, ang.sin() * 2.6, col));
                }
                g.polarity = -g.polarity;
                go(g, LEV_ORBIT);
            }
        }
        LEV_AIM => {
            // To the far end of the platform, down to the ground, and wait
            let side = if g.state_timer <= 1 { -toward(g, t.x) } else { g.vx.signum() };
            g.vx = side;
            let tx = g.home_x + side * LEV_REACH;
            g.x += (tx - g.x).clamp(-9.0, 9.0);
            // (high up until it gets there, so it never comes down on you)
            if (tx - g.x).abs() < 60.0 {
                g.y += (floor - g.y).clamp(-6.0, 6.0);
            }
            if g.state_timer >= [104, 90][ph] {
                g.vx = -side * [5.2, 6.4][ph];
                go(g, LEV_ROLL);
                g.stun = 0;
                g.on_ground = false;
                a.sfx.push("rhino_charge");
            }
        }
        LEV_ROLL => {
            g.y = floor;
            g.x += g.vx;
            let end = g.home_x + g.vx.signum() * LEV_REACH;
            if (g.x - end) * g.vx.signum() >= 0.0 {
                g.x = end;
                a.sfx.push("rhino_crash");
                a.fx.push((fxk::DEBRIS, gx, gy, fxc::STONE, 12));
                if ph == 1 && !g.on_ground {
                    // Phase 2: it turns its pole over and rolls back once
                    g.on_ground = true;
                    g.polarity = -g.polarity;
                    g.vx = -g.vx;
                    a.fx.push((fxk::RING, gx, gy, fxc::WHITE, 14));
                } else {
                    go(g, LEV_DAZED);
                    g.vx = 0.0;
                    g.stun = [160, 130][ph];
                    a.hint = Some("Its magnets went out! Get the opposite pole (Y) and hit it");
                }
            }
        }
        LEV_DAZED => {
            g.stun -= 1;
            if g.stun <= 0 {
                g.stun = 0;
                go(g, LEV_RISE);
            }
        }
        LEV_RISE => {
            g.stun = 0;
            g.y -= 4.0;
            if g.y <= g.home_y - 110.0 || g.state_timer >= 60 {
                // Its orbit goes on from where it is
                g.vy = ((g.x - g.home_x) / 200.0).clamp(-1.0, 1.0).acos();
                go(g, LEV_ORBIT);
            }
        }
        _ => go(g, LEV_ORBIT),
    }
}

// ----------------------------------------------------------------------------
// R-4: the Thunder Titan
// ----------------------------------------------------------------------------
pub const TITAN_FLOAT: u8 = 0;
/// Down on the ground without its shield (struck by its own lightning)
pub const TITAN_DOWN: u8 = 1;
/// Its fists go up: the next lightning follows you (warning)
pub const TITAN_CALL: u8 = 2;
/// Phase 2: a curtain of lightning with gaps between the bolts
pub const TITAN_CURTAIN: u8 = 3;

pub(super) fn step_titan(g: &mut Guardian, t: Target, a: &mut Acts) {
    let ph = usize::from(g.phase == 2);
    if g.stun > 0 {
        let floor = g.home_y + 7.0 * TS;
        if g.state != TITAN_DOWN {
            go(g, TITAN_DOWN);
        }
        g.stun -= 1;
        g.y = (g.y + 5.0).min(floor);
        if g.stun == 0 {
            go(g, TITAN_FLOAT);
        }
        return;
    }
    // `vx` is its floating clock
    let speed = if g.state == TITAN_FLOAT { [0.02, 0.028][ph] } else { 0.0 };
    g.vx += speed;
    let tx = g.home_x + g.vx.sin() * 280.0;
    let ty = g.home_y + (g.vx * 2.3).sin() * 22.0 - if g.state == TITAN_FLOAT { 0.0 } else { 18.0 };
    g.x += (tx - g.x) * 0.08;
    g.y += (ty - g.y) * 0.07;
    let foot = g.y + g.h;
    match g.state {
        TITAN_FLOAT => {
            if g.state_timer >= [95, 70][ph] {
                g.polarity = -g.polarity;
                go(g, if ph == 1 && g.polarity > 0 { TITAN_CURTAIN } else { TITAN_CALL });
                a.sfx.push("rhino_paw");
            }
        }
        TITAN_CALL => {
            if g.state_timer == 34 {
                a.bolts.push((t.x, foot));
            }
            if g.state_timer >= 100 {
                go(g, TITAN_FLOAT);
            }
        }
        TITAN_CURTAIN => {
            // The sparks fall one after another across the arena
            if g.state_timer >= 30 && g.state_timer < 30 + 7 * 9 && (g.state_timer - 30) % 9 == 0 {
                let k = (g.state_timer - 30) / 9 - 3;
                let dir = toward(g, t.x);
                a.shots.push((
                    ProjectileKind::Bolt,
                    g.home_x + g.w * 0.5 + dir * k as f32 * 92.0,
                    g.home_y - TS,
                    0.0,
                    2.5,
                    paint::ORANGE,
                ));
            }
            if g.state_timer >= 130 {
                go(g, TITAN_FLOAT);
            }
        }
        _ => go(g, TITAN_FLOAT),
    }
}

// ----------------------------------------------------------------------------
// R-5: the Grand Clockmaker
// ----------------------------------------------------------------------------
pub const CLOCK_FLOAT: u8 = 0;
/// Frozen: it falls to the floor of its tower
pub const CLOCK_FROZEN: u8 = 1;
/// Its hands spin before the fan of gears (warning)
pub const CLOCK_WIND: u8 = 2;
/// It strikes the hour: gears fall in a row, one gap to stand in
pub const CLOCK_CHIME: u8 = 3;
/// Phase 2: it goes back in time to the other side of the tower
pub const CLOCK_SKIP: u8 = 4;

pub(super) fn step_clockmaker(g: &mut Guardian, t: Target, frozen: bool, a: &mut Acts) {
    let ph = usize::from(g.phase == 2);
    if frozen {
        let floor = g.home_y + 6.0 * TS;
        g.state = CLOCK_FROZEN;
        g.y = (g.y + 5.0).min(floor);
        return;
    }
    let (gx, gy) = (g.x + g.w * 0.5, g.y + g.h * 0.5);
    if g.state == CLOCK_FROZEN {
        go(g, CLOCK_FLOAT);
    }
    // `vx` is its floating clock
    g.vx += if g.state == CLOCK_FLOAT { [0.018, 0.026][ph] } else { 0.0 };
    let tx = g.home_x + g.vx.sin() * 250.0;
    let ty = g.home_y + (g.vx * 3.0).sin() * 18.0;
    g.x += (tx - g.x) * 0.07;
    g.y += (ty - g.y) * 0.06;
    match g.state {
        CLOCK_FLOAT => {
            if g.state_timer >= [80, 58][ph] {
                g.polarity = (g.polarity.max(0) + 1) % 3;
                go(
                    g,
                    match g.polarity {
                        0 => CLOCK_CHIME,
                        2 if ph == 1 => CLOCK_SKIP,
                        _ => CLOCK_WIND,
                    },
                );
                a.sfx.push("tick");
            }
        }
        CLOCK_WIND => {
            if g.state_timer >= [40, 32][ph] {
                let n = [3, 5][ph];
                let base = (t.y - gy).atan2(t.x - gx);
                for k in 0..n {
                    let ang = base + (k as f32 - (n - 1) as f32 * 0.5) * 0.32;
                    a.shots.push((ProjectileKind::Gear, gx, gy, ang.cos() * 3.4, ang.sin() * 3.4, paint::ORANGE));
                }
                go(g, CLOCK_FLOAT);
            }
        }
        CLOCK_CHIME => {
            if g.state_timer == 45 {
                let gap = (t.frame / 11 % 5) as i32 - 2;
                for k in -3..=3 {
                    if k != gap {
                        let x = g.home_x + g.w * 0.5 + k as f32 * 88.0;
                        a.shots.push((ProjectileKind::Gear, x, g.home_y - 1.5 * TS, 0.0, 3.0, paint::ORANGE));
                    }
                }
                a.sfx.push("time_resume");
            }
            if g.state_timer >= 100 {
                go(g, CLOCK_FLOAT);
            }
        }
        CLOCK_SKIP => {
            // It fades, and comes back on the other side
            if g.state_timer == 30 {
                a.fx.push((fxk::RING, gx, gy, fxc::PURPLE, 18));
                g.vx += std::f32::consts::PI;
                g.x = g.home_x + g.vx.sin() * 250.0;
                a.fx.push((fxk::RING, g.x + g.w * 0.5, gy, fxc::GOLD, 18));
                a.sfx.push("echo");
            }
            if g.state_timer >= 55 {
                go(g, CLOCK_WIND);
            }
        }
        _ => go(g, CLOCK_FLOAT),
    }
}

/// What a hit is worth. The three that only open up for a moment lose more for
/// each clean hit, so a good fight takes about five openings
pub(super) fn worth(g: &Guardian, amount: i32) -> i32 {
    if amount < 2 {
        return amount;
    }
    match (g.kind, g.state) {
        (GuardianKind::KingMole, _) | (GuardianKind::ChromaKraken, KRAKEN_TIRED) => amount + 1,
        (GuardianKind::MagnetLeviathan, LEV_DAZED) => amount + 2,
        _ => amount,
    }
}

/// A clean hit landed: the ones that were down get up and away, harmless, so
/// each opening is worth exactly one hit
pub(super) fn after_hit(g: &mut Guardian, amount: i32) {
    if amount < 2 {
        // A scratch of the drill, a dash or a gust only shortens the opening
        if matches!(g.kind, GuardianKind::KingMole | GuardianKind::ChromaKraken | GuardianKind::MagnetLeviathan) && g.stun > 0 {
            g.stun = (g.stun - 30).max(1);
        }
        return;
    }
    let next = match (g.kind, g.state) {
        (GuardianKind::KingMole, _) => MOLE_SHAKE,
        (GuardianKind::ChromaKraken, KRAKEN_TIRED) => KRAKEN_RISE,
        (GuardianKind::MagnetLeviathan, LEV_DAZED) => LEV_RISE,
        _ => return,
    };
    g.stun = 0;
    go(g, next);
}

/// Moments of these guardians in which touching them doesn't hurt
pub(super) fn harmless(g: &Guardian) -> bool {
    match g.kind {
        GuardianKind::KingMole => matches!(g.state, MOLE_STUCK | MOLE_SHAKE | MOLE_DIG),
        GuardianKind::ChromaKraken => matches!(g.state, KRAKEN_TIRED | KRAKEN_RISE),
        GuardianKind::MagnetLeviathan => matches!(g.state, LEV_DAZED | LEV_RISE),
        // It gets up, with you probably still on top
        GuardianKind::StormTitan => g.stun > 0 || (g.state == TITAN_FLOAT && g.state_timer < 40),
        GuardianKind::ClockMaster => g.state == CLOCK_FLOAT && g.state_timer < 40,
        _ => false,
    }
}
