// ============================================================================
// Tiles of BEYOND THE MAP (R-39 to R-41). The three realms share the engine's
// `REALM_*` and `LOCK*` tiles, and each one draws them its own way:
// `t_<realm>_top_0/1`, `_wall_0/1`, `_sea_0/1`, `_lock`, `_lock_lit`, `_gate`,
// and the back walls `bg_<realm>` and `bg_<realm>_alt`.
// ============================================================================

import { ball, DARK, limb, oval, WHITE } from './beyondArt';
import { hash2, hex, mix, PixelCanvas, shade, type RGBA } from './pixels';

const S = 16;

type Add = (name: string, pc: PixelCanvas) => void;

function fillAll(pc: PixelCanvas, at: (x: number, y: number) => RGBA): void {
  for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) pc.set(x, y, at(x, y));
}

/** Knitting: rows of little Vs, four pixels wide, that repeat every tile */
function knitAt(x: number, y: number, c: RGBA): RGBA {
  const k = x % 4;
  const v = (y + (k < 2 ? 4 - k : k + 1)) % 4;
  return v === 0 ? shade(c, 0.72) : v === 1 ? shade(c, 1.14) : c;
}

function yarnTiles(add: Add): void {
  const WALL = hex('#b8607c');
  const BAND = hex('#e9a7a0');
  const GRASS = hex('#5fc07a');
  const wallAt = (v: number) => (x: number, y: number): RGBA => knitAt(x, y, v === 1 && y >= 4 && y < 8 ? BAND : WALL);
  for (const v of [0, 1]) {
    const wall = new PixelCanvas(S, S);
    fillAll(wall, wallAt(v));
    add(`t_yarn_wall_${v}`, wall);
    const top = new PixelCanvas(S, S);
    fillAll(top, wallAt(0));
    // A thick green edge, knitted too, with loops hanging from it
    for (let y = 0; y < 7; y++) for (let x = 0; x < S; x++) top.set(x, y, knitAt(x, y, GRASS));
    top.rect(0, 0, S, 1, hex('#a4ecae'));
    for (let x = 0; x < S; x += 4) {
      top.rect(x, 7, 3, 1 + ((x / 4 + v) % 2), GRASS);
      top.set(x + 1, 8 + ((x / 4 + v) % 2), shade(GRASS, 0.66));
    }
    if (v === 1) {
      top.set(5, 2, WHITE);
      top.set(6, 3, hex('#fde047'));
      top.set(7, 2, WHITE);
    }
    add(`t_yarn_top_${v}`, top);
    // Dye: slow swirls
    const sea = new PixelCanvas(S, S);
    fillAll(sea, (x, y) => {
      const k = Math.sin((x + v * 4) * 0.785) * 1.6 + y;
      return k < 1.5 ? hex('#d8c4ff') : k % 7 < 1.6 ? hex('#9a7bf0') : hex('#6a48d4');
    });
    add(`t_yarn_sea_${v}`, sea);
  }
  const dye = new PixelCanvas(S, S);
  fillAll(dye, (x, y) => (Math.floor(Math.sin(x * 0.785) * 1.6 + y + 16) % 8 < 1 ? hex('#5a3cc0') : hex('#4c30a8')));
  add('t_yarn_sea_deep', dye);
  // Thread knob: a big button hanging from its thread
  for (const lit of [false, true]) {
    const pc = new PixelCanvas(S, S);
    const c = lit ? hex('#5fd38a') : hex('#f5c542');
    pc.rect(7, 0, 2, lit ? 5 : 3, hex('#fff1dc'));
    ball(pc, 7.5, lit ? 9.5 : 8, 5, 5, c);
    for (const [x, y] of [[6, 7], [9, 7], [6, 10], [9, 10]]) pc.set(x, y + (lit ? 1 : 0), DARK);
    pc.outline(hex('#3b1f2e'));
    add(lit ? 't_yarn_lock_lit' : 't_yarn_lock', pc);
  }
  // Gate: a zip
  const gate = new PixelCanvas(S, S);
  fillAll(gate, (x, y) => (x < 5 || x > 10 ? knitAt(x, y, hex('#7d5bb8')) : hex('#3b2a5a')));
  for (let y = 0; y < S; y += 2) gate.rect(y % 4 ? 5 : 8, y, 3, 1, hex('#e2e8f0'));
  add('t_yarn_gate', gate);
  // Your stitches: a bridge of needles and wool
  const knit = new PixelCanvas(S, S);
  for (let y = 0; y < 6; y++) for (let x = 0; x < S; x++) knit.set(x, y, knitAt(x, y, hex('#ff8a5c')));
  knit.rect(0, 0, S, 1, hex('#ffd2b0'));
  knit.rect(0, 6, S, 1, hex('#8c3b22'));
  for (let x = 1; x < S; x += 4) knit.rect(x, 7, 2, 2, hex('#e06a3e'));
  add('t_knit', knit);
  // Your scarf, hanging
  const scarf = new PixelCanvas(S, S);
  for (let y = 0; y < S; y++) for (let x = 4; x < 12; x++) scarf.set(x, y, knitAt(x, y, y % 8 < 4 ? hex('#ff5d6c') : hex('#fff1dc')));
  scarf.rect(3, 0, 1, S, hex('#7a2230'));
  scarf.rect(12, 0, 1, S, hex('#7a2230'));
  add('t_scarf', scarf);
  // Its last piece, with a fringe
  const end = new PixelCanvas(S, S);
  end.blit(scarf, 0, 0);
  for (let y = 11; y < S; y++) for (let x = 0; x < S; x++) if (y > 14 || x % 2 === 1 || x < 4 || x > 11) end.clear(x, y);
  add('t_scarf_end', end);
  const peg = new PixelCanvas(S, S);
  oval(peg, 7.5, 3, 5, 2, hex('#8a5a34'));
  peg.rect(6, 3, 4, 8, hex('#c98a4a'));
  peg.rect(6, 3, 1, 8, hex('#f0b46a'));
  ball(peg, 7.5, 11, 3, 2.6, hex('#e0a15c'));
  peg.outline(hex('#3b2414'));
  add('t_peg', peg);
  // Loose knitting: big open stitches with a thread coming out
  const loose = new PixelCanvas(S, S);
  fillAll(loose, (x, y) => {
    const k = (Math.abs((x % 8) - 3.5) + y) % 6;
    return k < 1.2 ? hex('#8a5f1c') : k < 3.2 ? hex('#ffe08a') : hex('#eebb4d');
  });
  loose.line(12, 3, 14, 6, WHITE);
  loose.line(14, 6, 12, 9, WHITE);
  loose.line(12, 9, 13, 12, WHITE);
  add('t_loose', loose);
  // Back walls: patchwork seen from inside
  for (const alt of [false, true]) {
    const bg = new PixelCanvas(S, S);
    fillAll(bg, (x, y) => mix(knitAt(x, y, hex(alt ? '#4d3a5e' : '#55375a')), hex('#2c1c34'), 0.35));
    if (alt) {
      bg.rect(3, 3, 10, 10, hex('#6b4a5a'));
      for (let k = 4; k < 12; k += 2) {
        for (const [x, y] of [[k, 3], [k, 12], [3, k], [12, k]]) bg.set(x, y, hex('#c9a8a0'));
      }
    }
    add(alt ? 'bg_yarn_alt' : 'bg_yarn', bg);
  }
}

