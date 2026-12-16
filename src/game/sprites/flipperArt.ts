// ============================================================================
// Art of R-30 Flipper Heights, drawn in code (pixel-art): the Tilt Gremlin
// (a twitchy imp of loose wires), the Pop Bug (a beetle with a bumper for a
// shell), the Rail Roller (a grumpy chrome bead), the Score Sprite (a
// flickering glow of points), the Jackpot Warden (a great scoring machine
// with a marquee for a brow and two score displays for eyes), Little
// Nudge's lucky token and the arcade decoration (neon arrows, scoreboards,
// gears with springs and arcade stools).
// ============================================================================

import { hex, mix, PixelCanvas, type RGBA } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const CYAN = hex('#22d3ee');
const CYAN_D = hex('#0e7490');
const CYAN_L = hex('#a5f3fc');
const MAG = hex('#f472b6');
const MAG_D = hex('#be185d');
const MAG_L = hex('#fbcfe8');
const YEL = hex('#facc15');
const YEL_D = hex('#a16207');
const YEL_L = hex('#fef08a');
const ORANGE = hex('#fb923c');
const LIME = hex('#a3e635');
const LIME_D = hex('#4d7c0f');
const LIME_L = hex('#d9f99d');
const RED = hex('#ef4444');
const RED_D = hex('#991b1b');
const RED_L = hex('#fecaca');
const NAVY = hex('#1e1b4b');
const NAVY_D = hex('#0b0820');
const PURPLE = hex('#7c3aed');
const PURPLE_D = hex('#4c1d95');
const CHROME = hex('#cbd5e1');
const CHROME_D = hex('#64748b');
const CHROME_DD = hex('#334155');

/** A shiny ball: an ellipse with a dark rim, a light top left and a glint */
function blob(pc: PixelCanvas, cx: number, cy: number, rx: number, ry: number, base: RGBA, dark: RGBA, light: RGBA): void {
  for (let y = Math.floor(cy - ry); y <= Math.ceil(cy + ry); y++) {
    for (let x = Math.floor(cx - rx); x <= Math.ceil(cx + rx); x++) {
      const d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2;
      if (d > 1) continue;
      let c = base;
      if (d > 0.7 && (x > cx || y > cy)) c = mix(base, dark, 0.6);
      else if ((x - cx) / rx + (y - cy) / ry < -0.7 && d > 0.2) c = mix(base, light, 0.6);
      pc.set(x, y, c);
    }
  }
  if (rx >= 2 && ry >= 2) pc.set(Math.round(cx - rx * 0.45), Math.round(cy - ry * 0.45), WHITE);
}

/**
 * Tilt Gremlin: a little lime imp with a tangle of loose wires for hair,
 * big orange eyes and a spark between its fingers. 0/1 scurrying, 2/3
 * twitching a flipper (arms up, sparks flying). Faces right. 11x12.
 */
function tiltGremlin(frame: number): PixelCanvas {
  const pc = new PixelCanvas(11, 12);
  const twitch = frame >= 2;
  const step = frame % 2;
  // Legs
  pc.rect(3 + (step ? 1 : 0), 10, 1, 2, LIME_D);
  pc.rect(7 - (step ? 1 : 0), 10, 1, 2, LIME_D);
  pc.set(2 + (step ? 1 : 0), 11, LIME_D);
  pc.set(8 - (step ? 1 : 0), 11, LIME_D);
  // Body and head in one pear
  blob(pc, 5.2, 7.5, 3.2, 3, LIME, LIME_D, LIME_L);
  blob(pc, 5.5, 4.2, 3.6, 3, LIME, LIME_D, LIME_L);
  // Pointy ears
  pc.set(1, 3, LIME);
  pc.set(0, 2, LIME_D);
  pc.set(10, 3, LIME);
  // Wire hair: three coloured strands sticking out
  pc.line(4, 1, 3, 0, RED);
  pc.line(6, 1, 6, 0, YEL);
  pc.line(7, 1, 9, 0, CYAN);
  // Eyes: big and orange, with a dark pupil looking ahead
  pc.rect(4, 3, 2, 2, ORANGE);
  pc.rect(7, 3, 2, 2, ORANGE);
  pc.set(5, 4, K);
  pc.set(8, 4, K);
  // A grin with one tooth
  pc.rect(5, 6, 3, 1, LIME_D);
  pc.set(6, 6, WHITE);
  // Arms: down at its sides, or up with a spark
  if (twitch) {
    pc.set(2, 5, LIME_D);
    pc.set(1, 4, LIME_D);
    pc.set(9, 5, LIME_D);
    pc.set(10, 4, LIME_D);
    pc.set(frame === 2 ? 10 : 9, frame === 2 ? 2 : 1, YEL_L);
    pc.set(0, frame === 2 ? 1 : 2, CYAN_L);
  } else {
    pc.set(2, 8, LIME_D);
    pc.set(9, 8, LIME_D);
    pc.set(10, 7, step ? YEL : YEL_L);
  }
  return pc;
}

