// ============================================================================
// Art of R-38 Alchemist's Cellar, drawn in code (pixel-art): Flask Slime,
// Homunculus, Fume Bat, Mortar Golem, the Grand Alembic, Transmute Flask,
// the Star Elixir quest item, and decoration (Alchemy Shelf, Copper Still,
// Book Stack).
// ============================================================================

import { hex, PixelCanvas } from './pixels';
import { PAL } from './palette';
import type { ClockSprite } from './clockArt';

const K = PAL.k;
const WHITE = hex('#ffffff');
const MINT = hex('#34d399');
const MINT_L = hex('#a7f3d0');
const EMERALD = hex('#059669');
const VIOLET = hex('#a855f7');
const VIOLET_L = hex('#d8b4fe');
const COPPER = hex('#d97706');
const COPPER_L = hex('#fbbf24');
const COPPER_D = hex('#78350f');
const CORK = hex('#c28e5a');
const CLAY = hex('#a8a29e');
const CLAY_D = hex('#57534e');
const BLACK = hex('#1c1917');

/** Flask Slime: bouncy emerald slime topped with a wooden cork */
function flaskSlime(frame: number): PixelCanvas {
  const pc = new PixelCanvas(14, 13);
  const sq = frame === 1 ? 1 : 0;
  pc.rect(5, 1 + sq, 4, 3, CORK);
  pc.rect(2, 4 + sq, 10, 8 - sq, MINT);
  pc.rect(3, 5 + sq, 3, 2, MINT_L);
  pc.set(5, 7 + sq, BLACK);
  pc.set(9, 7 + sq, BLACK);
  pc.outline(K);
  return pc;
}

/** Little Homunculus: hooded clay helper scurrying with a brass spoon */
function homunculus(frame: number): PixelCanvas {
  const pc = new PixelCanvas(13, 14);
  const step = frame === 1 ? 1 : 0;
  pc.rect(3, 2, 7, 5, VIOLET);
  pc.rect(4, 4, 5, 3, BLACK);
  pc.set(5, 5, COPPER_L);
  pc.set(8, 5, COPPER_L);
  pc.rect(3, 7, 7, 5, CLAY);
  pc.line(10, 6, 12, 9, COPPER_L);
  pc.rect(4 + step, 12, 2, 2, CLAY_D);
  pc.rect(8 - step, 12, 2, 2, CLAY_D);
  pc.outline(K);
  return pc;
}

/** Fume Bat: smoky violet wisp with fluttering wings */
function fumeBat(frame: number): PixelCanvas {
  const pc = new PixelCanvas(15, 11);
  const wy = frame === 0 ? 1 : 4;
  pc.line(1, wy, 5, 5, VIOLET);
  pc.line(2, wy + 1, 5, 6, VIOLET_L);
  pc.line(13, wy, 9, 5, VIOLET);
  pc.line(12, wy + 1, 9, 6, VIOLET_L);
  pc.disc(7, 5, 3, VIOLET);
  pc.set(6, 5, MINT_L);
  pc.set(8, 5, MINT_L);
  pc.outline(K);
  return pc;
}

/** Mortar Golem: heavy stone apothecary mortar-walker */
function mortarGolem(frame: number): PixelCanvas {
  const pc = new PixelCanvas(16, 14);
  const step = frame === 1 ? 1 : 0;
  pc.line(10, 1, 13, 5, CLAY_D);
  pc.rect(2, 4, 12, 7, CLAY);
  pc.rect(3, 4, 10, 2, MINT);
  pc.set(5, 7, BLACK);
  pc.set(10, 7, BLACK);
  pc.rect(3 + step, 11, 3, 2, CLAY_D);
  pc.rect(10 - step, 11, 3, 2, CLAY_D);
  pc.outline(K);
  return pc;
}