function postTiles(add: Add): void {
  const BRICK = hex('#b1503f');
  const MORTAR = hex('#e2bfa0');
  for (const v of [0, 1]) {
    const wall = new PixelCanvas(S, S);
    fillAll(wall, (x, y) => {
      const row = Math.floor(y / 4);
      const xx = x + (row % 2) * 4;
      if (y % 4 === 3 || xx % 8 === 7) return shade(MORTAR, 0.72);
      const c = shade(BRICK, 0.9 + hash2(Math.floor(xx / 8) % 2, row, 311 + v * 7) * 0.26);
      return y % 4 === 0 ? shade(c, 1.14) : c;
    });
    add(`t_post_wall_${v}`, wall);
    // Polished boards with a brass edge
    const top = new PixelCanvas(S, S);
    top.blit(wall, 0, 0);
    top.rect(0, 0, S, 7, hex('#c58b52'));
    top.rect(0, 0, S, 1, hex('#ffe6a8'));
    top.rect(0, 1, S, 1, hex('#e2b04a'));
    top.rect(0, 6, S, 1, hex('#6e4526'));
    top.rect(v === 0 ? 5 : 11, 2, 1, 4, hex('#8a5a34'));
    for (let x = 0; x < S; x++) if (hash2(x, v, 317) > 0.72) top.set(x, 4, hex('#a8713e'));
    add(`t_post_top_${v}`, top);
    // Glue: thick, with slow bubbles
    const sea = new PixelCanvas(S, S);
    fillAll(sea, (_, y) => (y < 2 ? hex('#ffffff') : y < 4 ? hex('#fff3c9') : hex('#f0dc9a')));
    oval(sea, 4 + v * 5, 7, 2, 2, hex('#fff8df'));
    sea.set(3 + v * 5, 6, WHITE);
    oval(sea, 12 - v * 6, 12, 1.4, 1.4, hex('#fff8df'));
    sea.rect(2, 10 + v, 3, 1, hex('#d9bf72'));
    add(`t_post_sea_${v}`, sea);
  }
  const glue = new PixelCanvas(S, S);
  fillAll(glue, (x, y) => (hash2(x, y, 347) > 0.95 ? hex('#f0dc9a') : hex('#e4ca80')));
  add('t_post_sea_deep', glue);
  // Scale for parcels, set in the floor
  for (const lit of [false, true]) {
    const pc = new PixelCanvas(S, S);
    pc.rect(0, 0, S, S, hex('#59657a'));
    pc.rect(0, lit ? 2 : 0, S, 3, hex('#e2b04a'));
    pc.rect(0, lit ? 2 : 0, S, 1, hex('#ffe6a8'));
    pc.rect(1, 6, 14, 9, hex('#3a4456'));
    ball(pc, 7.5, 10.5, 4, 3.6, hex('#fdf3df'));
    pc.line(7, 11, lit ? 10 : 5, 9, lit ? hex('#1f9d55') : hex('#d6404a'));
    pc.rect(13, 7, 2, 2, lit ? hex('#4ade80') : hex('#d6404a'));
    add(lit ? 't_post_lock_lit' : 't_post_lock', pc);
  }
  const gate = new PixelCanvas(S, S);
  fillAll(gate, (_, y) => [hex('#d7dee8'), hex('#9aa5b5'), hex('#7a879a'), hex('#4b5668')][y % 4]);
  gate.rect(0, 0, 2, S, hex('#e2b04a'));
  gate.rect(14, 0, 2, S, hex('#a87a24'));
  add('t_post_gate', gate);
  // The mail slot, a brass mouth right through the wall
  const slot = new PixelCanvas(S, S);
  slot.rect(0, 0, S, S, hex('#e2b04a'));
  slot.rect(0, 0, S, 2, hex('#ffe6a8'));
  slot.rect(0, 13, S, 3, hex('#a87a24'));
  slot.rect(0, 5, S, 6, hex('#1f1720'));
  slot.rect(0, 5, S, 1, hex('#6e4526'));
  slot.rect(5, 6, 6, 3, WHITE);
  slot.set(9, 7, hex('#d6404a'));
  add('t_slot', slot);
  // Back walls: pigeonholes with letters, and plain panels
  for (const alt of [false, true]) {
    const bg = new PixelCanvas(S, S);
    fillAll(bg, (x) => (x % 8 === 0 ? hex('#33222c') : hash2(x, 3, 331) > 0.7 ? hex('#46303a') : hex('#402b35')));
    bg.rect(0, 15, S, 1, hex('#33222c'));
    if (alt) {
      for (const [x, y] of [[1, 1], [9, 1], [1, 9], [9, 9]]) {
        bg.rect(x, y, 6, 6, hex('#241820'));
        const n = Math.floor(hash2(x, y, 337) * 3) + 1;
        for (let k = 0; k < n; k++) bg.rect(x + 1 + k * 2, y + 2 + (k % 2), 1, 4 - (k % 2), k % 2 ? hex('#8f5a54') : hex('#a49a8c'));
      }
    }
    add(alt ? 'bg_post_alt' : 'bg_post', bg);
  }
}

