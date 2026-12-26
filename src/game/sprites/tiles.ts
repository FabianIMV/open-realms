// ============================================================================
// Texturas de tiles 16x16 generadas por código (deterministas, con variantes).
// ============================================================================

import { hash2, hex, mix, PixelCanvas, shade, type RGBA } from './pixels';
import { buildBeyondTiles } from './beyondTiles';
import { GIFT_COLORS as GIFT_TILE_COLORS } from './globeArt';

const S = 16;

function canvas(): PixelCanvas {
  return new PixelCanvas(S, S);
}

/** Celdas tipo Voronoi para piedra/roca adoquinada. */
function cobble(pc: PixelCanvas, seed: number, base: RGBA, seam: RGBA, light: RGBA, cells = 4, y0 = 0): void {
  const pts: Array<[number, number]> = [];
  for (let i = 0; i < cells; i++) {
    pts.push([hash2(i, 1, seed) * S, y0 + hash2(i, 2, seed) * (S - y0)]);
  }
  // Puntos espejo para que la textura "encaje" en los bordes
  const all: Array<[number, number, number]> = [];
  pts.forEach(([x, y], i) => {
    for (const ox of [-S, 0, S]) for (const oy of [-S, 0, S]) all.push([x + ox, y + oy, i]);
  });
  for (let y = y0; y < S; y++) {
    for (let x = 0; x < S; x++) {
      let d1 = 1e9;
      let d2 = 1e9;
      let id = 0;
      let cx = 0;
      let cy = 0;
      for (const [px, py, i] of all) {
        const d = (px - x) ** 2 + (py - y) ** 2;
        if (d < d1) {
          d2 = d1;
          d1 = d;
          id = i;
          cx = px;
          cy = py;
        } else if (d < d2) d2 = d;
      }
      const edge = Math.sqrt(d2) - Math.sqrt(d1);
      let c = shade(base, 0.92 + hash2(id, 7, seed) * 0.16);
      if (edge < 1.1) c = seam;
      else if (x < cx - 1.5 && y < cy - 1.5 && edge > 2) c = mix(c, light, 0.35);
      else if (hash2(x, y, seed + 3) > 0.93) c = shade(c, 0.85);
      pc.set(x, y, c);
    }
  }
}

function speckle(pc: PixelCanvas, seed: number, base: RGBA, dark: RGBA, light: RGBA, pd: number, pl: number, y0 = 0): void {
  for (let y = y0; y < S; y++) {
    for (let x = 0; x < S; x++) {
      const n = hash2(x, y, seed);
      pc.set(x, y, n < pd ? dark : n > 1 - pl ? light : base);
    }
  }
}

const C = {
  dirt: hex('#8b5a2b'),
  dirtD: hex('#64401e'),
  dirtL: hex('#a8743f'),
  pebble: hex('#9aa0a6'),
  grass: hex('#4cc45a'),
  grassD: hex('#2f8f3e'),
  grassL: hex('#a6f08a'),
  stone: hex('#7b8494'),
  stoneSeam: hex('#3e4452'),
  stoneL: hex('#b7c0cf'),
  bed: hex('#2b2f3d'),
  bedSeam: hex('#14161e'),
  bedL: hex('#4a4f63'),
  gold: hex('#ffd84d'),
  goldD: hex('#c98a12'),
  violet: hex('#3a2156'),
  violetD: hex('#24123a'),
  crys: hex('#b77cff'),
  crysL: hex('#f0dcff'),
  crysD: hex('#7a3fd0'),
  wood: hex('#9a5b2e'),
  woodD: hex('#5e3417'),
  woodL: hex('#c27a2c'),
  plank: hex('#c98a4a'),
  plankD: hex('#8a5426'),
  plankL: hex('#f0b46a'),
  rock: hex('#6a5a80'),
  rockSeam: hex('#3b3050'),
  rockL: hex('#9a8ab4'),
  sand: hex('#e9c48f'),
  sandD: hex('#c99a5f'),
  sandL: hex('#fff0c8'),
  metal: hex('#4b5a73'),
  metalL: hex('#8a9ab3'),
  metalD: hex('#252d3c'),
  coral: hex('#d9467a'),
  coralD: hex('#8e1f4d'),
  coralL: hex('#ff9bbd'),
  brick: hex('#a0583a'),
  brickD: hex('#6b3424'),
  brickL: hex('#c97a52'),
  mortar: hex('#4a2a20'),
  moss: hex('#5fae4a'),
  cap: hex('#e8433f'),
  capD: hex('#a3202a'),
  capL: hex('#ff8f7a'),
  gill: hex('#ffe2c0'),
  leaf: hex('#3fa64a'),
  leafD: hex('#22703a'),
  leafL: hex('#8fe07a'),
  white: hex('#ffffff'),
};

export interface TileArt {
  name: string;
  pc: PixelCanvas;
}