/**
 * Pop Bug: a beetle carrying a pop bumper for a shell, a red skirt, a
 * white ring and a star on its cap. 0/1 plodding, 2/3 its shell flashes
 * as it pops you away. Faces right. 14x11.
 */
function popBug(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 11);
  const flash = frame >= 2;
  const step = frame % 2;
  // Six little legs
  for (const lx of [3, 6, 9]) {
    pc.set(lx + (step ? 1 : 0), 10, K);
    pc.set(lx + (step ? 0 : 1), 9, NAVY);
  }
  // Head peeking out at the front
  blob(pc, 11.5, 7, 2.2, 2, NAVY, NAVY_D, PURPLE);
  pc.set(12, 6, WHITE);
  pc.set(13, 6, K);
  pc.set(13, 4, NAVY);
  pc.set(13, 3, MAG_L);
  // The bumper shell: a red skirt, a white ring and a lit cap
  const skirt = flash ? RED_L : RED;
  for (let x = 1; x < 11; x++) pc.rect(x, 6, 1, 3, x === 1 || x === 10 ? RED_D : skirt);
  pc.rect(1, 8, 10, 1, RED_D);
  pc.rect(1, 5, 10, 1, flash ? WHITE : hex('#e2e8f0'));
  blob(pc, 6, 3.2, 4.4, 2.4, flash ? YEL_L : YEL, YEL_D, YEL_L);
  // A star on the cap
  const star = flash ? WHITE : RED;
  pc.set(6, 2, star);
  pc.set(5, 3, star);
  pc.set(6, 3, star);
  pc.set(7, 3, star);
  pc.set(6, 4, star);
  if (flash) {
    pc.set(0, frame === 2 ? 2 : 1, YEL_L);
    pc.set(12, frame === 2 ? 0 : 1, YEL_L);
  }
  return pc;
}

/**
 * Rail Roller: a chrome bead with a grumpy brow. Its shine and its band
 * turn as it rolls (four frames). Faces right. 12x11.
 */
function railRoller(frame: number): PixelCanvas {
  const pc = new PixelCanvas(12, 11);
  blob(pc, 5.8, 5.4, 5.2, 5, CHROME, CHROME_DD, WHITE);
  // A band of stripes around it that turns
  for (let y = 1; y < 10; y++) {
    const x = 1 + ((frame * 3 + y) % 10);
    if (pc.alpha(x, y) > 0) pc.set(x, y, CHROME_D);
  }
  // Grumpy face, always looking ahead
  pc.rect(6, 3, 2, 1, K);
  pc.rect(9, 3, 2, 1, K);
  pc.set(7, 4, CYAN_D);
  pc.set(10, 4, CYAN_D);
  pc.rect(7, 7, 3, 1, CHROME_DD);
  // Rim shadow under it on the rail
  pc.rect(2, 10, 8, 1, CHROME_DD);
  return pc;
}

/**
 * Score Sprite: a flickering glow of points with tiny wings: a bright
 * number with two dot eyes. 0/1 hovering (its number changes), 2/3
 * swooping down with its wings back. Faces right. 12x10.
 */
