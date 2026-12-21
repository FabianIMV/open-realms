// ============================================================================
// Art of R-37 Prism Citadel, drawn in code (pixel-art): Glass Moth, Gargoyle
// Imp, Bell Wisp, Shard Knight, the Prism Gargoyle, the Rose Shard quest item,
// and decoration (Rose Window, Stone Pillar, Brazier Stand).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const RUBY = hex('#f43f5e');
const EMERALD = hex('#10b981');
const SAPPHIRE = hex('#3b82f6');
const GOLD = hex('#fbbf24');
const STONE = hex('#cbd5e1');
const STONE_D = hex('#64748b');
const VIOLET = hex('#a855f7');
const BLACK = hex('#1e1b4b');

/** Glass Moth: mosaic stained-glass wings */
function glassMoth(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 12);
  const wy = frame === 0 ? 1 : 3;
  pc.rect(1, wy, 5, 5, RUBY);
  pc.rect(2, wy + 1, 3, 2, GOLD);
  pc.rect(10, wy, 5, 5, SAPPHIRE);
  pc.rect(11, wy + 1, 3, 2, EMERALD);
  pc.rect(6, 3, 4, 7, BLACK);
  pc.set(7, 4, WHITE);
  pc.set(9, 4, WHITE);
  pc.outline(K);
  return pc;
}

/** Gargoyle Imp: horned stone hopper */
function gargoyleImp(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 13);
  const hop = frame === 1 ? -1 : 0;
  pc.rect(3, 3 + hop, 8, 7, STONE);
  pc.rect(4, 4 + hop, 6, 1, WHITE);
  pc.set(3, 1 + hop, STONE_D);
  pc.set(10, 1 + hop, STONE_D);
  pc.set(5, 5 + hop, RUBY);
  pc.set(9, 5 + hop, RUBY);
  pc.line(1, 5 + hop, 3, 7 + hop, STONE_D);
  pc.line(12, 5 + hop, 10, 7 + hop, STONE_D);
  pc.rect(4, 10, 2, 2, STONE_D);
  pc.rect(8, 10, 2, 2, STONE_D);
  pc.outline(K);
  return pc;
}

/** Bell Wisp: glowing golden cathedral chime */
function bellWisp(frame: number): PixelCanvas {
  const pc = new PixelCanvas(12, 13);
  pc.rect(3, 2, 6, 7, GOLD);
  pc.rect(2, 7, 8, 2, GOLD);
  pc.rect(4, 3, 2, 4, WHITE);
  pc.set(frame === 0 ? 5 : 6, 10, VIOLET);
  pc.outline(K);
  return pc;
}

/** Shard Knight: stained-glass armored guard with lance */
function shardKnight(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 16);
  const step = frame === 1 ? 1 : 0;
  pc.rect(4, 2, 7, 5, STONE);
  pc.rect(5, 4, 5, 2, BLACK);
  pc.set(8, 4, SAPPHIRE);
  pc.rect(3, 7, 9, 6, RUBY);
  pc.rect(5, 8, 5, 4, EMERALD);
  pc.line(12, 3, 15, 11, GOLD);
  pc.rect(4 + step, 13, 2, 2, STONE_D);
  pc.rect(9 - step, 13, 2, 2, STONE_D);
  pc.outline(K);
  return pc;
}

/** Prism Gargoyle: 0/1 glide, 2 channel, 3 dazed on floor, 4 hurt */
function prismGargoyle(frame: number): PixelCanvas {
  const pc = new PixelCanvas(36, 28);
  const hurt = frame === 4;
  const dizzy = frame === 3;
  const body = hurt ? hex('#fca5a5') : STONE;
  const down = dizzy ? 3 : 0;
  // Stained-glass wings
  const wy = frame === 1 ? 2 : 5;
  pc.rect(2, wy + down, 10, 10, RUBY);
  pc.rect(4, wy + 2 + down, 5, 5, GOLD);
  pc.rect(24, wy + down, 10, 10, SAPPHIRE);
  pc.rect(26, wy + 2 + down, 5, 5, EMERALD);
  // Stone torso & horned head
  pc.rect(11, 7 + down, 14, 15, body);
  pc.rect(13, 3 + down, 10, 7, body);
  pc.line(12, 4 + down, 10, 1 + down, STONE_D);
  pc.line(23, 4 + down, 25, 1 + down, STONE_D);
  // Eyes
  pc.set(15, 6 + down, dizzy ? GOLD : WHITE);
  pc.set(20, 6 + down, dizzy ? GOLD : WHITE);
  // Chest prism socket (renderer overlays active color glow!)
  pc.disc(18, 15 + down, 4, BLACK);
  pc.disc(18, 15 + down, 2, dizzy ? STONE_D : WHITE);
  // Claws
  pc.rect(12, 22 + down, 4, 4 - Math.min(3, down), STONE_D);
  pc.rect(20, 22 + down, 4, 4 - Math.min(3, down), STONE_D);
  pc.outline(K);
  return pc;
}

/** Quest item: The Rose Shard */
function roseShard(): PixelCanvas {
  const pc = new PixelCanvas(11, 12);
  pc.disc(5, 6, 4, RUBY);
  pc.set(5, 3, GOLD);
  pc.set(3, 6, SAPPHIRE);
  pc.set(7, 6, EMERALD);
  pc.set(5, 6, WHITE);
  pc.outline(K);
  return pc;
}

/** Rose Window decor */
function roseWindow(): PixelCanvas {
  const pc = new PixelCanvas(28, 34);
  pc.rect(2, 10, 24, 24, STONE_D);
  pc.disc(14, 13, 11, STONE);
  pc.disc(14, 13, 8, RUBY);
  pc.disc(14, 13, 5, SAPPHIRE);
  pc.disc(14, 13, 2, GOLD);
  pc.line(14, 5, 14, 21, BLACK);
  pc.line(6, 13, 22, 13, BLACK);
  pc.outline(K);
  return pc;
}

/** Stone Pillar decor */
function stonePillar(): PixelCanvas {
  const pc = new PixelCanvas(16, 36);
  pc.rect(2, 2, 12, 4, STONE);
  pc.rect(4, 6, 8, 26, STONE);
  pc.rect(6, 6, 2, 26, WHITE);
  pc.rect(10, 6, 2, 26, STONE_D);
  pc.rect(2, 32, 12, 4, STONE_D);
  pc.outline(K);
  return pc;
}

/** Brazier Stand decor */
function brazierStand(): PixelCanvas {
  const pc = new PixelCanvas(14, 20);
  pc.rect(5, 10, 4, 10, STONE_D);
  pc.rect(2, 7, 10, 4, GOLD);
  pc.disc(7, 5, 3, RUBY);
  pc.disc(7, 4, 2, GOLD);
  pc.set(7, 3, WHITE);
  pc.outline(K);
  return pc;
}

export function buildCitadelArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 2; f++) out.push({ name: `e_glass_moth${f}`, pc: glassMoth(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_gargoyle_imp${f}`, pc: gargoyleImp(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_bell_wisp${f}`, pc: bellWisp(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_shard_knight${f}`, pc: shardKnight(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_prism_gargoyle${f}`, pc: prismGargoyle(f), mirror: true });
  out.push({ name: 'o_quest_shard', pc: roseShard(), mirror: false });
  out.push({ name: 'd_rose_window', pc: roseWindow(), mirror: false });
  out.push({ name: 'd_stone_pillar', pc: stonePillar(), mirror: false });
  out.push({ name: 'd_brazier_stand', pc: brazierStand(), mirror: false });
  return out;
}
