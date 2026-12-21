// ============================================================================
// Art of R-31 Windmill Highlands, drawn in code (pixel-art): the Tumbleweed,
// the Kestrel, the Woolly Ram, the Tempest Kite, the pinwheel glider, the
// bellwether's bell and the decoration (a windmill and a hay bale).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const BRUSH = hex('#c8a165');
const BRUSH_L = hex('#e3c58f');
const BRUSH_D = hex('#8a6a3a');
const RUFOUS = hex('#c2662d');
const RUFOUS_L = hex('#e08a4f');
const RUFOUS_D = hex('#7c3a14');
const SLATE = hex('#7c8aa5');
const SLATE_L = hex('#a5b4cf');
const CREAM = hex('#fef3c7');
const WOOL = hex('#f5f5f4');
const WOOL_D = hex('#d6d3d1');
const WOOL_DD = hex('#a8a29e');
const FACE = hex('#3f3f46');
const HORN = hex('#d6b98c');
const HORN_D = hex('#9c7c4f');
const GOLD = hex('#fbbf24');
const GOLD_L = hex('#fde68a');
const GOLD_D = hex('#b45309');
const RED = hex('#ef4444');
const RED_D = hex('#b91c1c');
const SKY = hex('#38bdf8');
const SKY_D = hex('#0369a1');
const YELLOW = hex('#facc15');
const SPAR = hex('#78350f');
const STONE = hex('#e7e5e4');
const STONE_D = hex('#a8a29e');
const ROOF = hex('#b45309');
const HAY = hex('#eab308');
const HAY_L = hex('#fde047');
const HAY_D = hex('#a16207');

/**
 * Tumbleweed: a tangled ball of dry brush. Frames 0..3 turn it a little
 * further each time, so it rolls. Faces right.
 */
function tumbleweed(frame: number): PixelCanvas {
  const pc = new PixelCanvas(13, 13);
  const cx = 6;
  const cy = 6;
  const r = 5.5;
  const a0 = (frame * Math.PI) / 8;
  // Twigs crossing the ball at different angles
  for (let i = 0; i < 6; i++) {
    const a = a0 + (i * Math.PI) / 6;
    const off = (i % 3) - 1;
    const dx = Math.cos(a);
    const dy = Math.sin(a);
    const px = -dy * off * 1.6;
    const py = dx * off * 1.6;
    pc.line(Math.round(cx + px - dx * r), Math.round(cy + py - dy * r), Math.round(cx + px + dx * r), Math.round(cy + py + dy * r), i % 2 === 0 ? BRUSH : BRUSH_D);
  }
  // The rim of the ball
  for (let k = 0; k < 24; k++) {
    const a = a0 + (k / 24) * Math.PI * 2;
    if (k % 4 === 3) continue;
    pc.set(Math.round(cx + Math.cos(a) * r), Math.round(cy + Math.sin(a) * r), k % 2 === 0 ? BRUSH_L : BRUSH);
  }
  pc.outline(K);
  return pc;
}

/**
 * Kestrel: a rusty falcon with a slate-blue head. 0/1 hovers (wings up and
 * down), 2 dives. Faces right.
 */
function kestrel(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 12);
  if (frame === 2) {
    // Diving: wings folded back like an arrow
    for (let y = 4; y < 8; y++) pc.rect(3, y, 9, 1, y < 6 ? RUFOUS_L : RUFOUS);
    pc.line(2, 4, 9, 6, RUFOUS_D);
    pc.rect(11, 3, 3, 3, SLATE);
    pc.set(12, 4, K);
    pc.set(14, 5, GOLD);
    pc.line(0, 4, 2, 6, SLATE);
    pc.set(6, 6, K);
    pc.outline(K);
    return pc;
  }
  const up = frame === 0;
  // Wings, spread wide to hover
  if (up) {
    pc.line(2, 0, 8, 5, RUFOUS_D);
    pc.line(3, 0, 9, 4, RUFOUS);
    pc.line(4, 0, 9, 3, RUFOUS_L);
    pc.set(2, 0, K);
  } else {
    pc.line(2, 10, 8, 6, RUFOUS_D);
    pc.line(3, 10, 9, 7, RUFOUS);
    pc.line(4, 11, 9, 8, RUFOUS_L);
  }
  // Body (spotted), fanned grey tail and the slate head
  for (let y = 4; y < 8; y++) pc.rect(4, y, 8, 1, y < 6 ? RUFOUS_L : RUFOUS);
  pc.set(6, 5, K);
  pc.set(9, 6, K);
  pc.rect(0, 4, 4, 1, SLATE);
  pc.rect(0, 5, 4, 2, SLATE_L);
  pc.rect(0, 6, 1, 1, K);
  pc.rect(11, 2, 3, 4, SLATE);
  pc.rect(11, 5, 3, 1, CREAM);
  pc.set(12, 3, K);
  pc.set(12, 4, FACE);
  pc.set(14, 3, GOLD);
  pc.set(14, 4, GOLD_D);
  pc.outline(K);
  return pc;
}