function scoreSprite(frame: number): PixelCanvas {
  const pc = new PixelCanvas(12, 10);
  const swoop = frame >= 2;
  // The glow
  for (let y = 0; y < 10; y++)
    for (let x = 0; x < 12; x++) {
      const d = ((x - 6) / 5.5) ** 2 + ((y - 5) / 4.5) ** 2;
      if (d < 1) pc.set(x, y, d < 0.45 ? YEL_L : mix(YEL, ORANGE, 0.3));
    }
  // A seven-segment digit: 5 or 0 on alternate frames
  const seg = frame % 2 === 0 ? [1, 1, 0, 1, 1, 0, 1] : [1, 1, 1, 0, 1, 1, 1];
  const D = YEL_D;
  // a top, b top left, c top right, d middle, e bottom left, f bottom right, g bottom
  if (seg[0]) pc.rect(5, 2, 3, 1, D);
  if (seg[1]) pc.rect(4, 3, 1, 2, D);
  if (seg[2]) pc.rect(8, 3, 1, 2, D);
  if (seg[3]) pc.rect(5, 5, 3, 1, D);
  if (seg[4]) pc.rect(8, 6, 1, 2, D);
  if (seg[5]) pc.rect(4, 6, 1, 2, D);
  if (seg[6]) pc.rect(5, 8, 3, 1, D);
  // Dot eyes, on the right
  pc.set(9, 4, K);
  pc.set(10, 4, K);
  // Wings: up and fluttering, or swept back
  const wing = MAG_L;
  if (swoop) {
    pc.set(0, 3, wing);
    pc.set(1, 2, wing);
    pc.set(0, 6, wing);
  } else {
    pc.set(1, frame === 0 ? 0 : 1, wing);
    pc.set(2, frame === 0 ? 1 : 2, wing);
    pc.set(1, frame === 0 ? 8 : 7, wing);
  }
  return pc;
}

/**
 * The Jackpot Warden: a great scoring machine. A rounded backglass head
 * with a marquee of chasing lights for a brow, two score displays for
 * eyes, a grille of a mouth and a chest panel with three sockets (the
 * renderer lights its targets and draws the shield over them); two pop
 * bumpers for shoulders and coin-slot cheeks. 0/1 floating (the marquee
 * chases), 2 hurt (a jackpot: eyes flash JP), 3 tilted (targets out,
 * waiting to light again). Faces right. 80x48.
 */