export function buildTileArt(): TileArt[] {
  const out: TileArt[] = [];
  const add = (name: string, pc: PixelCanvas) => out.push({ name, pc });

  // DIRT x3
  for (let v = 0; v < 3; v++) {
    const pc = canvas();
    speckle(pc, 11 + v, C.dirt, C.dirtD, C.dirtL, 0.12, 0.08);
    for (let k = 0; k < 2; k++) {
      const px = Math.floor(hash2(k, v, 91) * 13);
      const py = Math.floor(hash2(v, k, 92) * 14);
      pc.set(px, py, C.pebble);
      pc.set(px + 1, py, shade(C.pebble, 0.8));
    }
    add(`t_dirt_${v}`, pc);
  }
  // GRASS (superficie) x2
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    speckle(pc, 21 + v, C.dirt, C.dirtD, C.dirtL, 0.12, 0.08);
    for (let x = 0; x < S; x++) {
      const depth = 3 + Math.floor(hash2(x, v, 5) * 3);
      for (let y = 0; y < depth; y++) {
        const c = y === 0 ? (hash2(x, 0, 6 + v) > 0.6 ? C.grassL : C.grass) : y === depth - 1 ? C.grassD : C.grass;
        pc.set(x, y, c);
      }
    }
    add(`t_grass_${v}`, pc);
  }
  // STONE x2, BEDROCK, CRACKED
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    cobble(pc, 31 + v, C.stone, C.stoneSeam, C.stoneL, 4);
    add(`t_stone_${v}`, pc);
  }
  {
    const pc = canvas();
    cobble(pc, 41, C.bed, C.bedSeam, C.bedL, 5);
    add('t_bedrock', pc);
  }
  {
    const pc = canvas();
    cobble(pc, 33, shade(C.stone, 1.08), C.stoneSeam, C.stoneL, 3);
    // Grieta en zigzag bien visible
    let x = 3;
    for (let y = 0; y < S; y++) {
      pc.set(x, y, hex('#141022'));
      pc.set(x + 1, y, shade(C.stone, 0.6));
      if (y % 3 === 2) x += hash2(y, 0, 77) > 0.5 ? 2 : -1;
      x = Math.max(1, Math.min(13, x));
    }
    for (let y = 5; y < 10; y++) pc.set(10 + (y % 2), y, hex('#141022'));
    add('t_cracked', pc);
  }
  // ORE
  {
    const pc = canvas();
    cobble(pc, 51, C.stone, C.stoneSeam, C.stoneL, 4);
    for (const [cx, cy] of [
      [4, 4],
      [11, 9],
      [5, 12],
    ]) {
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) if (Math.abs(dx) + Math.abs(dy) < 2) pc.set(cx + dx, cy + dy, dy > 0 || dx > 0 ? C.goldD : C.gold);
      pc.set(cx - 1, cy - 1, C.white);
    }
    add('t_ore', pc);
  }
  // CRYSTAL
  {
    const pc = canvas();
    speckle(pc, 61, C.violet, C.violetD, shade(C.violet, 1.3), 0.15, 0.06);
    const shards: Array<[number, number, number]> = [
      [3, 13, 6],
      [8, 14, 9],
      [12, 12, 5],
    ];
    for (const [bx, by, hgt] of shards) {
      for (let i = 0; i < hgt; i++) {
        const w = Math.max(1, 2 - Math.floor(i / 3));
        for (let k = 0; k < w; k++) pc.set(bx + k + Math.floor(i / 3), by - i, k === 0 ? C.crysL : i % 2 ? C.crys : C.crysD);
      }
    }
    add('t_crystal', pc);
  }
  // ROOT (corteza / madera de barco)
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const grain = Math.sin(x * 1.7 + Math.sin(y * 0.6) * 1.2);
        let c = grain > 0.55 ? C.woodL : grain < -0.6 ? C.woodD : C.wood;
        if (hash2(x, y, 71) > 0.95) c = C.woodD;
        pc.set(x, y, c);
      }
    }
    pc.set(9, 6, C.woodD);
    pc.set(10, 6, C.woodD);
    pc.set(9, 7, C.woodD);
    add('t_root', pc);
  }
  // ROCK (islas) x2
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    cobble(pc, 81 + v, C.rock, C.rockSeam, C.rockL, 3);
    add(`t_rock_${v}`, pc);
  }
  // SAND (playa)
  {
    const pc = canvas();
    speckle(pc, 91, C.sand, C.sandD, C.sandL, 0.1, 0.1);
    for (let x = 0; x < S; x++) pc.set(x, 0, C.sandL);
    add('t_sand', pc);
  }
  // METAL
  {
    const pc = canvas();
    pc.rect(0, 0, S, S, C.metal);
    pc.rect(0, 0, S, 1, C.metalL);
    pc.rect(0, 0, 1, S, C.metalL);
    pc.rect(0, S - 1, S, 1, C.metalD);
    pc.rect(S - 1, 0, 1, S, C.metalD);
    for (let x = 2; x < S - 2; x++) if (hash2(x, 3, 101) > 0.7) pc.set(x, 8, shade(C.metal, 0.85));
    for (const [rx, ry] of [
      [3, 3],
      [12, 3],
      [3, 12],
      [12, 12],
    ]) {
      pc.set(rx, ry, C.metalL);
      pc.set(rx + 1, ry + 1, C.metalD);
    }
    add('t_metal', pc);
  }
  // PIPE (vertical)
  {
    const pc = canvas();
    const ramp = [hex('#1f5f4f'), hex('#2f8f6f'), hex('#5fd0a8'), hex('#2f8f6f'), hex('#1f5f4f')];
    for (let x = 0; x < S; x++) {
      const t = Math.floor((x / S) * ramp.length);
      for (let y = 0; y < S; y++) pc.set(x, y, ramp[Math.min(ramp.length - 1, t)]);
    }
    pc.rect(0, 0, S, 2, hex('#174a3e'));
    pc.rect(0, 2, S, 1, hex('#8af0c8'));
    add('t_pipe', pc);
  }
  // GLASS
  {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#a8f0ff', 110));
    pc.rect(0, 0, S, 1, hex('#e8fbff', 220));
    pc.rect(0, S - 1, S, 1, hex('#5ab8d0', 220));
    for (let i = 0; i < 6; i++) pc.set(3 + i, 10 - i, hex('#ffffff', 200));
    add('t_glass', pc);
  }
  // CORAL
  {
    const pc = canvas();
    cobble(pc, 111, C.coral, C.coralD, C.coralL, 4);
    for (const [hx, hy] of [
      [4, 5],
      [11, 10],
      [7, 13],
    ]) {
      pc.set(hx, hy, C.coralD);
      pc.set(hx + 1, hy, C.coralD);
    }
    add('t_coral', pc);
  }
  // BRICK (+ variante con musgo)
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    pc.rect(0, 0, S, S, C.mortar);
    for (let row = 0; row < 4; row++) {
      const off = row % 2 ? 4 : 0;
      for (let b = -1; b < 3; b++) {
        const bx = b * 8 + off;
        for (let y = row * 4; y < row * 4 + 3; y++) {
          for (let x = bx; x < bx + 7; x++) {
            if (x < 0 || x >= S) continue;
            let c = y === row * 4 ? C.brickL : y === row * 4 + 2 ? C.brickD : C.brick;
            if (hash2(x, y, 121) > 0.9) c = shade(c, 0.85);
            pc.set(x, y, c);
          }
        }
      }
    }
    if (v === 1) {
      for (let x = 0; x < S; x++) {
        if (hash2(x, 0, 131) > 0.35) pc.set(x, 0, C.moss);
        if (hash2(x, 1, 131) > 0.65) pc.set(x, 1, C.moss);
      }
    }
    add(`t_brick_${v}`, pc);
  }
  // MUSHROOM (sombrero rebotador)
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        pc.set(x, y, y < 10 ? (y < 2 ? C.capL : y > 7 ? C.capD : C.cap) : y === 10 ? hex('#c97a52') : C.gill);
      }
    }
    for (const [sx, sy] of [
      [3, 3],
      [10, 2],
      [7, 6],
      [13, 6],
    ]) {
      pc.rect(sx, sy, 2, 2, C.white);
    }
    for (let x = 1; x < S; x += 3) pc.set(x, 12 + (x % 2), shade(C.gill, 0.8));
    add('t_mushroom', pc);
  }
  // LEAVES (follaje, plataforma)
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const n = hash2(x >> 1, y >> 1, 141);
        if (y > 12 && n > 0.55) continue;
        const c = y < 2 ? C.leafL : n > 0.75 ? C.leafL : n < 0.25 ? C.leafD : C.leaf;
        pc.set(x, y, c);
      }
    }
    add('t_leaves', pc);
  }
  // PLANK (plataforma de madera)
  {
    const pc = canvas();
    pc.rect(0, 0, S, 6, C.plank);
    pc.rect(0, 0, S, 1, C.plankL);
    pc.rect(0, 5, S, 1, C.plankD);
    pc.set(2, 2, C.plankD);
    pc.set(13, 2, C.plankD);
    pc.rect(7, 1, 1, 4, C.plankD);
    pc.rect(3, 6, 2, 3, C.plankD);
    pc.rect(11, 6, 2, 3, C.plankD);
    add('t_plank', pc);
  }
  // CLOUD (plataforma)
  {
    const pc = canvas();
    const W = hex('#ffffff');
    const g = hex('#d6e2f0');
    for (let x = 0; x < S; x++) {
      const top = 2 + Math.round(Math.sin(x * 0.8) * 1.5 + 1);
      for (let y = top; y < 10; y++) pc.set(x, y, y > 7 ? g : W);
    }
    add('t_cloud', pc);
  }
  // NIGHT_PLAT encendida / apagada
  for (const on of [true, false]) {
    const pc = canvas();
    const a = on ? 255 : 70;
    pc.rect(0, 1, S, 4, hex('#6b4a2a', a));
    pc.rect(0, 1, S, 1, hex('#9a6b3a', a));
    pc.rect(0, 4, S, 1, hex('#3a2614', a));
    if (on) {
      for (const fx of [2, 7, 12]) {
        pc.set(fx, 0, hex('#fff6a0'));
        pc.set(fx + 1, 0, hex('#ffd84d'));
        pc.set(fx, 6, hex('#ffd84d', 180));
      }
    }
    add(on ? 't_nightplat_on' : 't_nightplat_off', pc);
  }
  // VINE (enredadera / cadena en R-3)
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      const x = 7 + Math.round(Math.sin(y * 0.5) * 1.2);
      pc.set(x, y, C.grassD);
      pc.set(x + 1, y, C.grass);
      if (y % 5 === 1) {
        pc.set(x - 2, y, C.grass);
        pc.set(x - 1, y, C.grassL);
        pc.set(x - 2, y + 1, C.grassD);
      }
      if (y % 5 === 3) {
        pc.set(x + 2, y, C.grass);
        pc.set(x + 3, y, C.grassL);
        pc.set(x + 3, y + 1, C.grassD);
      }
    }
    add('t_vine', pc);
    const chain = canvas();
    for (let y = 0; y < S; y++) {
      const link = y % 6;
      if (link < 4) {
        chain.set(6, y, hex('#9aa6b8'));
        chain.set(9, y, hex('#5b6577'));
      }
      if (link === 0 || link === 3) for (let x = 6; x < 10; x++) chain.set(x, y, hex('#c9d2df'));
    }
    add('t_chain', chain);
  }
  // SPIKES
  {
    const pc = canvas();
    for (let i = 0; i < 4; i++) {
      const bx = i * 4;
      for (let y = 0; y < 8; y++) {
        const half = Math.floor(y / 4);
        for (let x = 2 - half; x <= 1 + half; x++) pc.set(bx + x, 8 + y, x <= 1 ? hex('#e2e8f0') : hex('#94a3b8'));
      }
    }
    add('t_spikes', pc);
  }
  // MAGNETS
  for (const [name, base, dark, symbol] of [
    ['t_magnet_red', hex('#e8433f'), hex('#a3202a'), '+'],
    ['t_magnet_blue', hex('#3f7be6'), hex('#24439c'), '-'],
  ] as Array<[string, RGBA, RGBA, string]>) {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#3c4a63'));
    pc.rect(1, 1, S - 2, S - 2, dark);
    pc.rect(2, 2, S - 4, S - 4, base);
    pc.rect(2, 2, S - 4, 1, shade(base, 1.35));
    pc.rect(5, 7, 6, 2, hex('#ffffff'));
    if (symbol === '+') pc.rect(7, 5, 2, 6, hex('#ffffff'));
    add(name, pc);
  }
  // WATER (2 cuadros) + superficie
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#2d8fd8', 120));
    for (let y = 2; y < S; y += 5) {
      for (let x = 0; x < S; x++) {
        if (Math.sin((x + f * 4 + y) * 0.7) > 0.7) pc.set(x, y, hex('#9fdcff', 110));
      }
    }
    add(`t_water_${f}`, pc);
    const top = canvas();
    top.rect(0, 0, S, S, hex('#2d8fd8', 120));
    for (let x = 0; x < S; x++) {
      const wave = Math.sin((x + f * 5) * 0.55) > 0.2 ? 0 : 1;
      top.set(x, wave, hex('#e8f8ff', 230));
      top.set(x, wave + 1, hex('#9fdcff', 170));
    }
    add(`t_water_top_${f}`, top);
  }
  // KELP (en agua)
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#2d8fd8', 120));
    for (let y = 0; y < S; y++) {
      const x = 7 + Math.round(Math.sin(y * 0.45 + f * 1.6) * 2);
      pc.set(x, y, hex('#2f8f3e'));
      pc.set(x + 1, y, hex('#4cc45a'));
      if (y % 6 === 2) pc.set(x + 2, y, hex('#a6f08a'));
    }
    add(`t_kelp_${f}`, pc);
  }
  // INK_SEA (2 cuadros) + superficie
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    speckle(pc, 151 + f, hex('#5a1466'), hex('#3a0a44'), hex('#9a2aa8'), 0.08, 0.06);
    add(`t_ink_${f}`, pc);
    const top = canvas();
    speckle(top, 161 + f, hex('#5a1466'), hex('#3a0a44'), hex('#9a2aa8'), 0.08, 0.06);
    for (let x = 0; x < S; x++) {
      const wave = Math.sin((x + f * 6) * 0.6) > 0 ? 0 : 1;
      for (let y = 0; y < wave; y++) top.clear(x, y);
      top.set(x, wave, hex('#e879f9'));
      top.set(x, wave + 1, hex('#c026d3'));
    }
    add(`t_ink_top_${f}`, top);
  }
  // Fondos de cueva / interiores (tiles de pared posterior)
  {
    const pc = canvas();
    speckle(pc, 171, hex('#4a3220'), hex('#33200f'), hex('#5e4430'), 0.16, 0.1);
    pc.rect(0, 15, 16, 1, hex('#33200f'));
    add('bg_cave', pc);
    // Cueva de hielo (R-7): azul profundo con vetas heladas
    const ice = canvas();
    speckle(ice, 181, hex('#1c3557'), hex('#132744'), hex('#27497a'), 0.16, 0.1);
    ice.line(2, 3, 6, 7, hex('#3a6aa3'));
    ice.line(10, 9, 13, 12, hex('#3a6aa3'));
    ice.set(12, 2, hex('#7cc7f2'));
    ice.rect(0, 15, 16, 1, hex('#132744'));
    // Galería volcánica (R-8): roca oscura con resplandor de magma
    const lava = canvas();
    speckle(lava, 191, hex('#2a1c22'), hex('#1a1014'), hex('#3a262c'), 0.16, 0.1);
    lava.set(4, 5, hex('#7a2a14'));
    lava.set(11, 11, hex('#7a2a14'));
    lava.set(12, 11, hex('#a83a14'));
    lava.rect(0, 15, 16, 1, hex('#1a1014'));
    add('bg_lavacave', lava);
    // Gruta de piedra (R-4 y huecos de islas): pizarra violeta oscura
    const stone = canvas();
    speckle(stone, 201, hex('#2c2840'), hex('#1e1a2e'), hex('#3a3552'), 0.16, 0.1);
    stone.line(3, 4, 7, 6, hex('#1a1628'));
    stone.line(9, 11, 13, 10, hex('#1a1628'));
    stone.set(12, 3, hex('#4a4466'));
    stone.rect(0, 15, 16, 1, hex('#1e1a2e'));
    add('bg_stonecave', stone);
    // Salones del palacio (R-9): papel tapiz índigo con rombos dorados
    const palace = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const d = Math.abs(x - 7.5) + Math.abs(y - 7.5);
        palace.set(x, y, d > 7 && d < 8.6 ? hex('#6b5a2a') : (x + y) % 2 === 0 ? hex('#251a48') : hex('#2a1e52'));
      }
    }
    palace.set(7, 7, hex('#8a6a2a'));
    palace.set(8, 8, hex('#8a6a2a'));
    palace.rect(0, 15, 16, 1, hex('#1a1236'));
    add('bg_palace', palace);
    // Fábrica de jabón y grutas (R-10): azulejos verde agua con una burbujita
    const soap = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const grout = x % 8 === 0 || y % 8 === 0;
        const odd = (Math.floor(x / 8) + Math.floor(y / 8)) % 2 === 1;
        soap.set(x, y, grout ? hex('#173a44') : odd ? hex('#24525e') : hex('#285a66'));
      }
    }
    soap.set(2, 2, hex('#3d7a86'));
    soap.set(10, 10, hex('#3d7a86'));
    for (const [x, y] of [[12, 3], [13, 4], [12, 5], [11, 4]]) soap.set(x, y, hex('#5fa9b5'));
    add('bg_soapcave', soap);
    // Bodegas y cuevas del bosque (R-11): tierra oscura con raíces y hongos
    // que brillan apenas
    const forest = canvas();
    speckle(forest, 281, hex('#1f1a2e'), hex('#151122'), hex('#2a2440'), 0.16, 0.1);
    forest.line(1, 3, 6, 6, hex('#2e2236'));
    forest.line(6, 6, 9, 5, hex('#2e2236'));
    forest.line(10, 12, 14, 14, hex('#2e2236'));
    forest.set(12, 4, hex('#5eead4', 150));
    forest.set(3, 11, hex('#fbbf24', 130));
    forest.set(4, 11, hex('#a16207', 130));
    forest.rect(0, 15, 16, 1, hex('#151122'));
    add('bg_forestcave', forest);
    // Hormiguero (R-12): tierra tibia con galerías y granitos de arena
    const ant = canvas();
    speckle(ant, 293, hex('#6b4a2e'), hex('#5a3d25'), hex('#7d5a3a'), 0.18, 0.12);
    ant.line(0, 4, 5, 3, hex('#4a3220'));
    ant.line(5, 3, 9, 6, hex('#4a3220'));
    ant.line(9, 11, 15, 12, hex('#4a3220'));
    ant.set(3, 9, hex('#e7cfa0'));
    ant.set(12, 5, hex('#e7cfa0'));
    ant.set(7, 14, hex('#c9a46a'));
    ant.rect(0, 15, 16, 1, hex('#4a3220'));
    add('bg_anthill', ant);
    add('bg_icecave', ice);
    const wood = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const plank = y % 8 === 7;
        wood.set(x, y, plank ? hex('#3a2010') : hash2(x, y, 177) > 0.85 ? hex('#4a2a14') : hex('#5a3418'));
      }
    }
    wood.set(3, 3, hex('#2a160a'));
    wood.set(12, 11, hex('#2a160a'));
    add('bg_wood', wood);
    // R-35 (3.49): the back wall of the Great Hive, six-sided cells in shade
    const comb = canvas();
    comb.rect(0, 0, S, S, hex('#8a4b12'));
    comb.rect(0, S / 2, S, S / 2, hex('#7f4410'));
    const seam = hex('#5f300a');
    const glow = hex('#a55d1a');
    for (const [ox, oy] of [[0, 0], [8, 8], [-8, 8], [0, 16]]) {
      // (a pointed cell, 16 wide, whose rows interlock)
      for (let k = 0; k <= 8; k++) {
        const y = oy - 4 + Math.floor(k / 2);
        for (const x of [ox + 8 - k, ox + 7 + k]) {
          if (x >= 0 && x < S && y >= 0 && y < S) comb.set(x, y, seam);
          if (x >= 0 && x < S && y + 1 >= 0 && y + 1 < S) comb.set(x, y + 1, glow);
        }
      }
      for (let y = oy; y < oy + 5; y++) {
        for (const x of [ox, ox + 15]) if (x >= 0 && x < S && y >= 0 && y < S) comb.set(x, y, seam);
      }
    }
    add('bg_combwall', comb);
    const pc2 = canvas();
    pc2.rect(0, 0, S, S, hex('#1e2633'));
    pc2.rect(0, 0, S, 1, hex('#2b3546'));
    pc2.rect(0, 0, 1, S, hex('#2b3546'));
    pc2.set(3, 3, hex('#3a465a'));
    pc2.set(12, 12, hex('#3a465a'));
    add('bg_metal', pc2);
  }
  // Bordes (sombras/brillos para dar volumen a los bloques)
  {
    const top = canvas();
    top.rect(0, 0, S, 1, hex('#ffffff', 70));
    add('edge_top', top);
    const bottom = canvas();
    bottom.rect(0, S - 2, S, 2, hex('#000000', 90));
    add('edge_bottom', bottom);
    const left = canvas();
    left.rect(0, 0, 1, S, hex('#000000', 70));
    add('edge_left', left);
    const right = canvas();
    right.rect(S - 1, 0, 1, S, hex('#000000', 90));
    add('edge_right', right);
  }
  // BUILT: caja de madera construida por el jugador (R-2)
  {
    const pc = canvas();
    const wood = hex('#c27a2c');
    const light = hex('#f2b04a');
    const dark = hex('#6b3a14');
    pc.rect(0, 0, S, S, wood);
    pc.rect(0, 0, S, 2, dark);
    pc.rect(0, S - 2, S, 2, dark);
    pc.rect(0, 0, 2, S, dark);
    pc.rect(S - 2, 0, 2, S, dark);
    pc.rect(2, 2, S - 4, 1, light);
    for (let i = 2; i < S - 2; i++) {
      pc.set(i, i, dark);
      pc.set(i + 1, i, dark);
    }
    pc.rect(2, 7, S - 4, 1, shade(wood, 0.82));
    for (const [nx, ny] of [
      [3, 3],
      [12, 3],
      [3, 12],
      [12, 12],
    ])
      pc.set(nx, ny, hex('#9aa6b8'));
    add('t_built', pc);
  }
  // Capas de pintura (azul, naranja, verde) con chorreado
  for (const [idx, base] of [
    [1, hex('#3b82f6')],
    [2, hex('#f97316')],
    [3, hex('#22c55e')],
  ] as Array<[number, RGBA]>) {
    const pc = canvas();
    const light = shade(base, 1.35);
    const dark = shade(base, 0.7);
    for (let x = 0; x < S; x++) {
      const drip = 3 + (hash2(x, idx, 181) > 0.75 ? Math.floor(hash2(x, 2, 182) * 6) : 0);
      for (let y = 0; y < drip; y++) pc.set(x, y, y === 0 ? light : y === drip - 1 ? dark : base);
    }
    for (let y = 3; y < S; y++) {
      pc.set(0, y, hash2(0, y, 183 + idx) > 0.3 ? base : dark);
      pc.set(S - 1, y, hash2(1, y, 184 + idx) > 0.3 ? base : dark);
    }
    pc.set(4, 1, hex('#ffffff', 200));
    add(`paint_${idx}`, pc);
  }
  // Mechones de pasto y flores sobre el césped
  {
    const tuft = new PixelCanvas(16, 6);
    for (const [x, h] of [
      [2, 3],
      [3, 5],
      [4, 2],
      [9, 4],
      [10, 3],
      [13, 5],
      [14, 3],
    ]) {
      for (let y = 6 - h; y < 6; y++) tuft.set(x, y, y === 6 - h ? C.grassL : C.grass);
    }
    add('tuft_0', tuft);
    const fl = new PixelCanvas(16, 6);
    fl.rect(4, 3, 1, 3, C.grassD);
    fl.set(3, 2, hex('#ff6f91'));
    fl.set(5, 2, hex('#ff6f91'));
    fl.set(4, 1, hex('#ff6f91'));
    fl.set(4, 2, hex('#ffd84d'));
    fl.rect(11, 2, 1, 4, C.grassD);
    fl.set(10, 1, hex('#ffffff'));
    fl.set(12, 1, hex('#ffffff'));
    fl.set(11, 0, hex('#ffffff'));
    fl.set(11, 1, hex('#ffd84d'));
    add('tuft_1', fl);
  }
  // ---- Ronda 5: Cumbres del Trueno ----
  // ANCHOR: anillo dorado para el gancho, con su soporte
  {
    const pc = canvas();
    const gold = hex('#ffd84d');
    const goldD = hex('#c98a12');
    const goldL = hex('#fff4c0');
    pc.rect(7, 0, 2, 4, hex('#5b6577'));
    pc.rect(5, 0, 6, 1, hex('#9aa6b8'));
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const d = Math.hypot(x - 7.5, y - 9.5);
        if (d >= 3.4 && d <= 5.6) pc.set(x, y, x + y < 16 ? goldL : x + y > 19 ? goldD : gold);
      }
    }
    pc.set(5, 6, hex('#ffffff'));
    add('t_anchor', pc);
  }
  // MARBLE x2: mármol blanco con vetas
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    cobble(pc, 201 + v, hex('#e8e4f0'), hex('#a9a3bd'), hex('#ffffff'), 3);
    for (let k = 0; k < 9; k++) {
      const x = Math.floor(hash2(k, v, 203) * S);
      const y = Math.floor(hash2(v, k, 204) * S);
      pc.set(x, y, hex('#c7c0da'));
      pc.set(Math.min(S - 1, x + 1), Math.min(S - 1, y + 1), hex('#c7c0da'));
    }
    add(`t_marble_${v}`, pc);
  }
  // MIRROR x2 (R-9): panel de azogue con marco dorado. El cuadro 1 lleva un
  // destello que recorre el vidrio en diagonal.
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const t = (x + y) / (2 * S);
        pc.set(x, y, mix(hex('#e4ecff'), hex('#7e8fc4'), t));
      }
    }
    // Reflejos suaves en diagonal
    for (let i = 0; i < S; i++) {
      pc.set(i, S - 1 - i - 6, hex('#ffffff', 150));
      pc.set(i, S - 1 - i - 4, hex('#f4f8ff', 90));
    }
    if (f === 1) {
      for (let i = 0; i < S; i++) {
        pc.set(i, S - 1 - i + 2, hex('#ffffff', 230));
        pc.set(i, S - 1 - i + 3, hex('#ffffff', 160));
      }
      pc.set(4, 4, hex('#ffffff'));
      pc.set(3, 4, hex('#ffffff', 180));
      pc.set(5, 4, hex('#ffffff', 180));
      pc.set(4, 3, hex('#ffffff', 180));
      pc.set(4, 5, hex('#ffffff', 180));
    }
    // Marco dorado con bisel
    pc.rect(0, 0, S, 1, hex('#fff1a8'));
    pc.rect(0, 0, 1, S, hex('#f6d060'));
    pc.rect(0, S - 1, S, 1, hex('#a8741a'));
    pc.rect(S - 1, 0, 1, S, hex('#c88a1e'));
    pc.set(0, 0, hex('#ffffff'));
    add(`t_mirror_${f}`, pc);
  }
  // SOAP x2 (R-10): pastilla de jabón rosada y resbalosa, con brillo húmedo
  // arriba y burbujitas pegadas en la superficie
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const t = (y + (x % 4 === 0 ? 1 : 0)) / S;
        pc.set(x, y, mix(hex('#ffd6ea'), hex('#e58bb8'), t));
      }
    }
    pc.rect(0, 0, S, 1, hex('#fff6fb'));
    pc.rect(1, 1, S - 2, 1, hex('#ffe9f4'));
    pc.rect(2, 3, 5, 1, hex('#ffffff', 200));
    pc.rect(2, 4, 2, 1, hex('#ffffff', 140));
    pc.rect(0, S - 1, S, 1, hex('#b85a8c'));
    pc.rect(S - 1, 0, 1, S, hex('#cf6fa1'));
    // Burbujitas de espuma
    const foam: Array<[number, number, number]> = v ? [[11, 6, 1.6], [5, 10, 1.2], [9, 12, 0.9]] : [[4, 8, 1.5], [11, 11, 1.2], [12, 5, 0.9]];
    for (const [cx, cy, r] of foam) {
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const d = Math.hypot(x - cx, y - cy);
          if (d <= r + 0.5 && d > r - 0.6) pc.set(x, y, hex('#fff4fa'));
        }
      }
      pc.set(Math.round(cx - r * 0.5), Math.round(cy - r * 0.5), hex('#ffffff'));
    }
    add(`t_soap_${v}`, pc);
  }
  // VENT x3 (R-10): burbujero de piedra con boca oscura; las burbujitas suben
  // por la boca (3 cuadros)
  for (let f = 0; f < 3; f++) {
    const pc = canvas();
    cobble(pc, 271, hex('#7c8fb0'), hex('#3f4d6b'), hex('#c4d2ee'), 4);
    // Brocal de nácar
    pc.rect(0, 0, S, 3, hex('#d9e8ff'));
    pc.rect(0, 0, S, 1, hex('#ffffff'));
    pc.rect(0, 3, S, 1, hex('#5b6f99'));
    // Boca
    pc.rect(4, 0, 8, 6, hex('#1a2440'));
    pc.rect(5, 6, 6, 2, hex('#1a2440'));
    pc.rect(3, 0, 1, 5, hex('#f4f8ff'));
    pc.rect(12, 0, 1, 5, hex('#9fb3d9'));
    // Burbujitas que suben por la boca
    const ys = [7 - f * 2, 5 - f * 2 + 6, 3 - f * 2 + 6];
    const xs = [6, 9, 7];
    for (let k = 0; k < 3; k++) {
      const y = ((ys[k] % 8) + 8) % 8;
      pc.set(xs[k], y, hex('#bff3ff'));
      pc.set(xs[k] + 1, y, hex('#7fd9f2'));
    }
    add(`t_vent_${f}`, pc);
  }
  // LUMEN x2 (R-11): puente de luz encendido, una tabla de cristal ámbar que
  // brilla y suelta motas de luz hacia abajo (2 cuadros de titileo)
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    for (let y = 0; y < 6; y++) {
      for (let x = 0; x < S; x++) {
        const k = y / 5;
        let c = mix(hex('#fff7c2'), hex('#f59e0b'), k);
        if ((x + f * 3) % 7 === 0 && y > 0 && y < 5) c = mix(c, hex('#ffffff'), 0.5);
        pc.set(x, y, c);
      }
    }
    pc.rect(0, 0, S, 1, hex('#ffffff'));
    pc.rect(0, 5, S, 1, hex('#b45309'));
    // Motas que caen del puente
    const motes: Array<[number, number]> = f ? [[3, 8], [11, 10], [7, 13]] : [[5, 9], [12, 7], [9, 12]];
    for (const [x, y] of motes) {
      pc.set(x, y, hex('#fde68a', 220));
      pc.set(x, y + 1, hex('#f59e0b', 120));
    }
    add(`t_lumen_${f}`, pc);
  }
  // LUMEN_OFF: el puente apagado se adivina como un contorno punteado
  {
    const pc = canvas();
    for (let x = 0; x < S; x++) {
      if (x % 3 !== 2) {
        pc.set(x, 0, hex('#fbbf24', 120));
        pc.set(x, 5, hex('#92400e', 110));
      }
    }
    pc.set(0, 2, hex('#fbbf24', 90));
    pc.set(0, 3, hex('#fbbf24', 90));
    pc.set(S - 1, 2, hex('#fbbf24', 90));
    pc.set(S - 1, 3, hex('#fbbf24', 90));
    pc.set(7, 2, hex('#fde68a', 80));
    add('t_lumen_off', pc);
  }
  // UMBRA x2 (R-11): muro de sombra sólida que se arremolina; en la oscuridad
  // a veces se le abren dos ojitos
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const swirl = Math.sin(x * 0.55 + y * 0.35 + f * 1.4) + Math.sin(y * 0.7 - x * 0.25);
        const c = swirl > 1.1 ? hex('#3b2a63') : swirl > 0.2 ? hex('#251a40') : swirl < -1.2 ? hex('#0d0818') : hex('#160f29');
        pc.set(x, y, c);
      }
    }
    // Bordes que humean
    for (let x = 0; x < S; x += 2) pc.set(x, 0, hex('#4c3a7a'));
    pc.rect(0, S - 1, S, 1, hex('#0a0614'));
    if (f === 1) {
      pc.set(5, 7, hex('#facc15'));
      pc.set(6, 7, hex('#fde68a'));
      pc.set(10, 7, hex('#facc15'));
      pc.set(11, 7, hex('#fde68a'));
    }
    add(`t_umbra_${f}`, pc);
  }
  // UMBRA_OFF: el muro disuelto deja jirones de humo violeta
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const k = Math.sin(x * 0.8 + y * 0.5) + Math.sin(y * 0.9 - x * 0.3);
        if (k > 1.3) pc.set(x, y, hex('#6d5aa8', 70));
        else if (k > 1.0 && (x + y) % 2 === 0) pc.set(x, y, hex('#6d5aa8', 40));
      }
    }
    add('t_umbra_off', pc);
  }
  // RATONERA (R-12): una rejilla de madera con agujeros por donde sólo cabe
  // alguien diminuto
  {
    const pc = canvas();
    const wood = hex('#a16207');
    const woodL = hex('#ca8a04');
    const woodD = hex('#713f12');
    const hole = hex('#2b1a0a');
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const bar = x % 5 === 0 || y % 5 === 0;
        pc.set(x, y, bar ? ((x + y) % 7 === 0 ? woodL : wood) : hole);
      }
    }
    // Borde de los agujeros: sombra arriba, luz abajo
    for (let y = 1; y < S; y += 5) for (let x = 1; x < S; x += 5) {
      pc.rect(x, y, 4, 1, woodD);
      pc.rect(x, y + 3, 4, 1, hex('#3d2610'));
    }
    pc.rect(0, 0, S, 1, woodL);
    pc.rect(0, S - 1, S, 1, woodD);
    add('t_ratonera', pc);
  }
  // HOJA x2 (R-12): una hoja grande con su nervadura; se mece un poquito
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const leaf = hex('#4ade80');
    const leafL = hex('#bbf7d0');
    const leafD = hex('#15803d');
    for (let y = 0; y < 7; y++) {
      for (let x = 0; x < S; x++) {
        const k = Math.abs(x - 7.5) / 8;
        const thick = 3.2 - k * k * 2.6 + (f && x > 10 ? -0.6 : 0);
        if (Math.abs(y - 2.5) > thick) continue;
        pc.set(x, y, y < 2 ? leafL : y > 4 ? leafD : leaf);
      }
    }
    // Nervadura
    pc.rect(1, 3, S - 2, 1, leafD);
    for (let x = 3; x < S - 2; x += 3) {
      pc.set(x, 2, leafD);
      pc.set(x + 1, 4, leafD);
    }
    // Gota de rocío
    pc.set(f ? 11 : 5, 1, hex('#ffffff'));
    add(`t_hoja_${f}`, pc);
  }
  // GALLETA (R-12): galleta gigante con chispas de chocolate y bordes tostados
  {
    const pc = canvas();
    speckle(pc, 307, hex('#e0a458'), hex('#d4913f'), hex('#ecc07c'), 0.22, 0.16);
    for (const [x, y] of [[3, 3], [10, 2], [6, 7], [12, 9], [2, 11], [8, 12], [13, 5]]) {
      pc.set(x, y, hex('#4a2511'));
      pc.set(x + 1, y, hex('#6b3a1e'));
      pc.set(x, y + 1, hex('#3a1c0c'));
    }
    // Agujeritos del horno
    for (const [x, y] of [[5, 4], [11, 12], [4, 9]]) pc.set(x, y, hex('#a86b2d'));
    pc.rect(0, 0, S, 1, hex('#f3d29b'));
    pc.rect(0, S - 1, S, 1, hex('#a86b2d'));
    pc.rect(S - 1, 0, 1, S, hex('#b77a35'));
    add('t_galleta', pc);
  }
  // ZARZA x2 (R-12): tallos espinosos enredados con moras
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const stem = hex('#3f6212');
    const stemD = hex('#1a2e05');
    const thorn = hex('#fca5a5');
    for (let i = 0; i < 4; i++) {
      const x0 = (i * 5 + f) % S;
      for (let y = 0; y < S; y++) {
        const x = Math.round(x0 + Math.sin(y * 0.6 + i * 1.7 + f * 0.5) * 2.5);
        if (x < 0 || x >= S) continue;
        pc.set(x, y, (y + i) % 4 === 0 ? stemD : stem);
        if ((y + i * 2) % 4 === 1) {
          const tx = x + ((i + y) % 2 ? 1 : -1);
          if (tx >= 0 && tx < S) pc.set(tx, y, thorn);
        }
      }
    }
    // Moritas
    for (const [x, y] of f ? [[4, 5], [11, 10]] : [[9, 3], [3, 12]]) {
      pc.set(x, y, hex('#581c87'));
      pc.set(x + 1, y, hex('#7e22ce'));
      pc.set(x, y + 1, hex('#7e22ce'));
    }
    add(`t_zarza_${f}`, pc);
  }
  // GRAV_PAD x2 (R-13): placa de metal con flechas violetas que suben y bajan
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const metal = hex('#475569');
    const metalL = hex('#94a3b8');
    const metalD = hex('#1e293b');
    const glow = f ? hex('#c4b5fd') : hex('#a78bfa');
    const glowD = hex('#6d28d9');
    pc.rect(0, 0, S, S, metal);
    pc.rect(0, 0, S, 2, metalL);
    pc.rect(0, S - 2, S, 2, metalD);
    pc.rect(0, 0, 1, S, metalL);
    pc.rect(S - 1, 0, 1, S, metalD);
    // Ventana de luz con dos flechas: una hacia arriba y otra hacia abajo
    pc.rect(2, 3, 12, 10, glowD);
    const o = f ? 1 : 0;
    for (let i = 0; i < 3; i++) {
      pc.rect(5 - i, 4 + i + o, 1 + i * 2, 1, glow);
      pc.rect(11 - i, 11 - i - o, 1 + i * 2, 1, glow);
    }
    pc.rect(5, 7 + o, 1, 3, glow);
    pc.rect(11, 6 - o, 1, 3, glow);
    for (const [x, y] of [[1, 1], [14, 1], [1, 14], [14, 14]]) pc.set(x, y, metalD);
    add(`t_grav_pad_${f}`, pc);
  }
  // METEOR (R-13): roca de meteorito oscura con grietas que brillan
  {
    const pc = canvas();
    speckle(pc, 331, hex('#4a2f2a'), hex('#3a231f'), hex('#5e3d35'), 0.24, 0.16);
    const crack = hex('#f97316');
    const crackL = hex('#fdba74');
    pc.line(1, 3, 5, 6, crack);
    pc.line(5, 6, 4, 10, crack);
    pc.line(5, 6, 10, 7, crack);
    pc.line(10, 7, 14, 4, crack);
    pc.line(10, 7, 12, 13, crack);
    pc.set(5, 6, crackL);
    pc.set(10, 7, crackL);
    for (const [x, y] of [[2, 12], [13, 1], [8, 2]]) pc.set(x, y, hex('#6b7280'));
    pc.rect(0, 0, S, 1, hex('#6e4a40'));
    pc.rect(0, S - 1, S, 1, hex('#24140f'));
    add('t_meteor', pc);
  }
  // QUARTZ x2 (R-13): cristales de cuarzo estelar que asoman del suelo y brillan
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const q = hex('#67e8f9');
    const qL = hex('#ecfeff');
    const qD = hex('#0e7490');
    const spikes: Array<[number, number, number]> = [[2, 9, 2], [6, 4, 2], [10, 7, 2], [13, 10, 1]];
    for (const [cx, top, half] of spikes) {
      for (let y = top; y < S; y++) {
        const w = Math.min(half, Math.floor((y - top) / 2));
        for (let x = cx - w; x <= cx + w; x++) {
          if (x < 0 || x >= S) continue;
          pc.set(x, y, x === cx - w ? qL : x === cx + w ? qD : q);
        }
      }
      pc.set(cx, top, qL);
    }
    if (f) {
      pc.set(6, 3, hex('#ffffff'));
      pc.set(10, 6, hex('#ffffff'));
    } else {
      pc.set(2, 8, hex('#ffffff'));
      pc.set(13, 9, hex('#ffffff'));
    }
    add(`t_quartz_${f}`, pc);
  }
  // DOME (R-13): vidrio de cúpula con marco de latón y reflejos
  {
    const pc = canvas();
    const glass = hex('#a5b4fc', 90);
    const glassL = hex('#e0e7ff', 170);
    const frame = hex('#b45309');
    const frameL = hex('#f59e0b');
    pc.rect(0, 0, S, S, glass);
    pc.rect(0, 0, S, 1, frameL);
    pc.rect(0, S - 1, S, 1, frame);
    pc.rect(7, 0, 2, S, frame);
    pc.rect(7, 0, 1, S, frameL);
    pc.line(2, 3, 5, 1, glassL);
    pc.line(10, 11, 13, 8, glassL);
    pc.set(3, 3, hex('#ffffff', 200));
    add('t_dome', pc);
  }
  // PAPER x2 (R-14): una hoja de cuaderno con renglones azules, el margen
  // rojo y una sombrita abajo (en la otra variante, la esquina doblada)
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const paper = hex('#fffdf7');
    const line = hex('#bfdbfe');
    const shade = hex('#e7e2d6');
    pc.rect(0, 0, S, S, paper);
    for (const y of [4, 8, 12]) pc.rect(0, y, S, 1, line);
    pc.rect(f ? 12 : 3, 0, 1, S, hex('#fca5a5'));
    pc.rect(0, S - 1, S, 1, shade);
    pc.rect(S - 1, 0, 1, S, shade);
    if (f) {
      for (let k = 0; k < 4; k++) pc.rect(0, k, 4 - k, 1, hex('#e5e7eb'));
      pc.line(0, 3, 3, 0, hex('#cbd5e1'));
    } else {
      pc.set(9, 6, hex('#e0e7ff'));
    }
    add(`t_paper_${f}`, pc);
  }
  // CARDBOARD (R-14): cartón corrugado con su onda asomando por el borde
  {
    const pc = canvas();
    const card = hex('#c8955c');
    const cardL = hex('#ddb07a');
    const cardD = hex('#9a6a3a');
    pc.rect(0, 0, S, S, card);
    for (let x = 1; x < S; x += 3) pc.rect(x, 1, 1, S - 2, cardD);
    pc.rect(0, 0, S, 2, cardL);
    for (let x = 0; x < S; x++) pc.set(x, 1, x % 3 === 0 ? cardD : cardL);
    pc.rect(0, S - 1, S, 1, hex('#7c4f25'));
    pc.set(4, 6, hex('#a67645'));
    pc.set(11, 10, hex('#a67645'));
    add('t_cardboard', pc);
  }
  // FOLD x2 (R-14): papel con la línea punteada del pliegue; tiembla (1)
  // cuando está por doblarse
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const paper = hex('#fef3c7');
    const paperD = hex('#fcd34d');
    const dash = hex('#d97706');
    const o = f ? 1 : 0;
    pc.rect(0, o, S, 7, paper);
    pc.rect(0, 7 + o, S, 1, paperD);
    pc.rect(0, 8 + o, S, 2, hex('#fde68a'));
    for (let x = 0; x < S; x += 4) pc.rect(x + o, 3 + o, 2, 1, dash);
    pc.rect(0, o, S, 1, hex('#fffbeb'));
    pc.set(0, 9 + o, hex('#b45309'));
    pc.set(S - 1, 9 + o, hex('#b45309'));
    add(`t_fold_${f}`, pc);
  }
  // FOLD_BENT (R-14): el pliegue doblado hacia abajo, en V; se atraviesa
  {
    const pc = canvas();
    const paper = hex('#fde68a');
    const paperD = hex('#d97706');
    for (let y = 0; y < 12; y++) {
      pc.set(Math.min(7, Math.floor(y * 0.6)), y, paper);
      pc.set(S - 1 - Math.min(7, Math.floor(y * 0.6)), y, paper);
      pc.set(Math.min(7, Math.floor(y * 0.6)) + 1, y, paperD);
      pc.set(S - 2 - Math.min(7, Math.floor(y * 0.6)), y, paperD);
    }
    add('t_fold_bent', pc);
  }
  // DUNE x2 + superficie (R-15): arena suelta dorada con ondas de viento;
  // más brillante que la arena firme para que se note que se cava
  for (let f = 0; f < 3; f++) {
    const pc = canvas();
    const base = hex('#f7c552');
    const dark = hex('#d9962b');
    const light = hex('#fde68a');
    speckle(pc, 140 + f, base, dark, light, 0.08, 0.1);
    // Ondas: arcos suaves que el viento dibuja en la arena
    for (const [y0, ph] of [[5, f * 3], [11, f * 3 + 5]]) {
      for (let x = 0; x < S; x++) {
        const y = y0 + Math.round(Math.sin((x + ph) * 0.55) * 1.2);
        if (y >= 0 && y < S) pc.set(x, y, dark);
        if (y - 1 >= 0 && y - 1 < S) pc.set(x, y - 1, light);
      }
    }
    if (f === 2) {
      // Superficie: la cresta brilla y caen granitos por el borde
      for (let x = 0; x < S; x++) {
        pc.set(x, 0, hex('#fff7d6'));
        pc.set(x, 1, light);
      }
      for (const x of [3, 9, 13]) pc.set(x, 2, hex('#fff7d6'));
    }
    add(f === 2 ? 't_dune_top' : `t_dune_${f}`, pc);
  }
  // QUICKSAND x2 (R-15): arena oscura y espesa con un remolino que gira
  // (en el segundo cuadro, el remolino avanza) y burbujitas
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const base = hex('#a8743a');
    const dark = hex('#7a4f22');
    const light = hex('#c9935a');
    speckle(pc, 160 + f, base, dark, light, 0.12, 0.06);
    for (let k = 0; k < 18; k++) {
      const ang = k * 0.55 + f * 0.9;
      const rad = 1.2 + k * 0.32;
      const x = Math.round(8 + Math.cos(ang) * rad);
      const y = Math.round(8 + Math.sin(ang) * rad * 0.7);
      if (x >= 0 && y >= 0 && x < S && y < S) pc.set(x, y, k % 3 === 0 ? light : dark);
    }
    pc.set(f ? 3 : 12, f ? 4 : 11, hex('#e0b57c'));
    pc.set(f ? 12 : 4, f ? 12 : 3, hex('#e0b57c'));
    add(`t_quicksand_${f}`, pc);
  }
  // SANDSTONE (R-15): arenisca rojiza en estratos, con grietas finas
  {
    const pc = canvas();
    const bands = [hex('#d08a52'), hex('#c47a44'), hex('#dc9a62'), hex('#b86c3a')];
    for (let y = 0; y < S; y++) {
      const b = bands[Math.floor((y + (y > 8 ? 1 : 0)) / 4) % bands.length];
      for (let x = 0; x < S; x++) pc.set(x, y, hash2(x, y, 177) < 0.08 ? mix(b, hex('#ffffff'), 0.25) : b);
    }
    for (const y of [3, 8, 12]) for (let x = 0; x < S; x++) if (hash2(x, y, 178) < 0.7) pc.set(x, y, hex('#9a5530'));
    pc.line(5, 4, 6, 7, hex('#8a4a28'));
    pc.line(11, 9, 12, 11, hex('#8a4a28'));
    for (let x = 0; x < S; x++) pc.set(x, 0, hex('#f0b47c'));
    add('t_sandstone', pc);
  }
  // PILLOW x2 + superficie (R-16): almohada lila mullida con costuras en
  // rombo y un botón; la de arriba se infla y brilla (t_pillow_top)
  for (let f = 0; f < 3; f++) {
    const pc = canvas();
    const base = hex('#ddd6fe');
    const dark = hex('#a78bfa');
    const light = hex('#f5f3ff');
    const off = f === 1 ? 8 : 0;
    for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) pc.set(x, y, hash2(x, y, 190) < 0.06 ? light : base);
    for (let k = 0; k < S; k += 2) {
      pc.set(k, (k + off) % S, dark);
      pc.set(k, (S - 1 - k + off) % S, dark);
    }
    pc.disc(f === 1 ? 4 : 11, f === 1 ? 11 : 6, 1.2, hex('#8b5cf6'));
    for (let x = 0; x < S; x++) pc.set(x, S - 1, dark);
    if (f === 2) {
      for (let x = 0; x < S; x++) {
        pc.set(x, 0, light);
        pc.set(x, 1, x % 5 === 2 ? base : light);
      }
    }
    add(f === 2 ? 't_pillow_top' : `t_pillow_${f}`, pc);
  }
  // NIGHTMARE x2 (R-16): zarzas de pesadilla: ramas violetas gruesas con
  // púas claras sobre un fondo oscuro, y ojitos rojos que parpadean
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const base = hex('#1e0b3a');
    const vine = hex('#9333ea');
    const vineD = hex('#581c87');
    const thorn = hex('#f5d0fe');
    for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) pc.set(x, y, hash2(x, y, 195) < 0.08 ? hex('#2e1065') : base);
    for (let k = 0; k < 3; k++) {
      for (let x = 0; x < S; x++) {
        const y = Math.round(2 + k * 5 + Math.sin(x * 0.6 + k * 2.3) * 1.6);
        if (y < 0 || y >= S) continue;
        pc.set(x, y, vine);
        if (y + 1 < S) pc.set(x, y + 1, vineD);
        if ((x + k * 2) % 5 === 0 && y - 1 >= 0) pc.set(x, y - 1, thorn);
        if ((x + k * 2) % 5 === 2 && y + 2 < S) pc.set(x, y + 2, thorn);
      }
    }
    const blink = f === 1;
    for (const [ex, ey] of [[4, 9], [11, 4]]) {
      pc.set(ex, ey, blink ? vineD : hex('#ef4444'));
      pc.set(ex + 2, ey, blink ? vineD : hex('#ef4444'));
    }
    add(`t_nightmare_${f}`, pc);
  }
  // DREAM_FLOWER (R-16): un tallo con hojas y flores de sueño rosadas que
  // brillan; se pisa por arriba y se cruza desde abajo
  {
    const pc = canvas();
    const stem = hex('#7c3aed');
    const leaf = hex('#a78bfa');
    for (let x = 0; x < S; x++) {
      pc.set(x, 4, stem);
      pc.set(x, 5, x % 3 === 0 ? leaf : stem);
    }
    for (const fx of [2, 8, 13]) {
      pc.disc(fx, 2, 2, hex('#f472b6'));
      pc.set(fx, 2, hex('#fde047'));
      pc.set(fx - 1, 1, hex('#fbcfe8'));
    }
    for (const [x, y] of [[5, 7], [11, 8], [3, 10]]) pc.set(x, y, hex('#f9a8d4'));
    add('t_dream_flower', pc);
  }
  // DOZE (R-16): la nube donde duerme un bicho (el bicho se dibuja encima)
  {
    const pc = canvas();
    const cloud = hex('#e0e7ff');
    const shadow = hex('#a5b4fc');
    for (const [cx, cy, r] of [[4, 9, 4], [8, 7, 5], [12, 9, 4]]) pc.disc(cx, cy, r, cloud);
    for (let x = 1; x < S - 1; x++) pc.set(x, 13, shadow);
    for (const [x, y] of [[6, 4], [9, 3]]) pc.set(x, y, hex('#ffffff'));
    add('t_doze', pc);
  }
  // FUSE x2 (R-17): cordón de mecha trenzado sobre un listón (se pisa desde
  // arriba); la trenza alterna entre las dos variantes
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const rope = hex('#a16207');
    const ropeL = hex('#eab308');
    const ropeD = hex('#713f12');
    pc.rect(0, 2, S, 5, rope);
    for (let x = 0; x < S; x++) {
      const k = (x + f * 2) % 4;
      pc.set(x, 2 + (k < 2 ? 0 : 1), ropeL);
      pc.set(x, 5 + (k < 2 ? 1 : 0), ropeD);
      if (k === 0) pc.line(x, 3, x + 1, 5, ropeD);
    }
    pc.rect(0, 7, S, 1, hex('#422006'));
    add(`t_fuse_${f}`, pc);
  }
  // FUSE_LIT x2 (R-17): la mecha ardiendo: brasas rojas y llamitas encima
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    pc.rect(0, 2, S, 5, hex('#7c2d12'));
    for (let x = 0; x < S; x++) {
      const hot = (x * 5 + f * 3) % 7;
      pc.set(x, 3, hot < 3 ? hex('#fde047') : hex('#f97316'));
      pc.set(x, 4, hot < 2 ? hex('#fb923c') : hex('#dc2626'));
      if (hot === 0) pc.set(x, 5, hex('#facc15'));
    }
    for (let x = f; x < S; x += 4) {
      pc.set(x, 1, hex('#fb923c'));
      pc.set(x + 1, 0, hex('#fde047'));
      pc.set(x + 1, 1, hex('#fef9c3'));
    }
    pc.rect(0, 7, S, 1, hex('#1c1917'));
    add(`t_fuse_lit_${f}`, pc);
  }
  // FUSE vertical x2 y FUSE_LIT vertical x2 (R-17): la mecha que sube por las torres
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    pc.rect(6, 0, 4, S, hex('#a16207'));
    for (let y = 0; y < S; y++) {
      const k = (y + f * 2) % 4;
      pc.set(6 + (k < 2 ? 0 : 1), y, hex('#eab308'));
      pc.set(9 - (k < 2 ? 0 : 1), y, hex('#713f12'));
    }
    add(`t_fuse_v_${f}`, pc);
  }
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    pc.rect(6, 0, 4, S, hex('#7c2d12'));
    for (let y = 0; y < S; y++) {
      const hot = (y * 5 + f * 3) % 7;
      pc.set(7, y, hot < 3 ? hex('#fde047') : hex('#f97316'));
      pc.set(8, y, hot < 2 ? hex('#fb923c') : hex('#dc2626'));
    }
    for (let y = f; y < S; y += 4) {
      pc.set(5, y, hex('#fb923c'));
      pc.set(10, y + 1, hex('#fde047'));
    }
    add(`t_fuse_lit_v_${f}`, pc);
  }
  // POWDER (R-17): caja de madera con la calavera de pólvora pintada
  {
    const pc = canvas();
    const wood = hex('#b45309');
    const woodL = hex('#d97706');
    const woodD = hex('#78350f');
    pc.rect(0, 0, S, S, wood);
    pc.rect(0, 0, S, 1, woodL);
    pc.rect(0, S - 1, S, 1, woodD);
    pc.rect(0, 0, 1, S, woodD);
    pc.rect(S - 1, 0, 1, S, woodD);
    pc.rect(1, 5, S - 2, 1, woodD);
    pc.rect(1, 10, S - 2, 1, woodD);
    // Etiqueta con la llamita de "¡peligro!"
    pc.rect(4, 3, 8, 10, hex('#fef3c7'));
    pc.rect(7, 5, 2, 6, hex('#dc2626'));
    pc.set(6, 7, hex('#dc2626'));
    pc.set(9, 6, hex('#dc2626'));
    pc.rect(7, 8, 2, 2, hex('#facc15'));
    pc.rect(4, 3, 8, 1, hex('#fde68a'));
    add('t_powder', pc);
  }
  // MORTAR (R-17): tubo de hierro con boca abierta y aros de latón
  {
    const pc = canvas();
    const iron = hex('#475569');
    const ironL = hex('#94a3b8');
    const ironD = hex('#1e293b');
    pc.rect(2, 2, 12, 14, iron);
    pc.rect(3, 2, 2, 14, ironL);
    pc.rect(12, 2, 2, 14, ironD);
    pc.rect(1, 0, 14, 3, ironD);
    pc.rect(3, 1, 10, 1, hex('#0f172a'));
    pc.rect(1, 0, 14, 1, ironL);
    for (const y of [6, 11]) pc.rect(2, y, 12, 1, hex('#ca8a04'));
    pc.rect(0, S - 2, S, 2, hex('#334155'));
    add('t_mortar', pc);
  }
  // EMBER x2 (R-17): brasa de palmera: carbón encendido que se puede pisar
  // (la segunda variante es más oscura: se está apagando)
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const hot = f ? hex('#7f1d1d') : hex('#f97316');
    const core = f ? hex('#b91c1c') : hex('#fde047');
    for (let x = 0; x < S; x++) {
      const top = 1 + ((x * 7) % 3 === 0 ? 1 : 0);
      for (let y = top; y < 7; y++) pc.set(x, y, y < 3 ? core : y < 5 ? hot : hex('#44403c'));
    }
    for (const x of [2, 7, 12]) pc.set(x, 0, f ? hex('#ef4444', 160) : hex('#fef9c3'));
    add(`t_ember_${f}`, pc);
  }
  // TENT x2 (R-17): lona de carpa a rayas rojas y crema (con costura)
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    const a = f ? hex('#fff7ed') : hex('#dc2626');
    const b = f ? hex('#fed7aa') : hex('#991b1b');
    pc.rect(0, 0, S, S, a);
    pc.rect(S - 3, 0, 3, S, b);
    for (let y = 1; y < S; y += 4) pc.set(1, y, f ? hex('#fdba74') : hex('#fca5a5'));
    add(`t_tent_${f}`, pc);
  }
  // RAIL / LAID_RAIL (R-18): riel de acero sobre durmientes. La variante
  // "_bed" rellena la casilla con balasto (vía apoyada en el suelo); la otra
  // es fina (vía al aire, sobre un viaducto o un caballete). El riel tendido
  // con X es de acero nuevo, más brillante, con durmientes de madera clara.
  for (const laid of [false, true]) {
    for (const bed of [false, true]) {
      const pc = canvas();
      const steel = laid ? hex('#cbd5e1') : hex('#94a3b8');
      const steelL = laid ? hex('#f8fafc') : hex('#e2e8f0');
      const steelD = laid ? hex('#64748b') : hex('#475569');
      const tie = laid ? hex('#d97706') : hex('#78350f');
      const tieL = laid ? hex('#fbbf24') : hex('#a16207');
      if (bed) {
        // Balasto: piedritas grises bajo los durmientes
        for (let y = 4; y < S; y++) {
          for (let x = 0; x < S; x++) {
            const h = hash2(x, y, laid ? 331 : 337);
            pc.set(x, y, h < 0.3 ? hex('#57534e') : h < 0.75 ? hex('#78716c') : hex('#a8a29e'));
          }
        }
      }
      // Durmientes
      for (const x0 of [1, 9]) {
        pc.rect(x0, 2, 6, 3, tie);
        pc.rect(x0, 2, 6, 1, tieL);
      }
      // Riel: cabeza brillante y alma oscura
      pc.rect(0, 0, S, 1, steelL);
      pc.rect(0, 1, S, 1, steel);
      pc.rect(0, 2, S, 1, steelD);
      for (const x of [3, 11]) pc.set(x, 1, hex('#1e293b'));
      add(`t_${laid ? 'laid_rail' : 'rail'}${bed ? '_bed' : ''}`, pc);
    }
  }
  // SWITCH / SWITCH_UP (R-18): la aguja, un riel con su palanca. Recta: la
  // palanca baja con la bandera verde. En subida: el riel se curva hacia arriba
  // como una rampa y la palanca levanta la bandera roja.
  for (const up of [false, true]) {
    const pc = canvas();
    for (let y = 6; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const h = hash2(x, y, 349);
        pc.set(x, y, h < 0.3 ? hex('#57534e') : h < 0.75 ? hex('#78716c') : hex('#a8a29e'));
      }
    }
    for (const x0 of [1, 9]) {
      pc.rect(x0, 6, 6, 2, hex('#78350f'));
      pc.rect(x0, 6, 6, 1, hex('#a16207'));
    }
    if (up) {
      // Rampa: el riel sube de izquierda a derecha... y de derecha a izquierda
      for (let x = 0; x < S; x++) {
        const y = Math.round(3 - Math.sin((x / (S - 1)) * Math.PI) * 3);
        pc.set(x, y, hex('#fde68a'));
        pc.set(x, y + 1, hex('#f59e0b'));
        pc.set(x, y + 2, hex('#92400e'));
        for (let yy = y + 3; yy < 6; yy++) pc.set(x, yy, hex('#44403c'));
      }
    } else {
      pc.rect(0, 3, S, 1, hex('#e2e8f0'));
      pc.rect(0, 4, S, 1, hex('#94a3b8'));
      pc.rect(0, 5, S, 1, hex('#475569'));
    }
    // Palanca y bandera
    const flag = up ? hex('#ef4444') : hex('#22c55e');
    if (up) {
      pc.line(12, 10, 12, 1, hex('#1e293b'));
      pc.rect(13, 1, 3, 2, flag);
    } else {
      pc.line(12, 10, 15, 8, hex('#1e293b'));
      pc.rect(13, 6, 3, 2, flag);
    }
    pc.rect(11, 10, 3, 2, hex('#334155'));
    add(`t_switch${up ? '_up' : ''}`, pc);
  }
  // BUMPER (R-18): tope de vía: un bastidor de vigas a rayas rojas y
  // blancas con dos topes redondos de hierro
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) pc.set(x, y, Math.floor((x + y) / 4) % 2 ? hex('#f8fafc') : hex('#dc2626'));
    }
    pc.rect(0, 0, S, 2, hex('#1e293b'));
    pc.rect(0, S - 2, S, 2, hex('#1e293b'));
    for (const x of [3, 12]) {
      pc.disc(x, 7, 2.6, hex('#334155'));
      pc.disc(x, 7, 1.6, hex('#94a3b8'));
      pc.set(x - 1, 6, hex('#e2e8f0'));
    }
    add('t_bumper', pc);
  }
  // COAL (R-18): bloque de carbón apilado, negro y facetado, con vetas que
  // brillan (la vagoneta lo rompe)
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const h = hash2(x >> 1, y >> 1, 353);
        pc.set(x, y, h < 0.35 ? hex('#18181b') : h < 0.8 ? hex('#27272a') : hex('#3f3f46'));
      }
    }
    for (const [x, y] of [[3, 3], [10, 5], [6, 11], [13, 12], [2, 13]]) {
      pc.set(x, y, hex('#71717a'));
      pc.set(x + 1, y, hex('#a1a1aa'));
    }
    pc.line(4, 7, 8, 9, hex('#f97316'));
    pc.set(9, 9, hex('#fde047'));
    pc.rect(0, 0, S, 1, hex('#52525b'));
    add('t_coal', pc);
  }
  // TRESTLE (R-18): caballete de madera bajo los viaductos (no es sólido:
  // se ve detrás de ti)
  {
    const pc = canvas();
    const wood = hex('#7c4a1e');
    const woodL = hex('#a16207');
    pc.rect(1, 0, 2, S, wood);
    pc.rect(13, 0, 2, S, wood);
    pc.rect(1, 0, 1, S, woodL);
    pc.rect(13, 0, 1, S, woodL);
    pc.line(3, 1, 12, 14, wood);
    pc.line(12, 1, 3, 14, wood);
    pc.rect(1, 0, 14, 1, woodL);
    for (const [x, y] of [[2, 4], [13, 4], [2, 12], [13, 12]]) pc.set(x, y, hex('#d6d3d1'));
    add('t_trestle', pc);
  }
  // RAFT (R-19): balsa de troncos atados con cuerda; flota y sube con la marea
  {
    const pc = canvas();
    for (let y = 0; y < 7; y++) {
      for (let x = 0; x < S; x++) {
        const log = Math.floor(x / 4);
        const edge = x % 4 === 0 || x % 4 === 3;
        const base = log % 2 ? hex('#a16207') : hex('#92400e');
        pc.set(x, y, y === 0 ? hex('#d97706') : edge ? shade(base, 0.75) : base);
      }
    }
    for (const x of [1, 9]) pc.rect(x, 3, 6, 1, hex('#fde68a'));
    pc.rect(0, 7, S, 1, hex('#451a03'));
    add('t_raft', pc);
  }
  // CLAM / CLAM_OPEN (R-19): almeja gigante en la pared de la gruta, de dos
  // casillas de alto (arriba y abajo). Cerrada: las valvas acanaladas juntas.
  // Abierta: las valvas separadas con una perla dentro y agua que pasa.
  for (const open of [false, true]) {
    for (const half of ['top', 'bot'] as const) {
      const pc = canvas();
      const shell = hex('#c4b5fd');
      const shellD = hex('#7c3aed');
      const shellL = hex('#ede9fe');
      const inner = hex('#fbcfe8');
      for (let y = 0; y < S; y++) {
        const gy = half === 'top' ? y : y + S;
        for (let x = 0; x < S; x++) {
          const dx = (x - 7.5) / 8;
          const dy = (gy - 16) / 16;
          if (dx * dx + dy * dy > 1.02) continue;
          const lip = Math.abs(gy - 16);
          if (open && lip < 5) {
            if (lip < 3) continue;
            pc.set(x, y, inner);
            continue;
          }
          if (!open && lip < 1) {
            pc.set(x, y, shellD);
            continue;
          }
          const rib = Math.floor((Math.atan2(gy - (half === 'top' ? 0 : 32), x - 7.5) + Math.PI) * 4) % 2;
          pc.set(x, y, rib ? shell : mix(shell, shellD, 0.35));
        }
      }
      if (half === 'top') {
        pc.set(5, 3, shellL);
        pc.set(6, 2, shellL);
      }
      if (open && half === 'bot') {
        pc.disc(7.5, 1.5, 2.2, hex('#f8fafc'));
        pc.set(6, 1, hex('#ffffff'));
      }
      add(`t_clam${open ? '_open' : ''}_${half}`, pc);
    }
  }
  // HULL (R-19): madera vieja del casco del barco y de los postes del muelle:
  // tablas oscuras con clavos y algo de musgo arriba
  for (const top of [false, true]) {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const seam = y % 5 === 4;
        const h = hash2(x >> 2, y, 367);
        pc.set(x, y, seam ? hex('#292524') : h < 0.3 ? hex('#57534e') : h < 0.8 ? hex('#44403c') : hex('#78716c'));
      }
    }
    for (const [x, y] of [[2, 1], [13, 1], [7, 6], [2, 11], [13, 11]]) pc.set(x, y, hex('#a8a29e'));
    if (top) {
      for (let x = 0; x < S; x++) {
        pc.set(x, 0, hex('#4d7c0f'));
        if (hash2(x, 1, 371) < 0.5) pc.set(x, 1, hex('#65a30d'));
      }
    }
    add(`t_hull${top ? '_top' : ''}`, pc);
  }
  // R-20: pasto de otoño (dorado, con hojas caídas) y de invierno (nevado)
  for (const season of ['autumn', 'winter'] as const) {
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 21 + v, C.dirt, C.dirtD, C.dirtL, 0.12, 0.08);
      for (let x = 0; x < S; x++) {
        const depth = 3 + Math.floor(hash2(x, v, 5) * 3);
        for (let y = 0; y < depth; y++) {
          let c: RGBA;
          if (season === 'autumn') {
            c = y === 0 ? (hash2(x, 0, 6 + v) > 0.6 ? hex('#d9b44a') : hex('#b8963a')) : y === depth - 1 ? hex('#7c6a2a') : hex('#a08532');
          } else {
            c = y < depth - 1 ? (hash2(x, y, 9 + v) > 0.85 ? hex('#dbeafe') : hex('#f8fafc')) : hex('#cbd5e1');
          }
          pc.set(x, y, c);
        }
      }
      if (season === 'autumn') {
        for (const [x, cc] of [[3 + v * 5, '#ea580c'], [10 - v * 3, '#dc2626'], [13, '#f59e0b']] as const) {
          pc.set(x, 1, hex(cc));
          pc.set(x + 1, 1, hex(cc));
          pc.set(x, 2, shade(hex(cc), 0.8));
        }
      }
      add(`t_grass_${season}_${v}`, pc);
    }
  }
  // BUD (R-20): capullo cerrado sobre su tallo; cambia con la estación (0
  // primavera no se usa: allí la flor está abierta)
  for (let s = 1; s < 4; s++) {
    const pc = canvas();
    const stem = s === 2 ? hex('#a16207') : s === 3 ? hex('#64748b') : hex('#3f8f3a');
    const bud = s === 2 ? hex('#b45309') : s === 3 ? hex('#94a3b8') : hex('#4ade80');
    const budD = s === 2 ? hex('#78350f') : s === 3 ? hex('#64748b') : hex('#15803d');
    pc.rect(7, 6, 2, 10, stem);
    pc.line(8, 12, 12, 9, stem);
    pc.disc(12.5, 9, 1.6, s === 3 ? hex('#cbd5e1') : stem);
    pc.disc(7.5, 4, 3, budD);
    pc.disc(7.5, 3.5, 2.4, bud);
    pc.set(7, 1, budD);
    pc.set(8, 0, budD);
    if (s === 1) pc.set(8, 2, hex('#f9a8d4'));
    if (s === 3) pc.rect(5, 1, 6, 2, hex('#f8fafc'));
    add(`t_bud_${s}`, pc);
  }
  // BLOOM (R-20): flor gigante abierta; los pétalos son la plataforma
  {
    const pc = canvas();
    const petal = hex('#f472b6');
    const petalL = hex('#fbcfe8');
    const petalD = hex('#be185d');
    pc.rect(7, 6, 2, 10, hex('#3f8f3a'));
    pc.line(8, 11, 3, 8, hex('#3f8f3a'));
    pc.disc(3, 8, 1.8, hex('#4ade80'));
    for (let x = 0; x < S; x++) {
      const k = Math.abs(x - 7.5);
      const top = k > 6 ? 1 : 0;
      for (let y = top; y < 5; y++) pc.set(x, y, y === top ? petalL : y === 4 ? petalD : petal);
    }
    for (const x of [3, 8, 12]) pc.set(x, 1, petalD);
    pc.disc(7.5, 2, 1.8, hex('#facc15'));
    pc.set(7, 1, hex('#fef08a'));
    add('t_bloom', pc);
  }
  // CANOPY (R-20): copa frondosa de verano, hojas que se pisan
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const h = hash2(x >> 1, y >> 1, 383);
        pc.set(x, y, h < 0.3 ? hex('#166534') : h < 0.75 ? hex('#15803d') : hex('#22a04a'));
      }
    }
    for (let x = 0; x < S; x++) pc.set(x, 0, hash2(x, 0, 389) > 0.4 ? hex('#4ade80') : hex('#22c55e'));
    for (const [x, y] of [[3, 4], [11, 7], [6, 11], [13, 13]]) {
      pc.set(x, y, hex('#86efac'));
      pc.set(x + 1, y + 1, hex('#14532d'));
    }
    add('t_canopy', pc);
  }
  // BOUGH (R-20): las ramas peladas fuera del verano (con brotes en
  // primavera, unas hojas doradas en otoño y nieve en invierno)
  for (const s of [0, 2, 3]) {
    const pc = canvas();
    const wood = hex('#6b4a2e');
    const woodL = hex('#8b6a46');
    pc.line(0, 9, 15, 7, wood);
    pc.line(0, 10, 15, 8, woodL);
    pc.line(4, 9, 2, 3, wood);
    pc.line(10, 8, 13, 2, wood);
    pc.line(7, 8, 8, 4, wood);
    if (s === 0) {
      for (const [x, y] of [[2, 3], [13, 2], [8, 4], [5, 8]]) {
        pc.set(x, y - 1, hex('#86efac'));
        pc.set(x, y, hex('#f9a8d4'));
      }
    } else if (s === 2) {
      for (const [x, y] of [[2, 3], [13, 2], [11, 10]]) {
        pc.set(x, y, hex('#f59e0b'));
        pc.set(x + 1, y, hex('#ea580c'));
      }
    } else {
      pc.line(0, 8, 15, 6, hex('#f8fafc'));
      for (const [x, y] of [[2, 2], [13, 1], [8, 3]]) pc.set(x, y, hex('#f8fafc'));
    }
    add(`t_bough_${s}`, pc);
  }
  // LEAF_PILE (R-20): montón de hojas de otoño, mullido (rebota). Fondo
  // pardo con hojas sueltas de varios colores encima, cada una con su nervio
  for (const top of [false, true]) {
    const pc = canvas();
    const crest = (x: number) => (top ? 3 + Math.round(Math.sin(x * 0.9) * 1.2 + Math.sin(x * 0.4 + 1) * 0.8) : 0);
    for (let x = 0; x < S; x++) {
      for (let y = crest(x); y < S; y++) pc.set(x, y, hash2(x, y, 397) < 0.5 ? hex('#7c3a10') : hex('#6b2f0c'));
    }
    const cols = ['#ea580c', '#d97706', '#b45309', '#c2410c', '#f59e0b', '#a16207'];
    for (let i = 0; i < 14; i++) {
      const x = Math.floor(hash2(i, 1, 409) * 15);
      const y = Math.max(crest(x), Math.floor(hash2(i, 2, 409) * 15));
      const c = hex(cols[i % cols.length]);
      const flip = hash2(i, 3, 409) < 0.5;
      // Hoja de 4x3 con el nervio más oscuro
      for (let k = 0; k < 4; k++) {
        const xx = (x + k) % S;
        const yy = y + (flip ? (k === 0 ? 1 : 0) : k === 3 ? 1 : 0);
        if (yy >= S || yy < crest(xx)) continue;
        pc.set(xx, yy, c);
        if (yy + 1 < S) pc.set(xx, yy + 1, k === 1 || k === 2 ? shade(c, 0.7) : c);
        if (yy + 2 < S && (k === 1 || k === 2)) pc.set(xx, yy + 2, c);
      }
    }
    if (top) {
      for (let x = 0; x < S; x++) pc.set(x, crest(x), hash2(x, 0, 419) < 0.5 ? hex('#fbbf24') : hex('#f97316'));
    }
    add(`t_leaf_pile${top ? '_top' : ''}`, pc);
  }
  // BARK (R-20): corteza de los grandes robles, con vetas y un nudo
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const groove = (x + Math.round(Math.sin(y * 0.5) * 1)) % 4 === 0;
        const h = hash2(x, y >> 2, 401);
        pc.set(x, y, groove ? hex('#3f2a14') : h < 0.5 ? hex('#5b4026') : hex('#6b4a2e'));
      }
    }
    pc.disc(10, 9, 1.8, hex('#3f2a14'));
    pc.set(10, 8, hex('#8b6a46'));
    add('t_bark', pc);
  }
  // GIFT (R-21): wrapped presents that slide when the globe tilts. Four
  // colors (box, ribbon), a ribbon cross and a bow on top
  for (const [i, [boxC, ribC]] of GIFT_TILE_COLORS.entries()) {
    const pc = canvas();
    const box = hex(boxC);
    const rib = hex(ribC);
    for (let y = 3; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const edge = x === 0 || x === S - 1 || y === S - 1;
        pc.set(x, y, edge ? shade(box, 0.6) : y === 3 ? shade(box, 1.25) : x < 3 ? shade(box, 1.1) : box);
      }
    }
    for (let y = 3; y < S - 1; y++) {
      pc.set(7, y, rib);
      pc.set(8, y, shade(rib, 0.8));
    }
    for (let x = 1; x < S - 1; x++) {
      pc.set(x, 9, rib);
      pc.set(x, 10, shade(rib, 0.8));
    }
    // Bow: two loops and a knot
    pc.disc(5, 2, 1.8, rib);
    pc.disc(10, 2, 1.8, rib);
    pc.set(5, 2, shade(rib, 0.7));
    pc.set(10, 2, shade(rib, 0.7));
    pc.rect(7, 2, 2, 2, shade(rib, 0.75));
    add(`t_gift_${i}`, pc);
  }
  // GINGER (R-21): gingerbread blocks with an icing zigzag on top
  {
    const pc = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const h = hash2(x, y, 431);
        pc.set(x, y, h < 0.12 ? hex('#92400e') : h > 0.92 ? hex('#d97706') : hex('#b45309'));
      }
    }
    for (let x = 0; x < S; x++) {
      const dip = x % 4 === 1 || x % 4 === 2 ? 1 : 0;
      for (let y = 0; y <= 1 + dip; y++) pc.set(x, y, hex('#fdf2f8'));
      pc.set(x, 2 + dip, hex('#f9a8d4'));
    }
    // Candy dots
    pc.set(4, 8, hex('#ef4444'));
    pc.set(11, 11, hex('#22c55e'));
    pc.set(8, 13, hex('#facc15'));
    for (let y = 0; y < S; y++) pc.set(S - 1, y, hex('#7c2d12'));
    add('t_ginger', pc);
    // Plain block (no icing) for the inside of the walls
    const inner = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const h = hash2(x, y, 433);
        inner.set(x, y, h < 0.12 ? hex('#92400e') : h > 0.92 ? hex('#d97706') : hex('#b45309'));
      }
    }
    inner.set(5, 6, hex('#7c2d12'));
    inner.set(11, 10, hex('#7c2d12'));
    for (let y = 0; y < S; y++) inner.set(S - 1, y, hex('#7c2d12'));
    add('t_ginger_in', inner);
  }
  // ICICLES (R-21): spikes hanging from a ceiling
  {
    const pc = canvas();
    for (let i = 0; i < 4; i++) {
      const bx = i * 4;
      const len = 7 + (i % 2) * 2;
      for (let y = 0; y < len; y++) {
        const half = y < len - 3 ? 1 : 0;
        for (let x = 1 - half; x <= 2 + half - (y >= len - 1 ? 1 : 0); x++) {
          pc.set(bx + x, y, x <= 1 ? hex('#f0f9ff') : hex('#7dd3fc'));
        }
      }
    }
    add('t_icicle', pc);
  }
  // BAMBOO (R-22): a stalk segment (two variants, one with a sprig of
  // leaves), its top with leaves, the shoot and the felled bamboo bridge
  {
    const G0 = hex('#65a30d');
    const GL = hex('#a3e635');
    const GD = hex('#3f6212');
    const NODE = hex('#d9f99d');
    const LEAF = hex('#4d7c0f');
    const LEAF_L = hex('#84cc16');
    const stalk = (pc: PixelCanvas, y0: number, y1: number) => {
      for (let y = y0; y < y1; y++) {
        for (let x = 4; x < 12; x++) {
          pc.set(x, y, x === 4 || x === 11 ? GD : x === 5 || x === 6 ? GL : x === 10 ? shade(G0, 0.85) : G0);
        }
      }
    };
    const node = (pc: PixelCanvas, y: number) => {
      for (let x = 3; x < 13; x++) pc.set(x, y, x === 3 || x === 12 ? GD : NODE);
      for (let x = 4; x < 12; x++) pc.set(x, y + 1, GD);
    };
    const leaf = (pc: PixelCanvas, x0: number, y0: number, dir: number) => {
      for (let i = 0; i < 4; i++) {
        pc.set(x0 + dir * i, y0 - (i >> 1), i < 2 ? LEAF : LEAF_L);
        pc.set(x0 + dir * i, y0 - (i >> 1) + 1, LEAF);
      }
    };
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      stalk(pc, 0, S);
      node(pc, 7);
      if (v === 1) {
        leaf(pc, 12, 6, 1);
        leaf(pc, 3, 12, -1);
      }
      add(`t_bamboo_${v}`, pc);
    }
    {
      const pc = canvas();
      stalk(pc, 5, S);
      // Slanted cut top
      for (let x = 4; x < 12; x++) for (let y = 3; y < 5 + Math.floor((x - 4) / 3); y++) pc.set(x, y, NODE);
      node(pc, 11);
      leaf(pc, 12, 4, 1);
      leaf(pc, 3, 7, -1);
      leaf(pc, 9, 2, 1);
      add('t_bamboo_top', pc);
    }
    {
      // Shoot: a pointed sprout wrapped in brown sheaths
      const pc = canvas();
      for (let y = 6; y < S; y++) {
        const half = Math.min(4, Math.floor((y - 5) / 2) + 1);
        for (let x = 8 - half; x < 8 + half; x++) {
          const sheath = (y + (x < 8 ? 0 : 2)) % 5 === 0;
          pc.set(x, y, sheath ? hex('#a16207') : x < 8 ? hex('#bef264') : hex('#84cc16'));
        }
      }
      pc.set(7, 4, LEAF_L);
      pc.set(8, 5, LEAF_L);
      pc.set(7, 5, LEAF);
      leaf(pc, 11, 10, 1);
      leaf(pc, 4, 11, -1);
      add('t_shoot', pc);
    }
    {
      // Bridge: a felled stalk lying flat, with its nodes and a lashing
      const pc = canvas();
      for (let x = 0; x < S; x++) {
        for (let y = 0; y < 7; y++) {
          pc.set(x, y, y === 0 ? GL : y === 6 ? GD : y === 1 || y === 2 ? shade(G0, 1.15) : G0);
        }
      }
      for (let y = 0; y < 7; y++) {
        pc.set(10, y, NODE);
        pc.set(11, y, GD);
      }
      pc.set(3, 7, hex('#a16207'));
      pc.set(3, 8, hex('#a16207'));
      add('t_bridge', pc);
    }
    // Mossy grass of the terraces, with a few clover leaves
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 21 + v, C.dirt, C.dirtD, C.dirtL, 0.12, 0.08);
      for (let x = 0; x < S; x++) {
        const depth = 3 + Math.floor(hash2(x, v, 5) * 3);
        for (let y = 0; y < depth; y++) {
          const c = y === 0 ? (hash2(x, 0, 16 + v) > 0.6 ? hex('#bef264') : hex('#65a30d')) : y === depth - 1 ? hex('#3f6212') : hex('#4d7c0f');
          pc.set(x, y, c);
        }
      }
      pc.set(4 + v * 6, 1, hex('#ecfccb'));
      pc.set(12 - v * 5, 2, hex('#d9f99d'));
      add(`t_grass_moss_${v}`, pc);
    }
  }
  // R-23 HAUNTED MANOR: haunted walls (they shimmer, two frames), ectoplasm
  // ledges (bright for a ghost, a faint outline for a body), the heavy iron
  // plate, the iron portcullis, the manor's dark stone bricks with a floor of
  // planks on top, the checkered ballroom floor and the graveyard's dead grass
  {
    const WALL = hex('#3b2f5c');
    const WALL_D = hex('#241c3c');
    const WALL_L = hex('#54457e');
    const GLOW = hex('#6ee7b7');
    const GLOW_L = hex('#d1fae5');
    for (let f = 0; f < 2; f++) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const brick = y % 8 === 7 || (x + (y >> 3) * 8) % 16 === 0;
          pc.set(x, y, brick ? WALL_D : hash2(x, y, 611) > 0.88 ? WALL_L : WALL);
        }
      }
      // A ghostly swirl drifting across the stones
      for (let i = 0; i < 12; i++) {
        const a = i * 0.55 + f * 1.4;
        const rr = 1.5 + i * 0.42;
        const x = Math.round(7.5 + Math.cos(a) * rr);
        const y = Math.round(7.5 + Math.sin(a) * rr);
        if (x >= 0 && x < S && y >= 0 && y < S) pc.set(x, y, i > 8 ? GLOW_L : GLOW);
      }
      pc.set(2 + f * 9, 3, GLOW_L);
      pc.set(12 - f * 8, 12, GLOW);
      add(`t_haunted_${f}`, pc);
    }
    // Ectoplasm ledge: a slab of glowing green goo that drips
    for (const on of [true, false]) {
      const pc = canvas();
      if (on) {
        for (let x = 0; x < S; x++) {
          pc.set(x, 0, GLOW_L);
          for (let y = 1; y < 5; y++) pc.set(x, y, y === 4 ? hex('#34d399') : GLOW);
          const drip = Math.floor(hash2(x, 0, 621) * 5);
          if (x % 5 === 2) for (let y = 5; y < 5 + drip; y++) pc.set(x, y, hex('#34d399'));
        }
        pc.set(3, 2, GLOW_L);
        pc.set(10, 1, hex('#ffffff'));
      } else {
        // For a body it's just a faint dotted outline
        for (let x = 0; x < S; x += 2) {
          pc.set(x, 0, hex('#5eead4'));
          pc.set(x + 1, 4, hex('#2dd4bf'));
        }
      }
      add(on ? 't_spirit' : 't_spirit_off', pc);
    }
    // Heavy plate: a thick iron slab over a frame with hazard stripes and
    // an anvil sign (sunk and glowing when pressed)
    for (const down of [false, true]) {
      const pc = canvas();
      for (let y = 6; y < S; y++) {
        for (let x = 0; x < S; x++) pc.set(x, y, ((x + y) >> 2) % 2 === 0 ? hex('#facc15') : hex('#1c1917'));
      }
      pc.rect(0, 6, S, 1, hex('#44403c'));
      const top = down ? 3 : 0;
      pc.rect(1, top, S - 2, 6 - top, down ? hex('#52525b') : hex('#a1a1aa'));
      pc.rect(1, top, S - 2, 1, down ? hex('#71717a') : hex('#e4e4e7'));
      pc.rect(1, 5, S - 2, 1, hex('#3f3f46'));
      // Anvil
      pc.rect(5, top + 1, 6, 2, down ? hex('#fde047') : hex('#27272a'));
      pc.rect(7, top + 3, 2, Math.max(1, 2 - top), down ? hex('#fde047') : hex('#27272a'));
      for (const x of [2, S - 3]) pc.set(x, top + 2, hex('#f4f4f5'));
      add(down ? 't_heavy_down' : 't_heavy_plate', pc);
    }
    // Iron portcullis: black bars with spiked tips; raised, only its frame
    {
      const pc = canvas();
      pc.rect(0, 0, S, S, hex('#1c1917'));
      for (let x = 1; x < S; x += 5) {
        pc.rect(x, 0, 2, S, hex('#57534e'));
        pc.set(x, 0, hex('#a8a29e'));
        pc.set(x, S - 1, hex('#d6d3d1'));
      }
      pc.rect(0, 4, S, 1, hex('#44403c'));
      pc.rect(0, 11, S, 1, hex('#44403c'));
      add('t_iron_gate', pc);
      const up = canvas();
      up.rect(0, 0, 2, S, hex('#44403c'));
      up.rect(S - 2, 0, 2, S, hex('#44403c'));
      for (let y = 1; y < S; y += 4) {
        up.set(0, y, hex('#78716c'));
        up.set(S - 1, y + 2, hex('#78716c'));
      }
      add('t_gate_up', up);
    }
    // The manor's stone bricks, and planks where there is a floor on top
    const MB = hex('#4b4560');
    const MB_D = hex('#2e2a3d');
    const MB_L = hex('#655e7e');
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const row = y >> 2;
          const seam = y % 4 === 3 || (x + (row % 2) * 4 + v * 2) % 8 === 0;
          const n = hash2(x + v * 17, y, 641);
          pc.set(x, y, seam ? MB_D : y % 4 === 0 && n > 0.4 ? MB_L : n > 0.93 ? shade(MB, 0.85) : MB);
        }
      }
      if (v === 1) {
        // A little ivy
        pc.set(3, 5, hex('#3f6212'));
        pc.set(4, 6, hex('#4d7c0f'));
        pc.set(3, 7, hex('#4d7c0f'));
      }
      add(`t_manor_brick_${v}`, pc);
    }
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          if (y < 5) {
            const seam = y === 4 || (x + (y < 2 ? 0 : 6)) % 9 === 0;
            pc.set(x, y, y === 0 ? hex('#a16207') : seam ? hex('#422006') : hex('#78350f'));
          } else {
            const seam = (y - 5) % 4 === 3 || (x + (((y - 5) >> 2) % 2) * 4) % 8 === 0;
            pc.set(x, y, seam ? MB_D : MB);
          }
        }
      }
      pc.set(5, 2, hex('#92400e'));
      pc.set(12, 1, hex('#422006'));
      add('t_manor_floor', pc);
    }
    // Ballroom floor: black and white checkers with a polished shine
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const light = ((x >> 3) + (y >> 3) + v) % 2 === 0;
          pc.set(x, y, light ? (y === 0 ? hex('#ffffff') : hex('#e2e8f0')) : y === 0 ? hex('#475569') : hex('#1e293b'));
        }
      }
      pc.set(2, 1, hex('#ffffff'));
      pc.set(11, 1, hex('#94a3b8'));
      add(`t_ballroom_${v}`, pc);
    }
    // Dead grass of the graveyard: grey-brown tufts over dark earth
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 651 + v, hex('#44403c'), hex('#292524'), hex('#57534e'), 0.12, 0.08);
      for (let x = 0; x < S; x++) {
        const depth = 2 + Math.floor(hash2(x, v, 653) * 3);
        for (let y = 0; y < depth; y++) {
          pc.set(x, y, y === 0 ? (hash2(x, 0, 655 + v) > 0.55 ? hex('#a8a29e') : hex('#78716c')) : y === depth - 1 ? hex('#3f3a36') : hex('#5c544c'));
        }
      }
      pc.set(5 + v * 5, 1, hex('#d6d3d1'));
      add(`t_grass_dead_${v}`, pc);
    }
    // Back wall inside the manor: wine-red damask wallpaper over panelling
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const d = Math.abs(x - 7.5) + Math.abs(y - 6.5) * 1.3;
          const motif = d > 4.2 && d < 5.4;
          pc.set(x, y, motif ? hex('#5b1a35') : (x + y) % 2 === 0 ? hex('#3a1025') : hex('#3f1229'));
        }
      }
      pc.set(7, 6, hex('#7a2348'));
      pc.set(8, 7, hex('#7a2348'));
      pc.rect(0, 15, 16, 1, hex('#2a0b1b'));
      add('bg_wallpaper', pc);
    }
  }
  // R-24 TEMPLE OF AGES: the temple's golden sandstone blocks (with a paved
  // floor on top), ancient walls carved with glyphs, the rubble they crumble
  // into, new and rotten planks, the sapling, trunk and crown of the trees
  // you grow, a fossil block, the oasis's dry grass and the temple's back
  // wall painted with a frieze
  {
    const TB = hex('#d9b26f');
    const TB_D = hex('#a87b3c');
    const TB_L = hex('#f0d39a');
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const row = y >> 3;
          const seam = y % 8 === 7 || (x + (row % 2) * 8 + v * 4) % 16 === 0;
          const n = hash2(x + v * 19, y, 701);
          pc.set(x, y, seam ? TB_D : y % 8 === 0 ? TB_L : n > 0.92 ? shade(TB, 0.88) : TB);
        }
      }
      if (v === 1) {
        // A little carved eye
        pc.rect(5, 3, 4, 1, TB_D);
        pc.set(6, 4, TB_D);
      }
      add(`t_temple_block_${v}`, pc);
    }
    {
      // Paved floor: worn flagstones over the blocks
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          if (y < 4) {
            const seam = y === 3 || x % 8 === 0;
            pc.set(x, y, y === 0 ? hex('#fbe7bf') : seam ? TB_D : hex('#e8c98c'));
          } else {
            const seam = (y - 4) % 6 === 5 || (x + (((y - 4) / 6) | 0) * 8) % 16 === 4;
            pc.set(x, y, seam ? TB_D : TB);
          }
        }
      }
      pc.set(5, 1, hex('#fff7e0'));
      add('t_temple_floor', pc);
    }
    // RUIN: an ancient wall of big carved blocks, lapis and gold glyphs
    {
      const RU = hex('#c79a5a');
      const RU_D = hex('#8a5d2b');
      const RU_L = hex('#e6c48d');
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const seam = y === 0 || y === 15 || x === 0 || x === 15;
          pc.set(x, y, seam ? RU_D : y === 1 || x === 1 ? RU_L : RU);
        }
      }
      // Glyphs: an ankh-like loop, a wave and a sun
      pc.rect(4, 3, 3, 1, hex('#1d4ed8'));
      pc.set(4, 4, hex('#1d4ed8'));
      pc.set(6, 4, hex('#1d4ed8'));
      pc.rect(5, 5, 1, 4, hex('#1d4ed8'));
      pc.rect(4, 6, 3, 1, hex('#1d4ed8'));
      pc.line(9, 5, 12, 5, hex('#0f766e'));
      pc.line(9, 7, 12, 7, hex('#0f766e'));
      pc.disc(10.5, 11, 1.4, hex('#fbbf24'));
      pc.set(4, 12, RU_D);
      pc.set(5, 11, RU_D);
      add('t_ruin', pc);
    }
    // RUBBLE: a heap of broken blocks; you walk through it
    {
      const pc = canvas();
      const stones: Array<[number, number, number, number]> = [
        [0, 11, 6, 5],
        [5, 12, 6, 4],
        [10, 10, 6, 6],
        [2, 7, 5, 4],
        [8, 6, 4, 4],
        [12, 4, 3, 3],
      ];
      for (const [sx, sy, sw, sh] of stones) {
        for (let y = sy; y < sy + sh; y++) {
          for (let x = sx; x < Math.min(S, sx + sw); x++) {
            const edge = y === sy || x === sx;
            pc.set(x, y, edge ? hex('#e6c48d') : y === sy + sh - 1 || x === sx + sw - 1 ? hex('#8a5d2b') : hex('#c79a5a'));
          }
        }
      }
      pc.set(4, 13, hex('#1d4ed8'));
      pc.set(9, 7, hex('#0f766e'));
      pc.rect(0, 15, S, 1, hex('#6b4423'));
      add('t_rubble', pc);
      // Above the heap: a faint dotted outline of the block that stood there
      const ghost = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const edge = x === 0 || y === 0 || x === S - 1 || y === S - 1;
          if (edge) {
            if ((x + y) % 3 === 0) ghost.set(x, y, hex('#f0d39a', 150));
          } else if ((x * 5 + y * 3) % 11 === 0) ghost.set(x, y, hex('#e6c48d', 50));
        }
      }
      // A falling pebble
      ghost.set(7, 9, hex('#c79a5a', 170));
      ghost.set(7, 10, hex('#8a5d2b', 170));
      add('t_rubble_ghost', ghost);
    }
    // PLANKS: a sound bridge of cedar boards lashed with rope
    {
      const pc = canvas();
      for (let x = 0; x < S; x++) {
        for (let y = 0; y < 5; y++) pc.set(x, y, y === 0 ? hex('#d6a062') : y === 4 ? hex('#5c3a1a') : x % 5 === 4 ? hex('#6b4423') : hex('#a8723c'));
      }
      pc.set(2, 2, hex('#6b4423'));
      pc.set(12, 1, hex('#6b4423'));
      // Rope lashings
      pc.rect(0, 5, 1, 3, hex('#d4c08a'));
      pc.rect(15, 5, 1, 3, hex('#d4c08a'));
      add('t_planks', pc);
    }
    // ROTTEN: the same boards gone grey, broken and full of holes
    {
      const pc = canvas();
      const segs: Array<[number, number, number]> = [
        [0, 4, 1],
        [6, 3, 2],
        [11, 4, 0],
      ];
      for (const [sx, sw, sag] of segs) {
        for (let x = sx; x < sx + sw; x++) {
          for (let y = sag; y < sag + 4; y++) pc.set(x, y, y === sag ? hex('#a8a29e') : y === sag + 3 ? hex('#44403c') : hex('#78716c'));
        }
      }
      pc.line(4, 3, 5, 6, hex('#57534e'));
      pc.line(10, 4, 10, 8, hex('#57534e'));
      pc.set(1, 2, hex('#65a30d'));
      pc.set(12, 1, hex('#4d7c0f'));
      add('t_rotten', pc);
    }
    // SAPLING: a little palm shoot in a sandy mound
    {
      const pc = canvas();
      pc.rect(3, 14, 10, 2, hex('#c9a36a'));
      pc.rect(5, 13, 6, 1, hex('#ddb97f'));
      pc.rect(7, 8, 2, 5, hex('#7c5a2e'));
      pc.line(8, 8, 3, 6, hex('#22c55e'));
      pc.line(8, 8, 13, 6, hex('#22c55e'));
      pc.line(8, 8, 5, 4, hex('#16a34a'));
      pc.line(8, 8, 11, 4, hex('#16a34a'));
      pc.set(8, 6, hex('#86efac'));
      add('t_sapling', pc);
    }
    // TRUNK: a ringed palm trunk
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 4; x < 12; x++) {
          const ring = y % 4 === 3;
          pc.set(x, y, x === 4 ? hex('#5c3a1a') : x === 11 ? hex('#4a2e14') : ring ? hex('#6b4423') : x < 7 ? hex('#a8723c') : hex('#8b5a2b'));
        }
      }
      add('t_trunk', pc);
    }
    // CROWN: the palm's fronds you can stand on (left, middle and right)
    for (const part of ['l', 'm', 'r']) {
      const pc = canvas();
      for (let x = 0; x < S; x++) {
        const edge = (part === 'l' && x < 3) || (part === 'r' && x > 12);
        const top = edge ? 3 : 0;
        for (let y = top; y < 7; y++) {
          const n = hash2(x + (part === 'm' ? 0 : part === 'l' ? 31 : 67), y, 711);
          pc.set(x, y, y === top ? hex('#86efac') : y > 4 ? hex('#15803d') : n > 0.6 ? hex('#4ade80') : hex('#22c55e'));
        }
        // Fronds hanging down
        if ((x + (part === 'l' ? 1 : part === 'r' ? 3 : 2)) % 4 === 0) {
          const len = 3 + Math.floor(hash2(x, 0, 713) * 4);
          for (let y = 7; y < 7 + len; y++) pc.set(x, y, y === 6 + len ? hex('#166534') : hex('#16a34a'));
        }
      }
      if (part === 'm') {
        // Dates under the fronds
        pc.disc(6, 8, 1.2, hex('#b45309'));
        pc.disc(9, 8.5, 1.2, hex('#92400e'));
      }
      add(`t_crown_${part}`, pc);
    }
    // FOSSIL: a scarab turned to stone, with its ridges in the rock
    {
      const pc = canvas();
      speckle(pc, 721, hex('#a8a29e'), hex('#78716c'), hex('#d6d3d1'), 0.12, 0.1);
      for (let y = 3; y < 13; y++) {
        for (let x = 2; x < 14; x++) {
          const dx = (x - 7.5) / 5.5;
          const dy = (y - 8) / 4.5;
          if (dx * dx + dy * dy <= 1) pc.set(x, y, y < 6 ? hex('#e7e5e4') : hex('#a8a29e'));
        }
      }
      for (let i = 0; i < 4; i++) pc.line(4 + i * 2, 5, 4 + i * 2, 11, hex('#78716c'));
      pc.disc(7.5, 3, 1.5, hex('#fbbf24'));
      pc.rect(0, 0, S, 1, hex('#e7e5e4'));
      add('t_fossil', pc);
    }
    // Dry oasis grass: golden tufts over sand
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 731 + v, hex('#d9b26f'), hex('#b98a52'), hex('#f0d39a'), 0.12, 0.1);
      for (let x = 0; x < S; x++) {
        const depth = 2 + Math.floor(hash2(x, v, 733) * 3);
        for (let y = 0; y < depth; y++) {
          pc.set(x, y, y === 0 ? (hash2(x, 0, 735 + v) > 0.5 ? hex('#bef264') : hex('#84cc16')) : y === depth - 1 ? hex('#4d7c0f') : hex('#65a30d'));
        }
      }
      pc.set(4 + v * 6, 1, hex('#ecfccb'));
      add(`t_grass_oasis_${v}`, pc);
    }
    // The temple's back wall: dim sandstone blocks in the shade, and now and
    // then a painted frieze of a lapis band with a sun and an eye
    for (const frieze of [false, true]) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const seam = y % 8 === 7 || (x + (y >> 3) * 8) % 16 === 0;
          const n = hash2(x, y, 741);
          pc.set(x, y, seam ? hex('#4a3620') : n > 0.9 ? hex('#6b5133') : hex('#5f4729'));
        }
      }
      if (frieze) {
        pc.rect(0, 3, S, 1, hex('#1e3a8a'));
        pc.rect(0, 12, S, 1, hex('#1e3a8a'));
        for (let x = 0; x < S; x++) for (let y = 4; y < 12; y++) pc.set(x, y, hex('#6e5433'));
        pc.disc(4, 7.5, 1.8, hex('#b7791f'));
        pc.set(4, 7, hex('#d69e2e'));
        pc.rect(9, 7, 4, 1, hex('#0f766e'));
        pc.set(10, 8, hex('#0f766e'));
        pc.set(11, 6, hex('#134e4a'));
      }
      add(frieze ? 'bg_templewall_frieze' : 'bg_templewall', pc);
    }
  }
  // R-25 Pastel Reverie
  {
    const PINK = hex('#fbcfe8');
    const PINK_D = hex('#f9a8d4');
    const WHITE = hex('#ffffff');
    const CREAM = hex('#fdf4ff');
    const LILAC = hex('#c4b5fd');
    const LILAC_L = hex('#ede9fe');
    const LILAC_D = hex('#a78bfa');
    const MINT = hex('#86efac');
    const MINT_L = hex('#bbf7d0');
    const MINT_D = hex('#4ade80');
    const MINT_DD = hex('#22a35a');
    // CHECKER: pink and white checks, polished on top
    for (const top of [false, true]) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const on = (Math.floor(x / 8) + Math.floor(y / 8)) % 2 === 0;
          pc.set(x, y, on ? PINK : CREAM);
        }
      }
      pc.rect(0, 15, S, 1, PINK_D);
      pc.rect(15, 0, 1, S, mix(PINK_D, CREAM, 0.5));
      if (top) {
        pc.rect(0, 0, S, 2, WHITE);
        pc.rect(0, 2, S, 1, PINK_D);
        pc.set(3, 0, hex('#fef9c3'));
        pc.set(11, 0, hex('#fef9c3'));
      }
      add(top ? 't_checker_top' : 't_checker', pc);
    }
    // DREAM_FAINT: the dream seen with your eyes open, a dotted outline of a
    // cloud step that shimmers a little
    for (let f = 0; f < 2; f++) {
      const pc = canvas();
      pc.rect(1, 2, 14, 12, hex('#ede9fe', 46));
      const dot = hex('#a78bfa', 200);
      for (let x = 0; x < S; x++) {
        if ((x + f) % 3 === 0) {
          pc.set(x, 1, dot);
          pc.set(x, 14, dot);
        }
      }
      for (let y = 2; y < 14; y++) {
        if ((y + f) % 3 === 0) {
          pc.set(0, y, dot);
          pc.set(15, y, dot);
        }
      }
      pc.set(5 + f * 4, 6 + f, hex('#ffffff', 120));
      add(`t_dream_faint_${f}`, pc);
    }
    // DREAM_SOLID: with your eyes closed, the step is a puffy lilac cloud
    // with a little star in it
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const edge = y >= 13;
          pc.set(x, y, y < 3 ? LILAC_L : edge ? LILAC_D : hash2(x, y, 881) > 0.9 ? LILAC_L : LILAC);
        }
      }
      for (const bx of [3, 8, 13]) pc.disc(bx, 2, 2.4, LILAC_L);
      pc.rect(0, 0, S, 1, WHITE);
      pc.set(8, 8, hex('#fef08a'));
      pc.set(7, 8, hex('#fde68a'));
      pc.set(9, 8, hex('#fde68a'));
      pc.set(8, 7, hex('#fde68a'));
      pc.set(8, 9, hex('#fde68a'));
      add('t_dream_solid', pc);
    }
    // WAKE_SOLID: a neat mint hedge of toy blocks, trimmed flat on top
    for (const top of [false, true]) {
      const pc = canvas();
      speckle(pc, 883, MINT, MINT_D, MINT_L, 0.18, 0.14);
      for (let k = 0; k < 4; k++) {
        const x = Math.floor(hash2(k, 1, 885) * 14) + 1;
        const y = Math.floor(hash2(k, 2, 885) * 12) + 3;
        pc.set(x, y, k % 2 ? hex('#fbcfe8') : WHITE);
      }
      pc.rect(0, 15, S, 1, MINT_DD);
      if (top) {
        pc.rect(0, 0, S, 2, MINT_L);
        pc.rect(0, 2, S, 1, MINT_D);
      }
      add(top ? 't_wake_top' : 't_wake', pc);
    }
    // WAKE_FAINT: the hedge with your eyes closed, a pale see-through ghost
    {
      const pc = canvas();
      pc.rect(1, 1, 14, 14, hex('#dcfce7', 40));
      const line = hex('#4ade80', 150);
      pc.rect(0, 0, S, 1, line);
      pc.rect(0, 15, S, 1, line);
      pc.rect(0, 0, 1, S, line);
      pc.rect(15, 0, 1, S, line);
      for (let k = 0; k < 6; k++) pc.set(2 + ((k * 5) % 12), 3 + ((k * 7) % 10), hex('#dcfce7', 90));
      add('t_wake_faint', pc);
    }
    // Pastel grass: mint tufts with tiny pink and white flowers over soft earth
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 887 + v, hex('#e8c7b8'), hex('#cfa898'), hex('#f5dcd0'), 0.12, 0.1);
      for (let x = 0; x < S; x++) {
        const depth = 3 + Math.floor(hash2(x, v, 889) * 2);
        for (let y = 0; y < depth; y++) pc.set(x, y, y === 0 ? MINT_L : y === depth - 1 ? MINT_D : MINT);
      }
      pc.set(3 + v * 5, 0, PINK_D);
      pc.set(11 - v * 3, 1, WHITE);
      pc.set(7, 0, hex('#fde047'));
      add(`t_grass_pastel_${v}`, pc);
    }
    // The Nap Room's wallpaper: soft lilac with little moons and stars
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) pc.set(x, y, (x + y) % 8 === 0 ? hex('#6d5a8f') : hex('#5f4d80'));
      }
      pc.set(4, 4, hex('#fef3c7'));
      pc.set(3, 4, hex('#fde68a'));
      pc.set(4, 3, hex('#fde68a'));
      pc.set(12, 11, hex('#fbcfe8'));
      pc.set(11, 11, hex('#f9a8d4'));
      pc.set(12, 10, hex('#f9a8d4'));
      add('bg_napwall', pc);
    }
  }
  // R-26 Humming Halls. Every pattern repeats every 1, 2 or 4 tiles, so
  // the Looping Hallway (8 tiles a stretch) looks exactly the same
  {
    const PAPER = hex('#e6d27a');
    const PAPER_L = hex('#efdf92');
    const PAPER_D = hex('#cdb762');
    const CARPET = hex('#b7a578');
    const CARPET_L = hex('#c7b78c');
    const CARPET_D = hex('#9b8a5f');
    const CEIL = hex('#e9e4d2');
    const CEIL_D = hex('#c9c2a8');
    const WHITE = hex('#ffffff');
    const METAL = hex('#a9aca4');
    const METAL_L = hex('#d2d5cc');
    const METAL_D = hex('#7c7f77');
    const POOL = hex('#eef6f8');
    const POOL_G = hex('#b6ccd2');
    const CONCRETE = hex('#a3a196');
    // Mono-yellow wallpaper: thin vertical stripes and a faint damp stain
    const wallpaper = (pc: ReturnType<typeof canvas>, alpha = 255) => {
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const stripe = x % 4 === 0 ? PAPER_D : x % 4 === 2 ? PAPER_L : PAPER;
          pc.set(x, y, alpha < 255 ? hex('#e6d27a', alpha) : stripe);
        }
      }
    };
    {
      const pc = canvas();
      wallpaper(pc);
      for (let x = 2; x < 6; x++) pc.set(x, 12, hex('#d9c36d'));
      add('t_hallwall', pc);
    }
    // The drop ceiling (a wall tile with air under it): grid panels
    for (const light of [0, 1, 2]) {
      const pc = canvas();
      wallpaper(pc);
      pc.rect(0, 9, S, 7, CEIL);
      pc.rect(0, 9, S, 1, CEIL_D);
      pc.rect(0, 15, S, 1, METAL_D);
      pc.rect(0, 9, 1, 7, CEIL_D);
      for (let k = 0; k < 5; k++) pc.set(2 + k * 3, 11 + (k % 2) * 2, CEIL_D);
      if (light) {
        // A fluorescent panel: lit (1) or off (2)
        pc.rect(2, 11, 12, 5, light === 1 ? hex('#fefce8') : hex('#8f8c7c'));
        pc.rect(2, 15, 12, 1, light === 1 ? WHITE : hex('#6f6c5e'));
        pc.rect(2, 11, 12, 1, METAL_L);
      }
      add(light === 0 ? 't_hallceil' : light === 1 ? 't_hallceil_light' : 't_hallceil_dark', pc);
    }
    // Damp beige carpet (with a darker top edge where it meets the wall)
    for (let v = 0; v < 2; v++) {
      for (const top of [false, true]) {
        const pc = canvas();
        speckle(pc, 911 + v, CARPET, CARPET_D, CARPET_L, 0.2, 0.18);
        if (top) {
          pc.rect(0, 0, S, 1, CARPET_L);
          pc.rect(0, 1, S, 1, CARPET_D);
          // A damp patch
          if (v) for (let x = 5; x < 11; x++) pc.set(x, 3 + (x % 2), hex('#8d7d55'));
        }
        add(`t_carpet${top ? '_top' : ''}_${v}`, pc);
      }
    }
    // A seam in the wallpaper: two strips that don't quite match
    {
      const pc = canvas();
      wallpaper(pc);
      for (let y = 0; y < S; y++) {
        pc.set(7, y, hex('#b9a253'));
        if (y % 3 !== 1) pc.set(8, y, PAPER_L);
      }
      pc.set(9, 4, hex('#c8b05c'));
      pc.set(6, 11, hex('#c8b05c'));
      add('t_seam', pc);
    }
    // A seam with a chalk door on it: a dark gap with a chalk outline
    {
      const pc = canvas();
      pc.rect(0, 0, S, S, hex('#2b2617'));
      for (let y = 0; y < S; y += 2) pc.set(0, y, hex('#f5f5f4'));
      for (let y = 1; y < S; y += 2) pc.set(15, y, hex('#f5f5f4'));
      pc.set(4, 6, hex('#3a3422'));
      pc.set(11, 10, hex('#3a3422'));
      add('t_seam_open', pc);
    }
    // A grey filing cabinet: three drawers with handles
    for (const top of [false, true]) {
      const pc = canvas();
      pc.rect(0, 0, S, S, METAL);
      pc.rect(0, 0, 1, S, METAL_L);
      pc.rect(15, 0, 1, S, METAL_D);
      for (let k = 0; k < 3; k++) {
        const y = 1 + k * 5;
        pc.rect(2, y, 12, 4, METAL_L);
        pc.rect(2, y + 3, 12, 1, METAL_D);
        pc.rect(6, y + 1, 4, 1, METAL_D);
        pc.set(12, y + 1, hex('#f5f5f4'));
      }
      if (top) pc.rect(0, 0, S, 1, WHITE);
      add(top ? 't_cabinet_top' : 't_cabinet', pc);
    }
    // White pool tiles with grey grout (and a blue-green line on top)
    for (const top of [false, true]) {
      const pc = canvas();
      for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) pc.set(x, y, x % 8 === 0 || y % 8 === 0 ? POOL_G : POOL);
      pc.set(3, 3, WHITE);
      pc.set(11, 11, WHITE);
      if (top) {
        pc.rect(0, 0, S, 2, hex('#5eb8c9'));
        pc.rect(0, 2, S, 1, POOL_G);
      }
      add(top ? 't_pooltile_top' : 't_pooltile', pc);
    }
    // Stockroom shelves (PLANK in the halls): grey steel with cardboard
    {
      const pc = canvas();
      pc.rect(0, 0, S, 3, METAL_L);
      pc.rect(0, 3, S, 2, METAL_D);
      pc.rect(1, 5, 1, 11, METAL_D);
      pc.rect(14, 5, 1, 11, METAL_D);
      add('t_shelf', pc);
    }
    // Concrete (STONE in the halls): the garage and the slab under the carpet
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 917 + v, CONCRETE, hex('#8f8d83'), hex('#b5b3a8'), 0.14, 0.12);
      if (v) pc.line(3, 4, 9, 7, hex('#7f7d73'));
      add(`t_concrete_${v}`, pc);
    }
    // Backdrops: wallpaper with a skirting board, pool tiles, bare concrete
    for (const skirt of [false, true]) {
      const pc = canvas();
      for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) pc.set(x, y, x % 4 === 0 ? hex('#bfab58') : x % 4 === 2 ? hex('#d3c069') : hex('#c9b660'));
      if (skirt) {
        pc.rect(0, 12, S, 4, hex('#a8956a'));
        pc.rect(0, 12, S, 1, hex('#c4b086'));
      }
      add(skirt ? 'bg_hallpaper_skirt' : 'bg_hallpaper', pc);
    }
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) pc.set(x, y, x % 8 === 0 || y % 8 === 0 ? hex('#9fb7bd') : hex('#d6e6ea'));
      add('bg_pooltile', pc);
    }
    {
      const pc = canvas();
      speckle(pc, 919, hex('#7c7a70'), hex('#6c6a61'), hex('#8a887e'), 0.12, 0.1);
      pc.rect(0, 15, S, 1, hex('#6a685f'));
      add('bg_concrete', pc);
    }
  }
  // R-27 Corrupted Cartridge: slipped palette stripes, missing textures, the
  // three data blocks (and their pasted copies, with a marching outline),
  // static, byte plates, corrupted gates, the Checksum Altar and a circuit
  // board under everything
  {
    const BLACK = hex('#0b0814');
    const WHITE = hex('#ffffff');
    const MAGENTA = hex('#e040fb');
    const MAGENTA_D = hex('#a21caf');
    const CYAN = hex('#22d3ee');
    const CYAN_L = hex('#a5f3fc');
    const INDIGO = hex('#312e81');
    const VIOLET = hex('#6d28d9');
    const VIOLET_L = hex('#8b5cf6');
    const PLUM = hex('#4c1d95');
    // Corrupted ground: bands of a palette that slipped out of line (some
    // rows are shifted sideways), with a bright cyan-green top edge
    const BANDS = [VIOLET, VIOLET, PLUM, INDIGO, VIOLET_L, PLUM, INDIGO, INDIGO];
    for (let v = 0; v < 2; v++) {
      for (const top of [false, true]) {
        const pc = canvas();
        for (let y = 0; y < S; y++) {
          const slip = (y * 5 + v * 3) % 7 === 0 ? 3 + v : 0;
          for (let x = 0; x < S; x++) {
            const band = BANDS[Math.floor(y / 2) % BANDS.length];
            const n = hash2((x + slip) % S, y, 941 + v);
            pc.set(x, y, n > 0.9 ? shade(band, 1.25) : n < 0.06 ? shade(band, 0.75) : band);
          }
          // A torn row: a strip of the wrong colour
          if (slip) for (let x = 0; x < 5; x++) pc.set((x + v * 7 + slip) % S, y, x % 2 ? MAGENTA_D : CYAN);
        }
        if (top) {
          pc.rect(0, 0, S, 2, hex('#4ade80'));
          pc.rect(0, 0, S, 1, hex('#bbf7d0'));
          pc.rect(0, 2, S, 1, hex('#15803d'));
          // The top edge is off by a few pixels in one place
          pc.rect(v ? 9 : 3, 0, 4, 2, CYAN);
          pc.rect(v ? 9 : 3, 2, 4, 1, hex('#0e7490'));
        }
        add(`t_glitch${top ? '_top' : ''}_${v}`, pc);
      }
    }
    // Missing texture: a magenta-and-black checker
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) pc.set(x, y, (x >> 3) ^ (y >> 3) ? BLACK : MAGENTA);
      pc.set(2, 2, hex('#f5b8ff'));
      pc.set(10, 10, hex('#f5b8ff'));
      add('t_missing', pc);
    }
    // The three data blocks: a bevelled block with its mark on the face
    const block = (pc: ReturnType<typeof canvas>, base: string, light: string, dark: string) => {
      pc.rect(0, 0, S, S, hex(base));
      pc.rect(0, 0, S, 2, hex(light));
      pc.rect(0, 0, 2, S, hex(light));
      pc.rect(0, 14, S, 2, hex(dark));
      pc.rect(14, 0, 2, S, hex(dark));
      pc.set(0, 15, hex(dark));
      pc.set(15, 0, hex(light));
    };
    const brickFace = (pc: ReturnType<typeof canvas>) => {
      // Bits: 1011 / 0110 in light pixels
      const bits = ['1011', '0110', '1101'];
      bits.forEach((row, j) => {
        for (let i = 0; i < 4; i++) {
          const x = 3 + i * 3;
          const y = 3 + j * 4;
          if (row[i] === '1') pc.rect(x, y, 1, 3, hex('#bfdbfe'));
          else {
            pc.rect(x - 1, y, 3, 1, hex('#93c5fd'));
            pc.rect(x - 1, y + 2, 3, 1, hex('#93c5fd'));
            pc.set(x - 1, y + 1, hex('#93c5fd'));
            pc.set(x + 1, y + 1, hex('#93c5fd'));
          }
        }
      });
    };
    const bounceFace = (pc: ReturnType<typeof canvas>) => {
      // Two chevrons pointing up, like a coiled spring
      for (const y0 of [4, 9]) {
        for (let i = 0; i < 5; i++) {
          pc.set(8 - i, y0 + i, hex('#dcfce7'));
          pc.set(7 + i, y0 + i, hex('#dcfce7'));
          pc.set(8 - i, y0 + i + 1, hex('#166534'));
          pc.set(7 + i, y0 + i + 1, hex('#166534'));
        }
      }
    };
    const heavyFace = (pc: ReturnType<typeof canvas>) => {
      // Rivets in the corners and a weight's handle in the middle
      for (const [x, y] of [[3, 3], [12, 3], [3, 12], [12, 12]]) {
        pc.set(x, y, hex('#e2e8f0'));
        pc.set(x + 1, y + 1, hex('#1e293b'));
      }
      pc.rect(5, 5, 6, 6, hex('#334155'));
      pc.rect(6, 6, 4, 4, hex('#475569'));
      pc.rect(7, 4, 2, 2, hex('#94a3b8'));
      pc.rect(6, 7, 4, 1, hex('#94a3b8'));
    };
    const kinds: Array<[string, string, string, string, (pc: ReturnType<typeof canvas>) => void]> = [
      ['brick', '#2563eb', '#60a5fa', '#1e3a8a', brickFace],
      ['bounce', '#16a34a', '#4ade80', '#14532d', bounceFace],
      ['heavy', '#64748b', '#94a3b8', '#1e293b', heavyFace],
    ];
    for (const [name, base, light, dark, face] of kinds) {
      {
        const pc = canvas();
        block(pc, base, light, dark);
        face(pc);
        add(name === 'brick' ? 't_data_brick' : name === 'bounce' ? 't_bounce_byte' : 't_heavy_byte', pc);
      }
      // A pasted copy: paler, with a marching dashed outline (2 frames)
      for (let f = 0; f < 2; f++) {
        const pc = canvas();
        block(pc, base, light, dark);
        face(pc);
        for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) {
          const c = pc.get(x, y);
          pc.set(x, y, mix(c, WHITE, 0.28));
        }
        for (let i = 0; i < S; i++) {
          const on = ((i + f * 2) >> 1) % 2 === 0;
          const cc = on ? WHITE : BLACK;
          pc.set(i, 0, cc);
          pc.set(S - 1 - i, S - 1, cc);
          pc.set(0, S - 1 - i, cc);
          pc.set(S - 1, i, cc);
        }
        add(`t_paste_${name}_${f}`, pc);
      }
    }
    // Static: grey snow that never sits still (4 frames), with a crackling
    // white edge on top
    for (let f = 0; f < 4; f++) {
      for (const top of [false, true]) {
        const pc = canvas();
        for (let y = 0; y < S; y++) {
          for (let x = 0; x < S; x++) {
            const n = hash2(x, y, 951 + f * 17);
            const g = Math.round(40 + n * 170);
            pc.set(x, y, n > 0.94 ? WHITE : [g, g, Math.min(255, g + 12), 255]);
          }
          // A rolling scanline
          if ((y + f * 4) % 16 === 0) for (let x = 0; x < S; x++) pc.set(x, y, hex('#d4d4dc'));
        }
        if (top) {
          for (let x = 0; x < S; x++) {
            const h = Math.floor(hash2(x, f, 957) * 3);
            for (let y = 0; y < h; y++) pc.clear(x, y);
            pc.set(x, h, WHITE);
          }
        }
        add(`t_static${top ? '_top' : ''}_${f}`, pc);
      }
    }
    // Byte plate: a yellow pressure plate set in the corrupted ground (up:
    // with a ▼ arrow; down: flush, with a green light)
    for (const down of [false, true]) {
      const pc = canvas();
      for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) pc.set(x, y, BANDS[Math.floor(y / 2) % BANDS.length]);
      const py = down ? 2 : 0;
      pc.rect(1, py, 14, 4, down ? hex('#a16207') : hex('#facc15'));
      pc.rect(1, py, 14, 1, down ? hex('#ca8a04') : hex('#fef08a'));
      pc.rect(1, py + 3, 14, 1, hex('#713f12'));
      if (!down) {
        pc.rect(6, 5, 4, 1, hex('#facc15'));
        pc.rect(7, 6, 2, 1, hex('#facc15'));
      } else {
        pc.rect(7, 7, 2, 2, hex('#4ade80'));
        pc.set(7, 7, hex('#dcfce7'));
      }
      add(down ? 't_plate_down' : 't_byte_plate', pc);
    }
    // Corrupted gate: a wall of scrambled pixels in magenta and cyan (2 frames)
    for (let f = 0; f < 2; f++) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        const shift = Math.floor(hash2(y, f, 961) * 6);
        for (let x = 0; x < S; x++) {
          const n = hash2((x + shift) % S, y >> 1, 963 + f);
          pc.set(x, y, n < 0.35 ? BLACK : n < 0.6 ? MAGENTA_D : n < 0.8 ? MAGENTA : n < 0.93 ? CYAN : WHITE);
        }
      }
      pc.rect(0, 0, 1, S, BLACK);
      pc.rect(15, 0, 1, S, BLACK);
      add(`t_glitch_gate_${f}`, pc);
    }
    // The Checksum Altar: a pedestal with a glowing socket on top
    {
      const pc = canvas();
      pc.rect(2, 4, 12, 12, VIOLET);
      pc.rect(2, 4, 2, 12, VIOLET_L);
      pc.rect(12, 4, 2, 12, PLUM);
      pc.rect(0, 13, S, 3, INDIGO);
      pc.rect(0, 13, S, 1, VIOLET_L);
      pc.rect(1, 1, 14, 3, PLUM);
      pc.rect(1, 1, 14, 1, VIOLET_L);
      pc.rect(5, 0, 6, 3, hex('#0e7490'));
      pc.rect(6, 1, 4, 2, CYAN);
      pc.set(7, 1, CYAN_L);
      // A checksum on its face: a column of tiny hex digits
      for (let k = 0; k < 3; k++) {
        pc.rect(6, 6 + k * 2, 1, 1, CYAN);
        pc.rect(8, 6 + k * 2, 2, 1, k % 2 ? MAGENTA : CYAN);
      }
      add('t_altar', pc);
    }
    // A circuit board (STONE in the cartridge): green, with copper traces
    // and solder dots
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 967 + v, hex('#14532d'), hex('#0f3d22'), hex('#166534'), 0.12, 0.1);
      const TRACE = hex('#b45309');
      const TRACE_L = hex('#f59e0b');
      if (v === 0) {
        pc.rect(0, 5, 9, 1, TRACE);
        pc.rect(8, 5, 1, 7, TRACE);
        pc.rect(8, 11, 8, 1, TRACE);
        pc.disc(8, 5, 1, TRACE_L);
      } else {
        pc.rect(4, 0, 1, 10, TRACE);
        pc.rect(4, 9, 12, 1, TRACE);
        pc.rect(11, 2, 1, 8, TRACE);
        pc.disc(11, 2, 1, TRACE_L);
      }
      pc.set(2, 13, hex('#e5e7eb'));
      pc.set(13, 3, hex('#e5e7eb'));
      add(`t_pcb_${v}`, pc);
    }
    // Backdrops: a dark grid in the cave and the vault
    for (const vault of [false, true]) {
      const pc = canvas();
      for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) {
        const line = x === 0 || y === 0;
        pc.set(x, y, line ? (vault ? hex('#3b0f4a') : hex('#1e1b4b')) : vault ? hex('#160a20') : hex('#0f0c24'));
      }
      if (vault) pc.set(8, 8, hex('#5b1a70'));
      add(vault ? 'bg_cartvault' : 'bg_cartgrid', pc);
    }
  }
  // R-28 Dusk Plaza: checkered marble, pastel walls, escalator steps and
  // moving walkways (with arrows for the way they run now), rolled-down
  // shutters, cart plates and two mall backdrops
  {
    const MARBLE = hex('#f8fafc');
    const MARBLE_V = hex('#e2e8f0');
    const PINKM = hex('#f9a8d4');
    const PINKM_V = hex('#f472b6');
    const TEAL = hex('#2dd4bf');
    const TEAL_D = hex('#0f766e');
    const TEAL_L = hex('#99f6e4');
    const STEEL = hex('#94a3b8');
    const STEEL_L = hex('#cbd5e1');
    const STEEL_D = hex('#475569');
    const BELT = hex('#334155');
    const LILAC = hex('#e9d5ff');
    const LILAC_D = hex('#c4b5fd');
    const GOLDY = hex('#facc15');
    // Checkered marble: big pink and white squares with fine grey veins
    for (let v = 0; v < 2; v++) {
      for (const top of [false, true]) {
        const pc = canvas();
        for (let y = 0; y < S; y++) {
          for (let x = 0; x < S; x++) {
            const pinkSq = ((x >> 3) + (y >> 3) + v) % 2 === 1;
            const vein = Math.abs(((x + y * 2 + v * 5) % 11) - 5) === 0 && hash2(x, y, 971 + v) > 0.45;
            pc.set(x, y, pinkSq ? (vein ? PINKM_V : PINKM) : vein ? MARBLE_V : MARBLE);
          }
        }
        if (top) {
          pc.rect(0, 0, S, 2, TEAL);
          pc.rect(0, 0, S, 1, TEAL_L);
          pc.rect(0, 2, S, 1, TEAL_D);
        }
        add(`t_plaza_floor${top ? '_top' : ''}_${v}`, pc);
      }
    }
    // Pastel wall: lilac plaster with a teal stripe and a thin gold trim
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 975 + v, LILAC, LILAC_D, hex('#f5f3ff'), 0.06, 0.06);
      pc.rect(0, 9, S, 2, TEAL);
      pc.rect(0, 9, S, 1, TEAL_L);
      pc.rect(0, 12, S, 1, hex('#fde68a'));
      if (v === 1) pc.rect(7, 0, 1, 9, LILAC_D);
      add(`t_plaza_wall_${v}`, pc);
    }
    // Escalator steps: a steel step with a grooved tread, the teal side
    // panel and a chevron for the way it runs now (2 frames of moving
    // grooves). The stairs rise to the right (r) or the left (l)
    for (const rise of ['r', 'l']) {
      for (const up of [true, false]) {
        for (let f = 0; f < 2; f++) {
          const pc = canvas();
          pc.rect(0, 0, S, S, STEEL);
          // The tread on top, its grooves moving with the belt
          pc.rect(0, 0, S, 4, STEEL_L);
          for (let x = 0; x < S; x++) if ((x + f * 2) % 4 === 0) pc.rect(x, 0, 1, 4, STEEL);
          pc.rect(0, 4, S, 1, STEEL_D);
          // The riser on the high side, the side panel below
          const hx = rise === 'r' ? 13 : 0;
          pc.rect(hx, 5, 3, 11, STEEL_D);
          pc.rect(0, 10, S, 6, TEAL);
          pc.rect(0, 10, S, 1, TEAL_L);
          pc.rect(0, 15, S, 1, TEAL_D);
          // The arrow: which way it carries you
          const right = (rise === 'r') === up;
          const ay = up ? 6 : 8;
          const cx = 8;
          for (let k = 0; k < 3; k++) {
            const dx = right ? k : -k;
            const dy = up ? -k : k;
            pc.set(cx + dx, ay + 1 + dy, GOLDY);
            pc.set(cx + dx - (right ? 1 : -1), ay + 1 + dy, GOLDY);
          }
          pc.set(cx + (right ? 2 : -2), ay + 1 + (up ? -2 : 2), hex('#fef9c3'));
          add(`t_esc_${rise}_${up ? 'up' : 'dn'}_${f}`, pc);
        }
      }
    }
    // Moving walkway: a dark rubber belt with teal chevrons sliding along
    // (4 frames each way) and steel combs at the edges
    for (const dir of ['r', 'l']) {
      for (let f = 0; f < 4; f++) {
        const pc = canvas();
        pc.rect(0, 0, S, S, STEEL_D);
        pc.rect(0, 0, S, 5, BELT);
        pc.rect(0, 0, S, 1, hex('#64748b'));
        for (let k = 0; k < 2; k++) {
          const base = ((k * 8 + f * 2) % S);
          const x0 = dir === 'r' ? base : S - 1 - base;
          for (let j = 0; j < 3; j++) {
            pc.set(x0 + (dir === 'r' ? -j : j), 1 + j, TEAL_L);
            pc.set(x0 + (dir === 'r' ? -j : j), 3 - j + 1, TEAL);
          }
        }
        pc.rect(0, 5, S, 1, STEEL_L);
        pc.rect(0, 10, S, 6, TEAL);
        pc.rect(0, 10, S, 1, TEAL_L);
        add(`t_walk_${dir}_${f}`, pc);
      }
    }
    // A rolled-down shop shutter: grey corrugated slats with a handle
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) pc.rect(0, y, S, 1, y % 4 === 0 ? STEEL_L : y % 4 === 3 ? STEEL_D : STEEL);
      pc.rect(0, 0, 1, S, STEEL_D);
      pc.rect(15, 0, 1, S, STEEL_D);
      pc.rect(6, 12, 4, 1, BELT);
      add('t_shutter', pc);
    }
    // Cart plate: a yellow plate with a little cart on it set into the
    // marble (up), or pressed flush with a green light (down)
    for (const down of [false, true]) {
      const pc = canvas();
      for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) pc.set(x, y, ((x >> 3) + (y >> 3)) % 2 ? PINKM : MARBLE);
      const py = down ? 2 : 0;
      pc.rect(1, py, 14, 4, down ? hex('#a16207') : GOLDY);
      pc.rect(1, py, 14, 1, down ? hex('#ca8a04') : hex('#fef08a'));
      pc.rect(1, py + 3, 14, 1, hex('#713f12'));
      if (!down) {
        // A tiny cart glyph under the plate
        pc.rect(5, 6, 6, 3, BELT);
        pc.set(5, 9, BELT);
        pc.set(10, 9, BELT);
        pc.set(11, 5, BELT);
      } else {
        pc.rect(7, 7, 2, 2, hex('#4ade80'));
        pc.set(7, 7, hex('#dcfce7'));
      }
      add(down ? 't_cart_plate_down' : 't_cart_plate', pc);
    }
    // Backdrops: a warm pastel mall wall with tall panels, and a dim one
    // for the closed wing and the service corridors
    for (const dim of [false, true]) {
      const pc = canvas();
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          const seam = x === 0 || x === 15;
          const base = dim ? hex('#3b2f5c') : hex('#5b3f7a');
          pc.set(x, y, seam ? shade(base, 0.8) : y < 2 ? shade(base, 1.12) : base);
        }
      if (!dim) pc.rect(7, 4, 2, 2, hex('#7c5a9c'));
      else pc.set(4, 11, hex('#4c3d73'));
      add(dim ? 'bg_mall_dim' : 'bg_mall', pc);
    }
  }
  // R-29 Bounce Fair: a boardwalk, candy-striped walls, the inflatables
  // (Puffy Blocks, Bounce Domes and Inflatable Tubes) in their three stages,
  // with rounded edges where a block ends, the foam-ball pit and two
  // backdrops (a striped tent and the pump works)
  {
    const PLANK = hex('#c08457');
    const PLANK_D = hex('#8a5a36');
    const PLANK_L = hex('#e0a878');
    const RED = hex('#ef4444');
    const CREAM = hex('#fff7ed');
    const CREAM_D = hex('#fde2c8');
    // Boardwalk planks, with a red-and-white striped edge where you walk
    for (let v = 0; v < 2; v++) {
      for (const top of [false, true]) {
        const pc = canvas();
        for (let y = 0; y < S; y++) {
          for (let x = 0; x < S; x++) {
            const seam = y % 5 === 4 || ((x + (Math.floor(y / 5) % 2) * 8 + v * 4) % 16 === 0);
            const grain = hash2(x, y, 990 + v) > 0.9;
            pc.set(x, y, seam ? PLANK_D : grain ? PLANK_L : PLANK);
          }
        }
        // Nail heads
        pc.set(3 + v * 6, 2, hex('#475569'));
        pc.set(11 - v * 4, 7, hex('#475569'));
        if (top) {
          for (let x = 0; x < S; x++) pc.rect(x, 0, 1, 3, ((x >> 2) % 2) ? CREAM : RED);
          pc.rect(0, 3, S, 1, PLANK_D);
        }
        add(`t_fair_floor${top ? '_top' : ''}_${v}`, pc);
      }
    }
    // Candy-striped wall: diagonal red and cream stripes of tent canvas (period
    // 8, so the stripes run on from one cell to the next). Deep inside a big
    // wall the canvas is quilted and quieter, so a cliff doesn't buzz.
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          const band = (((x + y) >> 2) % 2) === 0;
          const n = hash2(x, y, 993 + v);
          pc.set(x, y, band ? (n > 0.92 ? hex('#dc2626') : RED) : n > 0.92 ? CREAM_D : CREAM);
        }
      add(`t_fair_wall_${v}`, pc);
      const q = canvas();
      const QA = hex('#b9475a');
      const QB = hex('#a33a4e');
      const QS = hex('#7f2a3d');
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          const seam = x === 0 || y === 0;
          const n = hash2(x, y, 997 + v);
          q.set(x, y, seam ? QS : (x + y) % 16 < 8 ? (n > 0.9 ? QB : QA) : n > 0.9 ? QA : QB);
        }
      // Button tufts where the quilting crosses
      q.set(8, 8, hex('#fde68a'));
      q.set(8 + (v ? -4 : 4), 4, hex('#e58a9a'));
      add(`t_fair_wall_in_${v}`, q);
    }
    // The inflatables. mask: bit 1 the same inflatable goes on to the left,
    // 2 to the right, 4 above, 8 below (no edge there, only a seam)
    const FAM: Record<string, [RGBA, RGBA, RGBA, RGBA]> = {
      // base, dark, light, accent
      puff: [hex('#ef4444'), hex('#991b1b'), hex('#fecaca'), hex('#facc15')],
      dome: [hex('#3b82f6'), hex('#1e3a8a'), hex('#bfdbfe'), hex('#ffffff')],
      tube: [hex('#22c55e'), hex('#14532d'), hex('#bbf7d0'), hex('#facc15')],
    };
    for (const fam of ['puff', 'dome', 'tube']) {
      const [base, dark, light, acc] = FAM[fam];
      for (const stage of [1, 2]) {
        for (let mask = 0; mask < 16; mask++) {
          const pc = canvas();
          const openL = !(mask & 1);
          const openR = !(mask & 2);
          const openU = !(mask & 4);
          const openD = !(mask & 8);
          const horiz = (mask & 3) !== 0 || (mask & 12) === 0;
          const rad = stage === 2 ? 5 : 4;
          for (let y = 0; y < S; y++) {
            for (let x = 0; x < S; x++) {
              // Rounded corners where two open sides meet
              const cxr = openL && x < rad ? rad - x : openR && x > S - 1 - rad ? x - (S - 1 - rad) : 0;
              const cyr = openU && y < rad ? rad - y : openD && y > S - 1 - rad ? y - (S - 1 - rad) : 0;
              if (cxr > 0 && cyr > 0 && cxr * cxr + cyr * cyr > rad * rad) continue;
              // Distance to the nearest open edge (for the puffy shading)
              let d = 99;
              if (openL) d = Math.min(d, x);
              if (openR) d = Math.min(d, S - 1 - x);
              if (openU) d = Math.min(d, y);
              if (openD) d = Math.min(d, S - 1 - y);
              if (cxr > 0 && cyr > 0) d = Math.min(d, rad - Math.sqrt(cxr * cxr + cyr * cyr));
              let c = stage === 2 ? shade(base, 1.1) : base;
              if (fam === 'dome' && (((x + 2) >> 2) % 2) === 0) c = stage === 2 ? acc : mix(acc, base, 0.25);
              if (fam === 'tube') {
                const ring = horiz ? x % 8 === 3 || x % 8 === 4 : y % 8 === 3 || y % 8 === 4;
                if (ring) c = acc;
              }
              if (d < 1) c = dark;
              else if (d < 2.5) c = mix(c, dark, stage === 2 ? 0.35 : 0.45);
              // Light from the top left
              const lightSide = (openU && y >= 1 && y < 4) || (openL && x >= 1 && x < 3);
              if (d >= 1 && lightSide && !(openR && x > S - 4) && !(openD && y > S - 4)) c = mix(c, light, stage === 2 ? 0.55 : 0.35);
              pc.set(x, y, c);
            }
          }
          // Seams to the neighbours (stitched) and wrinkles or a shine
          if (!openR) for (let y = 2; y < S - 2; y += 3) pc.set(S - 1, y, mix(base, dark, 0.6));
          if (!openD) for (let x = 2; x < S - 2; x += 3) pc.set(x, S - 1, mix(base, dark, 0.6));
          if (stage === 1) {
            pc.set(6, 9, mix(base, dark, 0.5));
            pc.set(7, 10, mix(base, dark, 0.5));
            pc.set(10, 6, mix(base, dark, 0.4));
          } else {
            pc.rect(4, 4, 3, 1, hex('#ffffff'));
            pc.set(4, 5, hex('#ffffff'));
            pc.set(11, 11, light);
          }
          add(`t_${fam}_${stage}_${mask}`, pc);
        }
      }
      // Flat: a crumpled skin on the ground (pile), or only a faint dashed
      // outline where the rest of it hangs above the pile (ghost)
      {
        const pc = canvas();
        for (let x = 0; x < S; x++) {
          const h = 3 + Math.round(Math.sin(x * 1.3 + fam.length) * 1.2 + hash2(x, 1, 997) * 1.4);
          for (let y = S - h; y < S; y++) pc.set(x, y, y === S - h ? light : (x + y) % 5 === 0 ? dark : base);
        }
        pc.set(5, S - 2, dark);
        pc.set(11, S - 3, dark);
        add(`t_${fam}_flat`, pc);
      }
      {
        const pc = canvas();
        const ghost: RGBA = [light[0], light[1], light[2], 110];
        for (let k = 0; k < S; k += 3) {
          pc.set(k, 0, ghost);
          pc.set(k, S - 1, ghost);
          pc.set(0, k, ghost);
          pc.set(S - 1, k, ghost);
        }
        add(`t_${fam}_ghost`, pc);
      }
    }
    // Foam-ball pit: packed balls in primary colours (the top row shows
    // round tops that jiggle; 2 frames)
    const BALLS = [hex('#ef4444'), hex('#facc15'), hex('#3b82f6'), hex('#22c55e'), hex('#f8fafc'), hex('#f472b6')];
    // Deeper down the balls sit in shadow, so a full screen of pit stays readable
    for (const [top, deep] of [[false, false], [true, false], [false, true]] as const) {
      for (let f = 0; f < 2; f++) {
        const pc = canvas();
        if (!top) pc.rect(0, 0, S, S, hex(deep ? '#111827' : '#1e293b'));
        else pc.rect(0, 5, S, S - 5, hex('#1e293b'));
        const pts: [number, number][] = [];
        for (let y = top ? 4 : 1; y < S + 2; y += 5) for (let x = (Math.floor(y / 5) % 2) * 2 - 1; x < S + 3; x += 5) pts.push([x, y]);
        pts.forEach(([x, y], i) => {
          const jig = top && y <= 4 ? ((i + f) % 2) : 0;
          const b0 = BALLS[Math.floor(hash2(x, y, 1001 + f * (top ? 1 : 0)) * BALLS.length)];
          const bc = deep ? mix(b0, hex('#1e1b4b'), 0.45) : b0;
          pc.disc(x, y - jig, 2.4, bc);
          pc.set(x - 1, y - 1 - jig, mix(bc, hex('#ffffff'), deep ? 0.3 : 0.6));
        });
        add(`t_ball_pit${top ? '_top' : deep ? '_deep' : ''}_${f}`, pc);
      }
    }
    // Backdrops: the inside of a striped tent, and the dark pump works with
    // pipes and rivets
    {
      const pc = canvas();
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          const band = (x >> 3) % 2 === 0;
          const n = hash2(x, y, 1007) > 0.94;
          pc.set(x, y, band ? (n ? hex('#7f1d1d') : hex('#991b1b')) : n ? hex('#9a7b6a') : hex('#a8907e'));
        }
      add('bg_fair_tent', pc);
    }
    {
      const pc = canvas();
      speckle(pc, 1009, hex('#334155'), hex('#1e293b'), hex('#475569'), 0.08, 0.05);
      pc.rect(0, 5, S, 3, hex('#64748b'));
      pc.rect(0, 5, S, 1, hex('#94a3b8'));
      pc.rect(0, 7, S, 1, hex('#1e293b'));
      pc.rect(6, 4, 2, 5, hex('#475569'));
      pc.set(2, 13, hex('#94a3b8'));
      pc.set(13, 13, hex('#94a3b8'));
      add('bg_works', pc);
    }
  }
  // R-30 Flipper Heights: the cabinet's floor (a dark playfield with a
  // neon strip where you walk), its walls (a neon grid on dark violet,
  // plain deep inside the cabinet body), the chrome rails, drop targets
  // standing up or knocked down, the lit gates and two backdrops (the
  // playfield with its inserts, and the works of the Tilt Mechanism)
  {
    const NAVY = hex('#1e1b4b');
    const NAVY_D = hex('#120f33');
    const NAVY_L = hex('#2e2a6b');
    const NEON = hex('#22d3ee');
    const NEON_L = hex('#a5f3fc');
    const MAGENTA = hex('#f472b6');
    for (let v = 0; v < 2; v++) {
      for (const top of [false, true]) {
        const pc = canvas();
        for (let y = 0; y < S; y++)
          for (let x = 0; x < S; x++) {
            const seam = y === 15 || (x + v * 8) % 16 === 0;
            const n = hash2(x, y, 1101 + v);
            pc.set(x, y, seam ? NAVY_D : n > 0.93 ? NAVY_L : NAVY);
          }
        // A rivet
        pc.set(4 + v * 7, 9, hex('#64748b'));
        if (top) {
          pc.rect(0, 0, S, 1, NEON_L);
          pc.rect(0, 1, S, 2, NEON);
          pc.rect(0, 3, S, 1, hex('#0e7490'));
          // Little chase lights along the strip
          pc.set(3 + v * 8, 1, hex('#ffffff'));
        }
        add(`t_flip_floor${top ? '_top' : ''}_${v}`, pc);
      }
    }
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      const W = hex('#2b1f5c');
      const W2 = hex('#34276e');
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          const grid = x === 0 || y === 0;
          const n = hash2(x, y, 1105 + v);
          pc.set(x, y, grid ? (v ? hex('#7c3aed') : hex('#6d28d9')) : n > 0.9 ? W2 : W);
        }
      // A glowing dot where the grid lines cross
      pc.set(0, 0, v ? MAGENTA : NEON);
      pc.set(8, 8, hex('#3f2f80'));
      add(`t_flip_wall_${v}`, pc);
      const q = canvas();
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          const n = hash2(x, y, 1109 + v);
          q.set(x, y, n > 0.92 ? hex('#2a2160') : hex('#221a4a'));
        }
      q.set(3 + v * 8, 4 + v * 6, hex('#3b2f80'));
      add(`t_flip_wall_in_${v}`, q);
    }
    // Chrome rail: two bars on posts, open below (you can jump up through)
    {
      const pc = canvas();
      const CH = hex('#cbd5e1');
      const CH_D = hex('#64748b');
      pc.rect(0, 0, S, 1, hex('#ffffff'));
      pc.rect(0, 1, S, 2, CH);
      pc.rect(0, 3, S, 1, CH_D);
      pc.rect(0, 5, S, 1, CH);
      pc.rect(0, 6, S, 1, CH_D);
      pc.rect(3, 4, 1, 1, CH_D);
      pc.rect(11, 4, 1, 1, CH_D);
      // Posts down to the girder under it
      pc.rect(3, 7, 2, 9, hex('#475569'));
      pc.rect(3, 7, 1, 9, hex('#64748b'));
      pc.rect(11, 7, 2, 9, hex('#475569'));
      pc.rect(11, 7, 1, 9, hex('#64748b'));
      add('t_flip_rail', pc);
    }
    // Drop targets: a coloured plate with a white stripe on a chrome base
    const TCOL = [hex('#f472b6'), hex('#facc15'), hex('#22d3ee')];
    TCOL.forEach((tc, i) => {
      const pc = canvas();
      pc.rect(2, 0, 12, 14, tc);
      pc.rect(2, 0, 12, 1, mix(tc, hex('#ffffff'), 0.5));
      pc.rect(2, 0, 1, 14, mix(tc, hex('#ffffff'), 0.3));
      pc.rect(13, 0, 1, 14, shade(tc, 0.6));
      pc.rect(3, 6, 10, 2, hex('#ffffff'));
      pc.rect(1, 14, 14, 2, hex('#94a3b8'));
      pc.rect(1, 15, 14, 1, hex('#475569'));
      add(`t_drop_target_${i}`, pc);
    });
    {
      // Knocked down: only its top edge shows in the slot, and a faint
      // outline where it stood
      const pc = canvas();
      const ghost = hex('#f472b6', 90);
      for (let k = 2; k < 14; k += 3) {
        pc.set(k, 0, ghost);
        pc.set(2, k, ghost);
        pc.set(13, k, ghost);
      }
      pc.rect(1, 13, 14, 1, hex('#be185d'));
      pc.rect(1, 14, 14, 2, hex('#475569'));
      add('t_drop_down', pc);
    }
    // Lit gate: chrome bars behind a pulsing yellow glow (2 frames)
    for (let f = 0; f < 2; f++) {
      const pc = canvas();
      pc.rect(0, 0, S, S, hex('#422006', 200));
      for (let x = 1; x < S; x += 5) {
        pc.rect(x, 0, 2, S, hex('#facc15'));
        pc.rect(x, 0, 1, S, hex('#fef9c3'));
      }
      pc.rect(0, f ? 3 : 11, S, 2, hex('#fde047'));
      add(`t_flip_gate_${f}`, pc);
    }
    // Backdrops: the playfield (deep blue with faint arrow inserts) and the
    // dark works of the Tilt Mechanism (a girder and rivets)
    for (const arrow of [false, true]) {
      const pc = canvas();
      for (let y = 0; y < S; y++)
        for (let x = 0; x < S; x++) {
          const n = hash2(x, y, 1113);
          pc.set(x, y, n > 0.96 ? hex('#1e2a6e') : hex('#151a4a'));
        }
      if (arrow) {
        // An arrow insert pointing up, here and there on the playfield
        const A = hex('#2a347f');
        for (let k = 0; k < 4; k++) {
          pc.rect(7 - k, 4 + k, 1, 1, A);
          pc.rect(8 + k, 4 + k, 1, 1, A);
        }
        pc.rect(7, 4, 2, 7, A);
      }
      add(arrow ? 'bg_playfield_arrow' : 'bg_playfield', pc);
    }
    {
      const pc = canvas();
      speckle(pc, 1117, hex('#1f1b38'), hex('#17142b'), hex('#2a2550'), 0.08, 0.05);
      pc.rect(0, 10, S, 2, hex('#3f3a6b'));
      pc.rect(0, 10, S, 1, hex('#57518f'));
      for (let x = 2; x < S; x += 6) pc.set(x, 11, hex('#8b85c7'));
      pc.rect(7, 0, 1, 10, hex('#2a2550'));
      add('bg_cabinet', pc);
    }
  }
  // R-34 BOOMERANG SAVANNA: golden grass over red earth, the carved sun
  // totems (dark, and glowing once lit), reed gates, ropes and the planks of
  // a drawbridge deck
  {
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 821 + v, hex('#b45309'), hex('#92400e'), hex('#c2410c'), 0.12, 0.08);
      for (let x = 0; x < S; x++) {
        const h = 3 + Math.floor(hash2(x, v, 823) * 3);
        for (let y = 0; y < h; y++) pc.set(x, y, y === 0 ? hex('#fde68a') : y === h - 1 ? hex('#a16207') : hex('#eab308'));
        if (hash2(x, v, 827) > 0.8) pc.set(x, 0, hex('#fef3c7'));
      }
      add(`t_savanna_grass_${v}`, pc);
    }
    {
      const pc = canvas();
      speckle(pc, 831, hex('#b45309'), hex('#92400e'), hex('#c2410c'), 0.14, 0.1);
      add('t_savanna_dirt', pc);
    }
    const totem = (lit: number) => {
      // A carved wooden head with a sun on its brow
      const pc = canvas();
      for (let y = 0; y < S; y++) for (let x = 2; x < 14; x++) pc.set(x, y, (x + y) % 7 === 0 ? hex('#5b3416') : hex('#7c4a26'));
      pc.rect(2, 0, 12, 1, hex('#a0693a'));
      const sun = lit < 0 ? hex('#57534e') : lit === 0 ? hex('#facc15') : hex('#fde68a');
      pc.rect(6, 2, 4, 4, sun);
      if (lit >= 0) for (const [x, y] of [[5, 1], [10, 1], [5, 6], [10, 6], [4, 3], [11, 4]]) pc.set(x, y, sun);
      pc.rect(4, 9, 3, 2, lit < 0 ? hex('#1c1917') : hex('#fef3c7'));
      pc.rect(9, 9, 3, 2, lit < 0 ? hex('#1c1917') : hex('#fef3c7'));
      pc.rect(5, 13, 6, 1, hex('#1c1917'));
      return pc;
    };
    add('t_totem', totem(-1));
    add('t_totem_lit_0', totem(0));
    add('t_totem_lit_1', totem(1));
    {
      const pc = canvas();
      for (let x = 0; x < S; x++) for (let y = 0; y < S; y++) if (x % 3 !== 2) pc.set(x, y, (x + Math.floor(y / 5)) % 2 === 0 ? hex('#a3a34a') : hex('#84843a'));
      pc.rect(0, 5, S, 1, hex('#5b3416'));
      pc.rect(0, 11, S, 1, hex('#5b3416'));
      add('t_reed_gate', pc);
    }
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        pc.set(7 + ((y >> 1) % 2), y, hex('#d4b483'));
        pc.set(8 - ((y >> 1) % 2), y, hex('#9c7c4f'));
      }
      add('t_rope', pc);
    }
    {
      const pc = canvas();
      for (let x = 0; x < S; x++) {
        for (let y = 0; y < 6; y++) pc.set(x, y, y === 0 ? hex('#c08457') : x % 4 === 3 ? hex('#5b3416') : hex('#a0693a'));
      }
      pc.rect(0, 6, S, 1, hex('#d4b483'));
      add('t_deck', pc);
    }
  }
  // R-33 GEARWORK FOUNDRY: riveted iron floor plates, soot-black brick, the
  // brass hub of a gear and its iron arm (lying flat or standing up)
  {
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const plate = (x + v * 8) % 16 === 0 || y === S - 1;
          let c = plate ? hex('#1f2937') : hash2(x, y, 801 + v) > 0.88 ? hex('#4b5563') : hex('#565e6b');
          if (y === 0) c = hex('#9ca3af');
          if (y === 1 && !plate) c = hex('#6b7280');
          pc.set(x, y, c);
        }
      }
      pc.set(3 + v * 8, 3, hex('#d1d5db'));
      pc.set(12 - v * 8 + 8 * v, 3, hex('#d1d5db'));
      add(`t_foundry_floor_${v}`, pc);
    }
    {
      const pc = canvas();
      cobble(pc, 811, hex('#3f2a24'), hex('#1c1210'), hex('#5b3a30'), 4);
      for (let x = 0; x < S; x++) if (hash2(x, 3, 813) > 0.75) pc.set(x, 15, hex('#f97316', 120));
      add('t_foundry_wall', pc);
    }
    for (let f = 0; f < 2; f++) {
      // The hub: a brass cog with an axle (its teeth turn a little)
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const dx = x - 7.5;
          const dy = y - 7.5;
          const d = Math.hypot(dx, dy);
          const a = Math.atan2(dy, dx) + f * 0.4;
          const tooth = Math.cos(a * 8) > 0.3;
          if (d < 4.5) pc.set(x, y, d < 2 ? hex('#374151') : hex('#facc15'));
          else if (d < 6.5) pc.set(x, y, hex('#d4a017'));
          else if (d < 8 && tooth) pc.set(x, y, hex('#92600a'));
        }
      }
      add(`t_hub_${f}`, pc);
    }
    for (const vert of [false, true]) {
      // The arm: an iron girder with rivets and a brass edge
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          // Flat arms sit flush with the top of their cells (you stand on
          // them); standing arms are centred
          const a = vert ? x : y;
          const b = vert ? y : x;
          const lo = vert ? 2 : 0;
          const hi = vert ? 13 : 12;
          if (a < lo || a > hi) continue;
          let c = a === lo ? hex('#d4a017') : a === hi ? hex('#92600a') : hex('#6b7280');
          if (a > lo + 1 && a < hi - 1 && b % 8 === 3 && (a === lo + 2 || a === hi - 2)) c = hex('#d1d5db');
          pc.set(x, y, c);
        }
      }
      add(vert ? 't_arm_v' : 't_arm_h', pc);
    }
  }
  // R-32 SHADOW PLAYHOUSE: worn stage boards, the painted black walls of the
  // wings, cardboard flats, the shadows they cast (a crisp violet edge you
  // stand on over a soft body of darkness) and the paper screens, lit and in
  // shadow
  {
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const seam = (x + (Math.floor(y / 4) % 2) * 8 + v * 4) % 16 === 0;
          const grain = hash2(x, y, 771 + v) > 0.82;
          let c = y % 4 === 3 ? hex('#5b3416') : seam ? hex('#4a2a12') : grain ? hex('#8a5a2e') : hex('#a0693a');
          if (y === 0) c = hex('#d9a066');
          if (y === 1 && !seam) c = hex('#b97d45');
          pc.set(x, y, c);
        }
      }
      pc.set(3 + v * 7, 2, hex('#2b1608'));
      add(`t_stage_floor_${v}`, pc);
    }
    {
      const pc = canvas();
      speckle(pc, 781, hex('#1f1b24'), hex('#15121a'), hex('#2c2733'), 0.12, 0.08);
      for (let x = 0; x < S; x++) if (hash2(x, 0, 783) > 0.7) pc.set(x, 7, hex('#2c2733'));
      add('t_stage_wall', pc);
    }
    for (let v = 0; v < 2; v++) {
      // Cardboard painted on its face: corrugated edges and a brush stroke
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const flute = (x + y * 0) % 3 === 0;
          pc.set(x, y, flute ? hex('#c8a46a') : hex('#d8b77d'));
        }
      }
      const paint = v === 0 ? hex('#4f7fb8') : hex('#c7553f');
      for (let x = 2; x < 14; x++) {
        const y0 = 4 + Math.round(Math.sin((x + v * 3) * 0.6) * 2);
        for (let y = y0; y < y0 + 4; y++) pc.set(x, y, hash2(x, y, 787 + v) > 0.2 ? paint : shade(paint, 0.8));
      }
      pc.rect(0, 0, S, 1, hex('#efd9a8'));
      pc.rect(0, S - 1, S, 1, hex('#8c6a3a'));
      pc.rect(0, 0, 1, S, hex('#b08a52'));
      pc.rect(S - 1, 0, 1, S, hex('#8c6a3a'));
      add(`t_prop_${v}`, pc);
    }
    {
      // The edge of a shadow: solid dark violet with a faint lit rim on top
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const a = y === 0 ? 255 : y === 1 ? 240 : 205;
          const c = y === 0 ? hex('#a78bfa') : y === 1 ? hex('#4c3d78') : hex('#1a1530');
          pc.set(x, y, [c[0], c[1], c[2], a]);
        }
      }
      for (let x = 0; x < S; x += 4) pc.set(x + 1, 0, hex('#ddd6fe'));
      add('t_shadow', pc);
      // The body of a shadow: see-through darkness
      const body = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const n = hash2(x, y, 791) > 0.92 ? 175 : 150;
          body.set(x, y, [20, 16, 38, n]);
        }
      }
      add('t_shadow_fill', body);
    }
    for (const dark of [false, true]) {
      // A paper screen in a wooden lattice: glowing cream while lit, a dim
      // violet you can walk through in shadow
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const frame = x === 0 || x === S - 1 || y % 8 === 0;
          const bar = x === 8;
          if (frame || bar) pc.set(x, y, dark ? hex('#3b2a1c', 220) : hex('#7c5a3a'));
          else if (dark) pc.set(x, y, hex('#2e2550', 120));
          else pc.set(x, y, hash2(x, y, 797) > 0.9 ? hex('#fde68a') : hex('#fff7d6'));
        }
      }
      add(dark ? 't_screen_dark' : 't_screen', pc);
    }
  }
  // R-31 WINDMILL HIGHLANDS: meadow grass with clover and daisies, the
  // sail-bridges (striped sailcloth on a wooden spar: red for the west wind,
  // blue for the east wind) and their folded outline, and the iron grate of
  // an updraft vent glowing with warm air
  {
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 751 + v, hex('#8b6a3f'), hex('#6b4f2c'), hex('#a9875a'), 0.12, 0.08);
      for (let x = 0; x < S; x++) {
        const depth = 3 + Math.floor(hash2(x, v, 753) * 3);
        for (let y = 0; y < depth; y++) {
          pc.set(x, y, y === 0 ? (hash2(x, 0, 755 + v) > 0.55 ? hex('#a3e635') : hex('#65d26e')) : y === depth - 1 ? hex('#2f7d32') : hex('#43a047'));
        }
      }
      // A daisy, or a clover leaf
      if (v === 0) {
        pc.set(5, 0, hex('#ffffff'));
        pc.set(4, 1, hex('#ffffff'));
        pc.set(6, 1, hex('#ffffff'));
        pc.set(5, 1, hex('#facc15'));
      } else {
        pc.set(10, 1, hex('#166534'));
        pc.set(11, 1, hex('#15803d'));
        pc.set(10, 2, hex('#15803d'));
      }
      add(`t_grass_meadow_${v}`, pc);
    }
    for (const [side, stripe, stripeD] of [
      ['west', hex('#dc2626'), hex('#991b1b')],
      ['east', hex('#0ea5e9'), hex('#0369a1')],
    ] as Array<[string, RGBA, RGBA]>) {
      // Lowered: a taut deck of sailcloth on a spar
      const pc = canvas();
      for (let x = 0; x < S; x++) {
        pc.set(x, 0, hex('#b07a40'));
        pc.set(x, 1, hex('#8a5a2b'));
        for (let y = 2; y < 6; y++) {
          const st = Math.floor((x + (side === 'west' ? 0 : 2)) / 4) % 2 === 0;
          pc.set(x, y, st ? (y === 5 ? stripeD : stripe) : y === 5 ? hex('#d6d3d1') : hex('#f5f5f4'));
        }
        pc.set(x, 6, hex('#57534e'));
      }
      // Rope ties at both ends
      pc.rect(0, 7, 1, 2, hex('#d4c08a'));
      pc.rect(15, 7, 1, 2, hex('#d4c08a'));
      add(`t_sail_${side}`, pc);
      // Folded: a faint dashed outline where the deck will come down, and
      // little arrows of the wind that lowers it
      const up = canvas();
      const pale = mix(stripe, hex('#ffffff'), 0.3);
      for (let x = 0; x < S; x++) if (x % 4 < 2) up.set(x, 1, [pale[0], pale[1], pale[2], 150]);
      for (let x = 0; x < S; x++) if (x % 4 >= 2) up.set(x, 5, [pale[0], pale[1], pale[2], 110]);
      const ax = side === 'west' ? 5 : 10;
      const d = side === 'west' ? 1 : -1;
      up.set(ax, 3, hex('#ffffff', 140));
      up.set(ax + d, 2, hex('#ffffff', 140));
      up.set(ax + d, 4, hex('#ffffff', 140));
      up.set(ax + 3 * d, 3, hex('#ffffff', 90));
      add(`t_sail_${side}_up`, up);
    }
    // UPDRAFT: an iron grate set in stone; warm light glows through its
    // slots (two frames)
    for (let f = 0; f < 2; f++) {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const frame = y < 2 || x === 0 || x === S - 1;
          if (frame) pc.set(x, y, y === 0 ? hex('#9ca3af') : hex('#4b5563'));
          else if (y < 8 && x % 3 === 1) pc.set(x, y, (x + f) % 2 === 0 ? hex('#fdba74') : hex('#fb923c'));
          else if (y < 8) pc.set(x, y, hex('#374151'));
          else pc.set(x, y, hash2(x, y, 761) > 0.85 ? hex('#6b7280') : hex('#57534e'));
        }
      }
      pc.rect(1, 8, S - 2, 1, hex('#1f2937'));
      add(`t_updraft_${f}`, pc);
    }
  }
  // CLOUD_SEA (2 cuadros) + superficie: mar de nubes espesas
  for (let f = 0; f < 2; f++) {
    const pc = canvas();
    speckle(pc, 211 + f, hex('#d9d4f2'), hex('#b4acd9'), hex('#f4f2ff'), 0.1, 0.12);
    add(`t_cloud_sea_${f}`, pc);
    const top = canvas();
    speckle(top, 221 + f, hex('#d9d4f2'), hex('#b4acd9'), hex('#f4f2ff'), 0.1, 0.12);
    for (let x = 0; x < S; x++) {
      const bump = Math.round(1.5 + Math.sin((x + f * 4) * 0.7) * 1.5);
      for (let y = 0; y < bump; y++) top.clear(x, y);
      top.set(x, bump, hex('#ffffff'));
      top.set(x, bump + 1, hex('#ffffff'));
    }
    add(`t_cloud_sea_top_${f}`, top);
  }
  // CRUMBLE: nube gris agrietada (se cae al pisarla)
  {
    const pc = canvas();
    const body = hex('#c9c3df');
    const dark = hex('#8d86ad');
    const light = hex('#f1eefc');
    for (let x = 0; x < S; x++) {
      const t0 = 1 + Math.round(Math.sin(x * 0.9) * 1.2 + 1);
      for (let y = t0; y < 13; y++) pc.set(x, y, y < t0 + 2 ? light : y > 10 ? dark : body);
    }
    for (const [x, y] of [
      [4, 4],
      [5, 5],
      [5, 6],
      [6, 7],
      [11, 5],
      [10, 6],
      [10, 7],
      [11, 8],
      [11, 9],
    ])
      pc.set(x, y, dark);
    add('t_crumble', pc);
  }

  // ---------------- R-5 Relojería Eterna ----------------
  // BRASS x2: planchas de latón remachadas
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    const base = hex('#c9962e');
    const light = hex('#f2c75c');
    const dark = hex('#8a5a1a');
    pc.rect(0, 0, S, S, base);
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        const n = hash2(x + v * 31, y, 331);
        if (n < 0.08) pc.set(x, y, shade(base, 1.1));
        else if (n > 0.94) pc.set(x, y, shade(base, 0.9));
      }
    }
    pc.rect(0, 0, S, 1, light);
    pc.rect(0, 0, 1, S, light);
    pc.rect(0, S - 1, S, 1, dark);
    pc.rect(S - 1, 0, 1, S, dark);
    pc.rect(0, 7 + v, S, 1, dark);
    for (const [x, y] of [[2, 2], [S - 3, 2], [2, S - 3], [S - 3, S - 3]]) {
      pc.set(x, y, hex('#fff1b8'));
      pc.set(x + 1, y + 1, dark);
    }
    add(`t_brass_${v}`, pc);
  }
  // PLATE: placa de presión dorada (arriba / pisada y brillando)
  for (const down of [false, true]) {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#7a4a22'));
    for (let y = 4; y < S; y += 4) pc.rect(0, y, S, 1, hex('#5a3418'));
    const top = down ? 2 : 0;
    pc.rect(1, top, S - 2, 4 - top, down ? hex('#fff1a8') : hex('#f2c75c'));
    pc.rect(1, top, S - 2, 1, hex('#ffffff'));
    pc.rect(1, 3, S - 2, 1, hex('#a8721e'));
    pc.rect(6, top + 1, 4, 1, down ? hex('#ffffff') : hex('#ffe58a'));
    add(down ? 't_plate_down' : 't_plate', pc);
  }
  // GATE: rejas de hierro con marco de latón; abierta: sólo el marco
  {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#2b2f3a'));
    for (let x = 1; x < S; x += 4) {
      pc.rect(x, 0, 2, S, hex('#7f8aa3'));
      pc.set(x, 0, hex('#c9d2e3'));
    }
    pc.rect(0, 0, S, 2, hex('#c9962e'));
    pc.rect(0, S - 2, S, 2, hex('#8a5a1a'));
    pc.rect(6, 6, 4, 4, hex('#f2c75c'));
    pc.set(7, 7, hex('#2b2f3a'));
    pc.set(8, 8, hex('#2b2f3a'));
    add('t_gate', pc);
    const op = canvas();
    op.rect(0, 0, 2, S, hex('#8a5a1a'));
    op.rect(S - 2, 0, 2, S, hex('#8a5a1a'));
    op.rect(0, 0, S, 1, hex('#c9962e'));
    add('t_gate_open', op);
  }
  // BELT: cinta transportadora con flechas que avanzan (2 cuadros por sentido)
  for (const dir of ['r', 'l']) {
    for (let f = 0; f < 2; f++) {
      const pc = canvas();
      pc.rect(0, 0, S, S, hex('#3a3f4b'));
      pc.rect(0, 0, S, 2, hex('#6b7280'));
      pc.rect(0, S - 3, S, 3, hex('#23262e'));
      for (let k = 0; k < 2; k++) {
        const x0 = (k * 8 + f * 4) % S;
        for (let i = 0; i < 3; i++) {
          const xx = dir === 'r' ? x0 + i : x0 + 2 - i;
          pc.set(xx % S, 4 + i, hex('#f2c75c'));
          pc.set(xx % S, 10 - i, hex('#f2c75c'));
        }
      }
      // rodillos
      for (const x of [2, 8, 14]) pc.set(x, S - 2, hex('#9aa6b8'));
      add(`t_belt_${dir}_${f}`, pc);
    }
  }
  // R-6: bloques del compás (encendido = sólido, apagado = contorno punteado)
  for (const [name, base] of [
    ['red', '#e8433f'],
    ['blue', '#3f7be6'],
  ] as const) {
    const c = hex(base);
    const pc = canvas();
    pc.rect(0, 0, S, S, c);
    pc.rect(0, 0, S, 2, shade(c, 1.3));
    pc.rect(0, 0, 2, S, shade(c, 1.15));
    pc.rect(0, S - 2, S, 2, shade(c, 0.65));
    pc.rect(S - 2, 0, 2, S, shade(c, 0.75));
    // Corchea blanca en el centro
    pc.rect(9, 3, 1, 8, hex('#ffffff'));
    pc.rect(10, 3, 2, 1, hex('#ffffff'));
    pc.rect(11, 4, 1, 2, hex('#ffffff'));
    pc.disc(7.5, 10.5, 2.1, hex('#ffffff'));
    add(`t_beat_${name}`, pc);
    const off = canvas();
    for (let i = 0; i < S; i += 2) {
      off.set(i, 0, shade(c, 1.1));
      off.set(i, S - 1, shade(c, 1.1));
      off.set(0, i, shade(c, 1.1));
      off.set(S - 1, i, shade(c, 1.1));
    }
    off.rect(9, 4, 1, 6, hex(base, 120));
    off.disc(7.5, 10.5, 1.6, hex(base, 120));
    add(`t_beat_${name}_off`, off);
  }
  // DRUM: tambor con parche claro, aro rojo y cuerdas en zigzag
  {
    const pc = canvas();
    pc.rect(0, 0, S, 4, hex('#f4ecd8'));
    pc.rect(0, 0, S, 1, hex('#ffffff'));
    pc.rect(0, 4, S, 2, hex('#a3202a'));
    pc.rect(0, 6, S, 8, hex('#e8433f'));
    pc.rect(0, 14, S, 2, hex('#a3202a'));
    for (let x = 0; x < S; x++) {
      const y = 7 + Math.abs(((x + 2) % 8) - 4) * 1.5;
      pc.set(x, Math.round(y), hex('#ffd84d'));
    }
    pc.rect(0, 6, 1, 8, hex('#ff7b6f'));
    add('t_drum', pc);
  }
  // PIANO: tecla blanca (con una tecla negra encima en las que corresponde)
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#f7f4ec'));
    pc.rect(0, S - 3, S, 3, hex('#c9c2b0'));
    pc.rect(S - 1, 0, 1, S, hex('#8a8476'));
    pc.rect(0, 0, S, 1, hex('#ffffff'));
    if (v === 1) {
      pc.rect(11, 0, 5, 9, hex('#1d1a22'));
      pc.rect(12, 0, 2, 7, hex('#3a3542'));
    }
    add(`t_piano_${v}`, pc);
  }
  // BELL: campana dorada (y su versión vibrando, más clara)
  for (const lit of [false, true]) {
    const pc = canvas();
    const gold = lit ? hex('#ffe58a') : hex('#e0a92a');
    pc.rect(7, 0, 2, 2, hex('#6b3a14'));
    for (let y = 2; y < 13; y++) {
      const half = Math.min(7, 2 + Math.floor((y - 2) * 0.55) + (y > 10 ? 1 : 0));
      pc.rect(8 - half, y, half * 2, 1, y % 4 === 0 ? shade(gold, 0.85) : gold);
      pc.set(8 - half, y, shade(gold, 1.2));
    }
    pc.rect(1, 12, 14, 1, shade(gold, 0.7));
    pc.disc(8, 14, 1.6, hex('#6b3a14'));
    pc.rect(4, 4, 1, 5, hex('#fff6d0'));
    pc.outline(hex('#3a2208'));
    add(lit ? 't_bell_lit' : 't_bell', pc);
  }
  // ICE: hielo de glaciar, celeste con brillos y grietas finas (2 variantes)
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#7fd3f2'));
    pc.rect(0, 0, S, 2, hex('#e6fbff'));
    pc.rect(0, 2, S, 1, hex('#b8ecff'));
    pc.rect(0, S - 2, S, 2, hex('#4aa8d8'));
    for (let k = 0; k < 3; k++) pc.line(2 + k * 5 + v * 2, 4, 1 + k * 5 + v * 2, 9, hex('#c9f3ff'));
    pc.line(v ? 3 : 9, 11, v ? 7 : 13, 13, hex('#5bb8e2'));
    pc.set(v ? 12 : 4, 6, hex('#ffffff'));
    add(`t_ice_${v}`, pc);
  }
  // SNOW: nieve compacta con sombras azuladas y destellos
  {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#eef6ff'));
    pc.rect(0, 0, S, 1, hex('#ffffff'));
    pc.rect(0, 10, S, 6, hex('#d6e6f7'));
    pc.rect(0, 14, S, 2, hex('#b9cfe8'));
    for (const [x, y] of [[3, 4], [11, 7], [7, 12], [14, 3]]) pc.set(x, y, hex('#a9c4e6'));
    pc.set(5, 2, hex('#ffffff'));
    pc.set(12, 11, hex('#ffffff'));
    add('t_snow', pc);
  }
  // FROZEN: agua congelada (más clara, con vetas blancas y burbujas atrapadas)
  {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#a6e4f7'));
    pc.rect(0, 0, S, 2, hex('#f2fdff'));
    pc.rect(0, S - 3, S, 3, hex('#5fb6dd'));
    pc.line(1, 5, 7, 3, hex('#ffffff'));
    pc.line(8, 9, 14, 6, hex('#e6fbff'));
    pc.set(4, 10, hex('#6fc3e6'));
    pc.set(11, 12, hex('#6fc3e6'));
    pc.set(13, 3, hex('#ffffff'));
    add('t_frozen', pc);
  }
  // ICE_WALL: muro de hielo grueso, azul profundo con reflejos verticales
  {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#3b8fd0'));
    pc.rect(0, 0, 1, S, hex('#7cc7f2'));
    pc.rect(S - 1, 0, 1, S, hex('#1f5f99'));
    pc.rect(3, 1, 2, 14, hex('#9edcff'));
    pc.rect(4, 2, 1, 6, hex('#e6fbff'));
    pc.rect(10, 3, 1, 10, hex('#6ab8ea'));
    pc.line(7, 9, 12, 14, hex('#2a6fae'));
    add('t_ice_wall', pc);
  }
  // BRAZIER: brasero de hierro con cuenco redondo y brasas (apagado / encendido)
  for (const state of ['off', 'lit_0', 'lit_1']) {
    const pc = canvas();
    const iron = hex('#4b5563');
    const ironD = hex('#2b313b');
    // Cuenco
    for (let y = 0; y < 5; y++) pc.rect(1 + y, 7 + y, 14 - y * 2, 1, y === 0 ? hex('#9ca3af') : y % 2 ? ironD : iron);
    // Pie y trípode
    pc.rect(7, 12, 2, 2, ironD);
    pc.line(7, 13, 3, 15, ironD);
    pc.line(8, 13, 12, 15, ironD);
    pc.rect(7, 14, 2, 2, ironD);
    if (state === 'off') {
      // Ceniza y brasas apagadas
      pc.rect(3, 6, 10, 1, hex('#57534e'));
      pc.set(5, 5, hex('#78716c'));
      pc.set(8, 5, hex('#7f1d1d'));
      pc.set(10, 5, hex('#78716c'));
    } else {
      const f = state === 'lit_1';
      pc.rect(3, 6, 10, 1, hex('#f97316'));
      pc.set(5, 6, hex('#fde047'));
      pc.set(10, 6, hex('#fde047'));
      pc.disc(8, f ? 3.6 : 4.2, 3.3, hex('#ea580c'));
      pc.disc(f ? 7 : 9, f ? 2.2 : 2.8, 2.2, hex('#fb923c'));
      pc.disc(8, 4.4, 1.5, hex('#fef08a'));
      pc.set(f ? 4 : 12, 1, hex('#fdba74'));
      pc.set(f ? 11 : 5, 0, hex('#fde047'));
    }
    pc.outline(hex('#14161c'));
    add(state === 'off' ? 't_brazier' : `t_brazier_${state}`, pc);
  }

  // ---------------------------------------------------------------------------
  // R-8 Forja de Magma
  // ---------------------------------------------------------------------------
  // LAVA (2 cuadros) + superficie con burbujas y costra brillante
  for (let f = 0; f < 2; f++) {
    const body = canvas();
    speckle(body, 211 + f, hex('#e2470f'), hex('#a8230a'), hex('#ff8a1f'), 0.14, 0.12);
    for (let k = 0; k < 3; k++) {
      const x = Math.floor(hash2(k, f, 213) * 13) + 1;
      const y = Math.floor(hash2(f, k, 214) * 13) + 1;
      body.rect(x, y, 2, 1, hex('#ffd34d'));
    }
    add(`t_lava_${f}`, body);
    const top = canvas();
    speckle(top, 221 + f, hex('#e2470f'), hex('#a8230a'), hex('#ff8a1f'), 0.12, 0.12);
    for (let x = 0; x < S; x++) {
      const wave = Math.sin((x + f * 5) * 0.5) > 0.2 ? 1 : 0;
      for (let y = 0; y < wave; y++) top.clear(x, y);
      top.set(x, wave, hex('#fff1a8'));
      top.set(x, wave + 1, hex('#ffb020'));
      top.set(x, wave + 2, hex('#ff7a12'));
    }
    // Burbuja que revienta
    top.disc(f ? 11 : 4, 5, 1.6, hex('#ffd34d'));
    top.set(f ? 11 : 4, 4, hex('#fff6d0'));
    add(`t_lava_top_${f}`, top);
  }
  // BASALTO (piedra de R-8): adoquines oscuros con vetas de magma
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    cobble(pc, 231 + v, hex('#3a3340'), hex('#1c1820'), hex('#55495a'), 4);
    let x = 2 + v * 7;
    for (let y = 3; y < 13; y++) {
      pc.set(x, y, hex(y % 3 === 0 ? '#ffb020' : '#e2470f'));
      if (y % 2 === 1) x += hash2(y, v, 233) > 0.5 ? 1 : -1;
      x = Math.max(1, Math.min(14, x));
    }
    add(`t_basalt_${v}`, pc);
  }
  // ROCA VOLCÁNICA (roca de R-8): obsidiana rojiza con brillos
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    cobble(pc, 241 + v, hex('#5a2a26'), hex('#2e1414'), hex('#7a3a30'), 3);
    pc.line(3 + v * 4, 2, 6 + v * 4, 5, hex('#9a4a36'));
    pc.set(11 - v * 6, 10, hex('#ff8a1f'));
    pc.set(12 - v * 6, 10, hex('#e2470f'));
    add(`t_volcrock_${v}`, pc);
  }
  // LADRILLO DE CENIZA (ladrillo de R-8): oscuro; arriba, brasas encendidas
  for (let v = 0; v < 2; v++) {
    const pc = canvas();
    pc.rect(0, 0, S, S, hex('#3b2a2e'));
    for (let row = 0; row < 4; row++) {
      const y = row * 4;
      pc.rect(0, y + 3, S, 1, hex('#1c1416'));
      const off = row % 2 ? 4 : 0;
      for (let x = off; x < S; x += 8) pc.rect(x, y, 1, 3, hex('#1c1416'));
      for (let x = off + 1; x < S; x += 8) pc.rect(x, y, 6, 1, hex('#5a4046'));
    }
    if (v === 1) {
      // Borde superior con brasas
      pc.rect(0, 0, S, 2, hex('#2a1e20'));
      for (let x = 1; x < S; x += 3) pc.set(x, 0, hex(x % 2 ? '#ff8a1f' : '#ffd34d'));
      for (let x = 2; x < S; x += 5) pc.set(x, 1, hex('#e2470f'));
    }
    add(`t_ashbrick_${v}`, pc);
  }
  // ---------------------------------------------------------------------------
  // R-35 HONEYCOMB APIARY tiles
  // ---------------------------------------------------------------------------
  {
    for (let v = 0; v < 2; v++) {
      const pc = canvas();
      speckle(pc, 1101 + v, hex('#f59e0b'), hex('#d97706'), hex('#fde047'), 0.14, 0.12);
      // Hexagonal comb pattern
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const hexEdge = (y % 6 === 0) || ((x + (Math.floor(y / 6) % 2) * 4) % 8 === 0);
          if (hexEdge) pc.set(x, y, hex('#b45309'));
        }
      }
      pc.rect(0, 0, S, 2, hex('#fef08a'));
      add(`t_comb_floor_${v}`, pc);
    }
    // WAX_WALL & HONEY_WALL
    {
      const pc = canvas();
      speckle(pc, 1105, hex('#f5e0a0'), hex('#e2c87e'), hex('#fef3c7'), 0.1, 0.1);
      pc.rect(0, 0, S, 1, hex('#fef9c3'));
      pc.rect(0, S - 1, S, 1, hex('#d4b468'));
      add('t_wax_wall', pc);

      const hw = canvas();
      speckle(hw, 1107, hex('#d97706'), hex('#b45309'), hex('#f59e0b'), 0.12, 0.14);
      // Glossy honey drips along both edges
      hw.rect(0, 0, 3, S, hex('#fde047'));
      hw.rect(S - 3, 0, 3, S, hex('#fde047'));
      hw.rect(1, 0, 1, S, hex('#ffffff', 180));
      hw.rect(S - 2, 0, 1, S, hex('#ffffff', 180));
      hw.rect(0, 0, S, 2, hex('#fef08a'));
      add('t_honey_wall', hw);
    }
    // SWARM & SWARM_CALM (2 frames)
    for (let f = 0; f < 2; f++) {
      const sw = canvas();
      for (let k = 0; k < 10; k++) {
        const bx = (k * 5 + f * 3) % 13 + 1;
        const by = (k * 7 + f * 2) % 13 + 1;
        sw.rect(bx, by, 2, 2, hex('#facc15'));
        sw.set(bx + 1, by, hex('#1c1917'));
        sw.set(bx, by - 1, hex('#e0f2fe', 190));
      }
      add(`t_swarm_${f}`, sw);

      const sc = canvas();
      for (let k = 0; k < 5; k++) {
        const bx = (k * 6 + f) % 12 + 2;
        const by = 4 + (k * 3) % 10;
        sc.rect(bx, by, 2, 1, hex('#fef08a', 150));
      }
      add(`t_swarm_calm_${f}`, sc);
    }
    // HIVE_VALVE & HIVE_FULL
    for (const full of [false, true]) {
      const pc = canvas();
      speckle(pc, 1111, hex('#b45309'), hex('#78350f'), hex('#d97706'), 0.1, 0.1);
      pc.rect(2, 2, 12, 12, hex('#451a03'));
      pc.rect(3, 3, 10, 10, full ? hex('#fde047') : hex('#78350f'));
      if (full) {
        pc.rect(4, 4, 8, 3, hex('#ffffff', 200));
      } else {
        pc.rect(6, 6, 4, 4, hex('#f59e0b', 120));
      }
      add(full ? 't_hive_full' : 't_hive_valve', pc);
    }
    // WAX_GATE
    {
      const pc = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 0; x < S; x++) {
          const bar = x % 4 === 0 || x % 4 === 1;
          pc.set(x, y, bar ? (y % 4 === 0 ? hex('#fde047') : hex('#d97706')) : hex('#78350f'));
        }
      }
      pc.rect(0, 7, S, 2, hex('#fef08a'));
      add('t_wax_gate', pc);
    }
  }
  // ---------------------------------------------------------------------------
  // R-36 CORAL CALDERA tiles
  // ---------------------------------------------------------------------------
  {
    const rock = canvas();
    speckle(rock, 1121, hex('#1e3a4c'), hex('#112330'), hex('#335c75'), 0.14, 0.1);
    rock.rect(0, 0, S, 1, hex('#38bdf8', 90));
    add('t_coral_rock', rock);

    for (let v = 0; v < 2; v++) {
      const sand = canvas();
      speckle(sand, 1123 + v, hex('#2299b5'), hex('#15738c'), hex('#67e8f9'), 0.14, 0.12);
      sand.rect(0, 0, S, 2, hex('#a5f3fc'));
      add(`t_reef_sand_${v}`, sand);
    }
    for (let f = 0; f < 2; f++) {
      const vent = canvas();
      speckle(vent, 1127, hex('#334155'), hex('#1e293b'), hex('#64748b'), 0.1, 0.1);
      vent.rect(1, 0, 14, 4, hex('#475569'));
      for (let x = 2; x < 14; x += 3) vent.rect(x, 1, 2, 4, f === 0 ? hex('#67e8f9') : hex('#22d3ee'));
      add(`t_geyser_vent_${f}`, vent);

      const plume = canvas();
      for (let y = 0; y < S; y++) {
        for (let x = 2; x < 14; x++) {
          const w = ((x + y + f * 3) % 4) === 0;
          plume.set(x, y, w ? hex('#ffffff', 200) : hex('#67e8f9', 150));
        }
      }
      add(`t_geyser_plume_${f}`, plume);
    }
    const brittle = canvas();
    speckle(brittle, 1131, hex('#fb7185'), hex('#be123c'), hex('#fda4af'), 0.18, 0.14);
    brittle.line(2, 3, 7, 9, hex('#881337'));
    brittle.line(9, 4, 13, 12, hex('#881337'));
    brittle.rect(0, 0, S, 1, hex('#ffe4e6'));
    add('t_brittle_coral', brittle);

    for (const on of [false, true]) {
      const pc = canvas();
      speckle(pc, 1133, hex('#334155'), hex('#1e293b'), hex('#64748b'), 0.1, 0.1);
      pc.disc(8, 8, 6, on ? hex('#06b6d4') : hex('#64748b'));
      pc.line(3, 8, 13, 8, on ? hex('#ffffff') : hex('#cbd5e1'));
      pc.line(8, 3, 8, 13, on ? hex('#ffffff') : hex('#cbd5e1'));
      pc.disc(8, 8, 2, on ? hex('#fde047') : hex('#1e293b'));
      add(on ? 't_turbine_on' : 't_turbine', pc);
    }
    const rg = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        rg.set(x, y, x % 4 < 2 ? hex('#e11d48') : hex('#4c0519'));
      }
    }
    rg.rect(0, 7, S, 2, hex('#fda4af'));
    add('t_reef_gate', rg);
  }
  // R-38: the cellar's back walls, mossy brick with bottle niches
  for (const niche of [false, true]) {
    const bg = canvas();
    speckle(bg, 1161, hex('#1d2b2b'), hex('#192525'), hex('#233434'), 0.12, 0.1);
    bg.rect(0, 7, S, 1, hex('#152020'));
    bg.rect(0, 15, S, 1, hex('#152020'));
    bg.rect(3, 0, 1, 7, hex('#152020'));
    bg.rect(11, 8, 1, 7, hex('#152020'));
    if (niche) {
      bg.rect(3, 2, 10, 11, hex('#111a1a'));
      bg.rect(3, 12, 10, 1, hex('#3a4a42'));
      bg.rect(5, 8, 2, 4, hex('#1f6b4c'));
      bg.rect(9, 7, 3, 5, hex('#5a3f7d'));
      bg.rect(10, 5, 1, 2, hex('#5a3f7d'));
    }
    add(niche ? 'bg_cellar_niche' : 'bg_cellar', bg);
  }
  // ---------------------------------------------------------------------------
  // R-37 PRISM CITADEL tiles
  // ---------------------------------------------------------------------------
  {
    for (let v = 0; v < 2; v++) {
      const st = canvas();
      speckle(st, 1141 + v, hex('#cbd5e1'), hex('#94a3b8'), hex('#f1f5f9'), 0.1, 0.1);
      st.rect(0, 0, S, 1, hex('#ffffff'));
      st.rect(0, S - 1, S, 1, hex('#64748b'));
      st.rect(v === 0 ? 7 : 11, 0, 1, S, hex('#94a3b8'));
      add(`t_citadel_stone_${v}`, st);
    }
    // Each color has its own mark, so the glass reads without telling them apart
    // by color: a diamond (ruby), a square (emerald) and a disc (sapphire)
    const glassMark = (cv: ReturnType<typeof canvas>, name: string, c: RGBA): void => {
      if (name === 'ruby') for (let k = 0; k < 4; k++) cv.rect(8 - k, 5 + k, k * 2, 1, c), cv.rect(8 - k, 11 - k, k * 2, 1, c);
      else if (name === 'emerald') cv.rect(6, 6, 5, 5, c);
      else cv.disc(8, 8, 3, c);
    };
    // Inside walls: dusky masonry, with dim lancet windows in the nave
    for (const win of [false, true]) {
      const bg = canvas();
      speckle(bg, 1151, hex('#2f2a4d'), hex('#292444'), hex('#37315a'), 0.12, 0.1);
      bg.rect(0, 7, S, 1, hex('#252040'));
      bg.rect(0, 15, S, 1, hex('#252040'));
      bg.rect(4, 0, 1, 7, hex('#252040'));
      bg.rect(12, 8, 1, 7, hex('#252040'));
      if (win) {
        bg.rect(4, 0, 8, S, hex('#4a3f7a'));
        bg.rect(5, 0, 6, S, hex('#6d5aa8'));
        bg.rect(7, 0, 2, S, hex('#8b78c6'));
        bg.rect(5, 7, 6, 1, hex('#4a3f7a'));
      }
      add(win ? 'bg_citadel_window' : 'bg_citadel', bg);
    }
    for (const [name, c, cl, cd] of [
      ['ruby', hex('#f43f5e'), hex('#fda4af'), hex('#9f1239')],
      ['emerald', hex('#10b981'), hex('#6ee7b7'), hex('#065f46')],
      ['sapphire', hex('#3b82f6'), hex('#93c5fd'), hex('#1d4ed8')],
    ] as Array<[string, RGBA, RGBA, RGBA]>) {
      const on = canvas();
      on.rect(0, 0, S, S, c);
      on.rect(1, 1, S - 2, S - 2, cl);
      on.rect(2, 2, S - 4, S - 4, c);
      on.line(2, 2, 13, 13, cl);
      on.rect(0, 0, S, 1, cd);
      on.rect(0, S - 1, S, 1, cd);
      on.rect(0, 0, 1, S, cd);
      on.rect(S - 1, 0, 1, S, cd);
      glassMark(on, name, hex('#ffffff', 215));
      add(`t_${name}_on`, on);

      const off = canvas();
      const faint: RGBA = [c[0], c[1], c[2], 70];
      const edge: RGBA = [cl[0], cl[1], cl[2], 170];
      off.rect(2, 2, S - 4, S - 4, faint);
      for (let i = 0; i < S; i += 2) {
        off.set(i, 0, edge);
        off.set(i, S - 1, edge);
        off.set(0, i, edge);
        off.set(S - 1, i, edge);
      }
      glassMark(off, name, edge);
      add(`t_${name}_off`, off);
    }
    for (const lit of [false, true]) {
      const pc = canvas();
      speckle(pc, 1149, hex('#475569'), hex('#334155'), hex('#94a3b8'), 0.1, 0.1);
      pc.disc(8, 8, 5, lit ? hex('#fde047') : hex('#7c3aed'));
      pc.disc(8, 8, 2, lit ? hex('#ffffff') : hex('#c4b5fd'));
      add(lit ? 't_prism_lit' : 't_prism_lock', pc);
    }
    const cg = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        cg.set(x, y, x % 4 < 2 ? hex('#c084fc') : hex('#3b0764'));
      }
    }
    cg.rect(0, 7, S, 2, hex('#f5d0fe'));
    add('t_crystal_gate', cg);
  }
  // ---------------------------------------------------------------------------
  // R-38 ALCHEMIST'S CELLAR tiles
  // ---------------------------------------------------------------------------
  {
    const wall = canvas();
    speckle(wall, 1161, hex('#334155'), hex('#1e293b'), hex('#475569'), 0.12, 0.1);
    wall.rect(0, 7, S, 1, hex('#0f172a'));
    wall.rect(7, 0, 1, 8, hex('#0f172a'));
    wall.rect(13, 8, 1, 8, hex('#0f172a'));
    add('t_cellar_stone', wall);

    for (let v = 0; v < 2; v++) {
      const fl = canvas();
      speckle(fl, 1163 + v, hex('#475569'), hex('#334155'), hex('#64748b'), 0.12, 0.1);
      fl.rect(0, 0, S, 2, hex('#34d399', 130));
      fl.rect(0, 2, S, 1, hex('#94a3b8'));
      add(`t_cellar_floor_${v}`, fl);
    }
    for (let f = 0; f < 2; f++) {
      const ac = canvas();
      speckle(ac, 1167 + f, hex('#10b981'), hex('#047857'), hex('#34d399'), 0.18, 0.14);
      ac.rect(0, 0, S, 2, hex('#a7f3d0'));
      ac.disc(4 + f * 6, 6, 2, hex('#d1fae5'));
      ac.disc(11 - f * 5, 11, 1, hex('#d1fae5'));
      add(`t_acid_pool_${f}`, ac);
    }
    const salt = canvas();
    speckle(salt, 1171, hex('#fef3c7'), hex('#fde68a'), hex('#ffffff'), 0.15, 0.15);
    salt.rect(0, 0, S, 2, hex('#ffffff'));
    salt.rect(0, S - 2, S, 2, hex('#34d399', 160));
    add('t_salt_crust', salt);

    for (const lit of [false, true]) {
      const pc = canvas();
      speckle(pc, 1173, hex('#334155'), hex('#1e293b'), hex('#475569'), 0.1, 0.1);
      pc.rect(2, 5, 12, 10, hex('#78350f'));
      pc.rect(3, 6, 10, 8, hex('#b45309'));
      pc.rect(2, 4, 12, 2, lit ? hex('#fde047') : hex('#d97706'));
      if (lit) {
        pc.rect(4, 1, 8, 3, hex('#34d399'));
        pc.set(6, 2, hex('#ffffff'));
        pc.set(10, 1, hex('#fde047'));
      }
      add(lit ? 't_cauldron_lit' : 't_cauldron', pc);
    }
    const rg2 = canvas();
    for (let y = 0; y < S; y++) {
      for (let x = 0; x < S; x++) {
        rg2.set(x, y, x % 4 < 2 ? hex('#7c3aed') : hex('#1e1b4b'));
      }
    }
    rg2.rect(0, 7, S, 2, hex('#34d399'));
    add('t_rune_gate', rg2);
  }
  // R-39 to R-41: BEYOND THE MAP
  buildBeyondTiles(add);
  // ---------------------------------------------------------------------------
  // Vetas (3.11): roca blanda con estratos diagonales que el Super Taladro, el
  // pisotón y el dash rompen. Cada reino tiene sus colores; las vetas de gemas
  // llevan dos gemas facetadas. El cuadro 1 es un destello (con el Detector).
  // ---------------------------------------------------------------------------
  const VEINS: Array<[string, string, string, string, string]> = [
    // reino, base, junta, brillo, gema
    ['roots', '#b7793a', '#6b3f1d', '#e0a35c', '#34d399'],
    ['ink', '#d9b77a', '#8a6a3a', '#f3dcaa', '#60a5fa'],
    ['magnet', '#f08a8a', '#9b3d4a', '#ffc2b8', '#c084fc'],
    ['storm', '#c7cbe8', '#7c82b0', '#f2f4ff', '#fde047'],
    ['clock', '#c9a24a', '#6e5320', '#f3d98a', '#f43f5e'],
    ['music', '#8b6cc9', '#4b347a', '#c4b0f2', '#5eead4'],
    ['ice', '#9fd8f2', '#3d86b8', '#e6fbff', '#f472b6'],
    ['volcano', '#b9a89a', '#6d5d52', '#e2d6cb', '#fbbf24'],
    ['mirror', '#cfc8e6', '#7d6fa6', '#f4f1ff', '#22d3ee'],
    ['bubble', '#f2c4da', '#a95c86', '#fff0f7', '#38bdf8'],
    ['lantern', '#b39a6a', '#5e4a2a', '#e8d7a8', '#f59e0b'],
    ['garden', '#f1e9dc', '#b9a586', '#ffffff', '#f472b6'],
    ['observatory', '#8b8fb8', '#4c4f7a', '#d4d7f5', '#a78bfa'],
    ['workshop', '#e8d9c4', '#b8a48a', '#ffffff', '#f472b6'],
    ['dunes', '#e9c48f', '#c99a5f', '#fff0c8', '#f59e0b'],
    ['dreams', '#a5a0c8', '#6e6a96', '#e0e7ff', '#f472b6'],
    ['fireworks', '#8b7a6a', '#4a3d33', '#c9b8a6', '#fb923c'],
    ['railway', '#8a6f5a', '#4a3a2e', '#c4a98e', '#f97316'],
    ['tides', '#d8c39a', '#9a7f55', '#f4e7c8', '#2dd4bf'],
    ['seasons', '#a98a5e', '#5f4a2e', '#dcc39a', '#84cc16'],
    ['globe', '#d6dee8', '#8b98ab', '#ffffff', '#ef4444'],
    ['bamboo', '#9fb38a', '#56684a', '#d6e3c4', '#10b981'],
    ['manor', '#7f7585', '#463f4c', '#b8aec0', '#a855f7'],
    ['temple', '#d7b981', '#8f7343', '#f2dfb4', '#0ea5e9'],
    ['reverie', '#e3c8ef', '#a07cb8', '#fbf2ff', '#67e8f9'],
    ['halls', '#cdbd7a', '#8a7c42', '#ece0a8', '#84cc16'],
    ['cartridge', '#5a4a8a', '#2e2450', '#9a88d0', '#22d3ee'],
    ['plaza', '#e8d3e6', '#a3809f', '#fff4fd', '#2dd4bf'],
    ['fair', '#f4a6c6', '#b03a6e', '#ffe3ee', '#facc15'],
    ['flipper', '#4c3b8f', '#221a4a', '#8b7fd0', '#22d3ee'],
    ['highlands', '#b7a07a', '#6f5c3e', '#ddcba4', '#38bdf8'],
    ['theater', '#a8566a', '#5b2436', '#e09aa8', '#facc15'],
    ['foundry', '#a5805c', '#4f3a28', '#d9b48c', '#fb923c'],
    ['savanna', '#e3a35c', '#8f5524', '#f8d29a', '#34d399'],
    ['apiary', '#e8c468', '#a16207', '#fef08a', '#f59e0b'],
    ['caldera', '#5fb8cc', '#155e75', '#a5f3fc', '#fb7185'],
    ['citadel', '#94a3b8', '#475569', '#e2e8f0', '#f43f5e'],
    ['alchemy', '#5a6b82', '#1e293b', '#a7f3d0', '#34d399'],
    ['yarn', '#e0905c', '#8c4a30', '#ffd0a4', '#2bb3a3'],
    ['post', '#d9b98a', '#7a5a38', '#fff0cf', '#4f7fe0'],
    ['fossil', '#f0cf94', '#a07038', '#fff3d2', '#f2a52b'],
  ];
  const gemAt = (pc: PixelCanvas, cx: number, cy: number, gem: RGBA) => {
    for (let dy = -2; dy <= 2; dy++) {
      for (let dx = -2; dx <= 2; dx++) {
        const m = Math.abs(dx) + Math.abs(dy);
        if (m > 2) continue;
        const c = m === 2 ? shade(gem, 0.5) : dx + dy < 0 ? mix(gem, C.white, 0.45) : dx + dy > 0 ? shade(gem, 0.78) : gem;
        pc.set(cx + dx, cy + dy, c);
      }
    }
    pc.set(cx - 1, cy - 1, C.white);
  };
  VEINS.forEach(([realm, b, sm, l, g], i) => {
    const base = hex(b);
    const seam = hex(sm);
    const light = hex(l);
    const gem = hex(g);
    for (const kind of ['vein', 'gem']) {
      for (let f = 0; f < 2; f++) {
        const pc = canvas();
        speckle(pc, 251 + i * 3, base, shade(base, 0.86), light, 0.1, 0.07);
        // Estratos diagonales (período 8: encajan entre casillas vecinas)
        for (let y = 0; y < S; y++) {
          for (let x = 0; x < S; x++) {
            const d = (x - y + 32) & 7;
            if (d === 0) pc.set(x, y, shade(seam, 1.12));
            else if (d === 1) pc.set(x, y, mix(base, light, 0.55));
          }
        }
        // Grietas cortas: se ve que se rompe fácil
        pc.line(2, 10, 5, 13, seam);
        pc.line(10, 2, 13, 4, seam);
        pc.set(13, 5, seam);
        // Bisel de bloque blando
        pc.rect(0, 0, S, 1, light);
        pc.rect(0, 0, 1, S, mix(base, light, 0.6));
        pc.rect(0, S - 1, S, 1, seam);
        pc.rect(S - 1, 0, 1, S, seam);
        if (kind === 'gem') {
          gemAt(pc, 5, 5, gem);
          gemAt(pc, 11, 11, gem);
          pc.set(12, 4, mix(gem, C.white, 0.5));
        }
        if (f === 1) {
          // Destello en cruz
          const [sx, sy] = kind === 'gem' ? [4, 4] : [8, 7];
          const spark = hex('#ffffff');
          pc.set(sx, sy, spark);
          pc.set(sx - 1, sy, mix(spark, light, 0.4));
          pc.set(sx + 1, sy, mix(spark, light, 0.4));
          pc.set(sx, sy - 1, mix(spark, light, 0.4));
          pc.set(sx, sy + 1, mix(spark, light, 0.4));
          if (kind === 'gem') pc.set(11, 10, spark);
        }
        add(`t_${kind}_${realm}_${f}`, pc);
      }
    }
  });
  return out;
}
