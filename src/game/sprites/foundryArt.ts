// ============================================================================
// Art of R-33 Gearwork Foundry, drawn in code (pixel-art): the Spark Mite,
// the Cog Crab, the Steam Imp, the Rivet Bat, the Brass Colossus, the golden
// wrench and the decoration (a pile of gears and a steam pipe).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const BRASS = hex('#d4a017');
const BRASS_L = hex('#fde68a');
const BRASS_D = hex('#92600a');
const COPPER = hex('#c2662d');
const COPPER_D = hex('#7c3a14');
const IRON = hex('#6b7280');
const IRON_L = hex('#9ca3af');
const IRON_D = hex('#374151');
const SPARK = hex('#fde047');
const SPARK_O = hex('#fb923c');
const STEAM = hex('#e5e7eb');
const STEAM_D = hex('#cbd5e1');
const GLOW = hex('#f97316');
const GLOW_L = hex('#fdba74');
const RED = hex('#ef4444');

/** Spark Mite: a crackling ball of sparks on wire legs. 0/1 skitter. */
function sparkMite(frame: number): PixelCanvas {
  const pc = new PixelCanvas(11, 10);
  pc.disc(5, 4, 3, SPARK_O);
  pc.disc(5, 4, 2, SPARK);
  pc.set(5, 3, WHITE);
  pc.set(6, 3, K);
  pc.set(4, 3, K);
  const rays = frame === 0 ? [[0, 1], [10, 2], [2, 0], [9, 7]] : [[1, 0], [10, 5], [0, 6], [8, 0]];
  for (const [x, y] of rays) pc.set(x, y, SPARK);
  pc.line(3, 7, 2, 9, IRON_L);
  pc.line(7, 7, 8, 9, IRON_L);
  pc.line(5, 7, frame === 0 ? 4 : 6, 9, IRON_L);
  pc.outline(K);
  return pc;
}

/** Cog Crab: a brass crab whose shell is a cog. 0/1 scuttle. */
function cogCrab(frame: number): PixelCanvas {
  const pc = new PixelCanvas(15, 11);
  // The cog shell with teeth
  pc.disc(7, 5, 4, BRASS);
  pc.disc(7, 5, 2, BRASS_D);
  pc.set(7, 5, BRASS_L);
  for (const [x, y] of [[7, 0], [12, 5], [2, 5], [4, 1], [10, 1]]) pc.set(x, y, BRASS);
  // Eyes on stalks and claws
  pc.set(5, 0, K);
  pc.set(9, 0, K);
  pc.rect(0, frame === 0 ? 3 : 4, 2, 2, COPPER);
  pc.rect(13, frame === 0 ? 4 : 3, 2, 2, COPPER);
  // Legs
  for (let k = 0; k < 3; k++) {
    pc.set(3 + k * 4, 10, COPPER_D);
    pc.set(4 + k * 4 - (frame === 0 ? 0 : 1), 9, COPPER_D);
  }
  pc.outline(K);
  return pc;
}

/** Steam Imp: a grinning puff of steam with two coal eyes. 0/1 bob. */
function steamImp(frame: number): PixelCanvas {
  const pc = new PixelCanvas(13, 13);
  const dy = frame === 0 ? 0 : 1;
  pc.disc(6, 6 + dy, 5, STEAM);
  pc.disc(3, 4 + dy, 3, STEAM);
  pc.disc(9, 4 + dy, 3, STEAM);
  pc.disc(6, 8 + dy, 3, STEAM_D);
  pc.rect(4, 5 + dy, 2, 2, IRON_D);
  pc.rect(8, 5 + dy, 2, 2, IRON_D);
  pc.set(4, 5 + dy, GLOW);
  pc.set(8, 5 + dy, GLOW);
  pc.line(4, 9 + dy, 8, 9 + dy, IRON_D);
  pc.set(6, 0, STEAM_D);
  pc.set(frame === 0 ? 5 : 7, 0, STEAM);
  pc.outline(hex('#64748b'));
  return pc;
}

/** Rivet Bat: an iron bat with rivets on its wings. 0 hangs, 1/2 flap. */
function rivetBat(frame: number): PixelCanvas {
  const pc = new PixelCanvas(15, 10);
  if (frame === 0) {
    // Folded, hanging upside down from a girder
    pc.rect(5, 1, 5, 7, IRON);
    pc.rect(6, 1, 3, 7, IRON_L);
    pc.set(6, 6, GLOW);
    pc.set(8, 6, GLOW);
    pc.set(7, 0, IRON_D);
    pc.outline(K);
    return pc;
  }
  const up = frame === 1;
  pc.rect(5, 3, 5, 5, IRON);
  pc.set(6, 4, GLOW);
  pc.set(8, 4, GLOW);
  pc.set(5, 2, IRON);
  pc.set(9, 2, IRON);
  pc.line(0, up ? 1 : 7, 5, 4, IRON_D);
  pc.line(0, up ? 2 : 8, 5, 6, IRON);
  pc.line(14, up ? 1 : 7, 9, 4, IRON_D);
  pc.line(14, up ? 2 : 8, 9, 6, IRON);
  pc.set(2, up ? 2 : 7, BRASS);
  pc.set(12, up ? 2 : 7, BRASS);
  pc.outline(K);
  return pc;
}

/**
 * The Brass Colossus: a riveted brass giant with a boiler chest, a chimney
 * on its head and glowing furnace eyes. 0/1 stomp, 2 vents steam, 3 dazed
 * (dented head, swirling eyes), 4 hurt. Faces right.
 */