/**
 * Woolly ram: a cloud of wool on four thin legs, a dark face and curled
 * horns. 0/1 walks, 2 lowers its head and paws the grass, 3 charges, 4 dizzy
 * (stopped by a headwind). Faces right.
 */
function woollyRam(frame: number): PixelCanvas {
  const pc = new PixelCanvas(18, 15);
  const charge = frame === 3;
  const down = frame === 2 || charge;
  const step = frame === 1 ? 1 : 0;
  // Legs
  const legs = charge ? [2, 5, 11, 14] : [3 - step, 6 + step, 10 - step, 13 + step];
  for (let i = 0; i < 4; i++) {
    const lx = legs[i];
    const tilt = charge ? (i < 2 ? -1 : 1) : 0;
    pc.line(lx, 10, lx + tilt, 14, FACE);
  }
  // Wool: overlapping puffs
  for (const [x, y, r] of [
    [4, 7, 3.4],
    [8, 5.5, 3.8],
    [12, 7, 3.4],
    [6, 9, 3],
    [11, 9, 3],
  ] as Array<[number, number, number]>) {
    pc.disc(x, y, r, WOOL);
  }
  for (const [x, y] of [
    [4, 9],
    [8, 10],
    [12, 10],
    [3, 6],
  ]) {
    pc.set(x, y, WOOL_D);
  }
  pc.set(7, 3, WHITE);
  pc.set(10, 4, WOOL_D);
  pc.set(1, 7, WOOL_DD);
  // Head: low and forward while it charges
  const hy = down ? 8 : 4;
  const hx = 14;
  pc.rect(hx, hy, 3, 4, FACE);
  pc.set(hx + 2, hy + 3, hex('#18181b'));
  // Curled horn
  pc.line(hx - 1, hy - 1, hx + 1, hy - 1, HORN);
  pc.set(hx - 2, hy, HORN);
  pc.set(hx - 2, hy + 1, HORN_D);
  pc.set(hx - 1, hy + 2, HORN_D);
  pc.set(hx, hy, HORN_D);
  // Eye
  if (frame === 4) {
    // Dizzy: spiral eye and little stars
    pc.set(hx + 1, hy + 1, YELLOW);
    pc.set(5, 0, GOLD_L);
    pc.set(9, 1, WHITE);
    pc.set(12, 0, GOLD_L);
  } else {
    pc.set(hx + 1, hy + 1, frame === 2 || charge ? RED : WHITE);
  }
  pc.outline(K);
  return pc;
}

/**
 * The Tempest Kite: a giant living kite with four coloured panels, a
 * scowling face on its crossed spars and a long tail of bows. 0/1 flies (the
 * tail waves), 2 winds up (shivering, red-eyed), 3 swoops (the tail streams
 * up behind it), 4 grounded, crumpled on the grass. Faces right.
 */