/** Grand Alembic: walking copper potion still. 0/1 stride, 2 bubble, 3 foamed dizzy, 4 hurt */
function grandAlembic(frame: number): PixelCanvas {
  const pc = new PixelCanvas(36, 30);
  const hurt = frame === 4;
  const dizzy = frame === 3;
  const body = hurt ? hex('#fca5a5') : COPPER;
  const down = dizzy ? 3 : 0;
  // Glass bubbling dome on top (overflowing with emerald foam when dizzy!)
  pc.disc(18, 9 + down, 7, dizzy ? MINT_L : VIOLET_L);
  pc.disc(18, 10 + down, 5, dizzy ? MINT : VIOLET);
  pc.set(15, 7 + down, WHITE);
  if (dizzy) {
    for (const [bx, by] of [[10, 11], [14, 7], [22, 8], [26, 12]]) {
      pc.disc(bx, by, 2, MINT_L);
    }
  }
  // Copper boiler belly + coiled spout
  pc.rect(8, 14 + down, 20, 11, body);
  pc.rect(9, 14 + down, 18, 2, COPPER_L);
  pc.line(27, 15 + down, 33, 10 + down, COPPER_L);
  pc.line(27, 16 + down, 33, 11 + down, COPPER_D);
  // Gauge eyes
  pc.rect(13, 17 + down, 4, 4, WHITE);
  pc.rect(20, 17 + down, 4, 4, WHITE);
  pc.set(15, 19 + down, dizzy ? EMERALD : BLACK);
  pc.set(22, 19 + down, dizzy ? EMERALD : BLACK);
  // Copper legs
  const step = frame === 1 ? 1 : 0;
  pc.rect(10 + step, 25 + down, 4, 4 - Math.min(3, down), COPPER_D);
  pc.rect(22 - step, 25 + down, 4, 4 - Math.min(3, down), COPPER_D);
  pc.outline(K);
  return pc;
}

/** Flying Transmute Flask */
function transmuteFlask(): PixelCanvas {
  const pc = new PixelCanvas(10, 11);
  pc.rect(4, 1, 2, 2, CORK);
  pc.disc(5, 6, 4, MINT);
  pc.set(4, 5, WHITE);
  pc.set(6, 7, COPPER_L);
  pc.outline(K);
  return pc;
}

/** Quest item: The Star Elixir */
function starElixir(): PixelCanvas {
  const pc = new PixelCanvas(11, 13);
  pc.rect(4, 1, 3, 2, CORK);
  pc.rect(3, 3, 5, 2, WHITE);
  pc.disc(5, 8, 4, VIOLET);
  pc.disc(5, 8, 2, COPPER_L);
  pc.set(4, 7, WHITE);
  pc.outline(K);
  return pc;
}

/** Alchemy Shelf decor */
function alchemyShelf(): PixelCanvas {
  const pc = new PixelCanvas(24, 30);
  pc.rect(2, 2, 20, 26, COPPER_D);
  pc.rect(4, 4, 16, 6, BLACK);
  pc.rect(4, 12, 16, 6, BLACK);
  pc.rect(4, 20, 16, 6, BLACK);
  // Little bottles
  pc.rect(6, 6, 3, 4, MINT);
  pc.rect(11, 5, 3, 5, VIOLET);
  pc.rect(16, 6, 3, 4, COPPER_L);
  pc.rect(7, 14, 3, 4, VIOLET_L);
  pc.rect(13, 13, 4, 5, MINT_L);
  pc.rect(6, 22, 4, 4, COPPER);
  pc.rect(13, 22, 4, 4, EMERALD);
  pc.outline(K);
  return pc;
}

/** Copper Still decor */
function copperStill(): PixelCanvas {
  const pc = new PixelCanvas(22, 28);
  pc.disc(10, 18, 7, COPPER);
  pc.rect(7, 8, 6, 6, COPPER_L);
  pc.line(12, 9, 19, 13, COPPER_L);
  pc.rect(17, 14, 3, 12, MINT);
  pc.rect(5, 25, 10, 3, CLAY_D);
  pc.outline(K);
  return pc;
}

/** Book Stack decor */
function bookStack(): PixelCanvas {
  const pc = new PixelCanvas(16, 14);
  pc.rect(2, 9, 12, 4, VIOLET);
  pc.rect(3, 5, 10, 4, EMERALD);
  pc.rect(4, 2, 8, 3, COPPER);
  pc.rect(5, 6, 6, 1, COPPER_L);
  pc.outline(K);
  return pc;
}

export function buildAlchemyArt(): ClockSprite[] {
  const out: ClockSprite[] = [];
  for (let f = 0; f < 2; f++) out.push({ name: `e_flask_slime${f}`, pc: flaskSlime(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_homunculus${f}`, pc: homunculus(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_fume_bat${f}`, pc: fumeBat(f), mirror: true });
  for (let f = 0; f < 2; f++) out.push({ name: `e_mortar_golem${f}`, pc: mortarGolem(f), mirror: true });
  for (let f = 0; f < 5; f++) out.push({ name: `b_grand_alembic${f}`, pc: grandAlembic(f), mirror: true });
  out.push({ name: 'o_transmute_flask', pc: transmuteFlask(), mirror: false });
  out.push({ name: 'o_quest_elixir', pc: starElixir(), mirror: false });
  out.push({ name: 'd_alchemy_shelf', pc: alchemyShelf(), mirror: false });
  out.push({ name: 'd_copper_still', pc: copperStill(), mirror: false });
  out.push({ name: 'd_book_stack', pc: bookStack(), mirror: false });
  return out;
}