function brassColossus(frame: number): PixelCanvas {
  const pc = new PixelCanvas(38, 42);
  const cx = 19;
  const dazed = frame === 3;
  const hurt = frame === 4;
  const step = frame === 1 ? 1 : 0;
  // Chimney with a puff when it vents
  pc.rect(cx + 3, 0, 4, 6, IRON_D);
  pc.rect(cx + 3, 0, 4, 1, IRON_L);
  if (frame === 2) {
    pc.disc(cx + 5, 0, 2, STEAM);
    pc.disc(cx + 8, 1, 2, STEAM);
  }
  // Head: a dome with a visor
  for (let y = 5; y < 14; y++) {
    const half = Math.min(8, 4 + (y - 5));
    pc.rect(cx - half, y, half * 2 + 1, 1, hurt ? hex('#fca5a5') : y < 8 ? BRASS_L : BRASS);
  }
  if (dazed) pc.rect(cx - 3, 5, 6, 2, BRASS_D);
  pc.rect(cx - 6, 9, 13, 3, IRON_D);
  if (dazed) {
    pc.set(cx - 3, 10, SPARK);
    pc.set(cx - 4, 9, SPARK);
    pc.set(cx + 3, 10, SPARK);
    pc.set(cx + 4, 11, SPARK);
  } else {
    pc.rect(cx - 4, 10, 3, 1, GLOW_L);
    pc.rect(cx + 2, 10, 3, 1, GLOW_L);
  }
  // Boiler chest with a glowing grate and rivets
  pc.rect(cx - 11, 14, 23, 15, BRASS);
  pc.rect(cx - 11, 14, 23, 1, BRASS_L);
  pc.rect(cx - 11, 28, 23, 1, BRASS_D);
  pc.rect(cx - 5, 18, 11, 7, IRON_D);
  for (let x = cx - 4; x <= cx + 4; x += 2) pc.rect(x, 19, 1, 5, frame === 2 ? GLOW_L : GLOW);
  for (const x of [cx - 9, cx + 9]) for (const y of [16, 20, 24]) pc.set(x, y, BRASS_D);
  // Arms: pistons with clamp hands
  pc.rect(cx - 16, 15 + step, 5, 12, COPPER);
  pc.rect(cx + 12, 15 - step, 5, 12, COPPER);
  pc.rect(cx - 17, 27 + step, 7, 4, IRON);
  pc.rect(cx + 11, 27 - step, 7, 4, IRON);
  // Legs: thick iron columns with wide feet
  pc.rect(cx - 9, 29, 7, 9 - step * 2, IRON);
  pc.rect(cx + 3, 29, 7, 9 - (1 - step) * 2, IRON);
  pc.rect(cx - 11, 38 - step * 2, 10, 3, IRON_D);
  pc.rect(cx + 2, 38 - (1 - step) * 2, 10, 3, IRON_D);
  if (hurt) pc.set(cx, 22, RED);
  pc.outline(K);
  return pc;
}

/** The golden wrench */
function wrench(): PixelCanvas {
  const pc = new PixelCanvas(12, 12);
  pc.line(2, 9, 8, 3, BRASS);
  pc.line(3, 9, 9, 3, BRASS_D);
  pc.disc(9, 2, 2, BRASS);
  pc.set(10, 1, K);
  pc.set(9, 1, BRASS_L);
  pc.disc(2, 9, 2, BRASS);
  pc.set(2, 9, BRASS_D);
  pc.outline(K);
  return pc;
}

/** A pile of spare gears */
function gearPile(): PixelCanvas {
  const pc = new PixelCanvas(22, 14);
  const gear = (x: number, y: number, r: number, c: typeof BRASS, d: typeof BRASS) => {
    pc.disc(x, y, r, c);
    pc.disc(x, y, Math.max(1, r - 2), d);
    for (let k = 0; k < 8; k++) {
      const a = (k * Math.PI) / 4;
      pc.set(Math.round(x + Math.cos(a) * (r + 1)), Math.round(y + Math.sin(a) * (r + 1)), c);
    }
  };
  gear(6, 9, 4, IRON, IRON_D);
  gear(15, 9, 4, BRASS, BRASS_D);
  gear(10, 4, 3, COPPER, COPPER_D);
  pc.outline(K);
  return pc;
}

/** A steam pipe rising from the floor, with a valve wheel and a gauge */
function steamPipe(): PixelCanvas {
  const pc = new PixelCanvas(14, 40);
  pc.rect(5, 0, 4, 40, COPPER);
  pc.rect(5, 0, 1, 40, hex('#e08a4f'));
  pc.rect(8, 0, 1, 40, COPPER_D);
  for (const y of [6, 20, 34]) pc.rect(4, y, 6, 2, BRASS_D);
  pc.disc(7, 14, 3, RED);
  pc.disc(7, 14, 1, IRON_D);
  pc.disc(7, 27, 3, WHITE);
  pc.line(7, 27, 9, 25, K);
  pc.rect(3, 38, 8, 2, IRON_D);
  pc.outline(K);
  return pc;
}

export function buildFoundryArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 2; f++) out.push({ name: `e_spark_mite${f}`, pc: sparkMite(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_cog_crab${f}`, pc: cogCrab(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_steam_imp${f}`, pc: steamImp(f), mirror: true });
  for (let f = 0; f < 3; f++) out.push({ name: `e_rivet_bat${f}`, pc: rivetBat(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_brass_colossus${f}`, pc: brassColossus(f), mirror: true });
  out.push({ name: 'o_quest_wrench', pc: wrench(), mirror: false });
  out.push({ name: 'd_gear_pile', pc: gearPile(), mirror: false });
  out.push({ name: 'd_steam_pipe', pc: steamPipe(), mirror: false });
  return out;
}