function kite(frame: number): PixelCanvas {
  const pc = new PixelCanvas(44, 31);
  const grounded = frame === 4;
  const cx = 28;
  const cy = grounded ? 24 : 13;
  const hw = grounded ? 14 : 12;
  const hh = grounded ? 6 : 13;
  // Tail of bows
  {
    const pts: Array<[number, number]> = [];
    for (let k = 0; k <= 26; k++) {
      let x: number;
      let y: number;
      if (grounded) {
        x = cx - hw - k;
        y = 29 - (k % 6 === 0 ? 1 : 0);
      } else if (frame === 3) {
        x = cx - 6 - k;
        y = cy - k * 0.45 + Math.sin(k * 0.5) * 1.5;
      } else {
        x = cx - k * 0.95;
        y = cy + hh + Math.sin(k * 0.45 + frame * 1.6) * 2.5 - k * 0.12;
      }
      pts.push([Math.round(x), Math.round(y)]);
    }
    for (let k = 1; k < pts.length; k++) pc.line(pts[k - 1][0], pts[k - 1][1], pts[k][0], pts[k][1], SPAR);
    for (let k = 5; k < pts.length; k += 6) {
      const [bx, by] = pts[k];
      const c = (k / 6) % 2 < 1 ? RED : YELLOW;
      pc.rect(bx - 2, by - 1, 2, 3, c);
      pc.rect(bx + 1, by - 1, 2, 3, c);
      pc.set(bx, by, K);
    }
  }
  // The four panels
  for (let y = cy - hh; y <= cy + hh; y++) {
    for (let x = cx - hw; x <= cx + hw; x++) {
      const dx = (x - cx) / hw;
      const dy = (y - cy) / hh;
      if (Math.abs(dx) + Math.abs(dy) > 1) continue;
      const top = y < cy;
      const left = x < cx;
      const c = top ? (left ? YELLOW : RED) : left ? SKY : SKY_D;
      pc.set(x, y, Math.abs(dx) + Math.abs(dy) > 0.86 ? (top ? (left ? GOLD_D : RED_D) : SKY_D) : c);
    }
  }
  // Crossed spars
  pc.line(cx, cy - hh, cx, cy + hh, SPAR);
  pc.line(cx - hw, cy, cx + hw, cy, SPAR);
  // The face
  const ey = grounded ? cy - 2 : cy - 4;
  if (grounded) {
    // Dazed: X eyes and a wobbly mouth
    for (const ex of [cx - 5, cx + 4]) {
      pc.line(ex - 1, ey - 1, ex + 1, ey + 1, K);
      pc.line(ex - 1, ey + 1, ex + 1, ey - 1, K);
    }
    pc.line(cx - 2, ey + 3, cx + 2, ey + 3, K);
    pc.set(cx, ey + 4, K);
  } else {
    const angry = frame === 2 || frame === 3;
    for (const ex of [cx - 5, cx + 4]) {
      pc.rect(ex - 1, ey, 3, 3, WHITE);
      pc.set(ex + 1, ey + 1, angry ? RED : K);
      pc.set(ex + 1, ey + 2, K);
    }
    // Brows that slant in a scowl
    pc.line(cx - 7, ey - 2, cx - 3, ey - 1, K);
    pc.line(cx + 2, ey - 1, cx + 6, ey - 2, K);
    // Grinning mouth with teeth
    pc.rect(cx - 3, ey + 5, 7, 2, K);
    pc.set(cx - 2, ey + 5, WHITE);
    pc.set(cx, ey + 5, WHITE);
    pc.set(cx + 2, ey + 5, WHITE);
  }
  if (frame === 2) {
    // Shivering: little lines of wind around it
    pc.line(cx + hw + 2, cy - 6, cx + hw + 5, cy - 6, WHITE);
    pc.line(cx + hw + 3, cy + 2, cx + hw + 6, cy + 2, WHITE);
    pc.line(cx - hw - 4, cy - 3, cx - hw - 1, cy - 3, WHITE);
  }
  if (grounded) {
    pc.set(cx - 3, 13, GOLD_L);
    pc.set(cx + 5, 14, WHITE);
    pc.set(cx + 1, 11, GOLD_L);
  }
  pc.outline(K);
  return pc;
}

/** The pinwheel glider: four coloured blades on a stick, spinning (0/1) */
function pinwheel(frame: number): PixelCanvas {
  const pc = new PixelCanvas(13, 17);
  const cx = 6;
  const cy = 6;
  const cols = [RED, YELLOW, SKY, hex('#22c55e')];
  for (let k = 0; k < 4; k++) {
    const a = (k * Math.PI) / 2 + (frame * Math.PI) / 4;
    for (let r = 1; r <= 5; r++) {
      const w = r < 3 ? 1 : 2;
      for (let s = 0; s < w; s++) {
        const aa = a + s * 0.35;
        pc.set(Math.round(cx + Math.cos(aa) * r), Math.round(cy + Math.sin(aa) * r), cols[k]);
      }
    }
  }
  pc.set(cx, cy, WHITE);
  pc.line(cx, cy + 1, cx, 16, SPAR);
  pc.outline(K);
  return pc;
}