function fossilTiles(add: Add): void {
  const SAND = hex('#dc9a5c');
  const strataAt = (v: number) => (x: number, y: number): RGBA => {
    const yy = (y + Math.round(Math.sin(x * 0.393) * 1)) & 15;
    const c = yy < 4 ? SAND : yy < 7 ? shade(SAND, 0.86) : yy < 12 ? hex('#cc8248') : hex('#b86f3d');
    return hash2(x, y, 401 + v) > 0.93 ? shade(c, 1.16) : hash2(x, y, 409 + v) < 0.06 ? shade(c, 0.82) : c;
  };
  for (const v of [0, 1]) {
    const wall = new PixelCanvas(S, S);
    fillAll(wall, strataAt(v));
    add(`t_fossil_wall_${v}`, wall);
    const top = new PixelCanvas(S, S);
    fillAll(top, strataAt(0));
    top.rect(0, 0, S, 4, hex('#6cbf5a'));
    top.rect(0, 0, S, 1, hex('#b8ec8c'));
    for (let x = 0; x < S; x++) {
      const n = Math.floor(hash2(x, v, 419) * 3);
      top.rect(x, 4, 1, n, hex('#4c9a4a'));
    }
    if (v === 1) {
      // A little bone sticks out
      limb(top, 5, 10, 10, 9, 1, hex('#f1e7cf'));
      for (const [x, y] of [[4, 9], [4, 11], [11, 8], [11, 10]]) top.set(x, y, hex('#f1e7cf'));
    }
    add(`t_fossil_top_${v}`, top);
    const sea = new PixelCanvas(S, S);
    fillAll(sea, (x, y) => {
      const k = Math.sin((x + v * 3) * 0.393) * 1.4 + y;
      return k < 1.4 ? hex('#8d7aa6') : k < 3 ? hex('#4a3a58') : hash2(x, y, 431) > 0.95 ? hex('#3f3150') : hex('#241a2e');
    });
    oval(sea, v ? 11 : 4, 8, 2.4, 1.6, hex('#4a3a58'));
    sea.set(v ? 10 : 3, 7, hex('#b8a6d0'));
    add(`t_fossil_sea_${v}`, sea);
  }
  const tar = new PixelCanvas(S, S);
  fillAll(tar, () => hex('#1c1424'));
  add('t_fossil_sea_deep', tar);
  // Rock seen when a wall holds a fossil
  const ammo = new PixelCanvas(S, S);
  fillAll(ammo, strataAt(0));
  for (let a = 0; a < 16; a += 0.08) {
    const r = 0.5 + a * 0.36;
    if (r > 5.4) break;
    ammo.set(Math.round(7.5 + Math.cos(a) * r), Math.round(7.5 + Math.sin(a) * r), hex('#f1e7cf'));
  }
  add('t_fossil_wall_shell', ammo);
  // Bone chime
  for (const lit of [false, true]) {
    const pc = new PixelCanvas(S, S);
    const b = lit ? hex('#ffe08a') : hex('#f1e7cf');
    pc.rect(1, 0, 14, 2, hex('#8a5f3c'));
    for (const [x, h] of [[3, 8], [7, 11], [11, 7]]) {
      const dx = lit ? 1 : 0;
      pc.rect(x + dx, 3, 2, h, b);
      pc.rect(x + dx - 1, 2 + h, 4, 2, b);
      pc.set(x + dx, 2, hex('#6b4a30'));
    }
    pc.outline(hex('#3b2414'));
    add(lit ? 't_fossil_lock_lit' : 't_fossil_lock', pc);
  }
  // Gate: a row of ribs
  const gate = new PixelCanvas(S, S);
  for (const x of [1, 6, 11]) {
    gate.rect(x, 0, 4, S, hex('#e6d8b6'));
    gate.rect(x, 0, 1, S, hex('#fffaf0'));
    gate.rect(x + 3, 0, 1, S, hex('#a89468'));
  }
  gate.rect(0, 7, S, 2, hex('#c3b38f'));
  add('t_fossil_gate', gate);
  // Boulder: two tiles by two, `t_boulder_<column><row>`
  const rock = new PixelCanvas(S * 2, S * 2);
  ball(rock, 15.5, 15.5, 15, 15, hex('#a8876c'));
  for (const [x, y, r] of [[8, 20, 2], [20, 9, 3], [24, 22, 2], [13, 13, 1.4]]) oval(rock, x, y, r, r * 0.8, hex('#8a6a52'));
  for (const [x0, y0, x1, y1] of [[17, 14, 22, 19], [22, 19, 20, 26], [17, 14, 12, 18], [22, 19, 28, 17]]) rock.line(x0, y0, x1, y1, hex('#5a4030'));
  rock.outline(hex('#3b2414'));
  for (let q = 0; q < 4; q++) {
    const piece = new PixelCanvas(S, S);
    fillAll(piece, (x, y) => rock.get(x + (q % 2) * S, y + Math.floor(q / 2) * S));
    add(`t_boulder_${q % 2}${Math.floor(q / 2)}`, piece);
  }
  // Back walls of the caves: dark strata, now and then with a shell
  for (const alt of [false, true]) {
    const bg = new PixelCanvas(S, S);
    const at = strataAt(1);
    fillAll(bg, (x, y) => mix(at(x, y), hex('#24161e'), 0.72));
    if (alt) {
      for (let a = 0; a < 14; a += 0.1) {
        const r = 0.5 + a * 0.34;
        if (r > 4.6) break;
        bg.set(Math.round(7.5 + Math.cos(a) * r), Math.round(7.5 + Math.sin(a) * r), hex('#8a6a4c'));
      }
    }
    add(alt ? 'bg_fossil_alt' : 'bg_fossil', bg);
  }
}

export function buildBeyondTiles(add: Add): void {
  yarnTiles(add);
  postTiles(add);
  fossilTiles(add);
}