function jackpotWarden(frame: number): PixelCanvas {
  const pc = new PixelCanvas(80, 48);
  const hurt = frame === 2;
  const tilt = frame === 3;
  const body = hurt ? hex('#3b1d6e') : NAVY;
  const rim = hurt ? RED : CYAN;
  // Thrusters under it: two little glowing jets
  for (const jx of [24, 56]) {
    pc.rect(jx - 3, 44, 6, 2, CHROME_D);
    pc.rect(jx - 2, 46, 4, 1, frame === 1 ? YEL_L : ORANGE);
    pc.set(jx, 47, YEL);
  }
  // Shoulders: two pop bumpers
  for (const sx of [5, 74]) {
    blob(pc, sx, 20, 5, 5, RED, RED_D, RED_L);
    pc.rect(sx - 4, 19, 9, 1, WHITE);
    blob(pc, sx, 17, 3, 2, YEL, YEL_D, YEL_L);
  }
  // The head and chest: a big rounded box with a chrome rim
  for (let y = 4; y < 45; y++)
    for (let x = 9; x < 71; x++) {
      const cx = x < 16 ? 16 - x : x > 63 ? x - 63 : 0;
      const cy = y < 11 ? 11 - y : 0;
      if (cx * cx + cy * cy > 49) continue;
      const edge = cx * cx + cy * cy > 30 || x === 9 || x === 70 || y === 44;
      pc.set(x, y, edge ? CHROME_D : body);
    }
  // Neon trim along the rim
  for (let x = 16; x < 64; x++) pc.set(x, 5, rim);
  pc.rect(10, 24, 1, 18, rim);
  pc.rect(69, 24, 1, 18, rim);
  // Marquee: a band of chasing bulbs
  pc.rect(16, 8, 48, 6, NAVY_D);
  for (let k = 0; k < 12; k++) {
    const on = (k + frame) % 2 === 0 && !tilt;
    pc.rect(18 + k * 4, 10, 2, 2, on ? (k % 3 === 0 ? MAG : k % 3 === 1 ? YEL : CYAN) : CHROME_DD);
  }
  // Eyes: two score displays with digits (or JP when hit, TILT dark)
  for (const ex of [18, 44]) {
    pc.rect(ex, 16, 18, 9, K);
    pc.rect(ex, 16, 18, 1, CHROME_D);
    const glow = hurt ? RED : tilt ? CHROME_DD : YEL;
    // Three segment digits as little bars
    for (let d = 0; d < 3; d++) {
      const dx = ex + 2 + d * 5;
      pc.rect(dx, 18, 3, 1, glow);
      pc.rect(dx, 20, 3, 1, (d + frame) % 2 ? glow : mix(glow, K, 0.6));
      pc.rect(dx, 22, 3, 1, glow);
      pc.set(dx + (d % 2 ? 0 : 2), 19, glow);
      pc.set(dx + (d % 2 ? 2 : 0), 21, glow);
    }
    // Pupils: a bright dot looking right
    if (!tilt) pc.rect(ex + 13, 19, 3, 3, hurt ? WHITE : CYAN_L);
  }
  // Mouth: a speaker grille
  for (let k = 0; k < 7; k++) pc.rect(32 + k * 2, 27, 1, 3, CHROME_D);
  pc.rect(31, 26, 15, 1, CHROME_DD);
  pc.rect(31, 30, 15, 1, CHROME_DD);
  // Coin slot cheeks
  pc.rect(13, 28, 3, 5, CHROME_DD);
  pc.rect(14, 29, 1, 3, tilt ? K : ORANGE);
  pc.rect(64, 28, 3, 5, CHROME_DD);
  pc.rect(65, 29, 1, 3, tilt ? K : ORANGE);
  // Chest panel with its three target sockets
  pc.rect(12, 33, 56, 11, NAVY_D);
  pc.rect(12, 33, 56, 1, CHROME_D);
  for (const tx of [15, 40, 65]) {
    for (let y = 33; y < 44; y++)
      for (let x = tx - 7; x <= tx + 7; x++) {
        const d = ((x - tx) / 7) ** 2 + ((y - 38) / 5.5) ** 2;
        if (d < 1 && d > 0.6) pc.set(x, y, CHROME);
        else if (d <= 0.6) pc.set(x, y, K);
      }
  }
  return pc;
}

/** Little Nudge's lucky token: a gold coin with a star. 9x9 */
function luckyToken(): PixelCanvas {
  const pc = new PixelCanvas(9, 9);
  blob(pc, 4, 4, 4, 4, YEL, YEL_D, YEL_L);
  for (let y = 0; y < 9; y++)
    for (let x = 0; x < 9; x++) {
      const d = (x - 4) ** 2 + (y - 4) ** 2;
      if (d > 12 && d <= 16.5 && pc.alpha(x, y) > 0) pc.set(x, y, YEL_D);
    }
  pc.set(4, 2, WHITE);
  pc.rect(3, 3, 3, 1, WHITE);
  pc.set(4, 4, WHITE);
  pc.set(3, 5, WHITE);
  pc.set(5, 5, WHITE);
  return pc;
}

/** A neon arrow sign on a pole, pointing up the tower. 12x24 */
function neonArrow(): PixelCanvas {
  const pc = new PixelCanvas(12, 24);
  pc.rect(5, 10, 2, 14, CHROME_D);
  pc.rect(5, 10, 1, 14, CHROME);
  pc.rect(3, 23, 6, 1, CHROME_DD);
  // The sign board
  pc.rect(0, 0, 12, 11, NAVY_D);
  pc.rect(0, 0, 12, 1, CHROME_D);
  pc.rect(0, 10, 12, 1, CHROME_D);
  // Arrow tube
  const tube = (x: number, y: number) => pc.set(x, y, MAG);
  for (let k = 0; k < 4; k++) {
    tube(5 - k, 2 + k);
    tube(6 + k, 2 + k);
  }
  pc.rect(5, 2, 2, 7, MAG);
  pc.set(5, 1, MAG_L);
  pc.set(6, 1, MAG_L);
  return pc;
}