function sheepBell(): PixelCanvas {
  // A brass bell on a red leather collar strap
  const pc = new PixelCanvas(11, 12);
  pc.rect(1, 0, 9, 2, RED);
  pc.rect(1, 1, 9, 1, RED_D);
  pc.rect(4, 2, 3, 1, GOLD_D);
  for (let y = 3; y < 10; y++) {
    const half = 1 + Math.floor((y - 3) / 2);
    pc.rect(5 - half, y, half * 2 + 1, 1, y < 6 ? GOLD_L : GOLD);
  }
  pc.rect(1, 10, 9, 1, GOLD_D);
  pc.set(5, 11, FACE);
  pc.set(3, 6, WHITE);
  pc.outline(K);
  return pc;
}

function windmill(): PixelCanvas {
  // A whitewashed stone tower with a thatched cap and four lattice sails
  const pc = new PixelCanvas(30, 48);
  const tx = 15;
  for (let y = 18; y < 47; y++) {
    const half = 4 + Math.floor((y - 18) / 7);
    pc.rect(tx - half, y, half * 2 + 1, 1, STONE);
    pc.set(tx - half, y, WHITE);
    pc.set(tx + half, y, STONE_D);
  }
  // Door and window
  pc.rect(tx - 2, 40, 5, 7, SPAR);
  pc.set(tx + 1, 43, GOLD);
  pc.rect(tx - 1, 27, 3, 3, SKY_D);
  // Cap
  for (let y = 12; y < 19; y++) {
    const half = Math.min(6, y - 12 + 1);
    pc.rect(tx - half, y, half * 2 + 1, 1, y % 2 === 0 ? ROOF : HAY_D);
  }
  // Sails: four lattice arms from the hub
  const hy = 15;
  const arms: Array<[number, number]> = [
    [1, -1],
    [-1, 1],
    [-1, -1],
    [1, 1],
  ];
  for (const [dx, dy] of arms) {
    for (let k = 2; k < 14; k++) {
      const x = tx + dx * k;
      const y = hy + dy * k;
      pc.set(x, y, SPAR);
      if (k > 4) {
        pc.set(x + dx, y, k % 2 === 0 ? STONE_D : WHITE);
        pc.set(x, y - dy, WHITE);
      }
    }
  }
  pc.disc(tx, hy, 1.5, SPAR);
  pc.rect(tx - 9, 47, 19, 1, hex('#57534e'));
  pc.outline(K);
  return pc;
}

function hayBale(): PixelCanvas {
  // A round bale of hay with its spiral showing on the side
  const pc = new PixelCanvas(18, 13);
  for (let y = 1; y < 13; y++) pc.rect(2, y, 14, 1, y < 4 ? HAY_L : y > 10 ? HAY_D : HAY);
  pc.disc(4, 7, 4.5, HAY);
  pc.disc(4, 7, 3, HAY_L);
  pc.disc(4, 7, 1.5, HAY);
  pc.set(4, 7, HAY_D);
  for (let x = 6; x < 16; x += 3) pc.line(x, 2, x + 1, 11, HAY_D);
  pc.rect(9, 1, 1, 12, RED_D);
  pc.outline(K);
  return pc;
}

export function buildHighlandsArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 4; f++) out.push({ name: `e_tumbleweed${f}`, pc: tumbleweed(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_kestrel${f}`, pc: kestrel(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `e_woolly_ram${f}`, pc: woollyRam(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_kite${f}`, pc: kite(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `tool_pinwheel${f}`, pc: pinwheel(f), mirror: false });
  out.push({ name: 'o_quest_sheepbell', pc: sheepBell(), mirror: false });
  out.push({ name: 'd_windmill', pc: windmill(), mirror: false });
  out.push({ name: 'd_hay_bale', pc: hayBale(), mirror: false });
  return out;
}