/** A little scoreboard on legs with glowing digits. 24x20 */
function scoreboard(): PixelCanvas {
  const pc = new PixelCanvas(24, 20);
  pc.rect(3, 12, 2, 8, CHROME_D);
  pc.rect(19, 12, 2, 8, CHROME_D);
  pc.rect(0, 0, 24, 13, NAVY);
  pc.rect(0, 0, 24, 1, CYAN);
  pc.rect(0, 12, 24, 1, CHROME_D);
  pc.rect(2, 3, 20, 7, K);
  // 8 8 8 8 in amber segments
  for (let d = 0; d < 4; d++) {
    const dx = 3 + d * 5;
    pc.rect(dx, 4, 3, 1, ORANGE);
    pc.rect(dx, 6, 3, 1, d % 2 ? ORANGE : YEL_D);
    pc.rect(dx, 8, 3, 1, ORANGE);
    pc.set(dx, 5, ORANGE);
    pc.set(dx + 2, 7, ORANGE);
  }
  return pc;
}

/** A big brass gear with a coiled spring, from the tilt mechanism. 16x16 */
function gearSpring(): PixelCanvas {
  const pc = new PixelCanvas(16, 16);
  const BR = hex('#b45309');
  const BR_L = hex('#f59e0b');
  for (let y = 0; y < 12; y++)
    for (let x = 0; x < 12; x++) {
      const dx = x - 5.5;
      const dy = y - 5.5;
      const r = Math.hypot(dx, dy);
      const ang = Math.atan2(dy, dx);
      const tooth = Math.cos(ang * 8) > 0.3 ? 5.8 : 4.8;
      if (r <= tooth && r > 1.6) pc.set(x, y, r < 3 ? BR_L : BR);
    }
  pc.set(5, 5, K);
  pc.set(6, 6, K);
  // A spring coiled up beside it on the floor
  for (let k = 0; k < 4; k++) {
    pc.rect(11, 6 + k * 2, 5, 1, CHROME);
    pc.set(11, 7 + k * 2, CHROME_D);
  }
  pc.rect(10, 15, 6, 1, CHROME_DD);
  pc.rect(3, 12, 6, 4, CHROME_DD);
  return pc;
}

/** An arcade stool: a round magenta seat on a chrome post. 9x13 */
function arcadeStool(): PixelCanvas {
  const pc = new PixelCanvas(9, 13);
  pc.rect(0, 0, 9, 3, MAG);
  pc.rect(0, 0, 9, 1, MAG_L);
  pc.rect(0, 2, 9, 1, MAG_D);
  pc.rect(4, 3, 1, 8, CHROME);
  pc.rect(2, 7, 5, 1, CHROME_D);
  pc.rect(1, 11, 7, 2, CHROME_D);
  pc.rect(1, 11, 7, 1, CHROME);
  return pc;
}

/** Every sprite gets the realm's dark outline, like the rest of the game */
function ol(pc: PixelCanvas): PixelCanvas {
  pc.outline(K);
  return pc;
}

export function buildFlipperArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 4; f++) out.push({ name: `e_tilt_gremlin${f}`, pc: ol(tiltGremlin(f)), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `e_pop_bug${f}`, pc: ol(popBug(f)), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `e_rail_roller${f}`, pc: ol(railRoller(f)), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `e_score_sprite${f}`, pc: ol(scoreSprite(f)), mirror: true });
  for (let f = 0; f < 4; f++) out.push({ name: `b_jackpot_warden${f}`, pc: ol(jackpotWarden(f)), mirror: true });
  out.push({ name: 'o_quest_lucky_token', pc: ol(luckyToken()), mirror: false });
  out.push({ name: 'd_neon_arrow', pc: ol(neonArrow()), mirror: false });
  out.push({ name: 'd_scoreboard', pc: ol(scoreboard()), mirror: false });
  out.push({ name: 'd_gear_spring', pc: ol(gearSpring()), mirror: false });
  out.push({ name: 'd_arcade_stool', pc: ol(arcadeStool()), mirror: false });
  return out;
}
