// ============================================================================
// REINOS ABIERTOS 3.0 — Renderer pixel-art en Skia.
// Todo el mundo (tiles, objetos, personajes) se dibuja por lotes con drawAtlas
// a escala 2x y filtrado Nearest; fondos parallax como shaders repetibles;
// iluminación nocturna/subterránea con gradientes radiales; HUD con íconos.
// ============================================================================

import {
  BlendMode,
  PaintStyle,
  Skia,
  TileMode,
  type SkCanvas,
  type SkColor,
  type SkFont,
  type SkPaint,
  type SkRSXform,
  type SkRect,
} from '@shopify/react-native-skia';
import { tr as tl, trf } from '../../i18n';
import { MEDAL_NAME, nextMedal } from '../medals';
import { fragmentsCollected } from '../realmBridge';
import { isSolidTile, LIGHT_RADIUS, PAINT, POMPA, REALM_TILE, T, type GuardianView, type RealmView } from '../types';
import { bgShader, getRenderAssets, outfitImage, type RenderAssets, type SpriteFrame } from './assets';
import { backdropMask } from './backdrop';
import { drawDeepDream, drawOddDoorSign, drawOddPlaces, drawOddSky, drawOddSun, drawOddWalls, drawSkyWords, drawSlip, drawTenant, oddLean, oddLine } from './odd';
import { getMinimap } from './minimap';
import { HOME_SPRITES } from '../sprites/homeArt';
import { HOME_BACKDROP, HOUSE_THEMES } from '../sprites/houseThemes';

/** Largo de la cadena del péndulo (igual que PENDULUM_LEN en el motor). */
const PENDULUM_LEN = 112;

const TS = REALM_TILE;
const SC = 2; // escala del pixel-art

// ---------------------------------------------------------------------------
// Utilidades de dibujo
// ---------------------------------------------------------------------------
let fill: SkPaint;
let stroke: SkPaint;
let textPaint: SkPaint;
let shaderPaint: SkPaint;
/** Borra la oscuridad de R-11 alrededor de cada luz (DstOut dentro de una capa). */
let holePaint: SkPaint | null = null;
const colorCache = new Map<string, SkColor>();
/** Colores de la Estrella Prisma (aura, brillo y barra del HUD) */
const PRISM = ['#ff4d6d', '#ff9f1c', '#ffe14d', '#5ee06b', '#4dc3ff', '#b06bff'];

function col(hex: string): SkColor {
  let c = colorCache.get(hex);
  if (!c) {
    c = Skia.Color(hex);
    colorCache.set(hex, c);
  }
  return c;
}

function initPaints(): void {
  if (fill) return;
  fill = Skia.Paint();
  fill.setStyle(PaintStyle.Fill);
  fill.setAntiAlias(false);
  stroke = Skia.Paint();
  stroke.setStyle(PaintStyle.Stroke);
  stroke.setAntiAlias(true);
  textPaint = Skia.Paint();
  textPaint.setAntiAlias(true);
  shaderPaint = Skia.Paint();
  shaderPaint.setAntiAlias(false);
}

function rect(c: SkCanvas, x: number, y: number, w: number, h: number, hex: string): void {
  fill.setColor(col(hex));
  c.drawRect(Skia.XYWHRect(x, y, w, h), fill);
}

function rrect(c: SkCanvas, x: number, y: number, w: number, h: number, r: number, hex: string): void {
  fill.setColor(col(hex));
  fill.setAntiAlias(true);
  c.drawRRect(Skia.RRectXY(Skia.XYWHRect(x, y, w, h), r, r), fill);
  fill.setAntiAlias(false);
}

function circle(c: SkCanvas, x: number, y: number, r: number, hex: string): void {
  fill.setColor(col(hex));
  fill.setAntiAlias(true);
  c.drawCircle(x, y, r, fill);
  fill.setAntiAlias(false);
}

function ring(c: SkCanvas, x: number, y: number, r: number, hex: string, w: number): void {
  stroke.setColor(col(hex));
  stroke.setStrokeWidth(w);
  c.drawCircle(x, y, r, stroke);
}

function arc(c: SkCanvas, x: number, y: number, r: number, hex: string, w: number, sweep: number): void {
  stroke.setColor(col(hex));
  stroke.setStrokeWidth(w);
  const path = Skia.PathBuilder.Make();
  path.addArc(Skia.XYWHRect(x - r, y - r, r * 2, r * 2), -90, sweep);
  c.drawPath(path.build(), stroke);
}

const ACCENT_MAP: Record<string, string> = { Á: 'A', É: 'E', Í: 'I', Ó: 'O', Ú: 'U', Ü: 'U', Ñ: 'N', '¡': '!', '¿': '?', á: 'a', é: 'e', í: 'i', ó: 'o', ú: 'u', ñ: 'n' };
function pixelSafe(s: string): string {
  return s
    .replace(/[ÁÉÍÓÚÜÑ¡¿áéíóúñ]/g, (ch) => ACCENT_MAP[ch] ?? ch)
    .replace(/[●♥▲▼★]/g, (ch) => (ch === '●' ? 'o' : ch === '♥' ? '<3' : ch === '▲' ? '^' : ch === '▼' ? 'v' : '*'))
    .replace(/🧱/gu, 'BLOCKS');
}

/** Draws a line of text in the current language (`tl` translates the English text; numbers and names pass through). */
function text(c: SkCanvas, font: SkFont | null | undefined, s: string, x: number, y: number, hex: string, scale = 0.5, shadow = true): void {
  if (!font) return;
  s = tl(s);
  c.save();
  c.translate(x, y);
  c.scale(scale, scale);
  if (shadow) pixelLine(c, font, s, 2, 2, '#0b0814');
  pixelLine(c, font, s, 0, 0, hex);
  c.restore();
}

/** Mitad del alto de una mayúscula de la letra pixelada a 16 px (7 píxeles de 2) */
const GLYPH_MID = 7;
const INVERTED_MARKS = /[¡¿]/;

/** Una línea de texto; la letra no trae ¡ ni ¿, así que se dibujan ! y ? dados vuelta. */
function pixelLine(c: SkCanvas, font: SkFont, s: string, x: number, y: number, hex: string): void {
  textPaint.setColor(col(hex));
  if (!INVERTED_MARKS.test(s)) {
    c.drawText(pixelSafe(s), x, y, textPaint, font);
    return;
  }
  let cx = x;
  for (const part of s.split(/([¡¿])/)) {
    if (!part) continue;
    if (part === '¡' || part === '¿') {
      const g = part === '¡' ? '!' : '?';
      const gw = font.getTextWidth(g);
      c.save();
      c.rotate(180, cx + gw / 2, y - GLYPH_MID);
      c.drawText(g, cx, y, textPaint, font);
      c.restore();
      cx += gw;
    } else {
      const safe = pixelSafe(part);
      c.drawText(safe, cx, y, textPaint, font);
      cx += font.getTextWidth(safe);
    }
  }
}

function textWidth(font: SkFont | null | undefined, s: string, scale: number): number {
  const safe = pixelSafe(tl(s));
  if (!font) return safe.length * 16 * scale;
  return font.getTextWidth(safe) * scale;
}

function wrap(font: SkFont | null | undefined, s: string, maxW: number, scale: number): string[] {
  const words = tl(s).split(' ');
  const lines: string[] = [];
  let cur = '';
  for (const w of words) {
    const next = cur ? cur + ' ' + w : w;
    if (textWidth(font, next, scale) > maxW && cur) {
      lines.push(cur);
      cur = w;
    } else cur = next;
  }
  if (cur) lines.push(cur);
  return lines;
}

// ---------------------------------------------------------------------------
// Lote de sprites (drawAtlas)
// ---------------------------------------------------------------------------
class Batch {
  srcs: SkRect[] = [];
  xf: SkRSXform[] = [];
  constructor(private a: RenderAssets) {}

  add(f: SpriteFrame | undefined, x: number, y: number, scale = SC): void {
    if (!f) return;
    this.srcs.push(f.src);
    this.xf.push(Skia.RSXform(scale, 0, Math.round(x), Math.round(y)));
  }

  /** The same sprite turned upside down, in the same place */
  turn(f: SpriteFrame | undefined, x: number, y: number, scale = SC): void {
    if (!f) return;
    this.srcs.push(f.src);
    this.xf.push(Skia.RSXform(-scale, 0, Math.round(x) + f.w * scale, Math.round(y) + f.h * scale));
  }

  /** Sprite anclado por el centro inferior (pies). */
  foot(name: string, cx: number, footY: number, scale = SC): void {
    const f = this.a.frames.get(name);
    if (!f) return;
    this.add(f, cx - (f.w * scale) / 2, footY - f.h * scale, scale);
  }

  /** Sprite anclado por el centro. */
  center(name: string, cx: number, cy: number, scale = SC): void {
    const f = this.a.frames.get(name);
    if (!f) return;
    this.add(f, cx - (f.w * scale) / 2, cy - (f.h * scale) / 2, scale);
  }

  flush(c: SkCanvas): void {
    if (this.srcs.length === 0) return;
    c.drawAtlas(this.a.atlas, this.srcs, this.xf, this.a.spritePaint, BlendMode.SrcOver, undefined, this.a.sampling);
    this.srcs = [];
    this.xf = [];
  }
}

// ---------------------------------------------------------------------------
// Tiles
// ---------------------------------------------------------------------------
/** R-28: whether an escalator step runs up right now (the same rule as the
 * engine: it carries you the way it rises) */
function escalatorRunsUp(t: number, flipped: boolean): boolean {
  const rise = t === T.ESC_UR || t === T.ESC_DR ? 1 : -1;
  let carry = t === T.ESC_UR || t === T.ESC_DL ? 1 : -1;
  if (flipped) carry = -carry;
  return carry * rise > 0;
}

/** R-29: the family of an inflatable tile (puff, dome or tube) and its
 * stage (0 flat, 1 puffy, 2 taut), or null */
function fairFamily(t: number): [string, number] | null {
  if (t >= T.PUFF_FLAT && t <= T.PUFF_TAUT) return ['puff', t - T.PUFF_FLAT];
  if (t >= T.DOME_FLAT && t <= T.DOME_TAUT) return ['dome', t - T.DOME_FLAT];
  if (t >= T.TUBE_FLAT && t <= T.TUBE_TAUT) return ['tube', t - T.TUBE_FLAT];
  return null;
}

/** R-29: an inflatable tile, rounded where the inflatable ends */
function fairTileName(w: RealmView, t: number, c: number, r: number): string {
  const [fam, stage] = fairFamily(t)!;
  const same = (cc: number, rr: number) => {
    if (cc < 0 || rr < 0 || cc >= w.cols || rr >= w.rows) return false;
    const f = fairFamily(w.tiles[rr * w.cols + cc]);
    return !!f && f[0] === fam;
  };
  if (stage === 0) return same(c, r + 1) ? `t_${fam}_ghost` : `t_${fam}_flat`;
  const mask = (same(c - 1, r) ? 1 : 0) | (same(c + 1, r) ? 2 : 0) | (same(c, r - 1) ? 4 : 0) | (same(c, r + 1) ? 8 : 0);
  return `t_${fam}_${stage}_${mask}`;
}

function tileFrameName(w: RealmView, t: number, c: number, r: number, frame: number): string | null {
  const v = (c * 7 + r * 13) % 3;
  const above = r > 0 ? w.tiles[(r - 1) * w.cols + c] : T.AIR;
  switch (t) {
    case T.DIRT:
      return `t_dirt_${v}`;
    case T.GRASS:
      // R-20: el pasto se dora en otoño y se cubre de nieve en invierno
      if (w.realm === 'seasons' && w.season >= 2) return `t_grass_${w.season === 2 ? 'autumn' : 'winter'}_${v % 2}`;
      if (w.realm === 'bamboo') return `t_grass_moss_${v % 2}`;
      if (w.realm === 'manor') return `t_grass_dead_${v % 2}`;
      if (w.realm === 'temple') return `t_grass_oasis_${v % 2}`;
      if (w.realm === 'highlands') return `t_grass_meadow_${v % 2}`;
      if (w.realm === 'theater') return `t_stage_floor_${v % 2}`;
      if (w.realm === 'foundry') return `t_foundry_floor_${v % 2}`;
      if (w.realm === 'reverie') return `t_grass_pastel_${v % 2}`;
      return `t_grass_${v % 2}`;
    case T.STONE:
      if (w.realm === 'halls') return `t_concrete_${(c >> 1) % 2}`;
      if (w.realm === 'cartridge') return `t_pcb_${v % 2}`;
      if (w.realm === 'plaza') return `t_concrete_${(c >> 1) % 2}`;
      return w.realm === 'volcano' ? `t_basalt_${v % 2}` : `t_stone_${v % 2}`;
    case T.BEDROCK:
      return 't_bedrock';
    case T.ORE:
      return 't_ore';
    case T.CRYSTAL:
      return 't_crystal';
    case T.NIGHT_PLAT:
      return w.isNight ? 't_nightplat_on' : 't_nightplat_off';
    case T.VINE:
      return w.realm === 'magnet' ? 't_chain' : 't_vine';
    case T.CLOUD:
      return 't_cloud';
    case T.ROCK:
      return w.realm === 'volcano' ? `t_volcrock_${v % 2}` : `t_rock_${v % 2}`;
    case T.MAGNET_RED:
      return 't_magnet_red';
    case T.MAGNET_BLUE:
      return 't_magnet_blue';
    case T.SPIKES:
      // R-21: the icicles of the Ice Gate hang from the ceiling
      if (w.realm === 'globe' && isSolidTile(above) && r + 1 < w.rows && !isSolidTile(w.tiles[(r + 1) * w.cols + c])) return 't_icicle';
      return 't_spikes';
    case T.METAL:
      return 't_metal';
    case T.PLANK:
      return w.realm === 'halls' ? 't_shelf' : 't_plank';
    case T.CORAL:
      return 't_coral';
    case T.ROOT:
      return 't_root';
    case T.MUSHROOM:
      return 't_mushroom';
    case T.CRACKED:
      return 't_cracked';
    case T.LEAVES:
      return 't_leaves';
    case T.SAND:
      return 't_sand';
    case T.BRICK:
      // R-23: the manor's dark stone, with floorboards where you can stand
      if (w.realm === 'manor') return !isSolidTile(above) && above !== T.SPIKES ? 't_manor_floor' : `t_manor_brick_${(c * 3 + r * 5) % 11 === 0 ? 1 : 0}`;
      if (w.realm === 'volcano') return !isSolidTile(above) ? 't_ashbrick_1' : 't_ashbrick_0';
      return w.realm === 'roots' && !isSolidTile(above) ? 't_brick_1' : 't_brick_0';
    case T.GLASS:
      return 't_glass';
    case T.PIPE:
      return 't_pipe';
    case T.BUILT:
      return 't_built';
    case T.ANCHOR:
      return 't_anchor';
    case T.MARBLE:
      return w.realm === 'manor' ? 't_ballroom_0' : `t_marble_${v % 2}`;
    case T.CRUMBLE:
      return 't_crumble';
    case T.BRASS:
      return `t_brass_${v % 2}`;
    case T.PLATE:
      return w.platesDown.some((p, i) => i % 2 === 0 && p === c && w.platesDown[i + 1] === r) ? 't_plate_down' : 't_plate';
    case T.GATE:
      return 't_gate';
    case T.GATE_OPEN:
      return 't_gate_open';
    case T.BELT_R:
      return w.timeFreeze > 0 ? 't_belt_r_0' : `t_belt_r_${Math.floor(frame / 5) % 2}`;
    case T.BELT_L:
      return w.timeFreeze > 0 ? 't_belt_l_0' : `t_belt_l_${Math.floor(frame / 5) % 2}`;
    case T.BEAT_RED:
    case T.BEAT_BLUE: {
      // En el último tiempo del compás los bloques que se van a apagar parpadean
      const name = t === T.BEAT_RED ? 'red' : 'blue';
      const warn = w.beatTimer >= 90 && Math.floor(frame / 5) % 2 === 0;
      return warn ? `t_beat_${name}_off` : `t_beat_${name}`;
    }
    case T.BEAT_RED_OFF:
      return 't_beat_red_off';
    case T.BEAT_BLUE_OFF:
      return 't_beat_blue_off';
    case T.DRUM:
      return 't_drum';
    case T.PIANO:
      // Teclas negras entre do-re, re-mi, fa-sol, sol-la y la-si
      return [0, 1, 3, 4, 5].includes(((c % 7) + 7) % 7) ? 't_piano_1' : 't_piano_0';
    case T.BELL: {
      for (let i = 0; i < w.bells.length; i += 5) {
        if (w.bells[i] === c && w.bells[i + 1] === r) return w.bells[i + 2] > 0 && frame % 8 < 5 ? 't_bell_lit' : 't_bell';
      }
      return 't_bell';
    }
    case T.ICE:
      return `t_ice_${v % 2}`;
    case T.SNOW:
      return 't_snow';
    case T.FROZEN:
      return 't_frozen';
    case T.ICE_WALL:
      return 't_ice_wall';
    case T.BRAZIER: {
      // Los braseros del glaciar quedan encendidos; los de la arena, mientras duran
      for (let i = 0; i < w.bells.length; i += 5) {
        if (w.bells[i] === c && w.bells[i + 1] === r) {
          const on = w.bells[i + 3] === 1 ? w.bells[i + 2] > 0 : w.bells[i + 4] === 1;
          return on ? `t_brazier_lit_${Math.floor(frame / 6) % 2}` : 't_brazier';
        }
      }
      return 't_brazier';
    }
    case T.MIRROR:
      // Un destello recorre los espejos de vez en cuando
      return (Math.floor(frame / 6) + c * 3 + r * 5) % 29 === 0 ? 't_mirror_1' : 't_mirror_0';
    case T.LUMEN:
      return `t_lumen_${Math.floor(frame / 8 + c) % 2}`;
    case T.LUMEN_OFF:
      return 't_lumen_off';
    case T.UMBRA:
      // De vez en cuando el muro de sombra abre los ojos
      return (Math.floor(frame / 10) + c * 7 + r * 3) % 23 === 0 ? 't_umbra_1' : 't_umbra_0';
    case T.UMBRA_OFF:
      return 't_umbra_off';
    case T.RATONERA:
      return 't_ratonera';
    case T.HOJA:
      // Las hojas se mecen despacio, cada una a su ritmo
      return `t_hoja_${Math.floor(frame / 24 + c * 0.5) % 2}`;
    case T.GALLETA:
      return 't_galleta';
    case T.ZARZA:
      return `t_zarza_${(c + r) % 2}`;
    case T.GRAV_PAD:
      // Las flechas de la placa laten despacio
      return `t_grav_pad_${Math.floor(frame / 12) % 2}`;
    case T.METEOR:
      return 't_meteor';
    case T.QUARTZ:
      // El cuarzo destella, cada cristal a su ritmo
      return `t_quartz_${(Math.floor(frame / 16) + c) % 2}`;
    case T.DOME:
      return 't_dome';
    case T.DUNE: {
      // R-15: la arena suelta de arriba muestra su cresta
      const up = r > 0 ? w.tiles[(r - 1) * w.cols + c] : T.AIR;
      return up === T.DUNE || isSolidTile(up) ? `t_dune_${(c * 5 + r * 3) % 2}` : 't_dune_top';
    }
    case T.QUICKSAND:
      return `t_quicksand_${(Math.floor(frame / 20) + c) % 2}`;
    case T.SANDSTONE:
      // R-24: the temple is built of golden blocks, paved where you walk
      if (w.realm === 'temple') return !isSolidTile(above) && above !== T.RUBBLE ? 't_temple_floor' : `t_temple_block_${(c * 3 + r * 5) % 7 === 0 ? 1 : 0}`;
      return 't_sandstone';
    case T.PILLOW: {
      // R-16: la almohada de arriba se infla
      const up = r > 0 ? w.tiles[(r - 1) * w.cols + c] : T.AIR;
      return up === T.PILLOW || isSolidTile(up) ? `t_pillow_${(c + r) % 2}` : 't_pillow_top';
    }
    case T.NIGHTMARE:
      return `t_nightmare_${(Math.floor(frame / 24) + c + r) % 2}`;
    case T.DREAM_FLOWER:
      return 't_dream_flower';
    case T.DOZE:
      return 't_doze';
    case T.PAPER:
      return `t_paper_${(c * 3 + r) % 2}`;
    case T.CARDBOARD:
      return 't_cardboard';
    case T.FOLD:
      // Si te quedas parado encima, el pliegue tiembla antes de doblarse
      return w.foldPress > 8 && Math.floor(frame / 3) % 2 === 0 ? 't_fold_1' : 't_fold_0';
    case T.FOLD_BENT:
      return 't_fold_bent';
    case T.FUSE:
    case T.FUSE_LIT: {
      // La mecha que sube por una torre se dibuja vertical
      const isFuse = (x: number, y: number) => {
        if (x < 0 || y < 0 || x >= w.cols || y >= w.rows) return false;
        const v = w.tiles[y * w.cols + x];
        return v === T.FUSE || v === T.FUSE_LIT;
      };
      const vert = (isFuse(c, r - 1) || isFuse(c, r + 1)) && !isFuse(c - 1, r) && !isFuse(c + 1, r);
      const lit = t === T.FUSE_LIT;
      const k = lit ? (Math.floor(frame / 4) + c + r) % 2 : (c + r) % 2;
      return `t_fuse${lit ? '_lit' : ''}${vert ? '_v' : ''}_${k}`;
    }
    case T.POWDER:
      return 't_powder';
    case T.MORTAR:
      return 't_mortar';
    case T.EMBER: {
      // Las brasas que ya se apagan parpadean
      let fading = false;
      const ef = w.embersFading;
      for (let i = 0; i + 1 < ef.length && !fading; i += 2) fading = ef[i] === c && ef[i + 1] === r;
      return fading && Math.floor(frame / 5) % 2 === 0 ? 't_ember_1' : 't_ember_0';
    }
    case T.TENT:
      return `t_tent_${(c + (r >> 1)) % 2}`;
    case T.RAIL:
    case T.LAID_RAIL: {
      // R-18: la vía apoyada en el suelo lleva balasto; al aire, sólo durmientes
      const dn = r + 1 < w.rows ? w.tiles[(r + 1) * w.cols + c] : T.BEDROCK;
      return `t_${t === T.LAID_RAIL ? 'laid_rail' : 'rail'}${isSolidTile(dn) ? '_bed' : ''}`;
    }
    case T.SWITCH:
      return 't_switch';
    case T.SWITCH_UP:
      return 't_switch_up';
    case T.BUMPER:
      return 't_bumper';
    case T.COAL:
      return 't_coal';
    case T.TRESTLE:
      return 't_trestle';
    case T.RAFT:
      return 't_raft';
    case T.CLAM:
    case T.CLAM_OPEN: {
      // R-19: la almeja ocupa dos casillas; la de abajo tiene otra almeja encima
      const up = r > 0 ? w.tiles[(r - 1) * w.cols + c] : T.AIR;
      const low = up === T.CLAM || up === T.CLAM_OPEN;
      return `t_clam${t === T.CLAM_OPEN ? '_open' : ''}_${low ? 'bot' : 'top'}`;
    }
    case T.HULL: {
      const up = r > 0 ? w.tiles[(r - 1) * w.cols + c] : T.AIR;
      return isSolidTile(up) ? 't_hull' : 't_hull_top';
    }
    case T.BUD:
      return `t_bud_${Math.max(1, w.season & 3)}`;
    case T.BLOOM:
      return 't_bloom';
    case T.CANOPY:
      return 't_canopy';
    case T.BOUGH:
      return `t_bough_${w.season === 1 ? 0 : w.season & 3}`;
    case T.LEAF_PILE:
      return above === T.LEAF_PILE ? 't_leaf_pile' : 't_leaf_pile_top';
    case T.BARK:
      return 't_bark';
    case T.GIFT:
      return `t_gift_${(c * 7 + r * 3) & 3}`;
    case T.GINGER:
      return above === T.GINGER ? 't_ginger_in' : 't_ginger';
    case T.BAMBOO:
      return above === T.BAMBOO ? `t_bamboo_${(c * 3 + r) % 5 === 0 ? 1 : 0}` : 't_bamboo_top';
    case T.SHOOT:
      return 't_shoot';
    case T.BRIDGE:
      return 't_bridge';
    case T.HAUNTED:
      return `t_haunted_${Math.floor(frame / 14 + c * 0.5 + r * 0.25) % 2}`;
    case T.SPIRIT:
      // Ectoplasm only holds up a ghost: for a body it's a faint outline
      return w.ghostTimer > 0 ? 't_spirit' : 't_spirit_off';
    case T.HEAVY_PLATE:
      return 't_heavy_plate';
    case T.HEAVY_DOWN:
      return 't_heavy_down';
    case T.IRON_GATE:
      return 't_iron_gate';
    case T.GATE_UP:
      return 't_gate_up';
    case T.RUIN:
      return 't_ruin';
    case T.RUBBLE: {
      // The heap lies at the bottom; above it, the outline of the old wall
      const below = r + 1 < w.rows ? w.tiles[(r + 1) * w.cols + c] : T.AIR;
      return below === T.RUBBLE ? 't_rubble_ghost' : 't_rubble';
    }
    case T.PLANKS:
      return 't_planks';
    case T.ROTTEN:
      return 't_rotten';
    case T.SAPLING:
      return 't_sapling';
    case T.TRUNK:
      return 't_trunk';
    case T.CROWN: {
      const left = c > 0 ? w.tiles[r * w.cols + c - 1] : T.AIR;
      const right = c + 1 < w.cols ? w.tiles[r * w.cols + c + 1] : T.AIR;
      return left !== T.CROWN ? 't_crown_l' : right !== T.CROWN ? 't_crown_r' : 't_crown_m';
    }
    case T.SAIL_WEST:
      return 't_sail_west';
    case T.SAIL_EAST:
      return 't_sail_east';
    case T.SAIL_WEST_UP:
      return 't_sail_west_up';
    case T.SAIL_EAST_UP:
      return 't_sail_east_up';
    case T.UPDRAFT:
      // R-31: the vent grate breathes, its slats flicker
      return `t_updraft_${(Math.floor(frame / 10) + c) % 2}`;
    case T.STAGE_FLOOR:
      return `t_stage_floor_${v % 2}`;
    case T.STAGE_WALL:
      return 't_stage_wall';
    case T.PROP:
      // R-32: each flat keeps its painted colour (the waves blue, the rest red)
      return `t_prop_${((c * 7 + r * 3) >> 3) % 2}`;
    case T.SHADOW:
      return 't_shadow';
    case T.SHADOW_FILL:
      return 't_shadow_fill';
    case T.SCREEN:
      return 't_screen';
    case T.SCREEN_DARK:
      return 't_screen_dark';
    case T.FOUNDRY_FLOOR:
      return `t_foundry_floor_${v % 2}`;
    case T.FOUNDRY_WALL:
      return 't_foundry_wall';
    case T.HUB:
      return `t_hub_${Math.floor(frame / 30) % 2}`;
    case T.SAVANNA_GRASS:
      return `t_savanna_grass_${v % 2}`;
    case T.SAVANNA_DIRT:
      return 't_savanna_dirt';
    case T.TOTEM:
      return 't_totem';
    case T.TOTEM_LIT:
      return `t_totem_lit_${Math.floor(frame / 12) % 2}`;
    case T.REED_GATE:
      return 't_reed_gate';
    case T.ROPE:
      return 't_rope';
    case T.DECK:
      return 't_deck';
    case T.COMB_FLOOR:
      return `t_comb_floor_${v % 2}`;
    case T.WAX_WALL:
      return 't_wax_wall';
    case T.HONEY_WALL:
      return 't_honey_wall';
    case T.SWARM:
      return `t_swarm_${Math.floor(frame / 8 + c) % 2}`;
    case T.SWARM_CALM:
      return `t_swarm_calm_${Math.floor(frame / 16 + c) % 2}`;
    case T.HIVE_VALVE:
      return 't_hive_valve';
    case T.HIVE_FULL:
      return 't_hive_full';
    case T.WAX_GATE:
      return 't_wax_gate';
    case T.CORAL_ROCK:
      return 't_coral_rock';
    case T.REEF_SAND:
      return `t_reef_sand_${v % 2}`;
    case T.GEYSER_VENT:
      return `t_geyser_vent_${Math.floor(frame / 12 + c) % 2}`;
    case T.GEYSER_PLUME:
      return `t_geyser_plume_${Math.floor(frame / 6 + r) % 2}`;
    case T.BRITTLE_CORAL:
      return 't_brittle_coral';
    case T.TURBINE:
      return 't_turbine';
    case T.TURBINE_ON:
      return 't_turbine_on';
    case T.REEF_GATE:
      return 't_reef_gate';
    case T.CITADEL_STONE:
      return `t_citadel_stone_${v % 2}`;
    case T.RUBY_ON:
      return 't_ruby_on';
    case T.RUBY_OFF:
      return 't_ruby_off';
    case T.EMERALD_ON:
      return 't_emerald_on';
    case T.EMERALD_OFF:
      return 't_emerald_off';
    case T.SAPPHIRE_ON:
      return 't_sapphire_on';
    case T.SAPPHIRE_OFF:
      return 't_sapphire_off';
    case T.PRISM_LOCK:
      return 't_prism_lock';
    case T.PRISM_LIT:
      return 't_prism_lit';
    case T.CRYSTAL_GATE:
      return 't_crystal_gate';
    case T.CELLAR_STONE:
      return 't_cellar_stone';
    case T.CELLAR_FLOOR:
      return `t_cellar_floor_${v % 2}`;
    case T.ACID_POOL:
      return `t_acid_pool_${Math.floor(frame / 14 + c) % 2}`;
    case T.SALT_CRUST:
      return 't_salt_crust';
    case T.CAULDRON:
      return 't_cauldron';
    case T.CAULDRON_LIT:
      return 't_cauldron_lit';
    case T.RUNE_GATE:
      return 't_rune_gate';
    // R-39 to R-41 share these tiles, each realm with its own drawings
    case T.REALM_TOP:
      return `t_${w.realm}_top_${v % 2}`;
    case T.REALM_WALL:
      // (a shell now and then in the rock of the hollow)
      if (w.realm === 'fossil' && (c * 7 + r * 13) % 41 === 0) return 't_fossil_wall_shell';
      return `t_${w.realm}_wall_${w.realm === 'yarn' ? (r % 3 === 0 ? 1 : 0) : v % 2}`;
    case T.REALM_SEA: {
      // (under your bridges the dye goes on)
      const deep = above === T.REALM_SEA || above === T.KNIT;
      return deep ? `t_${w.realm}_sea_deep` : `t_${w.realm}_sea_${Math.floor(frame / 20 + c) % 2}`;
    }
    case T.LOCK:
      return `t_${w.realm}_lock`;
    case T.LOCK_LIT:
      return `t_${w.realm}_lock_lit`;
    case T.LOCK_GATE:
      return `t_${w.realm}_gate`;
    case T.KNIT:
      return 't_knit';
    case T.SCARF:
      return r + 1 < w.rows && w.tiles[(r + 1) * w.cols + c] === T.SCARF ? 't_scarf' : 't_scarf_end';
    case T.PEG:
      return 't_peg';
    case T.LOOSE:
      return 't_loose';
    case T.SLOT:
      return 't_slot';
    case T.BOULDER: {
      // Two tiles by two; they always stand on an even row
      const right = c > 0 && w.tiles[r * w.cols + c - 1] === T.BOULDER ? 1 : 0;
      return `t_boulder_${right}${r % 2}`;
    }
    case T.ARM: {
      // R-33: lying flat when its neighbours left or right are arm or hub
      const left = c > 0 ? w.tiles[r * w.cols + c - 1] : T.AIR;
      const right = c + 1 < w.cols ? w.tiles[r * w.cols + c + 1] : T.AIR;
      return left === T.ARM || left === T.HUB || right === T.ARM || right === T.HUB ? 't_arm_h' : 't_arm_v';
    }
    case T.FOSSIL:
      return 't_fossil';
    case T.CHECKER:
      // R-25: checkerboard floors; the top row is polished
      return !isSolidTile(above) ? 't_checker_top' : 't_checker';
    case T.DREAM_FAINT:
      // The dream with your eyes open: a faint dotted outline of a cloud step
      return `t_dream_faint_${Math.floor(frame / 24 + c * 0.3) % 2}`;
    case T.DREAM_SOLID:
      return 't_dream_solid';
    case T.WAKE_SOLID:
      return !isSolidTile(above) ? 't_wake_top' : 't_wake';
    case T.WAKE_FAINT:
      return 't_wake_faint';
    case T.CARPET:
      // R-26: damp beige carpet (every pattern repeats every 1, 2 or 4
      // tiles, so the Looping Hallway looks exactly the same)
      return !isSolidTile(above) ? `t_carpet_top_${(c >> 1) % 2}` : `t_carpet_${c % 2}`;
    case T.HALL_WALL: {
      // Wallpaper, or a drop ceiling over open air: a fluorescent panel
      // every 4 tiles, lit unless the lights are off (one now and then
      // flickers)
      const below = r + 1 < w.rows ? w.tiles[(r + 1) * w.cols + c] : T.AIR;
      if (isSolidTile(below)) return 't_hallwall';
      if (c % 4 !== 1) return 't_hallceil';
      if (w.lightsOff) return 't_hallceil_dark';
      return (c * 31 + r * 17 + Math.floor(frame / 9)) % 53 === 0 ? 't_hallceil_dark' : 't_hallceil_light';
    }
    case T.SEAM:
      return 't_seam';
    case T.SEAM_OPEN:
      return 't_seam_open';
    case T.CABINET:
      return !isSolidTile(above) ? 't_cabinet_top' : 't_cabinet';
    case T.POOL_TILE:
      return !isSolidTile(above) ? 't_pooltile_top' : 't_pooltile';
    case T.GLITCH_GROUND:
      // R-27: slipped palette stripes, with a bright edge where you walk
      return !isSolidTile(above) ? `t_glitch_top_${v % 2}` : `t_glitch_${v % 2}`;
    case T.MISSING:
      return 't_missing';
    case T.DATA_BRICK:
      return 't_data_brick';
    case T.BOUNCE_BYTE:
      return 't_bounce_byte';
    case T.HEAVY_BYTE:
      return 't_heavy_byte';
    case T.PASTE_BRICK:
    case T.PASTE_BOUNCE:
    case T.PASTE_HEAVY: {
      // Your pasted copies, with a marching outline
      const kind = t === T.PASTE_BRICK ? 'brick' : t === T.PASTE_BOUNCE ? 'bounce' : 'heavy';
      return `t_paste_${kind}_${Math.floor(frame / 8) % 2}`;
    }
    case T.STATIC: {
      // Snow that never sits still
      const f = (Math.floor(frame / 3) + c * 3 + r) % 4;
      return above !== T.STATIC && !isSolidTile(above) ? `t_static_top_${f}` : `t_static_${f}`;
    }
    case T.BYTE_PLATE:
      return 't_byte_plate';
    case T.PLATE_DOWN:
      return 't_plate_down';
    case T.GLITCH_GATE:
      return `t_glitch_gate_${(Math.floor(frame / 6) + r) % 2}`;
    case T.ALTAR:
      return 't_altar';
    case T.PLAZA_FLOOR:
      // R-28: checkered marble, with a teal edge where you walk
      return !isSolidTile(above) ? `t_plaza_floor_top_${v % 2}` : `t_plaza_floor_${v % 2}`;
    case T.PLAZA_WALL:
      return `t_plaza_wall_${(c + r) % 2}`;
    case T.ESC_UR:
    case T.ESC_UL:
    case T.ESC_DR:
    case T.ESC_DL: {
      // R-28: the arrow shows the way the step runs now (X flips them all)
      const rise = t === T.ESC_UR || t === T.ESC_DR ? 'r' : 'l';
      const up = escalatorRunsUp(t, w.escalatorsFlipped);
      return `t_esc_${rise}_${up ? 'up' : 'dn'}_${Math.floor(frame / 10) % 2}`;
    }
    case T.WALK_R:
    case T.WALK_L: {
      const right = (t === T.WALK_R) !== w.escalatorsFlipped;
      const f = Math.floor(frame / 6) % 4;
      return `t_walk_${right ? 'r' : 'l'}_${f}`;
    }
    case T.SHUTTER:
      return 't_shutter';
    case T.CART_PLATE:
      return 't_cart_plate';
    case T.CART_PLATE_DOWN:
      return 't_cart_plate_down';
    case T.FAIR_FLOOR:
      return !isSolidTile(above) ? `t_fair_floor_top_${v % 2}` : `t_fair_floor_${v % 2}`;
    case T.FAIR_WALL: {
      // Deep inside a big wall the canvas is quilted; the rim keeps the stripes
      const at = (cc: number, rr: number) =>
        cc < 0 || rr < 0 || cc >= w.cols || rr >= w.rows ? T.FAIR_WALL : w.tiles[rr * w.cols + cc];
      const deep = above === T.FAIR_WALL && at(c - 1, r) === T.FAIR_WALL && at(c + 1, r) === T.FAIR_WALL && at(c, r + 1) === T.FAIR_WALL;
      return `t_fair_wall_${deep ? 'in_' : ''}${(c + r) % 2}`;
    }
    case T.PUFF_FLAT:
    case T.PUFF_SOFT:
    case T.PUFF_TAUT:
    case T.DOME_FLAT:
    case T.DOME_SOFT:
    case T.DOME_TAUT:
    case T.TUBE_FLAT:
    case T.TUBE_SOFT:
    case T.TUBE_TAUT:
      return fairTileName(w, t, c, r);
    case T.BALL_PIT:
      if (above !== T.BALL_PIT) return `t_ball_pit_top_${(Math.floor(frame / 14) + c) % 2}`;
      // Two cells under the surface the balls sit in shadow
      return `t_ball_pit_${r >= 2 && w.tiles[(r - 2) * w.cols + c] === T.BALL_PIT ? 'deep_' : ''}${(c + r) % 2}`;
    case T.FLIP_FLOOR:
      return !isSolidTile(above) ? `t_flip_floor_top_${v % 2}` : `t_flip_floor_${v % 2}`;
    case T.FLIP_WALL: {
      // Deep inside the cabinet body the panel is plain; the rim keeps the
      // neon grid
      const at = (cc: number, rr: number) =>
        cc < 0 || rr < 0 || cc >= w.cols || rr >= w.rows ? T.FLIP_WALL : w.tiles[rr * w.cols + cc];
      const deep = above === T.FLIP_WALL && at(c - 1, r) === T.FLIP_WALL && at(c + 1, r) === T.FLIP_WALL && at(c, r + 1) === T.FLIP_WALL;
      return `t_flip_wall_${deep ? 'in_' : ''}${(c + r) % 2}`;
    }
    case T.FLIP_RAIL:
      return 't_flip_rail';
    case T.DROP_TARGET:
      return `t_drop_target_${(c + r) % 3}`;
    case T.DROP_DOWN:
      return 't_drop_down';
    case T.FLIP_GATE:
      return `t_flip_gate_${Math.floor(frame / 10 + r) % 2}`;
    case T.SOAP:
      return `t_soap_${v % 2}`;
    case T.VENT:
      return `t_vent_${Math.floor(frame / 8 + c) % 3}`;
    case T.VEIN:
    case T.GEM_VEIN: {
      // Las gemas destellan de vez en cuando; con el Detector de Vetas, también las vetas
      const kind = t === T.GEM_VEIN ? 'gem' : 'vein';
      const glint = (t === T.GEM_VEIN || w.upgrades.veinSense) && (Math.floor(frame / 7) + c * 5 + r * 3) % (w.upgrades.veinSense ? 5 : 9) === 0;
      // Dentro de tierra con pasto, la veta toma el color de la tierra (R-1)
      return `t_${kind}_${inDirt(w, c, r) ? 'roots' : w.realm}_${glint ? 1 : 0}`;
    }
    default:
      return null;
  }
}

function inDirt(w: RealmView, c: number, r: number): boolean {
  if (w.realm === 'roots') return false;
  const at = (cc: number, rr: number) => {
    if (cc < 0 || rr < 0 || cc >= w.cols || rr >= w.rows) return false;
    const t = w.tiles[rr * w.cols + cc];
    return t === T.DIRT || t === T.GRASS;
  };
  return at(c - 1, r) || at(c + 1, r) || at(c, r - 1) || at(c, r + 1);
}

function isLiquid(t: number): boolean {
  return t === T.WATER || t === T.KELP || t === T.CLAM_OPEN || t === T.INK_SEA || t === T.CLOUD_SEA || t === T.LAVA;
}

/** Primera fila sólida en la columna de x a partir de la altura y (para rayos). */
function groundBelow(w: RealmView, x: number, y: number): number {
  const c = Math.floor(x / TS);
  if (c < 0 || c >= w.cols) return y + 400;
  for (let r = Math.max(0, Math.floor(y / TS)); r < w.rows; r++) {
    if (isSolidTile(w.tiles[r * w.cols + c])) return r * TS;
  }
  return w.rows * TS;
}

/** Rayo en zigzag (determinista por posición y fotograma). */
function bolt(c: SkCanvas, x: number, top: number, bottom: number, seed: number, width: number, hex: string, alpha: number): void {
  const path = Skia.PathBuilder.Make();
  path.moveTo(x, top);
  const n = Math.max(3, Math.floor((bottom - top) / 26));
  for (let i = 1; i < n; i++) {
    const k = Math.sin(seed * 12.9898 + i * 78.233) * 43758.5453;
    const off = ((k - Math.floor(k)) - 0.5) * 26;
    path.lineTo(x + off, top + ((bottom - top) * i) / n);
  }
  path.lineTo(x, bottom);
  stroke.setColor(col(hex));
  stroke.setAlphaf(alpha);
  stroke.setStrokeWidth(width);
  c.drawPath(path.build(), stroke);
  stroke.setAlphaf(1);
}

/** Rombo relleno (destellos de cristal de R-9). */
/** R-37: the mark of each glass color: diamond (ruby), square (emerald), disc (sapphire) */
function lensMark(c: SkCanvas, x: number, y: number, r: number, lens: number, hex: string, core: string): void {
  if (lens === 2) {
    rect(c, x - r * 0.8, y - r * 0.8, r * 1.6, r * 1.6, hex);
    rect(c, x - r * 0.4, y - r * 0.4, r * 0.8, r * 0.8, core);
  } else if (lens === 3) {
    circle(c, x, y, r * 0.9, hex);
    circle(c, x, y, r * 0.45, core);
  } else {
    diamond(c, x, y, r * 1.15, hex);
    diamond(c, x, y, r * 0.55, core);
  }
}

function diamond(c: SkCanvas, x: number, y: number, r: number, hex: string): void {
  const pb = Skia.PathBuilder.Make();
  pb.moveTo(x, y - r);
  pb.lineTo(x + r * 0.7, y);
  pb.lineTo(x, y + r);
  pb.lineTo(x - r * 0.7, y);
  pb.close();
  fill.setColor(col(hex));
  c.drawPath(pb.build(), fill);
}

/**
 * Portales de R-9: un óvalo sobre la cara libre del panel de azogue (Sol
 * dorado, Luna cian). Cuando los dos están abiertos giran chispas por el
 * borde. La mira es una línea de puntos hasta el panel donde se abriría.
 */
/** R-17: ¿la casilla está dentro del Almacén de Pólvora, del Polvorín o de la Carpa Mayor? (como en `gen/fireworks.rs`) */
function fireworksInterior(c: number, r: number): boolean {
  if (c > 100 && c < 134 && r > 70) return true;
  if (c > 121 && c < 134 && r > 63 && r < 70) return true;
  if (c > 190 && c < 230) return r > 59 + Math.floor(Math.abs(c - 210) / 2);
  return false;
}

/** R-19: ¿la casilla está dentro del barco hundido o de una gruta? (como en `gen/tides.rs`) 0 = no, 1 = roca, 2 = madera */
function tidesInterior(c: number, r: number): number {
  if (c >= 87 && c <= 111 && r >= 84 && r <= 88) return 2;
  if (c >= 115 && c <= 119 && r >= 85 && r <= 89) return 1;
  if (c >= 163 && c <= 200 && r >= 87 && r <= 89) return 1;
  if (c >= 172 && c <= 180 && r >= 78 && r <= 86) return 1;
  if (c >= 223 && c <= 231 && r >= 85 && r <= 89) return 1;
  return 0;
}

/** R-18: ¿la casilla está dentro de la Mina de Carbón, de su Galería o del Depósito de Agua? (como en `gen/railway.rs`) 0 = no, 1 = roca, 2 = madera */
/** R-21: rooms of the Snow Globe Village (as in `gen/globe.rs`): 2 wood, 1 ice */
function globeInterior(c: number, r: number): number {
  if (c >= 135 && c <= 155 && r >= 66 && r <= 77) return 2;
  if (c >= 354 && c <= 357 && r >= 66 && r <= 69) return 2;
  if (c >= 237 && c <= 238 && r >= 64 && r <= 69) return 2;
  if (c >= 80 && c <= 89 && r >= 62 && r <= 65) return 1;
  if (c >= 112 && c <= 129 && r >= 77 && r <= 79) return 1;
  if (c >= 190 && c <= 205 && r >= 70 && r <= 73) return 1;
  return 0;
}

function railwayInterior(c: number, r: number): number {
  if (c >= 154 && c <= 199 && r >= 76 && r < 80) return 1;
  if (c >= 186 && c <= 197 && r >= 70 && r <= 73) return 1;
  if (c >= 239 && c <= 246 && r >= 58 && r <= 63) return 2;
  return 0;
}

/** R-17: los rayos y el aro de La Noria, detrás de sus góndolas (como en `gen/fireworks.rs`) */
const NORIA_AXLE: [number, number] = [161, 62];
function drawFerrisWheel(c: SkCanvas, w: RealmView, t: number): void {
  const [ac, ar] = NORIA_AXLE;
  const cx = ac * TS;
  const cy = ar * TS;
  if (Math.abs(cx - (w.cameraX + 400)) > 1200) return;
  const R = 12 * TS;
  stroke.setColor(col('#475569'));
  stroke.setStrokeWidth(4);
  stroke.setAntiAlias(true);
  for (let k = 0; k < 8; k++) {
    const ang = (k * Math.PI) / 4;
    const gc = ac + Math.round(Math.cos(ang) * 12);
    const gr = ar + Math.round(Math.sin(ang) * 12);
    c.drawLine(cx, cy, gc * TS + TS / 2, gr * TS, stroke);
  }
  stroke.setColor(col('#64748b'));
  stroke.setStrokeWidth(3);
  c.drawCircle(cx, cy, R - 10, stroke);
  // Bombillas del aro que se encienden en ronda
  for (let i = 0; i < 32; i++) {
    const ang = (i * Math.PI * 2) / 32;
    const on = (i + Math.floor(t / 6)) % 4 === 0;
    circle(c, cx + Math.cos(ang) * (R - 10), cy + Math.sin(ang) * (R - 10), on ? 3 : 2, on ? '#fde047' : '#a16207');
  }
  // Patas de la noria hasta el suelo
  stroke.setColor(col('#334155'));
  stroke.setStrokeWidth(5);
  c.drawLine(cx, cy, cx - 6 * TS, 80 * TS, stroke);
  c.drawLine(cx, cy, cx + 6 * TS, 80 * TS, stroke);
  stroke.setAntiAlias(false);
}

function drawMirrorPortals(c: SkCanvas, w: RealmView, t: number): void {
  const g = w.mirrorGuide;
  if (g) {
    const [x0, y0, x1, y1] = g;
    const len = Math.hypot(x1 - x0, y1 - y0);
    const n = Math.floor(len / 14);
    fill.setColor(col('#f5f3ff'));
    for (let i = 1; i < n; i++) {
      const k = (i + (t % 14) / 14) / n;
      fill.setAlphaf(0.25 + 0.35 * (1 - k));
      c.drawRect(Skia.XYWHRect(x0 + (x1 - x0) * k - 1, y0 + (y1 - y0) * k - 1, 3, 3), fill);
    }
    fill.setAlphaf(1);
    ring(c, x1, y1, 6 + Math.sin(t * 0.3) * 1.5, '#ffffff', 1.5);
  }
  const both = !!w.mirrors[0] && !!w.mirrors[1];
  w.mirrors.forEach((m, i) => {
    if (!m) return;
    const [mc, mr, nx, ny] = m;
    const fx = mc * TS + TS / 2 + nx * (TS / 2 + 3);
    const fy = mr * TS + TS / 2 + ny * (TS / 2 + 3);
    const wall = nx !== 0;
    const rw = wall ? 7 : 22;
    const rh = wall ? 22 : 7;
    const main = i === 0 ? '#fbbf24' : '#22d3ee';
    const light = i === 0 ? '#fef3c7' : '#cffafe';
    fill.setColor(col(main));
    fill.setAlphaf(both ? 0.3 + Math.sin(t * 0.2 + i * 3) * 0.08 : 0.18);
    c.drawOval(Skia.XYWHRect(fx - rw - 6, fy - rh - 6, (rw + 6) * 2, (rh + 6) * 2), fill);
    fill.setAlphaf(both ? 0.75 : 0.45);
    c.drawOval(Skia.XYWHRect(fx - rw, fy - rh, rw * 2, rh * 2), fill);
    fill.setColor(col(light));
    fill.setAlphaf(0.8);
    c.drawOval(Skia.XYWHRect(fx - rw * 0.45, fy - rh * 0.45, rw * 0.9, rh * 0.9), fill);
    fill.setAlphaf(1);
    stroke.setColor(col(main));
    stroke.setStrokeWidth(2.5);
    c.drawOval(Skia.XYWHRect(fx - rw, fy - rh, rw * 2, rh * 2), stroke);
    if (both) {
      for (let k = 0; k < 4; k++) {
        const ang = t * 0.09 * (i === 0 ? 1 : -1) + (k / 4) * Math.PI * 2;
        diamond(c, fx + Math.cos(ang) * rw, fy + Math.sin(ang) * rh, 3, '#ffffff');
      }
    }
  });
}

// ---------------------------------------------------------------------------
// R-10: pompas
// ---------------------------------------------------------------------------
type BubbleStyle = { rim: string; tint: string; sheen: string; alpha: number };
const SHOT_BUBBLE: BubbleStyle = { rim: '#7dd3fc', tint: '#e0f2fe', sheen: '#f5d0fe', alpha: 0.16 };
const TRAP_BUBBLE: BubbleStyle = { rim: '#f472b6', tint: '#fbcfe8', sheen: '#a5f3fc', alpha: 0.24 };
const VENT_BUBBLE: BubbleStyle = { rim: '#67e8f9', tint: '#cffafe', sheen: '#fbcfe8', alpha: 0.18 };
const HOSTILE_BUBBLE: BubbleStyle = { rim: '#a855f7', tint: '#e9d5ff', sheen: '#f0abfc', alpha: 0.3 };
const FLOAT_BUBBLE: BubbleStyle = { rim: '#38bdf8', tint: '#e0f2fe', sheen: '#f9a8d4', alpha: 0.14 };

/** Una pompa irisada que tiembla un poco, con su brillo arriba a la izquierda. */
function drawBubble(c: SkCanvas, x: number, y: number, r: number, t: number, st: BubbleStyle, seed = 0): void {
  const wob = Math.sin(t * 0.16 + seed) * 1.3;
  const rx = r + wob;
  const ry = r - wob;
  fill.setColor(col(st.tint));
  fill.setAlphaf(st.alpha);
  fill.setAntiAlias(true);
  c.drawOval(Skia.XYWHRect(x - rx, y - ry, rx * 2, ry * 2), fill);
  fill.setAlphaf(1);
  stroke.setColor(col(st.rim));
  stroke.setStrokeWidth(2);
  stroke.setAlphaf(0.9);
  c.drawOval(Skia.XYWHRect(x - rx, y - ry, rx * 2, ry * 2), stroke);
  // Reflejo irisado que gira por el borde
  stroke.setColor(col(st.sheen));
  stroke.setStrokeWidth(2.4);
  stroke.setAlphaf(0.75);
  const pb = Skia.PathBuilder.Make();
  pb.addArc(Skia.XYWHRect(x - rx + 1.5, y - ry + 1.5, rx * 2 - 3, ry * 2 - 3), (t * 2 + seed * 40) % 360, 70);
  c.drawPath(pb.build(), stroke);
  stroke.setAlphaf(1);
  fill.setColor(col('#ffffff'));
  fill.setAlphaf(0.85);
  c.drawOval(Skia.XYWHRect(x - rx * 0.62, y - ry * 0.66, r * 0.42, r * 0.26), fill);
  c.drawCircle(x + rx * 0.45, y + ry * 0.4, Math.max(1, r * 0.07), fill);
  fill.setAlphaf(1);
  fill.setAntiAlias(false);
}

function drawPompas(c: SkCanvas, w: RealmView, t: number): void {
  for (const [id, kind, x, y, r, life] of w.pompas) {
    // Parpadea cuando está por reventar
    if (life < 50 && t % 6 < 2) continue;
    const st = kind === POMPA.TRAP ? TRAP_BUBBLE : kind === POMPA.VENT ? VENT_BUBBLE : kind === POMPA.HOSTILE ? HOSTILE_BUBBLE : SHOT_BUBBLE;
    drawBubble(c, x, y, r, t, st, id);
    // La pompa en que vas montado lleva un aro bajo tus pies
    if (w.riding === id) ring(c, x, y - r * 0.8, 6 + (t % 12) * 0.4, '#fef9c3', 1.2);
  }
}

// ---------------------------------------------------------------------------
// R-15: el montículo del Escorpión que avanza bajo la arena
// ---------------------------------------------------------------------------
function drawScorpionMound(c: SkCanvas, gx: number, groundY: number, t: number): void {
  const wob = Math.sin(t * 0.4) * 1.5;
  fill.setAntiAlias(true);
  fill.setColor(col('#92400e'));
  c.drawOval(Skia.XYWHRect(gx - 30, groundY - 13 + wob * 0.3, 60, 24), fill);
  fill.setColor(col('#f7c552'));
  c.drawOval(Skia.XYWHRect(gx - 28, groundY - 12 + wob * 0.3, 56, 22), fill);
  fill.setColor(col('#fde68a'));
  c.drawOval(Skia.XYWHRect(gx - 18, groundY - 10 + wob * 0.3, 26, 7), fill);
  fill.setAntiAlias(false);
  // Grietas que se abren en la arena
  stroke.setColor(col('#b45309'));
  stroke.setStrokeWidth(1.5);
  for (let i = 0; i < 3; i++) {
    const x = gx - 16 + i * 14 + Math.sin(t * 0.2 + i) * 2;
    c.drawLine(x, groundY - 8, x + 4, groundY - 3, stroke);
  }
  // La punta de la cola (el reloj de arena) asoma y se mueve
  const tx = gx + Math.sin(t * 0.18) * 10;
  const ty = groundY - 18 + Math.abs(Math.sin(t * 0.25)) * 4;
  for (const dy of [-4, 4]) {
    const bulb = Skia.PathBuilder.Make();
    bulb.moveTo(tx - 5, ty + dy * 1.4);
    bulb.lineTo(tx + 5, ty + dy * 1.4);
    bulb.lineTo(tx, ty);
    bulb.close();
    fill.setColor(col('#bae6fd'));
    c.drawPath(bulb.build(), fill);
  }
  rect(c, tx - 6, ty - 7, 12, 2, '#78350f');
  rect(c, tx - 6, ty + 5, 12, 2, '#78350f');
  rect(c, tx - 1, ty - 1, 2, 4, '#fde047');
  // Arena que salta del montículo
  for (let i = 0; i < 6; i++) {
    const k = ((t * 2 + i * 11) % 30) / 30;
    const sx = gx + (i - 2.5) * 9 + Math.sin(i * 3 + t * 0.1) * 3;
    circle(c, sx, groundY - 10 - Math.sin(k * Math.PI) * 14, 1.6, '#fde68a');
  }
}

// ---------------------------------------------------------------------------
// R-11: faroles, destello y oscuridad
// ---------------------------------------------------------------------------
function drawFaroles(c: SkCanvas, batch: Batch, w: RealmView, t: number): void {
  for (const [id, x, y, rest] of w.faroles) {
    // Halo cálido que late un poco
    fill.setColor(col('#fbbf24'));
    fill.setAlphaf(0.16 + Math.sin(t * 0.2 + id) * 0.04);
    c.drawCircle(x, y, 22, fill);
    fill.setAlphaf(1);
    // Colgado de una pared: un clavo y su cadenita
    if (rest === 2) {
      stroke.setColor(col('#71717a'));
      stroke.setStrokeWidth(1.5);
      c.drawLine(x, y - 16, x, y - 10, stroke);
      circle(c, x, y - 17, 2, '#a1a1aa');
    }
    batch.center(`o_farol${Math.floor(t / 6 + id) % 2}`, x, y);
  }
  batch.flush(c);
  if (w.flashTimer > 0) {
    // Destello (Y): un anillo de luz que se abre desde ti hasta el radio de la luz
    const p = w.player;
    const k = 1 - w.flashTimer / 50;
    const cx = p.x + p.w / 2;
    const cy = p.y + p.h / 2;
    fill.setColor(col('#fef9c3'));
    fill.setAlphaf(0.28 * (1 - k));
    c.drawCircle(cx, cy, LIGHT_RADIUS * Math.min(1, 0.35 + k * 1.6), fill);
    fill.setAlphaf(1);
    ring(c, cx, cy, LIGHT_RADIUS * Math.min(1, 0.3 + k * 2), '#fde68a', 3 * (1 - k) + 1);
  }
}

/** Noche cerrada de R-11: la oscuridad tapa el bosque y solo la rompen tu
 *  resplandor, tus faroles, el destello, los faroles de la aldea y los puentes
 *  de luz encendidos. */
function drawLanternDark(c: SkCanvas, w: RealmView, viewW: number, viewH: number, px: number, py: number, below: number): void {
  const t = w.frame;
  if (!holePaint) {
    holePaint = Skia.Paint();
    holePaint.setBlendMode(BlendMode.DstOut);
    holePaint.setAntiAlias(true);
  }
  const holes: Array<[number, number, number, number]> = [[px, py, 96, 0.95]];
  for (const [id, fx, fy] of w.faroles) holes.push([fx - w.cameraX, fy - w.cameraY, LIGHT_RADIUS + 22 + Math.sin(t * 0.2 + id) * 3, 1]);
  if (w.flashTimer > 0) holes.push([px, py, LIGHT_RADIUS + 24, Math.min(1, w.flashTimer / 16)]);
  for (const d of w.decor) {
    if (d.kind === 'lamp' || d.kind === 'lantern_arch') holes.push([d.x - w.cameraX, d.y - 40 - w.cameraY, 84, 0.85]);
  }
  // El guardián y los enemigos se adivinan en la penumbra
  const g = w.guardian;
  if (g && g.active && !g.defeated) holes.push([g.x + g.w / 2 - w.cameraX, g.y + g.h / 2 - w.cameraY, 90, g.stun > 0 ? 0.9 : 0.6]);
  for (const e of w.enemies) holes.push([e.x + e.w / 2 - w.cameraX, e.y + e.h / 2 - w.cameraY, 34, 0.45]);
  // Los puentes de luz encendidos alumbran un poco a su alrededor
  const c0 = Math.max(0, Math.floor(w.cameraX / TS));
  const c1 = Math.min(w.cols - 1, Math.ceil((w.cameraX + viewW) / TS));
  const r0 = Math.max(0, Math.floor(w.cameraY / TS));
  const r1 = Math.min(w.rows - 1, Math.ceil((w.cameraY + viewH) / TS));
  for (let r = r0; r <= r1; r++) {
    for (let cc = c0; cc <= c1; cc += 2) {
      if (w.tiles[r * w.cols + cc] === T.LUMEN) holes.push([cc * TS + 16 - w.cameraX, r * TS + 6 - w.cameraY, 40, 0.6]);
    }
  }
  c.saveLayer();
  fill.setColor(col('#05030f'));
  fill.setAlphaf(below > 3 ? 0.78 : 0.6);
  c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
  fill.setAlphaf(1);
  for (const [hx, hy, r, k] of holes) {
    if (hx < -r || hx > viewW + r || hy < -r || hy > viewH + r) continue;
    const sh = Skia.Shader.MakeRadialGradient(
      { x: hx, y: hy },
      r,
      [Skia.Color(`rgba(0,0,0,${k})`), Skia.Color(`rgba(0,0,0,${k * 0.8})`), Skia.Color('rgba(0,0,0,0)')],
      [0, 0.55, 1],
      TileMode.Clamp
    );
    holePaint.setShader(sh);
    c.drawCircle(hx, hy, r, holePaint);
  }
  c.restore();
  // Luciérnagas sobre la oscuridad
  for (let i = 0; i < 14; i++) {
    const x = ((i * 137 - w.cameraX * (0.5 + (i % 3) * 0.15) + Math.sin(t * 0.021 + i) * 26) % viewW + viewW) % viewW;
    const y = ((i * 67 + Math.cos(t * 0.016 + i * 2) * 22 - w.cameraY * 0.1) % viewH + viewH) % viewH;
    const on = Math.sin(t * 0.07 + i * 1.9);
    if (on < 0.2) continue;
    fill.setColor(col(i % 4 === 0 ? '#a7f3d0' : '#fde68a'));
    fill.setAlphaf(0.25 * on);
    c.drawCircle(x, y, 5, fill);
    fill.setAlphaf(0.9 * on);
    c.drawRect(Skia.XYWHRect(x - 1, y - 1, 2, 2), fill);
  }
  fill.setAlphaf(1);
}

// ---------------------------------------------------------------------------
// Cielo y fondos
// ---------------------------------------------------------------------------
// R-31: how far the highland clouds have blown (they run with the wind)
let highlandsCloudX = 0;

function skyBands(c: SkCanvas, viewW: number, viewH: number, colors: string[]): void {
  const n = colors.length;
  const bh = Math.ceil(viewH / n);
  for (let i = 0; i < n; i++) rect(c, 0, i * bh, viewW, bh + 1, colors[i]);
}

function layer(c: SkCanvas, a: RenderAssets, name: string, camX: number, parallax: number, y: number, h: number, viewW: number, scale = SC, alpha = 1): void {
  const sh = bgShader(a, name, camX * parallax, y, scale);
  if (!sh) return;
  shaderPaint.setShader(sh);
  shaderPaint.setAlphaf(alpha);
  c.drawRect(Skia.XYWHRect(0, y, viewW, h), shaderPaint);
  shaderPaint.setAlphaf(1);
}

/** A cheap, repeatable noise for the static (0..1) */
function noise1(n: number): number {
  const x = Math.sin(n * 12.9898 + 78.233) * 43758.5453;
  return x - Math.floor(x);
}

/**
 * R-27: the sky inside the cartridge is static: deep violet bands, a snow of
 * grey pixels that changes every few frames, palette stripes that keep
 * slipping out of line and big loose pixels drifting far away. Under the
 * ground there is only the dark of the circuit board.
 */
function drawCartridgeSky(c: SkCanvas, w: RealmView, viewW: number, viewH: number): void {
  const t = w.frame;
  const camRow = (w.cameraY + viewH * 0.5) / TS;
  if (camRow > 80) {
    skyBands(c, viewW, viewH, ['#08140c', '#0a180e', '#0c1c10']);
    return;
  }
  skyBands(c, viewW, viewH, ['#12061f', '#170829', '#1c0a33', '#220c3d', '#280e47']);
  const parY = Math.max(-200, Math.min(60, -(w.cameraY - 60 * TS) * 0.2));
  // Palette stripes, each split in segments that slip sideways now and then
  const STRIPES = ['#e040fb', '#22d3ee', '#facc15', '#4ade80', '#3b82f6', '#f97316'];
  for (let i = 0; i < STRIPES.length; i++) {
    const y = 40 + i * 22 + parY;
    if (y < -10 || y > viewH) continue;
    const seg = 96;
    const scroll = (w.cameraX * (0.05 + i * 0.015)) % seg;
    fill.setColor(col(STRIPES[i]));
    fill.setAlphaf(0.16);
    for (let x = -seg - scroll; x < viewW + seg; x += seg) {
      const k = Math.floor((x + w.cameraX * (0.05 + i * 0.015)) / seg);
      const slip = noise1(k * 7 + i * 31 + Math.floor(t / 47)) > 0.82 ? (noise1(k + i) - 0.5) * 30 : 0;
      c.drawRect(Skia.XYWHRect(x + slip, y + (slip ? 3 : 0), seg - 6, 7), fill);
    }
  }
  // Big loose pixels drifting far away
  for (let i = 0; i < 9; i++) {
    const x = ((((i * 173 - w.cameraX * 0.08 + Math.sin(t * 0.01 + i) * 12) % (viewW + 60)) + viewW + 60) % (viewW + 60)) - 30;
    const y = 30 + ((i * 97) % 180) + parY * 0.6 + Math.sin(t * 0.02 + i * 2) * 6;
    fill.setColor(col(i % 3 === 0 ? '#e040fb' : i % 3 === 1 ? '#22d3ee' : '#c4b5fd'));
    fill.setAlphaf(0.22);
    c.drawRect(Skia.XYWHRect(x, y, 10 + (i % 3) * 4, 10 + (i % 3) * 4), fill);
  }
  // The static snow
  const seed = Math.floor(t / 3);
  fill.setColor(col('#d4d4dc'));
  for (let i = 0; i < 140; i++) {
    const x = noise1(i * 3.1 + seed * 17.7) * viewW;
    const y = noise1(i * 5.3 + seed * 9.1) * viewH;
    fill.setAlphaf(0.08 + noise1(i + seed) * 0.12);
    c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
  }
  fill.setAlphaf(1);
}

/**
 * R-28: the sky over the plaza is a sunset that never ends: violet at the
 * top fading through pink to orange, a huge striped sun sinking behind a
 * glowing perspective grid that runs to the horizon, and a few slow pastel
 * clouds. Under the floor there is only grey concrete.
 */
function drawPlazaSky(c: SkCanvas, w: RealmView, viewW: number, viewH: number): void {
  const t = w.frame;
  const camRow = (w.cameraY + viewH * 0.5) / TS;
  if (camRow > 80) {
    skyBands(c, viewW, viewH, ['#3f3a4f', '#37334a', '#302c42']);
    return;
  }
  skyBands(c, viewW, viewH, ['#2e1065', '#4c1d95', '#7e22ce', '#be185d', '#db2777', '#f472b6', '#fb923c']);
  const parY = Math.max(-160, Math.min(80, -(w.cameraY - 56 * TS) * 0.15));
  const horizon = viewH * 0.68 + parY;
  // The sun: a big disc cut by dark stripes that thicken toward the bottom
  const sx = viewW * 0.62 - ((w.cameraX * 0.02) % 60);
  const sy = horizon - 30;
  fill.setAntiAlias(true);
  fill.setColor(col('#fde047'));
  fill.setAlphaf(0.25);
  c.drawCircle(sx, sy, 92, fill);
  fill.setAlphaf(1);
  fill.setColor(col('#fbbf24'));
  c.drawCircle(sx, sy, 70, fill);
  fill.setColor(col('#fb7185'));
  fill.setAlphaf(0.5);
  c.drawCircle(sx, sy + 26, 44, fill);
  fill.setAlphaf(1);
  // Stripes across its lower half, each a chord of the disc
  for (let k = 0; k < 6; k++) {
    const dy = 6 + k * 11;
    const half = Math.sqrt(Math.max(0, 70 * 70 - dy * dy));
    rect(c, sx - half, sy + dy, half * 2, 2 + k, '#db2777');
  }
  // Pastel clouds drifting slowly
  for (let i = 0; i < 5; i++) {
    const cx = ((((i * 211 - w.cameraX * 0.05 + t * 0.05) % (viewW + 200)) + viewW + 200) % (viewW + 200)) - 100;
    const cy = 40 + ((i * 53) % 90) + parY * 0.5;
    fill.setColor(col(i % 2 ? '#fbcfe8' : '#c4b5fd'));
    fill.setAlphaf(0.35);
    c.drawRect(Skia.XYWHRect(cx, cy, 90 + (i % 3) * 30, 6), fill);
    c.drawRect(Skia.XYWHRect(cx + 16, cy - 5, 50, 5), fill);
  }
  fill.setAlphaf(1);
  // The grid floor to the horizon
  if (horizon < viewH) {
    rect(c, 0, horizon, viewW, viewH - horizon, '#1e1b4b');
    fill.setColor(col('#2dd4bf'));
    fill.setAlphaf(0.7);
    const depth = viewH - horizon;
    for (let k = 0; k < 9; k++) {
      const f = ((k + (t * 0.02) % 1) / 9) ** 2;
      const y = horizon + f * depth;
      c.drawRect(Skia.XYWHRect(0, y, viewW, 1), fill);
    }
    const vx = viewW * 0.5;
    const off = (w.cameraX * 0.3) % 40;
    for (let k = -20; k <= 20; k++) {
      const bx = vx + k * 40 - off;
      const tx = vx + (k * 40 - off) * 0.08;
      c.drawLine(tx, horizon, bx + (bx - vx) * 1.5, viewH, fill);
    }
    fill.setAlphaf(1);
    rect(c, 0, horizon - 1, viewW, 2, '#f9a8d4');
  }
}

/** R-29: the balloon platforms: a striped board on ropes under a balloon
 * that is limp (flat), round (puffy) or big and shiny (taut); one that was
 * over-pumped shakes */
function drawFairBalloons(c: SkCanvas, w: RealmView, t: number, inView: (x: number, y: number, m: number) => boolean): void {
  const BW = 96;
  const colors = ['#ef4444', '#3b82f6', '#facc15', '#22c55e'];
  w.balloons.forEach((b, i) => {
    if (!inView(b.x + BW / 2, b.y - 40, 160)) return;
    const shake = b.wobble > 0 ? Math.sin(t * 1.7) * 3 : 0;
    const cx = b.x + BW / 2 + shake;
    const r = b.stage === 2 ? 38 : b.stage === 1 ? 28 : 14;
    const by = b.y - (b.stage === 0 ? 24 : b.stage === 1 ? 52 : 64) + Math.sin(t * 0.05 + i) * (b.stage ? 2 : 0);
    const bc = colors[i % colors.length];
    // Ropes from the board's corners to the knot
    stroke.setColor(col('#e2e8f0'));
    stroke.setStrokeWidth(1);
    const knotY = by + (b.stage === 0 ? 4 : r * 0.95);
    c.drawLine(b.x + 4, b.y, cx, knotY, stroke);
    c.drawLine(b.x + BW - 4, b.y, cx, knotY, stroke);
    fill.setAntiAlias(true);
    if (b.stage === 0) {
      // Limp: a wrinkled sack slumped over the knot
      fill.setColor(col(bc));
      c.drawOval(Skia.XYWHRect(cx - 16, by - 8, 32, 16), fill);
      fill.setColor(col('#000000'));
      fill.setAlphaf(0.25);
      c.drawRect(Skia.XYWHRect(cx - 8, by - 2, 16, 2), fill);
      fill.setAlphaf(1);
    } else {
      fill.setColor(col(bc));
      c.drawOval(Skia.XYWHRect(cx - r, by - r * 1.1, r * 2, r * 2.15), fill);
      // Shine, bigger and brighter when taut
      fill.setColor(col('#ffffff'));
      fill.setAlphaf(b.stage === 2 ? 0.7 : 0.4);
      c.drawOval(Skia.XYWHRect(cx - r * 0.55, by - r * 0.8, r * 0.35, r * 0.55), fill);
      fill.setAlphaf(1);
      // The knot
      fill.setColor(col(bc));
      const k = Skia.PathBuilder.Make();
      k.moveTo(cx, knotY - 4);
      k.lineTo(cx - 4, knotY + 3);
      k.lineTo(cx + 4, knotY + 3);
      k.close();
      c.drawPath(k.build(), fill);
    }
    fill.setAntiAlias(false);
    // The board: candy-striped planks with a dark edge
    for (let k = 0; k < BW; k += 8) rect(c, b.x + k, b.y, 8, 12, (k >> 3) % 2 ? '#fff7ed' : '#ef4444');
    rect(c, b.x, b.y + 10, BW, 2, '#7f1d1d');
    rect(c, b.x, b.y, BW, 1, '#fecaca');
    if (w.ridingBalloon === i) ring(c, cx, by, r + 6 + Math.sin(t * 0.2) * 2, '#facc15', 1.5);
  });
}

/** 3.50: the paths of the moving platforms, behind everything that moves:
 * the dials of R-5, the rails of R-3, the cables of R-4 */
function drawFerryPaths(c: SkCanvas, w: RealmView, t: number, inView: (x: number, y: number, m: number) => boolean): void {
  if (!w.ferries.length) return;
  const seen = new Set<string>();
  for (const f of w.ferries) {
    if (f.by < 0) {
      // A clock face: one for all its hands
      const key = `${f.ax},${f.ay}`;
      const r = f.bx;
      if (!inView(f.ax, f.ay, r + 60)) continue;
      const frozen = w.timeFreeze > 0;
      if (!seen.has(key)) {
        seen.add(key);
        fill.setAntiAlias(true);
        stroke.setAntiAlias(true);
        fill.setColor(col('#1e1b4b'));
        fill.setAlphaf(0.2);
        c.drawCircle(f.ax, f.ay, r + 12, fill);
        fill.setAlphaf(1);
        ring(c, f.ax, f.ay, r + 12, '#78350f', 7);
        ring(c, f.ax, f.ay, r + 12, '#d4a13a', 3);
        for (let k = 0; k < 12; k++) {
          const a = (k / 12) * Math.PI * 2;
          const r0 = r - (k % 3 === 0 ? 14 : 6);
          stroke.setColor(col('#fcd34d'));
          stroke.setStrokeWidth(k % 3 === 0 ? 4 : 2);
          stroke.setAlphaf(0.7);
          c.drawLine(f.ax + Math.cos(a) * r0, f.ay + Math.sin(a) * r0, f.ax + Math.cos(a) * (r + 6), f.ay + Math.sin(a) * (r + 6), stroke);
          stroke.setAlphaf(1);
        }
      }
      // Its hand, from the hub to the platform
      stroke.setColor(col('#451a03'));
      stroke.setStrokeWidth(6);
      c.drawLine(f.ax, f.ay, f.x + f.w / 2, f.y + 6, stroke);
      stroke.setColor(col(frozen ? '#bae6fd' : '#b8862f'));
      stroke.setStrokeWidth(3);
      c.drawLine(f.ax, f.ay, f.x + f.w / 2, f.y + 6, stroke);
      circle(c, f.ax, f.ay, 9, '#78350f');
      circle(c, f.ax, f.ay, 6, frozen ? '#e0f2fe' : '#fcd34d');
      stroke.setAntiAlias(false);
      fill.setAntiAlias(false);
      continue;
    }
    if (w.realm !== 'magnet' && w.realm !== 'storm' && w.realm !== 'clock') continue;
    const mx = (f.ax + f.bx) / 2;
    const my = (f.ay + f.by) / 2;
    if (!inView(mx, my, Math.hypot(f.bx - f.ax, f.by - f.ay) / 2 + 40)) continue;
    stroke.setAntiAlias(true);
    if (w.realm === 'magnet') {
      // The rail: blue end, red end
      stroke.setColor(col('#1e293b'));
      stroke.setStrokeWidth(7);
      c.drawLine(f.ax, f.ay + 8, f.bx, f.by + 8, stroke);
      stroke.setStrokeWidth(3);
      stroke.setColor(col('#3b82f6'));
      c.drawLine(f.ax, f.ay + 8, mx, my + 8, stroke);
      stroke.setColor(col('#ef4444'));
      c.drawLine(mx, my + 8, f.bx, f.by + 8, stroke);
      const red = w.player.polarity === 1;
      circle(c, f.ax, f.ay + 8, red ? 7 : 9 + Math.sin(t * 0.15) * 1.5, '#3b82f6');
      circle(c, f.bx, f.by + 8, red ? 9 + Math.sin(t * 0.15) * 1.5 : 7, '#ef4444');
      rect(c, f.ax - 4, f.ay + 7, 8, 2, '#ffffff');
      rect(c, f.bx - 4, f.by + 7, 8, 2, '#ffffff');
      rect(c, f.bx - 1, f.by + 4, 2, 8, '#ffffff');
    } else {
      stroke.setColor(col(w.realm === 'storm' ? '#e0e7ff' : '#b8862f'));
      stroke.setStrokeWidth(1.5);
      stroke.setAlphaf(0.45);
      c.drawLine(f.ax, f.ay + 6, f.bx, f.by + 6, stroke);
      stroke.setAlphaf(1);
    }
    stroke.setAntiAlias(false);
  }
}

/** 3.50: the moving platforms, each realm with its own: leaves on warm air,
 * paper boats, pole trolleys, cloud gondolas, clock hands and pistons */
function drawFerries(c: SkCanvas, w: RealmView, t: number, inView: (x: number, y: number, m: number) => boolean): void {
  w.ferries.forEach((f, i) => {
    if (!inView(f.x + f.w / 2, f.y, f.w + 40)) return;
    const cx = f.x + f.w / 2;
    const on = w.ridingFerry === i;
    fill.setAntiAlias(true);
    if (w.realm === 'roots') {
      // Warm air under a big leaf
      for (let k = 0; k < 4; k++) {
        const p = ((t * 1.3 + k * 22 + i * 9) % 88) / 88;
        circle(c, cx - 20 + k * 13 + Math.sin(t * 0.07 + k) * 4, f.y + 84 - p * 74, 1.6, '#fef3c7');
      }
      fill.setColor(col('#14532d'));
      c.drawOval(Skia.XYWHRect(f.x - 8, f.y - 3, f.w + 16, 18), fill);
      fill.setColor(col('#22c55e'));
      c.drawOval(Skia.XYWHRect(f.x - 6, f.y - 1, f.w + 12, 12), fill);
      fill.setColor(col('#86efac'));
      c.drawOval(Skia.XYWHRect(f.x + 2, f.y, f.w - 4, 4), fill);
      rect(c, f.x - 2, f.y + 5, f.w + 4, 1.5, '#15803d');
    } else if (w.realm === 'ink') {
      // A folded paper boat: its sail behind you, its hull in front
      const sail = Skia.PathBuilder.Make();
      sail.moveTo(cx - 24, f.y + 6);
      sail.lineTo(cx, f.y - 26);
      sail.lineTo(cx + 24, f.y + 6);
      sail.close();
      const sp = sail.build();
      fill.setColor(col('#e2e8f0'));
      c.drawPath(sp, fill);
      stroke.setColor(col('#94a3b8'));
      stroke.setStrokeWidth(1);
      c.drawPath(sp, stroke);
      c.drawLine(cx, f.y - 26, cx, f.y + 4, stroke);
      const hull = Skia.PathBuilder.Make();
      hull.moveTo(f.x - 6, f.y);
      hull.lineTo(f.x + f.w + 6, f.y);
      hull.lineTo(f.x + f.w - 18, f.y + 20);
      hull.lineTo(f.x + 18, f.y + 20);
      hull.close();
      const hp = hull.build();
      fill.setColor(col('#f8fafc'));
      c.drawPath(hp, fill);
      stroke.setColor(col('#64748b'));
      stroke.setStrokeWidth(1.5);
      c.drawPath(hp, stroke);
      c.drawLine(f.x + 18, f.y + 20, cx, f.y + 6, stroke);
      c.drawLine(f.x + f.w - 18, f.y + 20, cx, f.y + 6, stroke);
      rect(c, f.x - 4, f.y, f.w + 8, 2, '#ffffff');
    } else if (w.realm === 'magnet') {
      const pole = w.player.polarity === 1 ? '#ef4444' : '#3b82f6';
      rrect(c, f.x - 2, f.y, f.w + 4, 14, 4, '#1e293b');
      rrect(c, f.x, f.y + 1, f.w, 10, 3, '#94a3b8');
      rect(c, f.x + 3, f.y + 1, f.w - 6, 2, '#e2e8f0');
      rect(c, f.x + 8, f.y + 6, f.w - 16, 3, pole);
      circle(c, f.x + 16, f.y + 15, 6, '#1e293b');
      circle(c, f.x + f.w - 16, f.y + 15, 6, '#1e293b');
      circle(c, f.x + 16, f.y + 15, 2.5, pole);
      circle(c, f.x + f.w - 16, f.y + 15, 2.5, pole);
    } else if (w.realm === 'storm') {
      const n = Math.max(3, Math.round(f.w / 24));
      for (let k = 0; k <= n; k++) {
        const px = f.x + (f.w * k) / n;
        circle(c, px, f.y + 13 + Math.sin(t * 0.06 + k + i) * 1.5, 11, '#c7d2fe');
      }
      for (let k = 0; k <= n; k++) {
        const px = f.x + (f.w * k) / n;
        circle(c, px, f.y + 10 + Math.sin(t * 0.06 + k + i) * 1.5, 9, '#ffffff');
      }
      rrect(c, f.x, f.y, f.w, 6, 2, '#b45309');
      rect(c, f.x + 1, f.y, f.w - 2, 2, '#fcd34d');
    } else {
      const ice = w.timeFreeze > 0;
      rrect(c, f.x - 1, f.y, f.w + 2, 14, 3, '#451a03');
      rrect(c, f.x + 1, f.y + 1, f.w - 2, 11, 2, ice ? '#7dd3fc' : '#b8862f');
      rect(c, f.x + 2, f.y + 1, f.w - 4, 3, ice ? '#e0f2fe' : '#fcd34d');
      for (let k = 10; k < f.w - 6; k += 19) circle(c, f.x + k, f.y + 8, 1.8, '#78350f');
    }
    if (on) {
      stroke.setAlphaf(0.35 + Math.sin(t * 0.2) * 0.15);
      stroke.setColor(col('#fef9c3'));
      stroke.setStrokeWidth(2);
      c.drawLine(f.x + 2, f.y - 1, f.x + f.w - 2, f.y - 1, stroke);
      stroke.setAlphaf(1);
    }
    fill.setAntiAlias(false);
  });
}

// ---------------------------------------------------------------------------
// 3.50: what the first five guardians (engine: sim/elders.rs) are up to
// ---------------------------------------------------------------------------
/** Where the Mole King's ground is (seen while it walks) */
let moleFloor = 0;

/** The states in which each one winds up its next attack */
const ELDER_WARNINGS: Partial<Record<GuardianView['kind'], number[]>> = {
  king_mole: [2, 5],
  chroma_kraken: [1, 2, 6],
  magnet_leviathan: [1, 2],
  storm_titan: [2, 3],
  clock_master: [2, 3, 4],
};

/** The Mole King by parts: sinking, a mound that runs, spinning out, stuck */
function drawMole(c: SkCanvas, batch: Batch, g: GuardianView, name: string, t: number): void {
  const gx = g.x + g.w / 2;
  if (g.state === 0 || g.state === 2 || !moleFloor) moleFloor = g.y + g.h;
  const floor = moleFloor + 4;
  if (g.state === 4 || g.state === 5) {
    const shake = g.state === 5 ? Math.sin(t * 1.9) * 3 : 0;
    const up = g.state === 5 ? 8 : 0;
    fill.setAntiAlias(true);
    fill.setColor(col('#422006'));
    c.drawOval(Skia.XYWHRect(gx - 34 + shake, floor - 16 - up, 68, 30 + up), fill);
    fill.setColor(col('#92400e'));
    c.drawOval(Skia.XYWHRect(gx - 30 + shake, floor - 14 - up, 60, 26 + up), fill);
    fill.setColor(col('#b45309'));
    c.drawOval(Skia.XYWHRect(gx - 18 + shake, floor - 12 - up, 28, 8), fill);
    // The tip of its drill
    const tip = Skia.PathBuilder.Make();
    tip.moveTo(gx - 8 + shake, floor - 12 - up);
    tip.lineTo(gx + shake + Math.sin(t * 0.9) * 2, floor - 32 - up);
    tip.lineTo(gx + 8 + shake, floor - 12 - up);
    tip.close();
    fill.setColor(col('#cbd5e1'));
    c.drawPath(tip.build(), fill);
    fill.setAntiAlias(false);
    return;
  }
  const clipAt = (): void => {
    c.save();
    c.clipRect(Skia.XYWHRect(gx - 110, floor - 260, 220, 260), 1, true);
  };
  if (g.state === 3) {
    clipAt();
    batch.foot(name, gx + Math.sin(t * 1.6) * 2, g.y + g.h + 4);
    batch.flush(c);
    c.restore();
  } else if (g.state === 6) {
    clipAt();
    c.translate(gx, g.y + g.h / 2);
    c.rotate((t * 24) % 360, 0, 0);
    batch.center(name, 0, 0);
    batch.flush(c);
    c.restore();
  } else if (g.state === 7) {
    clipAt();
    c.translate(gx, floor);
    c.rotate(Math.sin(t * 0.35) * (g.stun < 40 ? 9 : 4), 0, 0);
    c.scale(1, -1);
    batch.foot(name, 0, g.h * 0.72);
    batch.flush(c);
    c.restore();
  } else {
    const squash = g.state === 2 ? 1 - Math.min(0.18, (t % 12) * 0.015 + 0.05) : 1;
    c.save();
    c.translate(gx, g.y + g.h + 4);
    c.scale(2 - squash, squash);
    batch.foot(name, 0, 0);
    batch.flush(c);
    c.restore();
  }
}

/** Over any of the five: a warning before each attack, and stars with the time
 * left while it can be hit */
function drawElderSigns(c: SkCanvas, g: GuardianView, t: number): void {
  const warn = ELDER_WARNINGS[g.kind];
  if (!warn || g.defeated || !g.active) return;
  const gx = g.x + g.w / 2;
  const gy = g.y + g.h / 2;
  fill.setAntiAlias(true);
  stroke.setAntiAlias(true);
  if (warn.includes(g.state) && g.stun <= 0) {
    const r = 62 - (t % 20) * 1.2;
    ring(c, gx, gy, r, t % 10 < 5 ? '#fef08a' : '#fb923c', 3);
    // "!" over its head
    const y = g.y - 30 + Math.sin(t * 0.4) * 2;
    rrect(c, gx - 4, y - 16, 8, 17, 3, '#7f1d1d');
    rrect(c, gx - 2.5, y - 14.5, 5, 14, 2, '#fde047');
    circle(c, gx, y + 7, 4, '#7f1d1d');
    circle(c, gx, y + 7, 2.6, '#fde047');
    if (g.kind === 'chroma_kraken' && g.state === 2) {
      // Where it is going to fall
      const fy = g.y + g.h + 160;
      fill.setColor(col('#1e1b4b'));
      fill.setAlphaf(0.3 + Math.sin(t * 0.4) * 0.1);
      c.drawOval(Skia.XYWHRect(gx - 40, fy - 6, 80, 12), fill);
      fill.setAlphaf(1);
      for (let k = 0; k < 7; k++) rect(c, gx - 1, g.y + g.h + 14 + k * 20 + (t % 20), 2, 9, '#fef08a');
    }
    if (g.kind === 'magnet_leviathan' && g.state === 2) {
      // Which way it is going to roll
      const dir = (g.vx ?? 0) > 0 ? -1 : 1;
      for (let k = 0; k < 3; k++) {
        const ax = gx + dir * (60 + k * 22 + (t % 16));
        const p = Skia.PathBuilder.Make();
        p.moveTo(ax, gy - 9);
        p.lineTo(ax + dir * 12, gy);
        p.lineTo(ax, gy + 9);
        p.close();
        fill.setColor(col('#fde047'));
        fill.setAlphaf(1 - k * 0.28);
        c.drawPath(p.build(), fill);
        fill.setAlphaf(1);
      }
    }
  }
  if (g.stun > 0 && g.kind !== 'storm_titan') {
    const top = g.kind === 'king_mole' ? g.y - 4 : g.y;
    for (let i = 0; i < 3; i++) {
      const a = t * 0.12 + i * 2.1;
      circle(c, gx + Math.cos(a) * 26, top + Math.sin(a) * 6, 3, '#fde047');
    }
    arc(c, gx, top - 18, 10, '#fde047', 3, Math.min(1, g.stun / 130) * 360);
  }
  stroke.setAntiAlias(false);
  fill.setAntiAlias(false);
}

/** R-29: a colour between two (t quantized to 1/24, so few colours get cached) */
function mixHex(a: string, b: string, t: number): string {
  const q = Math.round(Math.max(0, Math.min(1, t)) * 24) / 24;
  const pa = [1, 3, 5].map((i) => parseInt(a.slice(i, i + 2), 16));
  const pb = [1, 3, 5].map((i) => parseInt(b.slice(i, i + 2), 16));
  return '#' + pa.map((v, i) => Math.round(v + (pb[i] - v) * q).toString(16).padStart(2, '0')).join('');
}

/** R-29: how far night has fallen over the fair (0 at Bunting Lane, 1 at the Big Top) */
function fairNight(w: RealmView, viewW: number): number {
  return Math.max(0, Math.min(1, ((w.cameraX + viewW * 0.5) / TS - 30) / 270));
}

/**
 * R-29: the sky over the fair turns from dusk to night as you go east: a
 * low orange sun gives way to stars and a moon, a Ferris wheel turns in
 * the distance with its lights coming on, and striped tents stand on the
 * horizon. Under the boardwalk there is only the dark of the pump works.
 */
function drawFairSky(c: SkCanvas, w: RealmView, viewW: number, viewH: number): void {
  const t = w.frame;
  const camRow = (w.cameraY + viewH * 0.5) / TS;
  if (camRow > 79) {
    skyBands(c, viewW, viewH, ['#1e293b', '#1a2433', '#151d2b']);
    return;
  }
  const n = fairNight(w, viewW);
  const dusk = ['#4c1d95', '#7e22ce', '#c026d3', '#ec4899', '#fb7185', '#fb923c', '#fdba74'];
  const night = ['#020617', '#0b1033', '#111a4a', '#1e1b5c', '#312e81', '#4338ca', '#6d28d9'];
  skyBands(c, viewW, viewH, dusk.map((d, i) => mixHex(d, night[i], n)));
  const parY = Math.max(-160, Math.min(80, -(w.cameraY - 60 * TS) * 0.15));
  const horizon = viewH * 0.74 + parY;
  fill.setAntiAlias(true);
  // Stars come out as night falls
  if (n > 0.15) {
    fill.setColor(col('#fef9c3'));
    for (let i = 0; i < 40; i++) {
      const sx = (((i * 157 - w.cameraX * 0.02) % viewW) + viewW) % viewW;
      const sy = (i * 71) % Math.max(40, horizon - 60);
      fill.setAlphaf(Math.min(1, (n - 0.15) * 1.6) * (0.4 + 0.5 * Math.abs(Math.sin(t * 0.03 + i))));
      c.drawRect(Skia.XYWHRect(sx, sy, i % 5 === 0 ? 2 : 1, i % 5 === 0 ? 2 : 1), fill);
    }
    fill.setAlphaf(1);
  }
  // The sun sinks and the moon rises
  if (n < 0.7) {
    const sy = horizon - 50 + n * 90;
    fill.setColor(col('#fde68a'));
    fill.setAlphaf(0.25 * (1 - n));
    c.drawCircle(viewW * 0.22, sy, 70, fill);
    fill.setAlphaf(1 - n);
    fill.setColor(col('#fbbf24'));
    c.drawCircle(viewW * 0.22, sy, 40, fill);
    fill.setAlphaf(1);
  }
  if (n > 0.35) {
    const my = 70 + (1 - n) * 60 + parY * 0.3;
    fill.setColor(col('#fef3c7'));
    fill.setAlphaf(Math.min(1, (n - 0.35) * 2));
    c.drawCircle(viewW * 0.8, my, 18, fill);
    fill.setColor(col(mixHex('#312e81', '#0b1033', n)));
    c.drawCircle(viewW * 0.8 + 7, my - 4, 15, fill);
    fill.setAlphaf(1);
  }
  // The Ferris wheel, far away: a dark rim with spokes and lights
  const wx = viewW * 0.55 - ((w.cameraX * 0.06) % (viewW + 600)) + 300;
  const wr = 96;
  const wy = horizon - wr - 14;
  const sil = mixHex('#581c87', '#0f0a2e', n);
  stroke.setColor(col(sil));
  stroke.setStrokeWidth(4);
  c.drawCircle(wx, wy, wr, stroke);
  stroke.setStrokeWidth(2);
  c.drawCircle(wx, wy, wr * 0.35, stroke);
  const rot = t * 0.004;
  for (let k = 0; k < 12; k++) {
    const ang = rot + (k * Math.PI) / 6;
    c.drawLine(wx, wy, wx + Math.cos(ang) * wr, wy + Math.sin(ang) * wr, stroke);
  }
  stroke.setStrokeWidth(4);
  c.drawLine(wx, wy, wx - 50, horizon, stroke);
  c.drawLine(wx, wy, wx + 50, horizon, stroke);
  const bulbs = ['#f87171', '#facc15', '#60a5fa', '#4ade80', '#f472b6'];
  for (let k = 0; k < 12; k++) {
    const ang = rot + (k * Math.PI) / 6;
    const bx = wx + Math.cos(ang) * wr;
    const by = wy + Math.sin(ang) * wr;
    // The gondolas hang under the rim
    fill.setColor(col(sil));
    c.drawRect(Skia.XYWHRect(bx - 6, by + 2, 12, 9), fill);
    fill.setColor(col(bulbs[k % bulbs.length]));
    fill.setAlphaf(0.35 + n * 0.65 * (0.6 + 0.4 * Math.sin(t * 0.1 + k)));
    c.drawCircle(bx, by, 3, fill);
    fill.setAlphaf(1);
  }
  // Striped tents on the horizon
  if (horizon < viewH + 40) {
    const off = (w.cameraX * 0.22) % 240;
    for (let k = -1; k < viewW / 240 + 2; k++) {
      const tx = k * 240 - off;
      const th = 60 + (k & 1) * 20;
      const tw = 120;
      for (let s = 0; s < 6; s++) {
        const path = Skia.PathBuilder.Make();
        const x0 = tx + (s * tw) / 6;
        const x1 = tx + ((s + 1) * tw) / 6;
        path.moveTo(tx + tw / 2, horizon - th);
        path.lineTo(x0, horizon);
        path.lineTo(x1, horizon);
        path.close();
        fill.setColor(col(s % 2 ? mixHex('#fda4af', '#4c1d4f', n) : mixHex('#fff1f2', '#2e1a47', n)));
        c.drawPath(path.build(), fill);
      }
      fill.setColor(col(mixHex('#facc15', '#a16207', n)));
      c.drawRect(Skia.XYWHRect(tx + tw / 2 - 1, horizon - th - 12, 2, 12), fill);
      c.drawRect(Skia.XYWHRect(tx + tw / 2 + 1, horizon - th - 12, 8, 5), fill);
    }
    rect(c, 0, horizon, viewW, viewH - horizon + 1, mixHex('#7c2d12', '#0f0a2e', n));
  }
  fill.setAntiAlias(false);
}

/**
 * R-30: the night over Flipper Heights: a deep violet sky full of stars, a
 * chrome moon like a steel ball, and a skyline of far-off arcade cabinets
 * with glowing screens and marquees. Under the cabinet floor there is only
 * the dark of the Tilt Mechanism.
 */
function drawFlipperSky(c: SkCanvas, w: RealmView, viewW: number, viewH: number): void {
  const t = w.frame;
  const camRow = (w.cameraY + viewH * 0.5) / TS;
  if (camRow > 99) {
    skyBands(c, viewW, viewH, ['#120f24', '#0f0c1f', '#0b0918']);
    return;
  }
  skyBands(c, viewW, viewH, ['#05031a', '#0b0730', '#140b45', '#1f0f5c', '#2e1371', '#431a85', '#5b1f8f']);
  const parY = Math.max(-200, Math.min(120, -(w.cameraY - 70 * TS) * 0.12));
  const horizon = viewH * 0.78 + parY;
  fill.setAntiAlias(true);
  // Stars that twinkle
  fill.setColor(col('#fef9c3'));
  for (let i = 0; i < 48; i++) {
    const sx = (((i * 149 - w.cameraX * 0.02) % viewW) + viewW) % viewW;
    const sy = (((i * 83 - w.cameraY * 0.02) % Math.max(60, horizon - 40)) + Math.max(60, horizon - 40)) % Math.max(60, horizon - 40);
    fill.setAlphaf(0.35 + 0.55 * Math.abs(Math.sin(t * 0.025 + i * 1.7)));
    c.drawRect(Skia.XYWHRect(sx, sy, i % 6 === 0 ? 2 : 1, i % 6 === 0 ? 2 : 1), fill);
  }
  fill.setAlphaf(1);
  // The chrome moon: a great steel ball with a neon reflection
  const mx = viewW * 0.78;
  const my = 90 + parY * 0.3;
  fill.setColor(col('#a78bfa'));
  fill.setAlphaf(0.18);
  c.drawCircle(mx, my, 46, fill);
  fill.setAlphaf(1);
  fill.setColor(col('#94a3b8'));
  c.drawCircle(mx, my, 30, fill);
  fill.setColor(col('#cbd5e1'));
  c.drawCircle(mx - 5, my - 5, 23, fill);
  fill.setColor(col('#f8fafc'));
  c.drawCircle(mx - 12, my - 12, 8, fill);
  fill.setColor(col('#f472b6'));
  fill.setAlphaf(0.6);
  c.drawRect(Skia.XYWHRect(mx + 6, my + 10, 14, 3), fill);
  fill.setColor(col('#22d3ee'));
  c.drawRect(Skia.XYWHRect(mx - 20, my + 16, 10, 2), fill);
  fill.setAlphaf(1);
  // A skyline of far-off arcade cabinets, each with a screen and a marquee
  if (horizon < viewH + 60) {
    const off = (w.cameraX * 0.18) % 180;
    const screens = ['#22d3ee', '#f472b6', '#facc15', '#a3e635'];
    for (let k = -1; k < viewW / 90 + 2; k++) {
      const bx = k * 90 - (off % 90);
      const id = k + Math.floor((w.cameraX * 0.18) / 90);
      const h = 70 + ((id * 37) & 63);
      const bw = 56;
      const top = horizon - h;
      fill.setColor(col('#140b33'));
      c.drawRect(Skia.XYWHRect(bx, top, bw, h + 2), fill);
      // Marquee
      const mc = screens[((id % 4) + 4) % 4];
      fill.setColor(col(mc));
      fill.setAlphaf(0.75 + 0.25 * Math.sin(t * 0.07 + id));
      c.drawRect(Skia.XYWHRect(bx + 4, top + 4, bw - 8, 8), fill);
      // Screen
      fill.setAlphaf(0.25 + 0.1 * Math.sin(t * 0.13 + id * 2));
      c.drawRect(Skia.XYWHRect(bx + 8, top + 20, bw - 16, 22), fill);
      fill.setAlphaf(1);
      fill.setColor(col('#2a1a5e'));
      c.drawRect(Skia.XYWHRect(bx + 6, top + 48, bw - 12, 4), fill);
    }
    // The floor of the arcade: a neon grid fading into the distance
    rect(c, 0, horizon, viewW, viewH - horizon + 1, '#120a30');
    stroke.setColor(col('#7c3aed'));
    stroke.setStrokeWidth(1);
    stroke.setAlphaf(0.5);
    for (let k = 1; k < 5; k++) {
      const gy = horizon + k * k * 6;
      if (gy < viewH) c.drawLine(0, gy, viewW, gy, stroke);
    }
    stroke.setAlphaf(1);
  }
  fill.setAntiAlias(false);
}

/** R-30: whether the left (side -1) or right flipper button is held */
function flipperHeld(w: RealmView, side: number): boolean {
  return side < 0 ? w.flipHeld[0] : w.flipHeld[1];
}

/**
 * R-30: the pinball pieces of Flipper Heights: pop bumpers (flashing when
 * they pop), slingshots, rollover lanes with their letters, plungers (the
 * spring squashes as you pull), the flippers (a white bat on a chrome hub,
 * glowing while its button is held) and the steel balls.
 */
function drawFlipperPieces(c: SkCanvas, w: RealmView, t: number, inView: (x: number, y: number, m: number) => boolean, font: SkFont | null | undefined): void {
  fill.setAntiAlias(true);
  // Slingshots: a white triangle with a red rubber band on its slanted face
  for (const s of w.slings) {
    if (!inView(s.x + s.w / 2, s.y + s.h / 2, 80)) continue;
    const back = s.side > 0 ? s.x : s.x + s.w;
    const front = s.side > 0 ? s.x + s.w : s.x;
    const p = Skia.PathBuilder.Make();
    p.moveTo(back, s.y);
    p.lineTo(back, s.y + s.h);
    p.lineTo(front, s.y + s.h);
    p.close();
    fill.setColor(col(s.flash > 0 ? '#fef9c3' : '#e2e8f0'));
    c.drawPath(p.build(), fill);
    stroke.setColor(col(s.flash > 0 ? '#facc15' : '#ef4444'));
    stroke.setStrokeWidth(4);
    c.drawLine(back + (s.side > 0 ? 2 : -2), s.y + 2, front - (s.side > 0 ? 3 : -3), s.y + s.h - 2, stroke);
    circle(c, back, s.y + 2, 3, '#94a3b8');
    circle(c, front, s.y + s.h - 2, 3, '#94a3b8');
    circle(c, back, s.y + s.h - 2, 3, '#94a3b8');
  }
  // Pop bumpers: a red skirt, a white ring and a lit cap with a star
  for (const b of w.bumpers) {
    if (!inView(b.x, b.y, b.r + 40)) continue;
    const pop = b.flash > 0;
    const r = b.r * (pop ? 1.12 : 1);
    if (pop) {
      fill.setColor(col('#facc15'));
      fill.setAlphaf(0.35);
      c.drawCircle(b.x, b.y, r + 12, fill);
      fill.setAlphaf(1);
    }
    circle(c, b.x, b.y + 3, r, '#7f1d1d');
    circle(c, b.x, b.y, r, pop ? '#fecaca' : '#ef4444');
    ring(c, b.x, b.y, r * 0.82, '#f8fafc', 3);
    circle(c, b.x, b.y - 1, r * 0.62, pop ? '#fef9c3' : '#facc15');
    circle(c, b.x - r * 0.2, b.y - r * 0.25, r * 0.18, '#ffffff');
    // A star on the cap
    const st = Skia.PathBuilder.Make();
    for (let k = 0; k < 10; k++) {
      const ang = -Math.PI / 2 + (k * Math.PI) / 5 + (pop ? t * 0.2 : 0);
      const rr = k % 2 ? r * 0.16 : r * 0.38;
      if (k === 0) st.moveTo(b.x + Math.cos(ang) * rr, b.y - 1 + Math.sin(ang) * rr);
      else st.lineTo(b.x + Math.cos(ang) * rr, b.y - 1 + Math.sin(ang) * rr);
    }
    st.close();
    fill.setColor(col(pop ? '#f472b6' : '#b91c1c'));
    c.drawPath(st.build(), fill);
  }
  // Rollover lanes: a wire button on the floor and its letter, glowing
  // when lit
  for (const l of w.lanes) {
    if (!inView(l.x, l.y - 30, 60)) continue;
    rect(c, l.x - 8, l.y - 3, 16, 3, l.lit ? '#facc15' : '#64748b');
    rect(c, l.x - 6, l.y - 5, 12, 2, l.lit ? '#fef08a' : '#94a3b8');
    const ly = l.y - 26;
    if (l.lit) {
      fill.setColor(col('#facc15'));
      fill.setAlphaf(0.25 + 0.1 * Math.sin(t * 0.15 + l.x));
      c.drawCircle(l.x, ly, 16, fill);
      fill.setAlphaf(1);
    }
    circle(c, l.x, ly, 10, l.lit ? '#facc15' : '#1e1b4b');
    ring(c, l.x, ly, 10, l.lit ? '#fef9c3' : '#475569', 1.5);
    text(c, font, l.letter, l.x - 4, ly + 4, l.lit ? '#422006' : '#64748b', 0.5, false);
  }
  // Plungers: a chrome rod with a red knob, its spring squashed as it is
  // pulled; arrows show which way it shoots
  for (const p of w.plungers) {
    if (!inView(p.x, p.y - 30, 60)) continue;
    const pull = p.charge / 60;
    const capY = p.y - 6 + pull * 4;
    // The spring, set into the floor
    rect(c, p.x - 14, p.y, 28, 14, '#0b0918');
    const coils = 5;
    for (let k = 0; k < coils; k++) {
      const yy = p.y + 2 + k * (10 - pull * 6) / coils * 1.6;
      rect(c, p.x - 11, yy, 22, 2, pull > 0.6 ? '#facc15' : '#cbd5e1');
    }
    rect(c, p.x - 15, capY, 30, 6, '#ef4444');
    rect(c, p.x - 15, capY, 30, 2, '#fecaca');
    // Up arrows that fill as it is pulled
    for (let k = 0; k < 3; k++) {
      const on = pull > k / 3 + 0.01;
      const ay = p.y - 18 - k * 10 - (Math.floor(t / 6) % 3 === k && pull === 0 ? 2 : 0);
      const path = Skia.PathBuilder.Make();
      path.moveTo(p.x, ay - 5);
      path.lineTo(p.x + 7, ay + 2);
      path.lineTo(p.x - 7, ay + 2);
      path.close();
      fill.setColor(col(on ? '#facc15' : '#7c3aed'));
      fill.setAlphaf(on ? 1 : 0.55);
      c.drawPath(path.build(), fill);
      fill.setAlphaf(1);
    }
  }
  // Flippers: a white bat with a red edge from a chrome hub
  w.flippers.forEach((f, i) => {
    if (!inView(f.x, f.y, f.len + 40)) return;
    const dir = -f.side;
    const a = (f.angle * Math.PI) / 180;
    const ux = dir * Math.cos(a);
    const uy = Math.sin(a);
    const nx = -dir * uy;
    const ny = dir * ux;
    const tx = f.x + ux * f.len;
    const ty = f.y + uy * f.len;
    const held = flipperHeld(w, f.side);
    if (held || w.ridingFlipper === i) {
      fill.setColor(col(held ? '#22d3ee' : '#facc15'));
      fill.setAlphaf(0.22);
      const g = Skia.PathBuilder.Make();
      g.moveTo(f.x - nx * 5, f.y - ny * 5);
      g.lineTo(tx - nx * 5, ty - ny * 5);
      g.lineTo(tx + nx * 12, ty + ny * 12);
      g.lineTo(f.x + nx * 20, f.y + ny * 20);
      g.close();
      c.drawPath(g.build(), fill);
      fill.setAlphaf(1);
    }
    const body = Skia.PathBuilder.Make();
    body.moveTo(f.x, f.y);
    body.lineTo(tx, ty);
    body.lineTo(tx + nx * 9, ty + ny * 9);
    body.lineTo(f.x + nx * 18, f.y + ny * 18);
    body.close();
    fill.setColor(col(held ? '#e0f7fb' : '#f8fafc'));
    c.drawPath(body.build(), fill);
    // A red rubber edge along the underside
    stroke.setColor(col('#ef4444'));
    stroke.setStrokeWidth(3);
    c.drawLine(f.x + nx * 16.5, f.y + ny * 16.5, tx + nx * 8, ty + ny * 8, stroke);
    // The rounded tip and the hub
    circle(c, tx + nx * 4.5, ty + ny * 4.5, 4.5, '#f8fafc');
    circle(c, f.x + nx * 9, f.y + ny * 9, 10, '#64748b');
    circle(c, f.x + nx * 9, f.y + ny * 9, 7, '#cbd5e1');
    circle(c, f.x + nx * 9 - 2, f.y + ny * 9 - 2, 2.5, '#ffffff');
  });
  // Steel balls: chrome, with a shine and a neon reflection
  for (const b of w.steelBalls) {
    if (!inView(b.x, b.y, 40)) continue;
    fill.setColor(col('#000000'));
    fill.setAlphaf(0.25);
    c.drawOval(Skia.XYWHRect(b.x - 9, b.y + 8, 18, 5), fill);
    fill.setAlphaf(1);
    circle(c, b.x, b.y, 10, '#475569');
    circle(c, b.x - 1, b.y - 1, 8.5, '#94a3b8');
    circle(c, b.x - 2.5, b.y - 2.5, 5.5, '#cbd5e1');
    circle(c, b.x - 4, b.y - 4, 2.5, '#ffffff');
    rect(c, b.x + 1, b.y + 4, 5, 1.5, '#f472b6');
    rect(c, b.x - 5, b.y + 6, 4, 1, '#22d3ee');
  }
  fill.setAntiAlias(false);
}

/** R-35: the inside of the Great Hive (shaped like a skep) and of the old skep */
function hiveInterior(c: number, r: number): boolean {
  if (r >= 104 && r < 110 && c >= 6 && c <= 20) return true;
  if (r < 38 || r >= 110) return false;
  const cut = r < 44 ? 8 : r < 52 ? 4 : r < 62 ? 2 : 0;
  return c >= 118 + cut && c <= 238 - cut;
}

/** R-36: the grottos, wells and halls inside the rock of the crater */
function calderaInterior(c: number, r: number): boolean {
  for (const [c0, r0, c1, r1] of CALDERA_ROOMS) if (c >= c0 && c <= c1 && r >= r0 && r <= r1) return true;
  return false;
}
const CALDERA_ROOMS: Array<[number, number, number, number]> = [
  [58, 36, 68, 39],
  [52, 45, 68, 49],
  [74, 59, 92, 63],
  [76, 64, 77, 75],
  [78, 71, 88, 75],
  [98, 74, 116, 79],
  [197, 108, 198, 117],
  [155, 112, 198, 123],
  [230, 78, 232, 90],
  [246, 70, 259, 75],
];

function drawBackground(c: SkCanvas, a: RenderAssets, w: RealmView, viewW: number, viewH: number): void {
  const camRow = (w.cameraY + viewH * 0.5) / TS;
  const surfaceGuess = w.realm === 'roots' ? 40 : w.realm === 'magnet' ? w.waterRow : 999;
  const depth = camRow - surfaceGuess;
  const t = w.frame;
  if (w.realm === 'roots') {
    if (depth > 9) {
      skyBands(c, viewW, viewH, ['#1a1008', '#20140a', '#26180c', '#2a1b0e']);
      return;
    }
    const parY = Math.max(-260, Math.min(80, -(w.cameraY - 30 * TS) * 0.35));
    if (w.isNight) {
      skyBands(c, viewW, viewH, ['#05061a', '#0a0c2a', '#11143a', '#1a1d4a', '#242a5a', '#2e3466']);
      layer(c, a, 'bg_stars', w.cameraX, 0.03, 0, 256, viewW);
      circle(c, viewW * 0.78, 64, 22, '#fff6d8');
      circle(c, viewW * 0.78 + 8, 58, 20, '#0a0c2a');
      layer(c, a, 'bg_roots_far', w.cameraX, 0.1, 70 + parY, 180, viewW, SC, 0.35);
      layer(c, a, 'bg_roots_mid', w.cameraX, 0.25, 150 + parY, 160, viewW, SC, 0.4);
    } else {
      skyBands(c, viewW, viewH, ['#3a8ee6', '#4f9ff0', '#68b2f6', '#82c3fa', '#a0d4fc', '#c0e4ff']);
      circle(c, viewW * 0.18, 70, 26, '#fff7c0');
      circle(c, viewW * 0.18, 70, 20, '#ffe98a');
      layer(c, a, 'bg_roots_clouds', w.cameraX + t * 6, 0.05, 30 + parY * 0.3, 120, viewW);
      layer(c, a, 'bg_roots_far', w.cameraX, 0.1, 70 + parY, 180, viewW);
      layer(c, a, 'bg_roots_mid', w.cameraX, 0.25, 150 + parY, 160, viewW);
    }
    if (depth > 3) {
      fill.setColor(col('#1a1008'));
      fill.setAlphaf(Math.min(1, (depth - 3) / 6));
      c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
      fill.setAlphaf(1);
    }
    return;
  }
  if (w.realm === 'ink') {
    skyBands(c, viewW, viewH, ['#2a0a4a', '#4a1268', '#701a80', '#a02a8a', '#d0488a', '#f07a8a', '#ffa88a']);
    circle(c, viewW * 0.7, viewH * 0.62, 40, '#ffd0a0');
    circle(c, viewW * 0.7, viewH * 0.62, 32, '#fff0c8');
    layer(c, a, 'bg_ink_clouds', w.cameraX + t * 8, 0.06, 20, 128, viewW);
    const parY = Math.max(-200, Math.min(60, -(w.cameraY - 40 * TS) * 0.25));
    layer(c, a, 'bg_ink_far', w.cameraX, 0.15, 180 + parY, 140, viewW);
    layer(c, a, 'bg_ink_sea', w.cameraX + t * 4, 0.3, 300 + parY, 200, viewW);
    rect(c, 0, 348 + parY, viewW, viewH, '#7a1f86');
    return;
  }
  if (w.realm === 'storm') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#1d1838', '#261f48', '#2f2758', '#3a3168', '#463c7a', '#55498c', '#66599c']);
    layer(c, a, 'bg_stars', w.cameraX, 0.02, 0, 256, viewW, SC, 0.35);
    layer(c, a, 'bg_storm_clouds', w.cameraX + t * 10, 0.05, 6 + parY * 0.2, 128, viewW);
    layer(c, a, 'bg_storm_far', w.cameraX, 0.12, 120 + parY, 200, viewW);
    layer(c, a, 'bg_storm_mist', w.cameraX + t * 5, 0.22, 250 + parY, 96, viewW, SC, 0.85);
    rect(c, 0, 340 + parY, viewW, viewH, '#9d95c8');
    return;
  }
  if (w.realm === 'clock') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    const frozen = w.timeFreeze > 0;
    skyBands(
      c,
      viewW,
      viewH,
      frozen
        ? ['#1e2a4a', '#28375a', '#33456a', '#3f547a', '#4c648a', '#5a749a', '#6a84a8']
        : ['#2a1838', '#46204a', '#6a2a56', '#93385c', '#bd5560', '#de7a62', '#f2a66a']
    );
    // Sol de atardecer como una gran esfera de reloj
    const sx = viewW * 0.74;
    const sy = 120 + parY * 0.4;
    circle(c, sx, sy, 46, frozen ? '#c7d7ef' : '#ffcf8a');
    circle(c, sx, sy, 40, frozen ? '#e6eefa' : '#ffe9b0');
    for (let i = 0; i < 12; i++) {
      const ang = (i / 12) * Math.PI * 2;
      circle(c, sx + Math.cos(ang) * 33, sy + Math.sin(ang) * 33, i % 3 === 0 ? 3 : 1.5, '#b9784a');
    }
    // Agujas: dan una vuelta por minuto (y se paran si el tiempo está detenido)
    const clockT = frozen ? w.frame - (210 - w.timeFreeze) : w.frame;
    const hand = (len: number, ang: number, width: number) => {
      stroke.setColor(col('#6b3a14'));
      stroke.setStrokeWidth(width);
      c.drawLine(sx, sy, sx + Math.sin(ang) * len, sy - Math.cos(ang) * len, stroke);
    };
    hand(28, (clockT / 3600) * Math.PI * 2, 2);
    hand(18, (clockT / 43200) * Math.PI * 2 + 1.2, 3.5);
    circle(c, sx, sy, 3, '#6b3a14');
    layer(c, a, 'bg_clock_clouds', w.cameraX + (frozen ? 0 : t * 6), 0.05, 20 + parY * 0.2, 112, viewW, SC, 0.8);
    // Engranajes gigantes girando lentamente (parallax)
    const spin = frozen ? 0 : t;
    const gb = new Batch(a);
    a.spritePaint.setAlphaf(0.4);
    for (let i = 0; i < 4; i++) {
      const gx = ((((i * 420 - w.cameraX * 0.15) % 1680) + 1680) % 1680) - 120;
      const gy = 250 + parY + (i % 2) * 60;
      if (gx < -160 || gx > viewW + 160) continue;
      c.save();
      c.translate(gx, gy);
      c.rotate(((i % 2 ? -spin : spin) * 0.25) % 360, 0, 0);
      gb.center('d_gear', 0, 0, SC * (i % 2 ? 2 : 3));
      gb.flush(c);
      c.restore();
    }
    a.spritePaint.setAlphaf(1);
    layer(c, a, 'bg_clock_far', w.cameraX, 0.2, 150 + parY, 220, viewW);
    rect(c, 0, 368 + parY, viewW, viewH, '#7a4660');
    if (frozen) {
      fill.setColor(col('#9fd3ff'));
      fill.setAlphaf(0.12);
      c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
      fill.setAlphaf(1);
    }
    return;
  }
  if (w.realm === 'music') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#1f1640', '#2f1d5a', '#45246e', '#64307e', '#8c3f88', '#b4538c', '#d9708e']);
    layer(c, a, 'bg_stars', w.cameraX, 0.02, 0, 256, viewW, SC, 0.5);
    // Luna con forma de disco de vinilo
    const mx = viewW * 0.2;
    const my = 90 + parY * 0.3;
    circle(c, mx, my, 34, '#2a2040');
    for (let k = 0; k < 4; k++) ring(c, mx, my, 14 + k * 5, '#3c2f5c', 1);
    circle(c, mx, my, 10, '#ec4899');
    circle(c, mx, my, 2.5, '#2a2040');
    layer(c, a, 'bg_music_clouds', w.cameraX + t * 5, 0.05, 30 + parY * 0.2, 112, viewW, SC, 0.85);
    // Pentagramas ondulando en el cielo con notas que viajan
    const beatPulse = 1 + Math.max(0, 1 - (w.beatTimer % 30) / 8) * 0.6;
    for (let band = 0; band < 2; band++) {
      const baseY = 150 + band * 70 + parY * 0.5;
      stroke.setColor(col(band ? '#f9a8d4' : '#c4b5fd'));
      stroke.setAlphaf(0.28);
      stroke.setStrokeWidth(1.5);
      for (let line = 0; line < 5; line++) {
        const path = Skia.PathBuilder.Make();
        for (let x = 0; x <= viewW; x += 16) {
          const wx = x + w.cameraX * (0.08 + band * 0.04);
          const y = baseY + line * 7 + Math.sin(wx * 0.006 + t * 0.01 + band) * 14 * (band ? 0.7 : 1);
          if (x === 0) path.moveTo(x, y);
          else path.lineTo(x, y);
        }
        c.drawPath(path.build(), stroke);
      }
      stroke.setAlphaf(1);
      for (let i = 0; i < 7; i++) {
        const x = (((i * 137 + band * 61 - w.cameraX * (0.08 + band * 0.04) - t * 0.6) % (viewW + 40)) + viewW + 40) % (viewW + 40) - 20;
        const wx = x + w.cameraX * (0.08 + band * 0.04);
        const y = baseY + ((i * 3) % 5) * 7 + Math.sin(wx * 0.006 + t * 0.01 + band) * 14 * (band ? 0.7 : 1);
        const hexN = band ? '#fbcfe8' : '#ddd6fe';
        fill.setColor(col(hexN));
        fill.setAlphaf(0.55);
        c.drawOval(Skia.XYWHRect(x - 4 * beatPulse, y - 3 * beatPulse, 8 * beatPulse, 6 * beatPulse), fill);
        c.drawRect(Skia.XYWHRect(x + 3, y - 16, 1.5, 16), fill);
        fill.setAlphaf(1);
      }
    }
    layer(c, a, 'bg_music_far', w.cameraX, 0.2, 150 + parY, 220, viewW);
    rect(c, 0, 368 + parY, viewW, viewH, '#8e64ac');
    return;
  }
  if (w.realm === 'ice') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#050b1f', '#0a1633', '#0f2246', '#143058', '#1b4266', '#24566f', '#2f6a78']);
    layer(c, a, 'bg_stars', w.cameraX, 0.02, 0, 256, viewW, SC, 0.9);
    // Aurora boreal: cortinas de luz que ondulan
    const curtains: Array<[string, number, number]> = [
      ['#34d399', 70, 0],
      ['#22d3ee', 105, 2.1],
      ['#a78bfa', 135, 4.2],
    ];
    for (const [hexC, baseY, ph] of curtains) {
      fill.setColor(col(hexC));
      for (let x = 0; x <= viewW; x += 6) {
        const wx = x + w.cameraX * 0.05;
        const y = baseY + parY * 0.35 + Math.sin(wx * 0.008 + t * 0.012 + ph) * 22 + Math.sin(wx * 0.021 + t * 0.02) * 8;
        const h = 46 + Math.sin(wx * 0.013 + t * 0.017 + ph) * 22;
        const glow = 0.1 + Math.max(0, Math.sin(wx * 0.004 + t * 0.008 + ph)) * 0.14;
        fill.setAlphaf(glow);
        c.drawRect(Skia.XYWHRect(x, y, 6, h), fill);
        fill.setAlphaf(glow * 0.45);
        c.drawRect(Skia.XYWHRect(x, y + h, 6, h * 0.7), fill);
      }
    }
    fill.setAlphaf(1);
    circle(c, viewW * 0.78, 70 + parY * 0.3, 20, '#eef6ff');
    circle(c, viewW * 0.78 + 7, 66 + parY * 0.3, 17, '#0f2246');
    layer(c, a, 'bg_ice_clouds', w.cameraX + t * 4, 0.05, 40 + parY * 0.2, 112, viewW, SC, 0.6);
    layer(c, a, 'bg_ice_far', w.cameraX, 0.2, 150 + parY, 220, viewW);
    rect(c, 0, 368 + parY, viewW, viewH, '#c7dbf2');
    return;
  }
  if (w.realm === 'dreams') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#0f0a2e', '#1e1b4b', '#2e2a6b', '#3f3a8a', '#5b4fa8', '#7c6bc0', '#9f8fd6']);
    layer(c, a, 'bg_stars', w.cameraX, 0.02, 0, 256, viewW, SC, 0.8);
    // Luna creciente enorme con un gorro de dormir
    const mx = viewW * 0.78;
    const my = 72 + parY * 0.3;
    fill.setColor(col('#fef9c3'));
    fill.setAlphaf(0.18 + Math.sin(t * 0.03) * 0.04);
    c.drawCircle(mx, my, 50, fill);
    fill.setAlphaf(1);
    circle(c, mx, my, 32, '#fde68a');
    circle(c, mx + 13, my - 8, 28, '#2e2a6b');
    // Ovejitas que saltan una valla lejana (contarlas da sueño)
    for (let i = 0; i < 3; i++) {
      const k = ((t * 0.6 + i * 60) % 180) / 180;
      const sx = viewW * 0.12 + k * 120;
      const sy = 120 + parY * 0.25 - Math.sin(k * Math.PI) * 22;
      circle(c, sx, sy, 5, '#ede9fe');
      circle(c, sx + 5, sy - 1, 2.5, '#4c1d95');
    }
    rect(c, viewW * 0.12 + 56, 118 + parY * 0.25, 2, 10, '#c4b5fd');
    rect(c, viewW * 0.12 + 50, 121 + parY * 0.25, 14, 2, '#c4b5fd');
    layer(c, a, 'bg_dreams_clouds', w.cameraX + t * 0.6, 0.04, 40 + parY * 0.2, 112, viewW, SC, 0.7);
    layer(c, a, 'bg_dreams_far', w.cameraX, 0.2, 150 + parY, 240, viewW);
    rect(c, 0, 388 + parY, viewW, viewH, '#4c3f86');
    return;
  }
  if (w.realm === 'dunes') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#3b82c4', '#5b9bd1', '#7fb3dc', '#a6c9e2', '#cfdbe0', '#f2dcc0', '#fbd3a0']);
    // Sol enorme que tiembla con el calor
    const sx = viewW * 0.22;
    const sy = 70 + parY * 0.3;
    fill.setColor(col('#fde68a'));
    fill.setAlphaf(0.25 + Math.sin(t * 0.05) * 0.05);
    c.drawCircle(sx, sy, 44, fill);
    fill.setAlphaf(1);
    circle(c, sx, sy, 30, '#fbbf24');
    circle(c, sx, sy, 27, '#fde047');
    circle(c, sx - 8, sy - 8, 9, '#fef9c3');
    layer(c, a, 'bg_dunes_clouds', w.cameraX + t * 1.2, 0.04, 30 + parY * 0.2, 112, viewW, SC, 0.8);
    // Pájaros lejanos que planean en círculos
    for (let i = 0; i < 2; i++) {
      const ang = t * 0.012 + i * 3;
      const bx = viewW * (0.55 + i * 0.2) + Math.cos(ang) * 40 - (w.cameraX * 0.02) % 40;
      const by = 60 + i * 18 + Math.sin(ang) * 10 + parY * 0.25;
      stroke.setColor(col('#57534e'));
      stroke.setStrokeWidth(1.5);
      c.drawLine(bx - 6, by - 2, bx, by, stroke);
      c.drawLine(bx, by, bx + 6, by - 2, stroke);
    }
    layer(c, a, 'bg_dunes_far', w.cameraX, 0.2, 150 + parY, 240, viewW);
    rect(c, 0, 388 + parY, viewW, viewH, '#d98b3a');
    return;
  }
  if (w.realm === 'tides') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    if (depth > 12 && w.cameraY > 88 * TS) {
      skyBands(c, viewW, viewH, ['#1c1917', '#22201c', '#272420', '#2c2823']);
      return;
    }
    // Atardecer violeta con la luna llena que mueve la marea
    skyBands(c, viewW, viewH, ['#1e1b4b', '#272a5e', '#323a73', '#434c88', '#5f5f9c', '#8a74a8', '#c48aa6']);
    layer(c, a, 'bg_stars', w.cameraX, 0.02, 0, 256, viewW, SC, 0.6);
    const mx = viewW * 0.72;
    const my = 78 + parY * 0.2;
    fill.setColor(col('#e0e7ff'));
    fill.setAlphaf(0.18 + Math.sin(t * 0.03) * 0.04);
    c.drawCircle(mx, my, 62, fill);
    fill.setAlphaf(0.3);
    c.drawCircle(mx, my, 46, fill);
    fill.setAlphaf(1);
    circle(c, mx, my, 36, '#fefce8');
    circle(c, mx - 10, my - 8, 7, '#ece9d0');
    circle(c, mx + 12, my + 6, 9, '#ece9d0');
    circle(c, mx + 4, my - 16, 4, '#ece9d0');
    layer(c, a, 'bg_tides_clouds', w.cameraX + t * 0.6, 0.05, 40 + parY * 0.2, 112, viewW, SC, 0.8);
    const farY = 150 + parY;
    layer(c, a, 'bg_tides_far', w.cameraX, 0.12, farY, 240, viewW);
    // El reflejo de la luna en el mar: franjas que titilan bajo ella
    fill.setColor(col('#fef9c3'));
    for (let i = 0; i < 9; i++) {
      const y = farY + (74 + i * 5) * SC;
      const half = 30 - i * 2.5 + Math.sin(t * 0.07 + i * 1.7) * 6;
      fill.setAlphaf(0.5 - i * 0.04);
      c.drawRect(Skia.XYWHRect(mx - half + Math.sin(t * 0.05 + i) * 4, y, half * 2, 2), fill);
    }
    fill.setAlphaf(1);
    // La luz del faro lejano barre el horizonte (el faro está en x = 180 de
    // la capa, que mide 256 y se repite)
    {
      const tile = 256 * SC;
      const off = ((w.cameraX * 0.12) % tile + tile) % tile;
      const swing = Math.sin(t * 0.025);
      for (let rep = -1; rep <= Math.ceil(viewW / tile); rep++) {
        const lx = rep * tile + 180 * SC - off;
        if (lx < -260 || lx > viewW + 260) continue;
        const ly = farY + 32 * SC;
        const beam = Skia.PathBuilder.Make();
        const dir = swing >= 0 ? 1 : -1;
        const reach = 240 * Math.abs(swing);
        beam.moveTo(lx, ly);
        beam.lineTo(lx + dir * reach, ly - 22);
        beam.lineTo(lx + dir * reach, ly + 22);
        beam.close();
        fill.setColor(col('#fef08a'));
        fill.setAlphaf(0.16 + Math.abs(swing) * 0.1);
        c.drawPath(beam.build(), fill);
        fill.setAlphaf(1);
        circle(c, lx, ly, 3, '#fffbeb');
      }
    }
    rect(c, 0, farY + 238, viewW, viewH, '#1e3a5f');
    return;
  }
  if (w.realm === 'cartridge') {
    drawCartridgeSky(c, w, viewW, viewH);
    return;
  }
  if (w.realm === 'plaza') {
    drawPlazaSky(c, w, viewW, viewH);
    return;
  }
  if (w.realm === 'fair') {
    drawFairSky(c, w, viewW, viewH);
    return;
  }
  if (w.realm === 'flipper') {
    drawFlipperSky(c, w, viewW, viewH);
    return;
  }
  if (w.realm === 'halls') {
    // R-26: there is no sky in the halls; the wallpaper backdrop covers the
    // rooms and this is only seen past the edges
    skyBands(c, viewW, viewH, w.lightsOff ? ['#0b0a06', '#0d0c07', '#0f0e08'] : ['#2a2614', '#2e2a16', '#322e18']);
    return;
  }
  if (w.realm === 'reverie') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 64 * TS) * 0.3));
    if (w.cameraY > 88 * TS) {
      skyBands(c, viewW, viewH, ['#2a2036', '#2e2340', '#33274a', '#382b52']);
      return;
    }
    // A pastel afternoon that never ends: baby blue on top, fading through
    // lilac into pink. With your eyes closed it turns a dreamier violet
    skyBands(
      c,
      viewW,
      viewH,
      w.eyesClosed
        ? ['#8f8df0', '#a48bee', '#b893ee', '#cd9cec', '#e2a5e6', '#f2b2de', '#fbcfe8']
        : ['#bae6fd', '#c7e3fb', '#d6dcfa', '#e3d4f8', '#efcdf2', '#f8c8e6', '#fbd5e9'],
    );
    // Daytime stars that twinkle softly even in the sunshine
    fill.setColor(col('#ffffff'));
    for (let i = 0; i < 26; i++) {
      const sx = ((((i * 197 + 53) % 997) / 997) * (viewW + 200) - w.cameraX * 0.02) % (viewW + 200);
      const x = sx < -100 ? sx + viewW + 200 : sx;
      const y = 18 + ((i * 89) % 160) + parY * 0.1;
      const k = 0.35 + Math.sin(t * 0.05 + i * 1.3) * 0.3;
      if (k <= 0.08) continue;
      fill.setAlphaf(Math.min(1, k));
      c.drawRect(Skia.XYWHRect(x - 0.5, y - 3, 1, 7), fill);
      c.drawRect(Skia.XYWHRect(x - 3, y - 0.5, 7, 1), fill);
    }
    fill.setAlphaf(1);
    // The sun sleeps while you're awake and looks at you while you dream
    // (blink enough and it never looks away again)
    drawOddSun(c, w, viewW, parY);
    layer(c, a, 'bg_reverie_clouds', w.cameraX + t * 0.35, 0.05, 30 + parY * 0.2, 112, viewW, SC, 0.95);
    // A far television drifts slowly through the sky, its screen full of
    // soft pastel static
    {
      const k = (t % 2400) / 2400;
      const tx = viewW + 60 - k * (viewW + 160);
      const ty = 120 + Math.sin(t * 0.02) * 8 + parY * 0.25;
      rect(c, tx - 17, ty - 13, 34, 26, '#c4b5fd');
      rect(c, tx - 14, ty - 10, 24, 20, '#e0e7ff');
      for (let i = 0; i < 14; i++) {
        const nx = tx - 14 + ((i * 7 + Math.floor(t / 3) * 5) % 24);
        const ny = ty - 10 + ((i * 11 + Math.floor(t / 3) * 3) % 20);
        rect(c, nx, ny, 2, 1, i % 3 === 0 ? '#f9a8d4' : i % 3 === 1 ? '#a5f3fc' : '#ffffff');
      }
      circle(c, tx + 13, ty - 4, 1.6, '#f472b6');
      circle(c, tx + 13, ty + 3, 1.6, '#f472b6');
      stroke.setColor(col('#a78bfa'));
      stroke.setStrokeWidth(1.5);
      c.drawLine(tx - 3, ty - 13, tx - 10, ty - 24, stroke);
      c.drawLine(tx + 3, ty - 13, tx + 9, ty - 24, stroke);
    }
    // 3.54: eyes that open when yours close, fish and, far up, two moons
    drawOddSky(c, a, w, viewW, viewH, parY);
    // Two butterflies flutter across now and then
    {
      const k = (t % 900) / 900;
      if (k < 0.5) {
        for (let i = 0; i < 2; i++) {
          const bx = -30 + (k / 0.5) * (viewW + 60) + i * 26;
          const by = 190 + i * 14 + Math.sin(k * 40 + i * 2) * 10 + parY * 0.3;
          const open = Math.floor(t / 6 + i) % 2 === 0;
          const wing = i === 0 ? '#f9a8d4' : '#a5f3fc';
          rect(c, bx - (open ? 5 : 2), by - 3, open ? 4 : 2, 4, wing);
          rect(c, bx + 1, by - 3, open ? 4 : 2, 4, wing);
          rect(c, bx - 0.5, by - 3, 1.5, 6, '#6d28d9');
        }
      }
    }
    layer(c, a, 'bg_reverie_far', w.cameraX, 0.14, 132 + parY, 240, viewW);
    rect(c, 0, 132 + parY + 236, viewW, viewH, '#a7ecc0');
    return;
  }
  if (w.realm === 'apiary') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 99 * TS) * 0.12));
    // (the meadow is at row 110: only the cave under it is dark)
    if (w.cameraY > 107 * TS) {
      skyBands(c, viewW, viewH, ['#361f08', '#42260a', '#4f2e0c', '#5c360e']);
      return;
    }
    // Warm honey-gold sky with a sunlit disc and distant giant hives
    skyBands(c, viewW, viewH, ['#fbbf24', '#fcd34d', '#fde68a', '#fef3c7', '#fffbeb']);
    const sx = viewW * 0.72;
    const sy = 105 + parY * 0.15;
    fill.setColor(col('#fffbeb'));
    fill.setAlphaf(0.32);
    c.drawCircle(sx, sy, 68, fill);
    fill.setAlphaf(1);
    circle(c, sx, sy, 38, '#fef9c3');
    layer(c, a, 'bg_apiary_far', w.cameraX, 0.12, 110 + parY, 240, viewW);
    rect(c, 0, 110 + parY + 236, viewW, viewH, '#b45309');
    return;
  }
  if (w.realm === 'caldera') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 34 * TS) * 0.1));
    // (the crater is open to the sky down to its floor, at row 108)
    if (w.cameraY > 106 * TS) {
      skyBands(c, viewW, viewH, ['#071e2b', '#0a293a', '#0d3449', '#103f58']);
      return;
    }
    // Turquoise reef-blue caldera with diagonal sunbeams and coral ridges
    skyBands(c, viewW, viewH, ['#0284c7', '#0ea5e9', '#38bdf8', '#22d3ee', '#67e8f9', '#a5f3fc']);
    for (let i = 0; i < 4; i++) {
      const bx = ((i * 230 - w.cameraX * 0.08) % (viewW + 160) + viewW + 160) % (viewW + 160) - 80;
      fill.setColor(col('#e0f2fe'));
      fill.setAlphaf(0.11);
      c.drawRect(Skia.XYWHRect(bx, 0, 38, viewH), fill);
    }
    fill.setAlphaf(1);
    layer(c, a, 'bg_caldera_far', w.cameraX, 0.12, 110 + parY, 240, viewW);
    rect(c, 0, 110 + parY + 236, viewW, viewH, '#0f766e');
    // Deeper down, less light
    const deep = Math.max(0, Math.min(1, (w.cameraY / TS - 40) / 60));
    if (deep > 0) {
      fill.setColor(col('#083344'));
      fill.setAlphaf(deep * 0.5);
      c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
      fill.setAlphaf(1);
    }
    return;
  }
  if (w.realm === 'citadel') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 64 * TS) * 0.3));
    if (w.cameraY > 82 * TS) {
      skyBands(c, viewW, viewH, ['#110a24', '#180f33', '#201542', '#281a52']);
      return;
    }
    // Twilight cathedral sky shifting subtly with the active stained-glass lens
    const accent = w.lens === 2 ? '#065f46' : w.lens === 3 ? '#1d4ed8' : '#9f1239';
    skyBands(c, viewW, viewH, ['#1e1b4b', '#312e81', '#4338ca', '#4f46e5', accent]);
    layer(c, a, 'bg_citadel_far', w.cameraX, 0.12, 100 + parY, 240, viewW);
    rect(c, 0, 100 + parY + 236, viewW, viewH, '#1e1b4b');
    return;
  }
  if (w.realm === 'yarn') {
    const parY = Math.max(-160, Math.min(120, -(w.cameraY - 44 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#8fcdf2', '#a9dcf5', '#c6e8f4', '#e6f0ea', '#fbeedd']);
    layer(c, a, 'bg_yarn_clouds', w.cameraX + w.frame * 0.25, 0.06, 20 + parY * 0.4, 112, viewW);
    layer(c, a, 'bg_yarn_far', w.cameraX, 0.14, 24 + parY, 240, viewW);
    rect(c, 0, 24 + parY + 236, viewW, viewH, '#7cc890');
    return;
  }
  if (w.realm === 'post') {
    // Dusk over the rooftops; from the top floors the town is far below
    const parY = Math.max(-60, Math.min(220, -(w.cameraY - 76 * TS) * 0.1));
    skyBands(c, viewW, viewH, ['#3a3370', '#6a4a86', '#a8628a', '#e08a80', '#f7b984']);
    layer(c, a, 'bg_post_clouds', w.cameraX + w.frame * 0.2, 0.05, 10 + parY * 0.3, 112, viewW);
    layer(c, a, 'bg_post_far', w.cameraX, 0.12, 30 + parY, 240, viewW);
    rect(c, 0, 30 + parY + 236, viewW, viewH, '#382a52');
    return;
  }
  if (w.realm === 'fossil') {
    const parY = Math.max(-160, Math.min(120, -(w.cameraY - 34 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#4fb3c8', '#86cdc8', '#c4ddb8', '#f7dea2', '#fcc98a']);
    layer(c, a, 'bg_fossil_clouds', w.cameraX + w.frame * 0.15, 0.05, 10 + parY * 0.4, 112, viewW);
    layer(c, a, 'bg_fossil_far', w.cameraX, 0.14, 24 + parY, 240, viewW);
    rect(c, 0, 24 + parY + 236, viewW, viewH, '#e9b56c');
    return;
  }
  if (w.realm === 'alchemy') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 64 * TS) * 0.3));
    if (w.cameraY > 82 * TS) {
      skyBands(c, viewW, viewH, ['#0a1912', '#0d2219', '#112c20', '#163628']);
      return;
    }
    // Deep emerald-indigo cellar vaults with glowing distillation arches
    skyBands(c, viewW, viewH, ['#0f172a', '#132238', '#153237', '#144335', '#165539']);
    layer(c, a, 'bg_alchemy_far', w.cameraX, 0.12, 100 + parY, 240, viewW);
    rect(c, 0, 100 + parY + 236, viewW, viewH, '#14261f');
    return;
  }
  if (w.realm === 'savanna') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 64 * TS) * 0.3));
    // (the riverbed of the gorge, row 92, is under the open sky)
    if (w.cameraY > 88 * TS) {
      skyBands(c, viewW, viewH, ['#2a160c', '#301a0e', '#361d10', '#3c2112']);
      return;
    }
    // A wide golden-hour sky with a huge low sun, far mesas and acacias
    skyBands(c, viewW, viewH, ['#f59e0b', '#f7a928', '#f9b443', '#fbc05f', '#fccd7c', '#fdd99a', '#fee6b8']);
    const sx = viewW * 0.3;
    const sy = 150 + parY * 0.15;
    fill.setColor(col('#fff7d6'));
    fill.setAlphaf(0.3);
    c.drawCircle(sx, sy, 80, fill);
    fill.setAlphaf(1);
    circle(c, sx, sy, 48, '#fde68a');
    layer(c, a, 'bg_savanna_far', w.cameraX, 0.12, 110 + parY, 240, viewW);
    rect(c, 0, 110 + parY + 236, viewW, viewH, '#b7791f');
    return;
  }
  if (w.realm === 'foundry') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    if (w.cameraY > 82 * TS) {
      skyBands(c, viewW, viewH, ['#140c0a', '#18100c', '#1c130e', '#201610']);
      return;
    }
    // The furnace hall: soot and an orange glow from below, great gears
    // turning on the far wall (a quarter turn with every press) and chains
    skyBands(c, viewW, viewH, ['#1a1210', '#231712', '#2c1c14', '#3a2316', '#4a2a17', '#5c3118']);
    layer(c, a, 'bg_foundry_far', w.cameraX, 0.12, 70 + parY, 240, viewW);
    rect(c, 0, 70 + parY + 236, viewW, viewH, '#24150f');
    const turns = w.rotorTurns;
    for (let i = 0; i < 3; i++) {
      const gxw = ((i * 330 - w.cameraX * 0.2) % (viewW + 300) + viewW + 300) % (viewW + 300) - 150;
      const gyw = 120 + parY * 0.4 + (i % 2) * 40;
      const ang = turns * (Math.PI / 2) * (i % 2 === 0 ? -1 : 1) + w.frame * 0.002;
      stroke.setColor(col('#3f2a1e'));
      stroke.setStrokeWidth(10);
      c.drawCircle(gxw, gyw, 54, stroke);
      for (let k = 0; k < 10; k++) {
        const a2 = ang + (k * Math.PI) / 5;
        rect(c, gxw + Math.cos(a2) * 62 - 6, gyw + Math.sin(a2) * 62 - 6, 12, 12, '#3f2a1e');
      }
      circle(c, gxw, gyw, 14, '#3f2a1e');
    }
    return;
  }
  if (w.realm === 'theater') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    if (w.cameraY > 82 * TS) {
      skyBands(c, viewW, viewH, ['#120d14', '#160f18', '#1a121c', '#1e1520']);
      return;
    }
    // The empty auditorium: red velvet walls, gilded balconies and rows of
    // seats in the dark. The house lights warm it all; a lamp throws its glow
    // in from its wing
    const house = w.lamp === 0;
    skyBands(c, viewW, viewH, house ? ['#3b0d1f', '#4a1226', '#57172c', '#641c31', '#702236'] : ['#16080f', '#1d0a14', '#250d19', '#2d101e', '#341324']);
    layer(c, a, 'bg_theater_far', w.cameraX, 0.12, 70 + parY, 240, viewW, SC, house ? 1 : 0.55);
    rect(c, 0, 70 + parY + 236, viewW, viewH, house ? '#2a0a16' : '#12060c');
    if (!house) {
      // A broad cone of warm light from the burning lamp's side
      const fromLeft = w.lamp < 0;
      for (let i = 0; i < 6; i++) {
        fill.setColor(col('#fde68a'));
        fill.setAlphaf(0.05);
        const wv = viewW * (0.25 + i * 0.12);
        c.drawRect(Skia.XYWHRect(fromLeft ? 0 : viewW - wv, 0, wv, viewH), fill);
      }
      fill.setAlphaf(1);
    }
    return;
  }
  if (w.realm === 'highlands') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 66 * TS) * 0.3));
    if (w.cameraY > 82 * TS) {
      skyBands(c, viewW, viewH, ['#1c1917', '#221d1a', '#28221d', '#2e2720']);
      return;
    }
    // A bright breezy day: blue sky, a pale sun and clouds that run with the
    // wind (and barely drift in a calm)
    skyBands(c, viewW, viewH, ['#3b82c4', '#4b93d1', '#5ea5dc', '#75b7e6', '#8fc8ee', '#aad7f3', '#c6e5f7']);
    const sx = viewW * 0.74;
    const sy = 90 + parY * 0.15;
    fill.setColor(col('#fffbeb'));
    fill.setAlphaf(0.25);
    c.drawCircle(sx, sy, 54, fill);
    fill.setAlphaf(1);
    circle(c, sx, sy, 30, '#fff7d1');
    highlandsCloudX += 0.2 + w.wind * 1.6;
    layer(c, a, 'bg_highlands_clouds', w.cameraX - highlandsCloudX, 0.05, 40 + parY * 0.2, 112, viewW, SC, 0.85);
    layer(c, a, 'bg_highlands_far', w.cameraX, 0.14, 120 + parY, 240, viewW);
    rect(c, 0, 120 + parY + 236, viewW, viewH, '#4f9e45');
    return;
  }
  if (w.realm === 'temple') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 62 * TS) * 0.3));
    if (w.cameraY > 80 * TS) {
      skyBands(c, viewW, viewH, ['#1f1408', '#24180b', '#2a1c0e', '#2f2011']);
      return;
    }
    // A desert evening: the sky fades from violet to gold over the dunes,
    // with a huge low sun that pulses slowly
    skyBands(c, viewW, viewH, ['#3b2a63', '#5b3473', '#83407a', '#b5527a', '#dd6f68', '#f29a5c', '#f8c06a']);
    const sx = viewW * 0.28;
    const sy = 150 + parY * 0.2;
    fill.setColor(col('#fde68a'));
    fill.setAlphaf(0.16 + Math.sin(t * 0.02) * 0.04);
    c.drawCircle(sx, sy, 84, fill);
    fill.setAlphaf(0.28);
    c.drawCircle(sx, sy, 62, fill);
    fill.setAlphaf(1);
    circle(c, sx, sy, 46, '#fff1c1');
    circle(c, sx, sy, 40, '#fde68a');
    // Thin bands of cloud across the sun
    rect(c, sx - 70, sy + 10, 140, 3, '#f29a5c');
    rect(c, sx - 50, sy + 22, 110, 2, '#e88262');
    {
      // A pair of birds glides across the sky now and then
      const k = (t % 1100) / 1100;
      if (k < 0.35) {
        for (let i = 0; i < 2; i++) {
          const bx = viewW + 40 - k * (viewW + 160) / 0.35 + i * 22;
          const by = 70 + i * 9 + Math.sin(k * 30 + i) * 4;
          const up = Math.floor(t / 8 + i) % 2 === 0;
          stroke.setColor(col('#3b2a63'));
          stroke.setStrokeWidth(2);
          c.drawLine(bx - 6, by + (up ? -3 : 1), bx, by, stroke);
          c.drawLine(bx, by, bx + 6, by + (up ? -3 : 1), stroke);
        }
      }
    }
    layer(c, a, 'bg_temple_haze', w.cameraX + t * 0.25, 0.04, 60 + parY * 0.2, 112, viewW, SC, 0.5);
    layer(c, a, 'bg_temple_far', w.cameraX, 0.14, 126 + parY, 240, viewW);
    rect(c, 0, 126 + parY + 236, viewW, viewH, '#dca361');
    return;
  }
  if (w.realm === 'manor') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    if (w.cameraY > 84 * TS) {
      skyBands(c, viewW, viewH, ['#120f1c', '#161222', '#1a1628', '#1e192e']);
      return;
    }
    // A haunted night: deep violet sky, a huge pale moon with a bat crossing it
    skyBands(c, viewW, viewH, ['#0f0a1f', '#160f2b', '#1d1438', '#261a46', '#302155', '#3b2963', '#4a3273']);
    layer(c, a, 'bg_stars', w.cameraX, 0.02, 0, 256, viewW, SC, 0.7);
    const mx = viewW * 0.7;
    const my = 84 + parY * 0.15;
    fill.setColor(col('#e9d5ff'));
    fill.setAlphaf(0.14 + Math.sin(t * 0.025) * 0.04);
    c.drawCircle(mx, my, 70, fill);
    fill.setAlphaf(0.24);
    c.drawCircle(mx, my, 52, fill);
    fill.setAlphaf(1);
    circle(c, mx, my, 40, '#f5f3ff');
    circle(c, mx - 12, my - 9, 8, '#e4e0f5');
    circle(c, mx + 14, my + 8, 10, '#e4e0f5');
    circle(c, mx + 3, my - 20, 4, '#e4e0f5');
    {
      // A bat flaps across the moon now and then
      const k = (t % 900) / 900;
      if (k < 0.3) {
        const bx = mx - 80 + k * 540;
        const by = my - 10 + Math.sin(k * 40) * 6;
        const up = Math.floor(t / 6) % 2 === 0;
        stroke.setColor(col('#0f0a1f'));
        stroke.setStrokeWidth(2);
        c.drawLine(bx - 7, by + (up ? -4 : 2), bx, by, stroke);
        c.drawLine(bx, by, bx + 7, by + (up ? -4 : 2), stroke);
        circle(c, bx, by, 1.6, '#0f0a1f');
      }
    }
    layer(c, a, 'bg_manor_fog', w.cameraX + t * 0.35, 0.05, 46 + parY * 0.2, 112, viewW, SC, 0.55);
    layer(c, a, 'bg_manor_far', w.cameraX, 0.14, 126 + parY, 240, viewW);
    rect(c, 0, 126 + parY + 236, viewW, viewH, '#1c1a30');
    return;
  }
  if (w.realm === 'bamboo') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 64 * TS) * 0.3));
    if (w.cameraY > 84 * TS) {
      skyBands(c, viewW, viewH, ['#16211b', '#1a271f', '#1e2d24', '#223329']);
      return;
    }
    // Misty morning sky: pale jade fading into a warm haze (deep blue at night)
    skyBands(
      c,
      viewW,
      viewH,
      w.isNight
        ? ['#0b1724', '#10202f', '#16293a', '#1d3345', '#253d4f', '#2e4858']
        : ['#cfe3d8', '#d7e8dd', '#dfece2', '#e7f0e6', '#eef3e8', '#f4f5e9', '#f9f6ea']
    );
    if (w.isNight) layer(c, a, 'bg_stars', w.cameraX, 0.03, 0, 256, viewW);
    // The sun (or the moon) behind the mist
    fill.setAlphaf(0.75);
    circle(c, viewW * 0.72, 74 + parY * 0.1, 26, w.isNight ? '#e2e8f0' : '#fde68a');
    fill.setAlphaf(1);
    layer(c, a, 'bg_bamboo_mist', w.cameraX + t * 0.2, 0.05, 36 + parY * 0.2, 112, viewW, SC, w.isNight ? 0.25 : 0.75);
    layer(c, a, 'bg_bamboo_far', w.cameraX, 0.16, 120 + parY, 240, viewW, SC, w.isNight ? 0.55 : 1);
    rect(c, 0, 120 + parY + 236, viewW, viewH, w.isNight ? '#3b5a48' : '#86ad92');
    return;
  }
  if (w.realm === 'globe') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 62 * TS) * 0.3));
    if (w.cameraY > 84 * TS) {
      skyBands(c, viewW, viewH, ['#1e1b2e', '#221e34', '#26213a', '#2a2440']);
      return;
    }
    // Dreamy sky inside the globe: lavender to pink (deep blue at night)
    skyBands(
      c,
      viewW,
      viewH,
      w.isNight
        ? ['#0f1033', '#16174a', '#1f1f5c', '#2a286b', '#37337a', '#453f86']
        : ['#a5b4fc', '#b4bdfb', '#c4c6f8', '#d4cff4', '#e4d6f0', '#f3dcec', '#fbe3ec']
    );
    if (w.isNight) layer(c, a, 'bg_stars', w.cameraX, 0.03, 0, 256, viewW);
    layer(c, a, 'bg_globe_clouds', w.cameraX + t * 0.3, 0.05, 26 + parY * 0.2, 112, viewW, SC, w.isNight ? 0.25 : 0.8);
    layer(c, a, 'bg_globe_far', w.cameraX, 0.16, 140 + parY, 240, viewW, SC, w.isNight ? 0.7 : 1);
    rect(c, 0, 140 + parY + 236, viewW, viewH, w.isNight ? '#8b93c9' : '#e0e7ff');
    // The glass of the globe: a big curved reflection and a glossy streak
    stroke.setAntiAlias(true);
    stroke.setColor(col('#ffffff'));
    stroke.setStrokeWidth(3);
    stroke.setAlphaf(0.22);
    const R = viewW * 0.9;
    c.drawCircle(viewW * 0.5, R + 18, R, stroke);
    stroke.setStrokeWidth(10);
    stroke.setAlphaf(0.14);
    const streak = Skia.PathBuilder.Make();
    for (let k = 0; k <= 12; k++) {
      const ang = ((-150 + k * 3.5) * Math.PI) / 180;
      const px = viewW * 0.5 + Math.cos(ang) * (R - 22);
      const py = R + 18 + Math.sin(ang) * (R - 22);
      if (k === 0) streak.moveTo(px, py);
      else streak.lineTo(px, py);
    }
    c.drawPath(streak.build(), stroke);
    stroke.setAlphaf(1);
    stroke.setAntiAlias(false);
    return;
  }
  if (w.realm === 'seasons') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    if (depth > 12 && w.cameraY > 84 * TS) {
      skyBands(c, viewW, viewH, ['#1c1917', '#211c18', '#27201b', '#2c241e']);
      return;
    }
    const s = w.season & 3;
    // Cada estación pinta su cielo: rosado, azul intenso, dorado y gris perla
    const SKY = [
      ['#7dd3fc', '#8fd6f8', '#a5dcf5', '#bde3f2', '#d6e7ee', '#f0e4ec', '#fbd5e6'],
      ['#2b8ee0', '#3b9ae4', '#4ea7e8', '#64b4ec', '#7fc2ef', '#9dcff0', '#bfe0f0'],
      ['#5b7fb8', '#7a8fbc', '#9b9fb8', '#bca9a8', '#d6ae8d', '#e8b070', '#f3b45c'],
      ['#94a3b8', '#a3b1c4', '#b3bfcf', '#c3ccd9', '#d3d9e3', '#e2e7ee', '#eef2f7'],
    ][s];
    skyBands(c, viewW, viewH, SKY);
    const sunX = viewW * (s === 2 ? 0.3 : 0.8);
    const sunY = (s === 1 ? 56 : s === 2 ? 110 : 76) + parY * 0.2;
    const sunCol = ['#fef9c3', '#fef08a', '#fdba74', '#f8fafc'][s];
    fill.setColor(col(sunCol));
    fill.setAlphaf(s === 3 ? 0.35 : 0.28);
    c.drawCircle(sunX, sunY, s === 1 ? 50 : 42, fill);
    fill.setAlphaf(1);
    circle(c, sunX, sunY, s === 1 ? 28 : 24, sunCol);
    layer(c, a, 'bg_seasons_clouds', w.cameraX + t * (s === 3 ? 0.4 : 0.8), 0.05, 30 + parY * 0.2, 112, viewW, SC, s === 1 ? 0.6 : 0.85);
    // Bandada de aves que cruza en primavera y vuelve al sur en otoño
    if (s === 0 || s === 2) {
      stroke.setColor(col('#475569'));
      stroke.setStrokeWidth(1.5);
      for (let i = 0; i < 5; i++) {
        const dir = s === 0 ? 1 : -1;
        const span = viewW + 200;
        const base = ((t * 0.6 * dir) % span + span) % span - 100;
        const bx = base - dir * Math.abs(i - 2) * 14;
        const by = 70 + Math.abs(i - 2) * 8 + parY * 0.25 + Math.sin(t * 0.1 + i) * 2;
        const flap = Math.sin(t * 0.25 + i) * 2;
        c.drawLine(bx - 5, by - 2 - flap, bx, by, stroke);
        c.drawLine(bx, by, bx + 5, by - 2 - flap, stroke);
      }
    }
    layer(c, a, `bg_seasons_far_${s}`, w.cameraX, 0.18, 140 + parY, 240, viewW);
    rect(c, 0, 140 + parY + 236, viewW, viewH, ['#5f9e4b', '#3a7a2e', '#93803c', '#c3cfdf'][s]);
    return;
  }
  if (w.realm === 'railway') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    if (depth > 12 && w.cameraY > 80 * TS) {
      skyBands(c, viewW, viewH, ['#1c1917', '#231d1a', '#29221e', '#2e2622']);
      return;
    }
    // Tarde clara de montaña
    skyBands(c, viewW, viewH, ['#38bdf8', '#53c4f5', '#6ecdf3', '#8ad5f0', '#a7ddec', '#c3e4e6', '#e0ebdf']);
    fill.setColor(col('#fef9c3'));
    fill.setAlphaf(0.35);
    c.drawCircle(viewW * 0.82, 70 + parY * 0.2, 40, fill);
    fill.setAlphaf(1);
    circle(c, viewW * 0.82, 70 + parY * 0.2, 24, '#fef08a');
    layer(c, a, 'bg_railway_clouds', w.cameraX + t * 0.8, 0.05, 24 + parY * 0.2, 112, viewW, SC, 0.9);
    layer(c, a, 'bg_railway_peaks', w.cameraX, 0.1, 90 + parY * 0.6, 240, viewW);
    layer(c, a, 'bg_railway_hills', w.cameraX, 0.22, 170 + parY, 240, viewW);
    // Un tren lejano cruza el viaducto del fondo echando humo (el viaducto
    // está en x = 96..174 de la capa, que mide 256 y se repite)
    {
      const tile = 256 * SC;
      const off = ((w.cameraX * 0.22) % tile + tile) % tile;
      const k = (t % 900) / 900;
      const ty = 170 + parY + 64 * SC - 9;
      for (let rep = -1; rep <= Math.ceil(viewW / tile); rep++) {
        const deck = rep * tile + 96 * SC - off;
        const tx = deck + 10 + k * (78 * SC + 40);
        if (tx < -80 || tx > viewW + 80) continue;
        c.save();
        c.clipRect(Skia.XYWHRect(deck, 0, 78 * SC, viewH), 1, true);
        for (let i = 0; i < 4; i++) {
          rect(c, tx - i * 15, ty, 13, 7, i === 0 ? '#1f2937' : i % 2 ? '#991b1b' : '#78350f');
          rect(c, tx - i * 15 + 1, ty + 7, 3, 2, '#111827');
          rect(c, tx - i * 15 + 9, ty + 7, 3, 2, '#111827');
        }
        rect(c, tx + 8, ty - 4, 3, 4, '#111827');
        c.restore();
        for (let i = 0; i < 5; i++) {
          const q = ((t + i * 14) % 70) / 70;
          if (tx + 9 < deck || tx + 9 > deck + 78 * SC) break;
          fill.setColor(col('#f8fafc'));
          fill.setAlphaf(0.7 * (1 - q));
          c.drawCircle(tx + 9 - q * 50, ty - 6 - q * 26, 3 + q * 7, fill);
        }
        fill.setAlphaf(1);
      }
    }
    rect(c, 0, 170 + parY + 236, viewW, viewH, '#3f6212');
    return;
  }
  if (w.realm === 'fireworks') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#0b0726', '#110a33', '#180d3f', '#21114a', '#2b1653', '#371b5a', '#45205f']);
    layer(c, a, 'bg_stars', w.cameraX, 0.02, 0, 256, viewW, SC, 0.85);
    // Fuegos artificiales lejanos: cada uno sube, se abre en una corona de
    // puntos de color y se apaga cayendo
    const palette = ['#f472b6', '#38bdf8', '#facc15', '#4ade80', '#fb923c', '#c084fc'];
    for (let i = 0; i < 4; i++) {
      const period = 150 + i * 37;
      const k = (t + i * 61) % period;
      const cycle = Math.floor((t + i * 61) / period);
      const bx = ((cycle * 173 + i * 211) % 997) / 997;
      const x = 30 + bx * (viewW - 60) - ((w.cameraX * 0.04) % 40);
      const y = 50 + ((cycle * 89 + i * 31) % 70) + parY * 0.25;
      const hexc = palette[(cycle + i) % palette.length];
      if (k < 30) {
        // La estela del cohete subiendo
        const yy = y + (30 - k) * 4;
        fill.setColor(col('#fde68a'));
        fill.setAlphaf(0.7);
        c.drawRect(Skia.XYWHRect(x - 1, yy, 2, 6), fill);
      } else if (k < 110) {
        const p = (k - 30) / 80;
        const rad = 8 + Math.sqrt(p) * 34;
        fill.setColor(col(hexc));
        fill.setAlphaf(Math.max(0, 1 - p));
        for (let j = 0; j < 14; j++) {
          const ang = (j * Math.PI * 2) / 14 + i;
          c.drawRect(Skia.XYWHRect(x + Math.cos(ang) * rad - 1, y + Math.sin(ang) * rad + p * p * 18 - 1, 2.5, 2.5), fill);
        }
        if (p < 0.25) {
          fill.setColor(col('#ffffff'));
          fill.setAlphaf(0.6 * (1 - p * 4));
          c.drawCircle(x, y, 10 * (1 - p * 2), fill);
        }
      }
    }
    fill.setAlphaf(1);
    layer(c, a, 'bg_fireworks_smoke', w.cameraX + t * 1.2, 0.05, 70 + parY * 0.2, 112, viewW, SC, 0.5);
    layer(c, a, 'bg_fireworks_far', w.cameraX, 0.2, 150 + parY, 240, viewW);
    rect(c, 0, 388 + parY, viewW, viewH, '#14532d');
    return;
  }
  if (w.realm === 'workshop') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#fde7ef', '#fbdbe7', '#f8cfdf', '#f5c3d7', '#f1b8cf', '#eeadc8', '#e9a3c1']);
    // Sol de cartulina con rayos recortados que giran despacio
    const sx = viewW * 0.8;
    const sy = 64 + parY * 0.3;
    fill.setColor(col('#fbbf24'));
    for (let i = 0; i < 12; i++) {
      const ang = (i * Math.PI) / 6 + t * 0.004;
      const ray = Skia.PathBuilder.Make();
      ray.moveTo(sx + Math.cos(ang - 0.13) * 24, sy + Math.sin(ang - 0.13) * 24);
      ray.lineTo(sx + Math.cos(ang) * 38, sy + Math.sin(ang) * 38);
      ray.lineTo(sx + Math.cos(ang + 0.13) * 24, sy + Math.sin(ang + 0.13) * 24);
      ray.close();
      c.drawPath(ray.build(), fill);
    }
    circle(c, sx + 2, sy + 2, 23, '#d97706');
    circle(c, sx, sy, 23, '#fcd34d');
    circle(c, sx - 7, sy - 7, 8, '#fef3c7');
    layer(c, a, 'bg_workshop_clouds', w.cameraX + t * 2, 0.05, 40 + parY * 0.2, 112, viewW, SC, 0.95);
    // Grullas de papel que cruzan el cielo a lo lejos
    for (let i = 0; i < 3; i++) {
      const gx = ((t * (0.35 + i * 0.1) + i * 260 - w.cameraX * 0.06) % (viewW + 80) + viewW + 80) % (viewW + 80) - 40;
      const gy = 46 + i * 26 + Math.sin(t * 0.03 + i) * 6 + parY * 0.25;
      const up = Math.floor((t + i * 9) / 14) % 2 === 0;
      const bird = Skia.PathBuilder.Make();
      bird.moveTo(gx - 8, gy + (up ? -5 : 3));
      bird.lineTo(gx, gy);
      bird.lineTo(gx + 8, gy + (up ? -5 : 3));
      bird.lineTo(gx + 2, gy + 2);
      bird.lineTo(gx - 2, gy + 2);
      bird.close();
      fill.setColor(col(i === 1 ? '#fef3c7' : '#ffffff'));
      c.drawPath(bird.build(), fill);
    }
    layer(c, a, 'bg_workshop_far', w.cameraX, 0.2, 150 + parY, 240, viewW);
    rect(c, 0, 388 + parY, viewW, viewH, '#86efac');
    return;
  }
  if (w.realm === 'observatory') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#05041a', '#0a0826', '#110d33', '#191340', '#22194c', '#2c2058', '#382863']);
    layer(c, a, 'bg_stars', w.cameraX, 0.02, 0, 256, viewW, SC, 0.95);
    layer(c, a, 'bg_observatory_nebula', w.cameraX + t * 1.5, 0.04, 40 + parY * 0.2, 112, viewW, SC, 0.6);
    // Un planeta con anillo, muy lejos
    const px = viewW * 0.22 - ((w.cameraX * 0.015) % 40);
    const py = 78 + parY * 0.3;
    fill.setColor(col('#a78bfa'));
    fill.setAlphaf(0.12);
    c.drawCircle(px, py, 40, fill);
    fill.setAlphaf(1);
    stroke.setColor(col('#fde68a'));
    stroke.setStrokeWidth(2);
    c.drawOval(Skia.XYWHRect(px - 38, py - 7, 76, 14), stroke);
    circle(c, px, py, 22, '#7c3aed');
    circle(c, px - 6, py - 6, 12, '#a78bfa');
    circle(c, px - 9, py - 9, 4, '#ddd6fe');
    rect(c, px - 38, py, 76, 2, '#fde68a');
    // Luna creciente
    const mx = viewW * 0.78;
    const my = 56 + parY * 0.3;
    circle(c, mx, my, 16, '#fef9c3');
    circle(c, mx + 7, my - 4, 14, '#110d33');
    // Estrellas fugaces de vez en cuando
    for (let i = 0; i < 2; i++) {
      const k = ((t + i * 211) % 420) / 60;
      if (k > 1) continue;
      const sx = ((i * 263 + Math.floor((t + i * 211) / 420) * 157) % Math.max(1, Math.round(viewW))) + k * 120;
      const sy = 30 + i * 40 + k * 50 + parY * 0.2;
      stroke.setColor(col('#ffffff'));
      stroke.setStrokeWidth(1.5);
      stroke.setAlphaf(0.8 * (1 - k));
      c.drawLine(sx, sy, sx - 26, sy - 11, stroke);
      stroke.setAlphaf(1);
    }
    layer(c, a, 'bg_observatory_far', w.cameraX, 0.2, 150 + parY, 240, viewW);
    rect(c, 0, 388 + parY, viewW, viewH, '#272a52');
    return;
  }
  if (w.realm === 'garden') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#7cc8f5', '#8fd1f6', '#a3d9f7', '#b8e2f7', '#cdeaf5', '#e0f0ef', '#eef5e2']);
    // Sol de la tarde con rayos que giran despacio
    const sx = viewW * 0.18;
    const sy = 64 + parY * 0.3;
    fill.setColor(col('#fde68a'));
    fill.setAlphaf(0.18);
    c.drawCircle(sx, sy, 46, fill);
    fill.setAlphaf(1);
    stroke.setColor(col('#fde68a'));
    stroke.setStrokeWidth(3);
    for (let i = 0; i < 10; i++) {
      const ang = t * 0.004 + (i * Math.PI) / 5;
      c.drawLine(sx + Math.cos(ang) * 30, sy + Math.sin(ang) * 30, sx + Math.cos(ang) * 40, sy + Math.sin(ang) * 40, stroke);
    }
    circle(c, sx, sy, 22, '#fef08a');
    circle(c, sx - 6, sy - 6, 6, '#fefce8');
    layer(c, a, 'bg_garden_clouds', w.cameraX + t * 3, 0.05, 30 + parY * 0.2, 112, viewW, SC, 0.85);
    layer(c, a, 'bg_garden_far', w.cameraX, 0.22, 120 + parY, 240, viewW);
    rect(c, 0, 358 + parY, viewW, viewH, '#4ea84f');
    return;
  }
  if (w.realm === 'lantern') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#070616', '#0b0a22', '#110f30', '#18163f', '#201d4d', '#2a2558', '#352d5f']);
    layer(c, a, 'bg_stars', w.cameraX, 0.02, 0, 256, viewW, SC, 0.8);
    // Luna con un eclipse: el Búho Eclipse le tapa un bocado
    const mx = viewW * 0.74;
    const my = 70 + parY * 0.3;
    fill.setColor(col('#fde68a'));
    fill.setAlphaf(0.1);
    c.drawCircle(mx, my, 48, fill);
    fill.setAlphaf(1);
    circle(c, mx, my, 22, '#fef3c7');
    circle(c, mx + 4, my + 5, 4, '#fde68a');
    circle(c, mx + 12, my - 6, 19, '#0b0a22');
    // Faroles del cielo que suben despacio
    for (let i = 0; i < 9; i++) {
      const x = ((((i * 151 - w.cameraX * (0.05 + (i % 3) * 0.04)) % (viewW + 40)) + viewW + 40) % (viewW + 40)) - 20 + Math.sin(t * 0.02 + i) * 8;
      const y = 300 - ((i * 61 + t * (0.12 + (i % 4) * 0.05)) % 320) + parY * 0.2;
      fill.setColor(col('#f59e0b'));
      fill.setAlphaf(0.22);
      c.drawCircle(x, y, 7, fill);
      fill.setAlphaf(0.95);
      fill.setColor(col(i % 3 === 0 ? '#ef4444' : '#fbbf24'));
      c.drawRect(Skia.XYWHRect(Math.round(x) - 2, Math.round(y) - 3, 4, 5), fill);
      fill.setColor(col('#fde68a'));
      c.drawRect(Skia.XYWHRect(Math.round(x) - 1, Math.round(y) - 1, 2, 2), fill);
    }
    fill.setAlphaf(1);
    layer(c, a, 'bg_lantern_mist', w.cameraX + t * 2, 0.05, 60 + parY * 0.2, 112, viewW, SC, 0.5);
    layer(c, a, 'bg_lantern_far', w.cameraX, 0.2, 150 + parY, 220, viewW);
    rect(c, 0, 368 + parY, viewW, viewH, '#18213f');
    return;
  }
  if (w.realm === 'bubble') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#7dd3fc', '#93dcfd', '#a9e4fb', '#c2ebf8', '#dcefff', '#f5e8fa', '#fde2f0']);
    // Sol tibio con halo
    fill.setColor(col('#fff7d6'));
    fill.setAlphaf(0.25);
    c.drawCircle(viewW * 0.8, 72 + parY * 0.3, 44, fill);
    fill.setAlphaf(1);
    circle(c, viewW * 0.8, 72 + parY * 0.3, 21, '#fff3b0');
    circle(c, viewW * 0.8 - 5, 67 + parY * 0.3, 7, '#fffbe6');
    layer(c, a, 'bg_bubble_clouds', w.cameraX + t * 3, 0.05, 36 + parY * 0.2, 112, viewW, SC, 0.8);
    layer(c, a, 'bg_bubble_far', w.cameraX, 0.2, 150 + parY, 220, viewW);
    rect(c, 0, 368 + parY, viewW, viewH, '#4fc4d4');
    // Pompitas que suben por el cielo con un vaivén
    stroke.setStrokeWidth(1.5);
    for (let i = 0; i < 18; i++) {
      const r = 3 + (i % 4) * 2;
      const x = ((((i * 173 - w.cameraX * (0.1 + (i % 3) * 0.08)) % (viewW + 40)) + viewW + 40) % (viewW + 40)) - 20 + Math.sin(t * 0.03 + i) * 10;
      const y = viewH + 20 - ((i * 89 + t * (0.4 + (i % 5) * 0.15)) % (viewH + 60));
      stroke.setColor(col(i % 2 ? '#f5d0fe' : '#e0f7ff'));
      stroke.setAlphaf(0.55);
      c.drawCircle(x, y, r, stroke);
      fill.setColor(col('#ffffff'));
      fill.setAlphaf(0.7);
      c.drawCircle(x - r * 0.4, y - r * 0.4, 1.2, fill);
    }
    stroke.setAlphaf(1);
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'mirror') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#160d33', '#20134a', '#2d1a5e', '#3d2373', '#552f88', '#73409a', '#9a55a8']);
    // Luna con halo y destellos prismáticos que titilan en el cielo
    fill.setColor(col('#e9d5ff'));
    fill.setAlphaf(0.12);
    c.drawCircle(viewW * 0.22, 80 + parY * 0.3, 46, fill);
    fill.setAlphaf(1);
    circle(c, viewW * 0.22, 80 + parY * 0.3, 22, '#f5f3ff');
    circle(c, viewW * 0.22 - 6, 74 + parY * 0.3, 5, '#ddd6fe');
    const hues = ['#f9a8d4', '#fde68a', '#a7f3d0', '#a5f3fc', '#c4b5fd'];
    for (let i = 0; i < 22; i++) {
      const x = ((((i * 131 - w.cameraX * 0.06) % viewW) + viewW) % viewW);
      const y = (i * 37) % 220 + parY * 0.2;
      const k = Math.abs(Math.sin(t * 0.05 + i * 1.7));
      if (k < 0.3) continue;
      fill.setAlphaf(k * 0.8);
      diamond(c, x, y, 1.5 + k * 2, hues[i % hues.length]);
    }
    fill.setAlphaf(1);
    layer(c, a, 'bg_mirror_clouds', w.cameraX + t * 3, 0.05, 40 + parY * 0.2, 112, viewW, SC, 0.55);
    layer(c, a, 'bg_mirror_far', w.cameraX, 0.2, 150 + parY, 220, viewW);
    rect(c, 0, 368 + parY, viewW, viewH, '#3e3180');
    return;
  }
  if (w.realm === 'volcano') {
    const parY = Math.max(-220, Math.min(80, -(w.cameraY - 60 * TS) * 0.3));
    skyBands(c, viewW, viewH, ['#1a0b14', '#2a0f18', '#3d141a', '#55191a', '#712216', '#8f3114', '#b04612']);
    // Brillo del cráter en el horizonte y ceniza que cae
    fill.setColor(col('#ff7a12'));
    fill.setAlphaf(0.1 + Math.sin(t * 0.03) * 0.03);
    c.drawCircle(viewW * 0.5, 330 + parY, viewW * 0.55, fill);
    fill.setAlphaf(1);
    layer(c, a, 'bg_volcano_smoke', w.cameraX + t * 3, 0.05, 30 + parY * 0.2, 112, viewW, SC, 0.8);
    layer(c, a, 'bg_volcano_far', w.cameraX, 0.2, 150 + parY, 220, viewW);
    rect(c, 0, 368 + parY, viewW, viewH, '#4a1a14');
    fill.setColor(col('#d6c8c0'));
    for (let i = 0; i < 36; i++) {
      const x = ((((i * 97 - w.cameraX * 0.3 + Math.sin(t * 0.02 + i) * 20) % (viewW + 20)) + viewW + 20) % (viewW + 20)) - 10;
      const y = (i * 53 + t * (0.6 + (i % 4) * 0.2)) % viewH;
      fill.setAlphaf(0.25 + (i % 3) * 0.12);
      c.drawRect(Skia.XYWHRect(x, y, i % 5 === 0 ? 3 : 2, 2), fill);
    }
    // Chispas que suben
    fill.setColor(col('#ffb020'));
    for (let i = 0; i < 14; i++) {
      const x = ((((i * 151 - w.cameraX * 0.5) % (viewW + 20)) + viewW + 20) % (viewW + 20)) - 10 + Math.sin(t * 0.05 + i * 2) * 8;
      const y = viewH - ((i * 71 + t * (1 + (i % 3) * 0.5)) % (viewH + 40));
      fill.setAlphaf(0.5);
      c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  // R-3
  if (depth > 0) {
    const d = Math.min(1, depth / 50);
    const top = d < 0.3 ? '#1a6aa8' : d < 0.6 ? '#0f4a80' : '#082a50';
    skyBands(c, viewW, viewH, [top, '#0d4278', '#0a3466', '#082a54', '#061f42', '#041530']);
    layer(c, a, 'bg_rays', w.cameraX + t * 3, 0.1, 0, 240, viewW, SC, 1 - d * 0.8);
    return;
  }
  skyBands(c, viewW, viewH, ['#0a1024', '#101a38', '#16244a', '#1c2e5a', '#24386a', '#2c4478']);
  layer(c, a, 'bg_stars', w.cameraX, 0.03, 0, 256, viewW, SC, 0.7);
  // Aurora: cintas onduladas de franjas verticales finas
  for (let band = 0; band < 2; band++) {
    fill.setColor(col(band ? '#a865f0' : '#3fd9c2'));
    for (let x = 0; x < viewW; x += 4) {
      const wx = x + w.cameraX * 0.04;
      const y = 40 + band * 26 + Math.sin(wx * 0.012 + t * 0.012 + band) * 18 + Math.sin(wx * 0.031) * 6;
      const h = 26 + Math.sin(wx * 0.02 + t * 0.02) * 10;
      fill.setAlphaf(0.07 + 0.05 * Math.max(0, Math.sin(wx * 0.008 + t * 0.006 + band * 2)));
      c.drawRect(Skia.XYWHRect(x, y, 4, h), fill);
    }
  }
  fill.setAlphaf(1);
  const parY = Math.max(-200, Math.min(60, -(w.cameraY - 30 * TS) * 0.3));
  layer(c, a, 'bg_magnet_far', w.cameraX, 0.15, 150 + parY, 180, viewW);
}

// ---------------------------------------------------------------------------
// Jugador
// ---------------------------------------------------------------------------
function playerFrame(w: RealmView): string {
  const p = w.player;
  const left = p.facing < 0 ? '_l' : '';
  const a = p.anim;
  let f: string;
  if (p.deathTimer > 0 || (p.invuln > (p.assist ? 135 : 60) && !p.onGround)) f = 'hurt';
  else if (p.climbing || p.stuck !== 'none') f = Math.abs(p.vy) + Math.abs(p.vx) > 0.1 ? `climb${Math.floor(a / 8) % 2}` : 'climb0';
  else if (p.swimming) f = `swim${Math.floor(a / 12) % 2}`;
  else if (p.drillUp > 0) f = 'jump';
  else if (p.dashTimer > 0) f = 'dash';
  else if (p.slamming) f = 'slam';
  else if (p.gliding) f = 'glide';
  else if (!p.onGround) f = p.vy < 0 ? 'jump' : 'fall';
  else if (p.drilling > 0 || p.shooting > 0) f = 'shoot';
  else if (Math.abs(p.vx) > 0.4) {
    const speed = Math.abs(p.vx);
    const period = speed > 6 ? 3 : speed > 4 ? 4 : 6;
    f = `run${Math.floor(a / period) % 4}`;
  } else f = a % 180 < 6 ? 'blink' : `idle${Math.floor(a / 32) % 2}`;
  return `p_${f}${left}`;
}

/** 3.51: the Block Magnet of R-1: the pull towards the next block and the
 *  field that smashes what is around Rumbo (it grows with the streak) */
function drawSmash(c: SkCanvas, w: RealmView, s: NonNullable<RealmView['smash']>, t: number): void {
  const px = w.player.x + w.player.w / 2;
  const py = w.player.y + w.player.h / 2;
  const r = (s.radius + 0.5) * TS;
  fill.setColor(col('#c084fc'));
  fill.setAlphaf(s.held ? 0.26 : 0.16);
  c.drawCircle(px, py, r, fill);
  fill.setAlphaf(1);
  // Waves that close in on him
  for (let i = 0; i < 2; i++) {
    const k = 1 - ((t / 26 + i / 2) % 1);
    ring(c, px, py, 12 + (r - 12) * k, i ? '#fbbf24' : '#e9d5ff', 2);
  }
  if (s.col < 0) return;
  const tx = s.col * TS + TS / 2;
  const ty = s.row * TS + TS / 2;
  const d = Math.hypot(tx - px, ty - py);
  // Dots that run from the block to Rumbo, and a frame around the block
  fill.setColor(col('#fde68a'));
  const n = Math.min(24, Math.floor(d / 14));
  for (let i = 0; i < n; i++) {
    const k = ((i + 1 - ((t / 6) % 1)) * 14) / d;
    c.drawCircle(px + (tx - px) * k, py + (ty - py) * k, 2.5, fill);
  }
  stroke.setColor(col('#fde047'));
  stroke.setStrokeWidth(3);
  const m = TS / 2 + 2 + Math.sin(t * 0.3) * 2;
  c.drawRect(Skia.XYWHRect(tx - m, ty - m, m * 2, m * 2), stroke);
}

// ---------------------------------------------------------------------------
// Render principal
// ---------------------------------------------------------------------------
export interface DrawOpts {
  hud?: boolean;
  showCompass?: boolean;
}

/**
 * 3.32: a room of a house (3.33: of any realm): timber walls, wallpaper, floor, the door out, the
 * pattern book, a window and the furniture on each spot. Previews (for sale,
 * not bought yet) are drawn see-through. Drawn over the bedrock shell.
 */
function drawHomeRoom(c: SkCanvas, batch: Batch, a: RenderAssets, w: RealmView, i: number, cx0: number, cy0: number, viewW: number, viewH: number, t: number): void {
  const h = w.home;
  if (!h || !h.rooms[i]) return;
  const g = h.rooms[i];
  const l = h.layout[i];
  // Indoor backdrop: a warm dark around the room instead of rock (3.33: in
  // the realm's tone)
  const theme = HOUSE_THEMES[w.realm];
  rect(c, cx0 - 40, cy0 - 40, viewW + 80, viewH + 80, theme?.backdrop ?? HOME_BACKDROP);
  const cols = Math.round(g.w / TS);
  const rows = Math.round(g.h / TS);
  const paper = a.frames.get(`hw_${l.paper}`) ?? a.frames.get('hw_0');
  const floor = a.frames.get(`hf_${l.flooring}`) ?? a.frames.get('hf_0');
  const beam = a.frames.get('hm_beam');
  for (let r = 0; r < rows; r++) {
    for (let cc = 0; cc < cols; cc++) {
      const x = g.x + cc * TS;
      const y = g.y + r * TS;
      if (r === rows - 1) batch.add(floor, x, y);
      else if (r === 0 || cc === 0 || cc === cols - 1) batch.add(beam, x, y);
      else batch.add(paper, x, y);
    }
  }
  batch.flush(c);
  // Shade under the ceiling and along the walls, a baseboard on the floor
  rect(c, g.x + TS, g.y + TS, g.w - 2 * TS, 6, 'rgba(0, 0, 0, 0.25)');
  rect(c, g.x + TS, g.y + TS, 6, g.floorY - g.y - TS, 'rgba(0, 0, 0, 0.18)');
  rect(c, g.x + g.w - TS - 6, g.y + TS, 6, g.floorY - g.y - TS, 'rgba(0, 0, 0, 0.18)');
  rect(c, g.x + TS, g.floorY - 6, g.w - 2 * TS, 6, '#5a3418');
  rect(c, g.x + TS, g.floorY - 6, g.w - 2 * TS, 1, '#8a5a2c');
  // The window above the pattern book shows the sky (darker at night)
  const winY = g.wallY + 30;
  batch.foot(a.frames.has(`hm_window@${w.realm}`) ? `hm_window@${w.realm}` : 'hm_window', g.bookX, winY);
  batch.foot('hm_door', g.exitX, g.floorY);
  batch.foot('hm_book', g.bookX, g.floorY);
  // Furniture: floor spots stand on the floor, wall spots hang on the wall
  const ghosts: Array<[string, number, number, boolean]> = [];
  const place = (id: number, k: number, x: number, y: number, wall: boolean) => {
    const name = HOME_SPRITES[id];
    if (!name) return;
    if (h.ghosts[i] & (1 << k)) ghosts.push([name, x, y, wall]);
    else if (wall) batch.center(name, x, y);
    else batch.foot(name, x, y);
  };
  // The rug goes first so the rest stands on it
  for (let k = 0; k < 4; k++) if (l.floor[k] === 2) place(2, k, g.floorX[k], g.floorY, false);
  for (let k = 0; k < 3; k++) place(l.wall[k], 4 + k, g.wallX[k], g.wallY, true);
  for (let k = 0; k < 4; k++) if (l.floor[k] !== 2) place(l.floor[k], k, g.floorX[k], g.floorY, false);
  batch.flush(c);
  if (w.isNight) rect(c, g.bookX - 18, winY - 36, 36, 26, 'rgba(15, 23, 72, 0.65)');
  if (ghosts.length) {
    a.spritePaint.setAlphaf(0.42 + Math.sin(t * 0.12) * 0.12);
    for (const [name, x, y, wall] of ghosts) {
      if (wall) batch.center(name, x, y);
      else batch.foot(name, x, y);
    }
    batch.flush(c);
    a.spritePaint.setAlphaf(1);
  }
  // Warm light around lamps and the stove
  for (let k = 0; k < 4; k++) {
    const id = l.floor[k];
    if ((id !== 7 && id !== 9) || h.ghosts[i] & (1 << k)) continue;
    fill.setColor(col('#fde68a'));
    fill.setAlphaf(0.14 + Math.sin(t * 0.05 + k) * 0.03);
    fill.setAntiAlias(true);
    c.drawCircle(g.floorX[k], g.floorY - (id === 7 ? 54 : 22), id === 7 ? 46 : 30, fill);
    fill.setAntiAlias(false);
    fill.setAlphaf(1);
  }
  // Empty spots: a mark on the floor or a nail on the wall
  for (let k = 0; k < 4; k++) if (!l.floor[k]) rect(c, g.floorX[k] - 14, g.floorY - 3, 28, 2, 'rgba(255, 244, 214, 0.35)');
  for (let k = 0; k < 3; k++) if (!l.wall[k]) rect(c, g.wallX[k] - 2, g.wallY - 2, 4, 4, '#4b5563');
  // The spot you stand at glows
  if (h.at >= 0 && h.at < 9) {
    const pulse = 0.5 + Math.sin(t * 0.2) * 0.5;
    const col1 = pulse > 0.5 ? '#fde047' : '#fbbf24';
    let x = 0;
    let y = 0;
    if (h.at < 4) {
      x = g.floorX[h.at];
      y = g.floorY - 30;
    } else if (h.at < 7) {
      x = g.wallX[h.at - 4];
      y = g.wallY;
    } else if (h.at === 7) {
      x = g.bookX;
      y = g.floorY - 22;
    } else {
      x = g.exitX;
      y = g.floorY - 34;
    }
    const s = 30 + pulse * 3;
    for (const [sx, sy] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
      rect(c, x + sx * s - (sx < 0 ? 0 : 8), y + sy * s - (sy < 0 ? 0 : 2), 8, 2, col1);
      rect(c, x + sx * s - (sx < 0 ? 0 : 2), y + sy * s - (sy < 0 ? 0 : 8), 2, 8, col1);
    }
  }
}

export function drawRealm(c: SkCanvas, w: RealmView, viewW: number, viewH: number, font: SkFont | null | undefined, opts: DrawOpts = {}): void {
  initPaints();
  const a = getRenderAssets();
  const batch = new Batch(a);
  const t = w.frame;
  const cx0 = w.cameraX;
  const cy0 = w.cameraY;

  drawBackground(c, a, w, viewW, viewH);
  if (w.realm === 'reverie') drawSkyWords(w, viewW, (s, x, y, hex, k) => {
    textPaint.setAlphaf(1);
    c.save();
    text(c, font, s, x, y, hex, k, false);
    c.restore();
  });

  const shakeX = w.shake > 0 ? Math.round(Math.sin(t * 1.9) * w.shake) : 0;
  const shakeY = w.shake > 0 ? Math.round(Math.cos(t * 2.3) * w.shake * 0.6) : 0;
  c.save();
  if (w.realm === 'globe') {
    // R-21: the whole world leans a little with the tilt of the globe
    // Eases toward the tilt (it snaps after a jump in time, like a load)
    if (Math.abs(t - globeLean.frame) > 8) globeLean.angle = w.tilt * 3;
    else globeLean.angle += (w.tilt * 3 - globeLean.angle) * 0.18;
    globeLean.frame = t;
    if (Math.abs(globeLean.angle) > 0.02) {
      c.translate(viewW / 2, viewH / 2);
      c.rotate(globeLean.angle, 0, 0);
      c.translate(-viewW / 2, -viewH / 2);
    }
  } else {
    globeLean.angle = 0;
  }
  // R-25: down in the deep dream the world rocks and breathes
  oddLean(c, w, viewW, viewH);
  c.translate(-Math.round(cx0) + shakeX, -Math.round(cy0) + shakeY);

  const c0 = Math.max(0, Math.floor(cx0 / TS) - 1);
  const c1 = Math.min(w.cols - 1, Math.ceil((cx0 + viewW) / TS) + 1);
  const r0 = Math.max(0, Math.floor(cy0 / TS) - 1);
  const r1 = Math.min(w.rows - 1, Math.ceil((cy0 + viewH) / TS) + 1);
  const inView = (x: number, y: number, m: number) => x > cx0 - m && x < cx0 + viewW + m && y > cy0 - m && y < cy0 + viewH + m;

  // 1. Paredes de fondo (cuevas / interiores)
  const fCave = a.frames.get('bg_cave');
  const fMetal = a.frames.get('bg_metal');
  const fWood = a.frames.get('bg_wood');
  const fIce = a.frames.get('bg_icecave');
  const fLavaCave = a.frames.get('bg_lavacave');
  const fStone = a.frames.get('bg_stonecave');
  const fPalace = a.frames.get('bg_palace');
  const fSoap = a.frames.get('bg_soapcave');
  const fForest = a.frames.get('bg_forestcave');
  const fAnthill = a.frames.get('bg_anthill');
  const fPaper = a.frames.get('bg_wallpaper');
  const fComb = a.frames.get('bg_combwall');
  const fTempleWall = a.frames.get('bg_templewall');
  const fTempleFrieze = a.frames.get('bg_templewall_frieze');
  const fNapWall = a.frames.get('bg_napwall');
  const fHallPaper = a.frames.get('bg_hallpaper');
  const fHallSkirt = a.frames.get('bg_hallpaper_skirt');
  const fPoolWall = a.frames.get('bg_pooltile');
  const fConcrete = a.frames.get('bg_concrete');
  const fCartGrid = a.frames.get('bg_cartgrid');
  const fCartVault = a.frames.get('bg_cartvault');
  const fMall = a.frames.get('bg_mall');
  const fMallDim = a.frames.get('bg_mall_dim');
  const fFairTent = a.frames.get('bg_fair_tent');
  const fWorks = a.frames.get('bg_works');
  const fPlayfield = a.frames.get('bg_playfield');
  const fPlayArrow = a.frames.get('bg_playfield_arrow');
  const fCabinet = a.frames.get('bg_cabinet');
  const fCitadel = a.frames.get('bg_citadel');
  const fCitadelWin = a.frames.get('bg_citadel_window');
  const fCellar = a.frames.get('bg_cellar');
  const fCellarNiche = a.frames.get('bg_cellar_niche');
  // R-39 to R-41: the rooms of each realm, with a patch, letters or a shell
  const beyond = BEYOND_ROOMS[w.realm];
  const fRoom = beyond ? a.frames.get(`bg_${w.realm}`) : undefined;
  const fRoomAlt = beyond ? a.frames.get(`bg_${w.realm}_alt`) : undefined;
  // Pared de fondo de huecos cerrados, tapones abiertos y pozos (3.11.1)
  const wallMask = backdropMask(w);
  const fWall =
    w.realm === 'roots' ? fCave : w.realm === 'magnet' ? fMetal : w.realm === 'storm' ? fStone : w.realm === 'ice' ? fIce : w.realm === 'volcano' ? fLavaCave : w.realm === 'mirror' ? fPalace : w.realm === 'bubble' ? fSoap : w.realm === 'lantern' ? fForest : w.realm === 'garden' ? fAnthill : w.realm === 'observatory' ? fStone : w.realm === 'citadel' ? fCitadel : w.realm === 'alchemy' ? fCellar : fRoom ?? fWood;
  const wallSolid = (t: number) => isSolidTile(t) && t !== T.BRAZIER && t !== T.BELL;
  for (let r = r0; r <= r1; r++) {
    for (let cc = c0; cc <= c1; cc++) {
      const tt = w.tiles[r * w.cols + cc];
      // R-39: a bridge knitted over the dye doesn't make a hole in it
      if (tt === T.KNIT && r + 1 < w.rows && w.tiles[(r + 1) * w.cols + cc] === T.REALM_SEA) {
        const sea = a.frames.get(`t_yarn_sea_${Math.floor(w.frame / 20 + cc) % 2}`);
        if (sea) batch.add(sea, cc * TS, r * TS);
        continue;
      }
      // El agua del glaciar es profunda y oscura (bajo el hielo se ve el frío)
      if (w.realm === 'ice' && tt === T.WATER) {
        const deep = r > 0 && w.tiles[(r - 1) * w.cols + cc] === T.WATER;
        rect(c, cc * TS, r * TS, TS, TS, deep ? '#1b3b63' : '#2b5c8a');
        continue;
      }
      // R-20: las charcas y el lago se oscurecen hacia el fondo (más bajo el hielo)
      if (w.realm === 'seasons' && tt === T.WATER) {
        let d = 0;
        while (d < 6 && r - d - 1 >= 0) {
          const u = w.tiles[(r - d - 1) * w.cols + cc];
          if (u !== T.WATER && u !== T.FROZEN) break;
          d++;
        }
        const shades = w.season === 3 ? ['#2f6690', '#285a80', '#214d70', '#1b4060'] : ['#3a8cc0', '#2f7cb0', '#276c9c', '#205c88'];
        rect(c, cc * TS, r * TS, TS, TS, shades[Math.min(3, d >> 1)]);
        continue;
      }
      // R-19: bajo la marea, el mar se oscurece con la profundidad
      if (w.realm === 'tides' && (tt === T.WATER || tt === T.CLAM_OPEN)) {
        const d = r - w.tideRow;
        rect(c, cc * TS, r * TS, TS, TS, d < 2 ? '#2a6f9e' : d < 5 ? '#225e8a' : d < 8 ? '#1b4d76' : '#163f63');
        continue;
      }
      // Los braseros y campanas son objetos: detrás se ve la pared
      const bgSolid = isSolidTile(tt) && tt !== T.BRAZIER && tt !== T.BELL && tt !== T.BOULDER && tt !== T.LOCK_GATE && tt !== T.LOCK;
      if (bgSolid || tt === T.WATER || tt === T.KELP || tt === T.INK_SEA || tt === T.LAVA) continue;
      if (w.realm === 'temple') {
        // R-24: shaded sandstone with painted friezes inside the temple (the
        // Root Court is open to the sky); the caves are stone
        const inside = cc >= 78 && cc <= 299;
        const open = (cc >= 131 && cc <= 170 && r < 67) || (!inside && r < (cc < 57 ? 74 : 66));
        if ((r > w.surface[cc] && !open) || wallMask[r * w.cols + cc]) {
          const halls = inside && (r < 68 || (cc >= 180 && cc <= 207 && r < 76));
          batch.add(halls ? (r % 6 === 2 ? fTempleFrieze : fTempleWall) : fStone, cc * TS, r * TS);
        }
        continue;
      }
      if (w.realm === 'halls') {
        // R-26: yellow wallpaper (with a skirting board along the floor),
        // white tiles in the Pool Rooms, bare concrete in the Stockroom and
        // the Garage and under the carpet
        const again = r >= 79 && r <= 85 && cc >= 5 && cc <= 28;
        if (r > 74 && !again) batch.add(fStone, cc * TS, r * TS);
        else if (cc >= 168 && cc <= 253 && r >= 58) batch.add(fPoolWall, cc * TS, r * TS);
        else if (cc >= 254 && cc <= 309 && r >= 56) batch.add(fConcrete, cc * TS, r * TS);
        else {
          const floor = r + 1 < w.rows && isSolidTile(w.tiles[(r + 1) * w.cols + cc]);
          batch.add(floor ? fHallSkirt : fHallPaper, cc * TS, r * TS);
        }
        continue;
      }
      if (w.realm === 'flipper') {
        // R-30: the playfield inside the tower, the works of the Tilt
        // Mechanism under the garden, rock below the rest
        if (r > 96) batch.add((cc >= 28 && cc <= 119 && r >= 92) ? fCabinet : fStone, cc * TS, r * TS);
        else if ((cc >= 122 && cc <= 233 && r >= 3) || wallMask[r * w.cols + cc]) batch.add(cc % 5 === 2 && r % 4 === 1 ? fPlayArrow : fPlayfield, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'fair') {
        // R-29: striped canvas inside the Bounce Castle and the Big Top, pipes
        // and rivets in the Air Pump Works and the prize booth, rock below
        if (r > 74) batch.add((cc >= 51 && cc <= 157 && r >= 75 && r <= 85) ? fWorks : fStone, cc * TS, r * TS);
        else if ((cc >= 72 && cc <= 112 && r >= 58) || (cc >= 301 && cc <= 359 && r >= 52) || wallMask[r * w.cols + cc]) batch.add(fFairTent, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'plaza') {
        // R-28: pastel mall walls under the roof and in the Fountain Court
        // (but not under the skylights, where you see the sunset), dim ones
        // in the Closed Wing and the Service Corridors, concrete below
        const skylight = r < 74 && ((cc >= 124 && cc <= 129) || (cc >= 172 && cc <= 177) || (cc >= 206 && cc <= 211));
        if (r > 74) batch.add(fStone, cc * TS, r * TS);
        else if ((cc >= 202 && cc <= 227 && r >= 66) || (cc >= 244 && cc <= 297 && r >= 43)) batch.add(fMallDim, cc * TS, r * TS);
        else if (wallMask[r * w.cols + cc] || (cc >= 298 && cc <= 357 && r >= 51) || (!skylight && cc >= 60 && cc <= 231 && r >= 42)) batch.add(fMall, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'cartridge') {
        // R-27: a dark grid inside the Dead Pixel Cave, the hidden debug
        // menu and the alcoves; a magenta one in the Checksum Vault; the
        // circuit board under the ground
        if (cc >= 301 && cc <= 356 && r >= 44 && r < 74) batch.add(fCartVault, cc * TS, r * TS);
        else if (r > 74) batch.add(fStone, cc * TS, r * TS);
        else if (wallMask[r * w.cols + cc] || (cc >= 241 && cc <= 300 && r >= 44 && r < 74) || (cc >= 44 && cc <= 51 && r >= 62 && r <= 67)) batch.add(fCartGrid, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'reverie') {
        // R-25: the Nap Room, the wishing well and the slide tower's hidden
        // room have soft starry wallpaper; below the meadow, stone (the
        // floating ledges and towers have open sky behind them)
        const nap = (cc >= 204 && cc <= 227 && r >= 80 && r <= 85) || (cc >= 207 && cc <= 216 && r >= 75 && r <= 79) || (cc >= 135 && cc <= 138 && r >= 70 && r <= 73) || (cc >= 236 && cc <= 241 && r >= 8 && r <= 51);
        if (nap) batch.add(fNapWall, cc * TS, r * TS);
        else if (r > 74 || wallMask[r * w.cols + cc]) batch.add(fStone, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'manor') {
        // R-23: damask wallpaper inside the manor; the crypt, the mausoleum
        // and the caves are stone
        if (r > w.surface[cc] || wallMask[r * w.cols + cc]) batch.add(cc >= 45 && cc <= 270 && r < 72 ? fPaper : fStone, cc * TS, r * TS);
        continue;
      }
      if (wallMask[r * w.cols + cc] && w.realm === 'dreams') {
        // R-16: dentro del castillo y la alcoba, madera; grutas y madrigueras, piedra
        batch.add(r <= 80 ? fWood : fStone, cc * TS, r * TS);
        continue;
      }
      if (wallMask[r * w.cols + cc] && w.realm === 'dunes') {
        // R-15: tumbas, cuevas y el templo, de piedra
        batch.add(fStone, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'apiary' && hiveInterior(cc, r)) {
        // R-35: the cells inside the Great Hive and the old skep
        batch.add(fComb, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'caldera' && calderaInterior(cc, r)) {
        batch.add(fStone, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'tides' && tidesInterior(cc, r) > 0) {
        // R-19: la bodega del barco hundido es de madera; las grutas, de piedra
        batch.add(tidesInterior(cc, r) === 2 ? fWood : fStone, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'globe' && globeInterior(cc, r) > 0) {
        // R-21: the Gift Factory, the toy room and the hollow pine are wood;
        // the snow burrow, the icicle tunnel and the pond cellar, ice
        batch.add(globeInterior(cc, r) === 2 ? fWood : fIce, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'railway' && r < 80 && railwayInterior(cc, r) > 0) {
        // R-18: la Mina de Carbón es de roca; el Depósito de Agua, de madera
        batch.add(railwayInterior(cc, r) === 2 ? fWood : fStone, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'fireworks' && r < 80 && fireworksInterior(cc, r)) {
        // R-17: dentro del Almacén, del Polvorín y de la Carpa Mayor, madera
        batch.add(fWood, cc * TS, r * TS);
        continue;
      }
      if (beyond && fRoom && fRoomAlt) {
        if (wallMask[r * w.cols + cc] || beyond.some(([x0, y0, x1, y1]) => cc >= x0 && cc <= x1 && r >= y0 && r <= y1)) {
          const alt = w.realm === 'post' ? r % 8 < 3 && cc % 11 < 6 : (cc * 5 + r * 11) % 23 === 0;
          batch.add(alt ? fRoomAlt : fRoom, cc * TS, r * TS);
        }
        continue;
      }
      if (wallMask[r * w.cols + cc] && w.realm === 'workshop') {
        // R-14: dentro de la torre y la biblioteca, cartón; bajo tierra, piedra
        batch.add(r <= 80 ? fWood : fStone, cc * TS, r * TS);
        continue;
      }
      if (wallMask[r * w.cols + cc] && w.realm === 'tides') {
        // R-19: dentro del barco hundido, madera; grutas y cuevas, piedra
        batch.add(cc >= 86 && cc <= 112 ? fWood : fStone, cc * TS, r * TS);
        continue;
      }
      if (wallMask[r * w.cols + cc]) {
        // R-11: sobre el suelo (torre, árbol) madera; bajo tierra, la cueva del bosque
        batch.add(w.realm === 'lantern' && r <= 80 ? fWood : fWall, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'alchemy') {
        // R-38: brick below the yard, with a bottle niche here and there; the
        // Moonlight Well stays open to the sky
        const well = cc >= 320 && cc <= 332 && r < 66;
        if (r > 16 && !well) batch.add(cc % 9 === 4 && r % 5 === 2 ? fCellarNiche : fCellar, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'citadel') {
        // R-37: masonry inside the towers, the cathedral and the undercroft,
        // with a row of tall windows along the nave
        const inside =
          (cc >= 50 && cc <= 78 && r >= 26) ||
          (cc >= 151 && cc <= 181 && r >= 10) ||
          (cc >= 182 && cc <= 262 && r >= 30) ||
          (cc >= 268 && cc <= 304 && r > 58 && r > w.surface[cc]) ||
          wallMask[r * w.cols + cc];
        const win = cc >= 186 && cc <= 256 && r >= 41 && r <= 52 && cc % 6 === 1;
        if (inside) batch.add(win ? fCitadelWin : fCitadel, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'ink') {
        // Interiores (bodega del barco, grutas): sólido cerca arriba y abajo
        // (not between glass: you see the sky through the ink bottle)
        const wall = (v: number): boolean => isSolidTile(v) && v !== T.GLASS;
        let up = false;
        let dn = false;
        for (let k = 1; k <= 4 && !up; k++) up = r - k >= 0 && wall(w.tiles[(r - k) * w.cols + cc]);
        for (let k = 1; k <= 4 && !dn; k++) dn = r + k < w.rows && wall(w.tiles[(r + k) * w.cols + cc]);
        if (up && dn) batch.add(fWood, cc * TS, r * TS);
        continue;
      }
      if (w.realm === 'clock' || w.realm === 'music') {
        // Interiores (taller, salón, órgano): techo grueso arriba y suelo abajo
        let top = -1;
        for (let k = 1; k <= 11 && top < 0; k++) if (r - k >= 0 && wallSolid(w.tiles[(r - k) * w.cols + cc])) top = r - k;
        if (top < 1 || !wallSolid(w.tiles[(top - 1) * w.cols + cc])) continue;
        let dn = false;
        for (let k = 1; k <= 11 && !dn; k++) dn = r + k < w.rows && isSolidTile(w.tiles[(r + k) * w.cols + cc]);
        if (dn) batch.add(fWood, cc * TS, r * TS);
        continue;
      }
      const sr = w.surface[cc];
      if (r <= sr) continue;
      if (w.realm === 'roots') batch.add(fCave, cc * TS, r * TS);
      else if (w.realm === 'ice' && r > 80) batch.add(fIce, cc * TS, r * TS);
      else if (w.realm === 'volcano' && r > 82) batch.add(fLavaCave, cc * TS, r * TS);
      else if (w.realm === 'mirror' && r > 80) batch.add(fPalace, cc * TS, r * TS);
      // R-11: cuevas y bodegas bajo el suelo; dentro de la Torre del Faro y del Gran Árbol, madera
      else if (w.realm === 'lantern') batch.add(r > 80 ? fForest : fWood, cc * TS, r * TS);
      // R-12: el Hormiguero, el sótano y la despensa bajo el jardín
      else if (w.realm === 'garden' && r > 80) batch.add(fAnthill, cc * TS, r * TS);
      // R-13: la gruta bajo el cráter y el sótano del observatorio
      else if (w.realm === 'observatory' && r > 80) batch.add(fStone, cc * TS, r * TS);
      // R-14: el Sótano de Recortes y el fondo del barranco
      else if (w.realm === 'workshop' && r > 80) batch.add(fStone, cc * TS, r * TS);
      // R-15: la Tumba de la Caravana, la cueva del cañón y el Templo del Reloj
      else if (w.realm === 'dunes' && (r > 80 || sr < 72)) batch.add(fStone, cc * TS, r * TS);
      // R-16: la Madriguera de la Oveja y la Gruta de las Pesadillas
      else if (w.realm === 'dreams' && r > 80) batch.add(fStone, cc * TS, r * TS);
      // R-17: el Túnel del Feriante y la Jaula de Pólvora
      else if (w.realm === 'fireworks' && r > 80) batch.add(fStone, cc * TS, r * TS);
      // R-18: la cueva bajo el viaducto y el fondo de la Mina de Carbón
      else if (w.realm === 'railway' && r > 80) batch.add(fStone, cc * TS, r * TS);
      // R-10: bajo el suelo y dentro de la Torre de Espuma (su techo es la única superficie tan alta)
      else if (w.realm === 'bubble' && (r > 80 || (sr < 50 && r < 80))) batch.add(fSoap, cc * TS, r * TS);
      else if (w.realm === 'magnet') batch.add(fMetal, cc * TS, r * TS);
      // R-22: the hollow, the Tea House cellar and the caves under the terraces
      else if (w.realm === 'bamboo') batch.add(r > 80 ? fStone : fWood, cc * TS, r * TS);
    }
  }
  batch.flush(c);
  if (w.realm === 'fireworks') drawFerrisWheel(c, w, t);

  // 2. Zonas: corrientes de aire y columnas de burbujas
  for (const z of w.zones) {
    if (z.x + z.w < cx0 || z.x > cx0 + viewW) continue;
    if (z.kind === 'updraft') {
      fill.setColor(col('#e0f2fe'));
      fill.setAlphaf(0.1);
      c.drawRect(Skia.XYWHRect(z.x, z.y, z.w, z.h), fill);
      fill.setAlphaf(0.55);
      for (let i = 0; i < 9; i++) {
        const yy = z.y + z.h - ((t * 4 + i * 53) % z.h);
        c.drawRect(Skia.XYWHRect(z.x + 10 + ((i * 37) % Math.max(10, z.w - 20)), yy, 2, 14), fill);
      }
      fill.setAlphaf(1);
    } else if (z.kind === 'storm') {
      // Lluvia oblicua dentro de la zona de tormenta
      const xa = Math.max(z.x, cx0 - 20);
      const xb = Math.min(z.x + z.w, cx0 + viewW + 20);
      const ya = Math.max(z.y, cy0 - 20);
      const yb = Math.min(z.y + z.h, cy0 + viewH + 20);
      if (xb > xa && yb > ya) {
        fill.setColor(col('#1a1530'));
        fill.setAlphaf(0.16);
        c.drawRect(Skia.XYWHRect(xa, ya, xb - xa, yb - ya), fill);
        fill.setColor(col('#c7d2fe'));
        fill.setAlphaf(0.45);
        for (let i = 0; i < 60; i++) {
          const rx = xa + ((i * 97 + t * 4) % Math.max(1, xb - xa));
          const ry = ya + ((i * 53 + t * 13) % Math.max(1, yb - ya));
          c.drawRect(Skia.XYWHRect(rx, ry, 1.5, 11), fill);
        }
        fill.setAlphaf(1);
      }
    } else {
      for (let i = 0; i < 10; i++) {
        const by = z.y + z.h - ((t * 2 + i * 61) % z.h);
        const bx = z.x + 14 + ((i * 23) % Math.max(20, z.w - 28)) + Math.sin(t * 0.1 + i) * 4;
        ring(c, bx, by, 3 + (i % 3), '#d8f4ff', 1.4);
      }
    }
  }

  // 3.54: what's wrong with the walls of R-25 and R-26
  if (w.realm === 'reverie' || w.realm === 'halls') drawOddWalls(c, a, batch, w, viewW, viewH);

  // 3. Decoración detrás de todo (3.33: the houses in the realm's own colors)
  for (const d of w.decor) {
    if (!inView(d.x, d.y - 60, 200)) continue;
    const name = 'd_' + d.kind;
    const skin = d.kind === 'house_a' || d.kind === 'house_b' ? `${name}@${w.realm}` : '';
    batch.foot(skin && a.frames.has(skin) ? skin : name, d.x, d.y + 2);
  }
  // R-27: the colour bars hum, the debug terminals blink their cursor, and
  // the Checksum Altar glows while you carry a shard
  if (w.realm === 'cartridge') {
    batch.flush(c);
    for (const d of w.decor) {
      if (!inView(d.x, d.y - 20, 80)) continue;
      if (d.kind === 'debug_terminal' && Math.floor(t / 20) % 2 === 0) rect(c, d.x - 2, d.y - 32, 4, 2, '#4ade80');
      if (d.kind === 'color_bars') {
        fill.setColor(col('#ffffff'));
        fill.setAlphaf(0.08 + noise1(Math.floor(t / 4) + d.x) * 0.08);
        c.drawRect(Skia.XYWHRect(d.x - 18, d.y - 42 + ((t * 2) % 28), 36, 2), fill);
        fill.setAlphaf(1);
      }
    }
    const ax = 306 * TS + TS / 2;
    const ay = 73 * TS;
    if (w.clipboard === 4 && inView(ax, ay, 100)) {
      fill.setColor(col('#22d3ee'));
      fill.setAlphaf(0.22 + Math.sin(t * 0.2) * 0.08);
      c.drawCircle(ax, ay - 4, 30, fill);
      fill.setAlphaf(1);
      ring(c, ax, ay - 4, 14 + (t % 20) * 0.8, '#a5f3fc', 1.5);
    }
  }
  // R-29: strings of fairy lights on the bunting poles and over the tents,
  // brighter as night falls; an over-pumped inflatable shakes (its cells
  // flash white at the seams); the pump's target gets a dotted outline
  if (w.realm === 'fair') {
    batch.flush(c);
    const night = fairNight(w, viewW);
    const bulbs = ['#f87171', '#facc15', '#60a5fa', '#4ade80', '#f472b6'];
    fill.setAntiAlias(true);
    for (const d of w.decor) {
      if ((d.kind !== 'bunting_pole' && d.kind !== 'candy_tent' && d.kind !== 'prize_stand') || !inView(d.x, d.y - 40, 120)) continue;
      // Along the bunting strings, the tent's scalloped edge, the awning
      const pole = d.kind === 'bunting_pole';
      const top = pole ? d.y - 54 : d.kind === 'candy_tent' ? d.y - 24 : d.y - 38;
      for (let k = -4; k <= 4; k++) {
        const bx = d.x + k * (pole ? 10 : 7);
        const by = top + (pole ? Math.abs(k) * 2.4 : 0);
        const on = (Math.floor(t / 20) + k) % 3 !== 0 || night < 0.3;
        fill.setColor(col(bulbs[(k + 5 + Math.floor(d.x / TS)) % bulbs.length]));
        fill.setAlphaf((0.15 + night * 0.25) * (on ? 1 : 0.4));
        c.drawCircle(bx, by, 6, fill);
        fill.setAlphaf(on ? 1 : 0.5);
        c.drawCircle(bx, by, 1.8, fill);
      }
    }
    fill.setAlphaf(1);
    fill.setAntiAlias(false);
    const wob = w.wobble;
    if (wob.length >= 3) {
      const jit = Math.sin(t * 1.9) * 2;
      for (let i = 1; i + 1 < wob.length; i += 2) {
        const x = wob[i] * TS + jit;
        const y = wob[i + 1] * TS;
        if (!inView(x, y, 40)) continue;
        fill.setColor(col('#ffffff'));
        fill.setAlphaf(t % 6 < 3 ? 0.35 : 0.15);
        c.drawRect(Skia.XYWHRect(x, y, TS, TS), fill);
        fill.setAlphaf(1);
      }
    }
    const [kind, , tx, ty] = w.pumpTarget;
    if (kind >= 1 && kind <= 3) {
      const cc = Math.floor(tx / TS);
      const cr = Math.floor(ty / TS);
      stroke.setColor(col('#fef08a'));
      stroke.setStrokeWidth(1.5);
      stroke.setAlphaf(0.5 + Math.sin(t * 0.25) * 0.3);
      c.drawRect(Skia.XYWHRect(cc * TS + 2, cr * TS + 2, TS - 4, TS - 4), stroke);
      stroke.setAlphaf(1);
    }
  }
  // R-30: the neon arrows pulse, a glow under the scoreboards' digits
  if (w.realm === 'flipper') {
    batch.flush(c);
    fill.setAntiAlias(true);
    for (const d of w.decor) {
      if ((d.kind !== 'neon_arrow' && d.kind !== 'scoreboard') || !inView(d.x, d.y - 30, 80)) continue;
      const arrow = d.kind === 'neon_arrow';
      fill.setColor(col(arrow ? '#f472b6' : '#fb923c'));
      fill.setAlphaf(arrow ? 0.18 + 0.14 * Math.sin(t * 0.12 + d.x * 0.01) : 0.16);
      c.drawCircle(d.x, d.y - (arrow ? 38 : 26), arrow ? 20 : 22, fill);
    }
    fill.setAlphaf(1);
    fill.setAntiAlias(false);
  }
  // R-28: the neon signs glow and flicker now and then
  if (w.realm === 'plaza') {
    batch.flush(c);
    for (const d of w.decor) {
      if (d.kind !== 'neon_sign' || !inView(d.x, d.y - 20, 80)) continue;
      const on = noise1(Math.floor(t / 5) + d.x) > 0.06;
      if (!on) continue;
      fill.setColor(col(Math.floor(d.x / TS) % 2 ? '#f472b6' : '#2dd4bf'));
      fill.setAlphaf(0.16 + Math.sin(t * 0.08 + d.x) * 0.04);
      c.drawCircle(d.x, d.y - 14, 34, fill);
      fill.setAlphaf(1);
    }
  }
  if (w.realm === 'reverie' || w.realm === 'halls') {
    drawOddPlaces(c, a, batch, w, viewW, viewH, (s, x, y, hex, k) => text(c, font, s, x - textWidth(font, s, k) / 2, y, hex, k, false));
  }
  // R-26: the exit signs that tell the truth glow in the dark; the ones
  // that lie glow while the lights are on. Chalk marks on the walls
  if (w.realm === 'halls') {
    batch.flush(c);
    fill.setAntiAlias(true);
    for (const d of w.decor) {
      if (d.kind !== 'exit_sign' && d.kind !== 'false_exit') continue;
      if (!inView(d.x, d.y - 12, 120)) continue;
      const lit = d.kind === 'exit_sign' ? w.lightsOff : !w.lightsOff;
      if (!lit) continue;
      const k = d.kind === 'false_exit' && Math.floor(t / 5 + d.x) % 23 === 0 ? 0.05 : 1;
      fill.setColor(col('#4ade80'));
      fill.setAlphaf((0.2 + Math.sin(t * 0.06 + d.x) * 0.04) * k);
      c.drawCircle(d.x, d.y - 12, 26, fill);
      fill.setAlphaf(0.35 * k);
      c.drawCircle(d.x, d.y - 12, 14, fill);
    }
    fill.setAlphaf(1);
    stroke.setColor(col('#f5f5f4'));
    stroke.setStrokeWidth(2);
    for (const [mc, mr, md] of w.chalkMarks) {
      const mx = mc * TS + TS / 2;
      const my = mr * TS + TS / 2;
      if (!inView(mx, my, 60)) continue;
      // A chalk arrow on the wall, pointing the way you were facing
      const dir = md < 0 ? -1 : 1;
      c.drawLine(mx - 9 * dir, my, mx + 9 * dir, my, stroke);
      c.drawLine(mx + 9 * dir, my, mx + 3 * dir, my - 6, stroke);
      c.drawLine(mx + 9 * dir, my, mx + 3 * dir, my + 6, stroke);
      c.drawLine(mx - 9 * dir, my - 4, mx - 9 * dir, my + 4, stroke);
    }
  }
  // R-25: the memory door you planted (Y), with a soft glow around it
  if (w.realm === 'reverie' && w.doorC >= 0) {
    const dx = w.doorC * TS + TS / 2;
    const dy = w.doorR * TS;
    if (inView(dx, dy - 30, 120)) {
      batch.flush(c);
      fill.setColor(col('#f9a8d4'));
      fill.setAlphaf(0.18 + Math.sin(t * 0.07) * 0.06);
      fill.setAntiAlias(true);
      c.drawCircle(dx, dy - 30, 40, fill);
      fill.setAlphaf(1);
      batch.foot('d_lone_door', dx, dy + 2);
    }
  }
  batch.flush(c);
  // Humo de chimeneas
  for (const d of w.decor) {
    if ((d.kind !== 'chimney' && d.kind !== 'house_a' && d.kind !== 'house_b') || !inView(d.x, d.y, 200)) continue;
    const top = d.kind === 'chimney' ? d.y - 88 : d.y - 72;
    const sx = d.kind === 'chimney' ? d.x : d.x + 22;
    for (let i = 0; i < 4; i++) {
      const k = (t * 0.6 + i * 22) % 88;
      fill.setColor(col('#9aa0aa'));
      fill.setAlphaf(0.45 * (1 - k / 88));
      const r2 = 3 + Math.floor(k * 0.06);
      c.drawRect(Skia.XYWHRect(Math.round(sx + Math.sin((t + i * 40) * 0.03) * 6 + k * 0.2) - r2, Math.round(top - k) - r2, r2 * 2, r2 * 2), fill);
    }
    fill.setAlphaf(1);
  }

  // R-22: a drop of water bobs over the bamboo shoots near you (X waters them)
  if (w.realm === 'bamboo') {
    const pc = Math.floor((w.player.x + w.player.w / 2) / TS);
    const pr = Math.floor((w.player.y + w.player.h - 1) / TS);
    for (let r = Math.max(0, pr - 5); r <= Math.min(w.rows - 1, pr + 3); r++) {
      for (let cc = Math.max(0, pc - 5); cc <= Math.min(w.cols - 1, pc + 5); cc++) {
        if (w.tiles[r * w.cols + cc] !== T.SHOOT) continue;
        const x = cc * TS + TS / 2;
        const y = r * TS - 6 + Math.sin(t * 0.12 + cc) * 3;
        fill.setAlphaf(0.55 + 0.35 * Math.sin(t * 0.1 + cc * 2));
        circle(c, x, y + 2, 4, '#38bdf8');
        const drop = Skia.PathBuilder.Make();
        drop.moveTo(x, y - 6);
        drop.lineTo(x - 3.6, y + 1);
        drop.lineTo(x + 3.6, y + 1);
        drop.close();
        c.drawPath(drop.build(), fill);
        circle(c, x - 1.4, y + 1, 1.2, '#e0f2fe');
        fill.setAlphaf(1);
      }
    }
  }

  // 4. Tiles sólidos y plataformas (+ bordes, pasto y pintura)
  const edgeT = a.frames.get('edge_top');
  const edgeB = a.frames.get('edge_bottom');
  const edgeL = a.frames.get('edge_left');
  const edgeR = a.frames.get('edge_right');
  const tuft = [a.frames.get('tuft_0'), a.frames.get('tuft_1')];
  for (let r = r0; r <= r1; r++) {
    for (let cc = c0; cc <= c1; cc++) {
      const idx = r * w.cols + cc;
      const tt = w.tiles[idx];
      if (tt === T.AIR || (isLiquid(tt) && tt !== T.CLAM_OPEN)) continue;
      const name = tileFrameName(w, tt, cc, r, t);
      if (!name) continue;
      const x = cc * TS;
      const y = r * TS;
      if (w.realm === 'reverie' && r >= 33 && r <= 35 && tt === T.GRASS) {
        // R-25: the street that hangs has its grass underneath (3.54)
        batch.turn(a.frames.get(name), x, y);
        continue;
      }
      batch.add(a.frames.get(name), x, y);
      if (isSolidTile(tt) && tt !== T.GLASS && tt !== T.CRUMBLE && tt !== T.BRAZIER && tt !== T.BELL) {
        const up = r > 0 ? w.tiles[idx - w.cols] : T.AIR;
        const dn = r < w.rows - 1 ? w.tiles[idx + w.cols] : T.BEDROCK;
        const lf = cc > 0 ? w.tiles[idx - 1] : T.BEDROCK;
        const rt = cc < w.cols - 1 ? w.tiles[idx + 1] : T.BEDROCK;
        if (!isSolidTile(up) && tt !== T.GRASS && tt !== T.SAND) batch.add(edgeT, x, y);
        if (!isSolidTile(dn)) batch.add(edgeB, x, y);
        if (!isSolidTile(lf)) batch.add(edgeL, x, y);
        if (!isSolidTile(rt)) batch.add(edgeR, x, y);
        if (tt === T.GRASS && up === T.AIR && (cc * 31 + r * 17) % 5 < 2) batch.add(tuft[(cc + r) % 2], x, y - 12);
      }
      const pc = w.paint[idx];
      if (pc !== PAINT.NONE) batch.add(a.frames.get(`paint_${pc}`), x, y);
    }
  }
  batch.flush(c);

  // R-30: the pinball pieces (bumpers, slingshots, lanes, plungers,
  // flippers and steel balls)
  if (w.realm === 'flipper') drawFlipperPieces(c, w, t, inView, font);

  // R-18: con los 12 rieles tendidos, el más viejo parpadea (es el próximo en recogerse)
  if (w.realm === 'railway' && w.railsOut >= 12 && w.railOldest.length === 2 && Math.floor(t / 8) % 2 === 0) {
    const ox = w.railOldest[0] * TS;
    const oy = w.railOldest[1] * TS;
    stroke.setColor(col('#fde047'));
    stroke.setStrokeWidth(2);
    c.drawRect(Skia.XYWHRect(ox + 1, oy - 1, TS - 2, 10), stroke);
  }

  // Campanas vibrando (y las del escenario avisan cuando el Maestro está activo)
  if (w.realm === 'music') {
    const bossOn = !!w.guardian && w.guardian.active && !w.guardian.defeated && w.guardian.stun <= 0;
    for (let i = 0; i < w.bells.length; i += 5) {
      const bx = w.bells[i] * TS + 16;
      const by = w.bells[i + 1] * TS + 16;
      if (!inView(bx, by, 80)) continue;
      const lit = w.bells[i + 2];
      if (lit > 0) {
        const k = (t % 24) / 24;
        ring(c, bx, by, 14 + k * 22, '#fde68a', 2.5 * (1 - k) + 0.5);
        fill.setColor(col('#fde047'));
        fill.setAlphaf(0.18);
        c.drawCircle(bx, by, 24, fill);
        fill.setAlphaf(1);
      } else if (w.bells[i + 3] === 1 && bossOn) {
        ring(c, bx, by, 20 + Math.sin(t * 0.2) * 3, '#f9a8d4', 2);
      } else if (w.bells[i + 3] === 0 && w.bells[i + 4] === 0) {
        fill.setColor(col('#fde68a'));
        fill.setAlphaf(0.1 + Math.sin(t * 0.1 + i) * 0.05);
        c.drawCircle(bx, by, 20, fill);
        fill.setAlphaf(1);
      }
    }
  }

  // Braseros: resplandor cálido (los de la cueva del Yeti avisan cuando hay que encenderlos)
  if (w.realm === 'ice') {
    const bossOn = !!w.guardian && w.guardian.active && !w.guardian.defeated && w.guardian.stun <= 0;
    for (let i = 0; i < w.bells.length; i += 5) {
      const bx = w.bells[i] * TS + 16;
      const by = w.bells[i + 1] * TS + 10;
      if (!inView(bx, by, 80)) continue;
      const arena = w.bells[i + 3] === 1;
      const on = arena ? w.bells[i + 2] > 0 : w.bells[i + 4] === 1;
      if (on) {
        fill.setColor(col('#fb923c'));
        fill.setAlphaf(0.16 + Math.sin(t * 0.25 + i) * 0.05);
        c.drawCircle(bx, by, 34, fill);
        fill.setAlphaf(1);
        if (arena) {
          // Barra de tiempo restante del brasero de la arena
          const k = Math.min(1, w.bells[i + 2] / 420);
          rect(c, bx - 14, by + 24, 28, 3, '#1f2937');
          rect(c, bx - 14, by + 24, 28 * k, 3, '#fb923c');
        }
      } else if (arena && bossOn) {
        ring(c, bx, by, 18 + Math.sin(t * 0.2) * 3, '#fdba74', 2);
      }
    }
  }

  // 4b. Espejos de R-9: portales Sol (dorado) y Luna (cian) y la mira
  if (w.realm === 'mirror') drawMirrorPortals(c, w, t);

  // 4c. 3.32: inside a house (3.33: of any realm), or the ▲ over a door outside
  if (w.home && w.home.inside >= 0) {
    batch.flush(c);
    drawHomeRoom(c, batch, a, w, w.home.inside, cx0, cy0, viewW, viewH, t);
  } else if (w.home && w.home.near >= 0) {
    const [dx, dy] = w.home.doors[w.home.near];
    const bob = Math.round(Math.sin(t * 0.15) * 3);
    rrect(c, dx - 10, dy - 88 + bob, 20, 18, 4, 'rgba(2, 6, 23, 0.8)');
    // A little up arrow: press ▲ to go in
    for (let k = 0; k < 5; k++) rect(c, dx - 1 - k * 1.5, dy - 84 + bob + k * 2, 2 + k * 3, 2, '#fde047');
  }

  // 5. Objetos del mundo
  for (const sf of w.sunflowers) {
    if (!inView(sf.x, sf.y, 60)) continue;
    batch.foot(w.isNight ? 'o_sunflower_night' : 'o_sunflower', sf.x, sf.y + 2);
  }
  for (const s of w.shrines) {
    if (!inView(s.x, s.y, 80)) continue;
    batch.foot(s.active ? 'o_shrine_on' : 'o_shrine_off', s.x + 4, s.y + 1);
  }
  for (const ch of w.chests) {
    if (!inView(ch.x, ch.y, 60)) continue;
    batch.foot(ch.opened ? 'o_chest_open' : 'o_chest', ch.x, ch.y + 1);
  }
  for (const tr of w.trials) {
    if (!inView(tr.x, tr.y, 60)) continue;
    batch.foot('o_totem', tr.x, tr.y + 1);
  }
  for (const b of w.brawls) {
    if (!inView(b.x, b.y, 60)) continue;
    batch.foot(b.won ? 'o_brawl_won' : 'o_brawl', b.x, b.y + 1);
  }
  // 3.16: gong de la revancha (tras vencer al guardián); vibra al empezar
  if (w.gongX > 0 && (w.fury || w.guardian?.defeated) && inView(w.gongX, w.gongY, 80)) {
    const ringing = w.fury && w.furyTime < 90;
    batch.foot(ringing ? (Math.floor(t / 3) % 2 ? 'o_gong1' : 'o_gong2') : 'o_gong', w.gongX, w.gongY + 1);
  }
  for (const b of w.beacons) {
    if (!inView(b.x, b.y, 80)) continue;
    batch.foot('o_beacon', b.x, b.y + 1);
  }
  for (const r of w.rods) {
    if (!inView(r.x, r.y, 80)) continue;
    batch.foot(r.charged || r.glow > 0 ? 'o_rod_on' : 'o_rod', r.x, r.y + 1);
  }
  // Lugares de pesca: cartel junto al agua
  for (const f of w.fishingSpots) {
    if (!inView(f.x, f.y, 80)) continue;
    batch.foot('d_sign', f.x - (f.bobX > f.x ? 14 : -14), f.y + 2);
  }
  batch.flush(c);
  for (const r of w.rods) {
    if (!inView(r.x, r.y, 120) || !(r.charged || r.glow > 0)) continue;
    const tipY = r.y - 36;
    fill.setColor(col(r.arena ? '#a5f3fc' : '#fde047'));
    fill.setAlphaf(r.glow > 0 ? 0.25 + (r.glow / 120) * 0.45 : 0.16 + Math.sin(t * 0.1 + r.x) * 0.06);
    c.drawCircle(r.x, tipY, r.glow > 0 ? 26 : 14, fill);
    fill.setAlphaf(1);
    if (r.glow > 60 && t % 4 < 2) bolt(c, r.x, tipY - 18, tipY + 30, t + r.x, 1.5, '#fef9c3', 0.9);
  }
  for (const f of w.fishingSpots) {
    if (!inView(f.bobX, f.bobY, 60)) continue;
    if (w.fishing && w.fishingSpots[w.fishing[0]] === f) continue;
    // Ondas donde pican los peces
    const k = (t % 90) / 90;
    stroke.setColor(col('#ffffff'));
    stroke.setAlphaf(0.5 * (1 - k));
    stroke.setStrokeWidth(1.5);
    c.drawOval(Skia.XYWHRect(f.bobX - 6 - k * 14, f.bobY - 3 - k * 3, 12 + k * 28, 6 + k * 6), stroke);
    stroke.setAlphaf(1);
  }
  // Luces de faros, santuarios y tótems
  for (const b of w.beacons) {
    if (!inView(b.x, b.y, 120)) continue;
    const hex = b.color === 1 ? '#3b82f6' : b.color === 2 ? '#f97316' : '#22c55e';
    const gy = b.y - 36 * SC + 8;
    rect(c, b.x - 10, gy, 20, 8, b.lit ? hex : '#1a1a2a');
    if (b.lit) {
      fill.setColor(col(hex));
      fill.setAlphaf(0.25 + Math.sin(t * 0.1) * 0.08);
      c.drawCircle(b.x, gy + 4, 34, fill);
      fill.setAlphaf(0.12);
      const sweep = Math.sin(t * 0.03) * 120;
      const path = Skia.PathBuilder.Make();
      path.moveTo(b.x, gy + 4);
      path.lineTo(b.x + sweep - 40, gy - 220);
      path.lineTo(b.x + sweep + 40, gy - 220);
      path.close();
      c.drawPath(path.build(), fill);
      fill.setAlphaf(1);
    } else {
      ring(c, b.x, gy + 4, 9, hex, 2);
    }
  }
  for (const tr of w.trials) {
    if (!inView(tr.x, tr.y, 80)) continue;
    const glow = tr.done ? '#ffd84d' : '#fff7c0';
    fill.setColor(col(glow));
    fill.setAlphaf(tr.done ? 0.35 : 0.15 + Math.sin(t * 0.12) * 0.08);
    c.drawCircle(tr.x, tr.y - 44, 22, fill);
    fill.setAlphaf(1);
  }

  // Portal del santuario
  {
    const px = w.portal.x;
    const py = w.portal.y - 70;
    if (inView(px, py, 120)) {
      if (w.portal.open) {
        for (let i = 0; i < 4; i++) {
          const r = 30 - i * 6 + Math.sin(t * 0.15 + i) * 2;
          ring(c, px, py, r, ['#38bdf8', '#a855f7', '#67e8f9', '#f0abfc'][i], 3);
        }
        fill.setColor(col('#e0f2fe'));
        fill.setAlphaf(0.4 + Math.sin(t * 0.2) * 0.15);
        c.drawCircle(px, py, 14, fill);
        fill.setAlphaf(1);
        for (let i = 0; i < 6; i++) {
          const ang = t * 0.08 + i * 1.05;
          circle(c, px + Math.cos(ang) * 26, py + Math.sin(ang) * 26, 2.5, '#ffffff');
        }
      } else {
        ring(c, px, py, 28, '#4a4f63', 6);
        ring(c, px, py, 28, '#7b8494', 2);
      }
    }
  }

  // Anillos del desafío activo
  if (w.activeTrial) {
    const tr = w.trials[w.activeTrial.idx];
    tr?.rings.forEach(([rx, ry], i) => {
      if (w.activeTrial!.mask & (1 << i)) return;
      const fr = Math.floor((t + i * 7) / 10) % 4 === 3 ? 'o_ring1' : 'o_ring0';
      batch.center(fr, rx, ry + Math.sin(t * 0.1 + i) * 3);
    });
  }

  // Objetos recogibles
  const orbCycle = ['o_orb0', 'o_orb1', 'o_orb2', 'o_orb1'];
  for (const pk of w.pickups) {
    if (pk.taken || !inView(pk.x, pk.y, 40)) continue;
    const bob = Math.round(Math.sin((t + pk.bob) * 0.1) * 3);
    switch (pk.kind) {
      case 'orb':
        batch.center(orbCycle[Math.floor((t + pk.bob) / 8) % 4], pk.x, pk.y + bob);
        break;
      case 'big_orb':
        batch.center('o_big_orb0', pk.x, pk.y + bob);
        break;
      case 'heart':
        batch.center('o_heart', pk.x, pk.y + bob);
        break;
      case 'heart_container':
        batch.center('o_heart_container', pk.x, pk.y + bob);
        break;
      case 'seed':
        batch.center('o_seed', pk.x, pk.y + bob);
        break;
      case 'relic':
        batch.center('o_relic', pk.x, pk.y + bob);
        break;
      case 'super_star':
        batch.center(Math.floor((t + pk.bob) / 8) % 2 ? 'o_super_star1' : 'o_super_star0', pk.x, pk.y + bob);
        break;
      case 'quest_item':
        batch.center(
          w.realm === 'roots' ? 'o_quest_ball' : w.realm === 'ink' ? 'o_quest_spyglass' : w.realm === 'storm' ? 'o_quest_kite' : w.realm === 'clock' ? 'o_quest_key' : w.realm === 'music' ? 'o_quest_baton' : w.realm === 'ice' ? 'o_quest_scarf' : w.realm === 'volcano' ? 'o_quest_hammer' : w.realm === 'mirror' ? 'o_quest_lens' : w.realm === 'bubble' ? 'o_quest_blower' : w.realm === 'lantern' ? 'o_quest_paper_lantern' : w.realm === 'garden' ? 'o_quest_watering_can' : w.realm === 'observatory' ? 'o_quest_star_chart' : w.realm === 'workshop' ? 'o_quest_crane_mold' : w.realm === 'dunes' ? 'o_quest_sand_compass' : w.realm === 'dreams' ? 'o_quest_teddy' : w.realm === 'fireworks' ? 'o_quest_sparkler' : w.realm === 'railway' ? 'o_quest_whistle' : w.realm === 'tides' ? 'o_quest_bottle' : w.realm === 'seasons' ? 'o_quest_leaf_kite' : w.realm === 'globe' ? 'o_quest_sled' : w.realm === 'bamboo' ? 'o_quest_kettle' : w.realm === 'manor' ? 'o_quest_locket' : w.realm === 'temple' ? 'o_quest_suncoin' : w.realm === 'reverie' ? 'o_quest_nightlight' : w.realm === 'halls' ? 'o_quest_yoyo' : w.realm === 'cartridge' ? 'o_quest_memory_card' : w.realm === 'plaza' ? 'o_quest_token' : w.realm === 'fair' ? 'o_quest_hoop' : w.realm === 'flipper' ? 'o_quest_lucky_token' : w.realm === 'highlands' ? 'o_quest_sheepbell' : w.realm === 'theater' ? 'o_quest_script' : w.realm === 'foundry' ? 'o_quest_wrench' : w.realm === 'savanna' ? 'o_quest_bead' : w.realm === 'apiary' ? 'o_quest_jelly' : w.realm === 'caldera' ? 'o_quest_compass' : w.realm === 'citadel' ? 'o_quest_shard' : w.realm === 'alchemy' ? 'o_quest_elixir' : w.realm === 'yarn' ? 'o_quest_mitten' : w.realm === 'post' ? 'o_quest_postcard' : w.realm === 'fossil' ? 'o_quest_amber' : 'o_quest_gear',
          pk.x,
          pk.y + bob
        );
        break;
      default:
        batch.center('o_' + pk.kind, pk.x, pk.y + bob);
    }
  }
  for (const f of w.fragments) {
    if (f.taken || !inView(f.x, f.y, 40)) continue;
    const bob = Math.round(Math.sin(t * 0.09 + f.id) * 4);
    batch.center(Math.floor(t / 14) % 2 ? 'o_fragment1' : 'o_fragment0', f.x, f.y + bob);
  }
  batch.flush(c);
  // 3.41 Wonders: shower orbs, the Guiding Wisp and the Wishing Star
  drawWonders(c, batch, w, viewW, viewH);
  if (w.realm === 'savanna') drawSavanna(c, batch, w);
  if (w.realm === 'apiary') drawApiary(c, batch, w);
  if (w.realm === 'caldera') drawCaldera(c, w);
  if (w.realm === 'citadel') drawCitadel(c, w);
  if (w.realm === 'alchemy') drawAlchemy(c, batch, w);
  if (w.realm === 'yarn') drawYarn(c, w);
  if (w.realm === 'post') drawPost(c, batch, w, viewW);
  if (w.realm === 'fossil') drawFossil(c, batch, w);
  // Brillos de objetos especiales
  for (const pk of w.pickups) {
    if (pk.taken || !inView(pk.x, pk.y, 40)) continue;
    if (pk.kind === 'super_star') {
      const by = pk.y + Math.sin((t + pk.bob) * 0.1) * 3;
      fill.setColor(col(PRISM[Math.floor(t / 6) % PRISM.length]));
      fill.setAlphaf(0.24 + Math.sin(t * 0.2) * 0.08);
      c.drawCircle(pk.x, by, 20, fill);
      fill.setAlphaf(1);
      for (let i = 0; i < 4; i++) {
        const ang = t * 0.06 + (i * Math.PI) / 2;
        circle(c, pk.x + Math.cos(ang) * 17, by + Math.sin(ang) * 17, 1.6, PRISM[(i + Math.floor(t / 6)) % PRISM.length]);
      }
      continue;
    }
    if (pk.kind === 'relic' || pk.kind.startsWith('up_') || pk.kind === 'heart_container' || pk.kind === 'quest_item') {
      fill.setColor(col(pk.kind === 'relic' || pk.kind === 'quest_item' ? '#ffd84d' : '#ffffff'));
      fill.setAlphaf(0.18 + Math.sin(t * 0.12 + pk.id) * 0.08);
      c.drawCircle(pk.x, pk.y, 18, fill);
      fill.setAlphaf(1);
      if (pk.kind.startsWith('up_')) ring(c, pk.x, pk.y + Math.sin((t + pk.bob) * 0.1) * 3, 16, '#e0f2fe', 1.5);
    }
  }
  for (const f of w.fragments) {
    if (f.taken || !inView(f.x, f.y, 40)) continue;
    fill.setColor(col('#fde047'));
    fill.setAlphaf(0.22 + Math.sin(t * 0.15) * 0.1);
    c.drawCircle(f.x, f.y, 20, fill);
    fill.setAlphaf(1);
  }

  // 6. Aldeanos
  for (let i = 0; i < w.npcs.length; i++) {
    const n = w.npcs[i];
    if (!inView(n.x, n.y, 60)) continue;
    let sprite: string = n.kind;
    if (n.kind === 'merchant') sprite = w.realm === 'roots' ? 'owl' : w.realm === 'ink' ? 'parrot' : w.realm === 'storm' ? 'crane' : w.realm === 'clock' ? 'owl' : w.realm === 'music' ? 'parrot' : w.realm === 'ice' ? 'owl' : 'mechanic';
    const faceLeft = w.player.x + 10 < n.x;
    const hop = w.talk === i ? Math.round(Math.abs(Math.sin(t * 0.15)) * -2) : 0;
    batch.foot(`n_${sprite}${faceLeft ? '_l' : ''}`, n.x, n.y + 2 + hop);
  }
  batch.flush(c);
  // Signo de misión sobre el aldeano (! nueva, ! verde = entregar)
  if (w.quest && w.questState >= 0 && w.questState !== 1 && w.questState < 3) {
    const n = w.npcs[w.quest.npc];
    if (n && inView(n.x, n.y, 80)) {
      const by = n.y - 52 + Math.round(Math.sin(t * 0.12) * 3);
      const hex = w.questState === 2 ? '#4ade80' : '#fde047';
      circle(c, n.x, by, 9, '#0f172a');
      ring(c, n.x, by, 9, hex, 2);
      rect(c, n.x - 1.5, by - 6, 3, 7, hex);
      rect(c, n.x - 1.5, by + 3, 3, 3, hex);
    }
  }

  // Peces (ambiente) en el mar abisal y el lago subterráneo
  drawFish(c, batch, w, viewW, viewH);

  // 7. Enemigos y guardián
  // Cadenas de los péndulos (detrás de la cuchilla)
  for (const e of w.enemies) {
    if (e.kind !== 'pendulum') continue;
    const bx = e.x + e.w / 2;
    const by = e.y + e.h / 2;
    if (!inView(bx, by - 60, 160)) continue;
    const ang = e.state / 100 - 1.2;
    const pvx = bx - Math.sin(ang) * PENDULUM_LEN;
    const pvy = by - Math.cos(ang) * PENDULUM_LEN;
    stroke.setColor(col('#3c2a14'));
    stroke.setStrokeWidth(4);
    c.drawLine(pvx, pvy, bx, by, stroke);
    stroke.setColor(col('#d19a1c'));
    stroke.setStrokeWidth(2);
    c.drawLine(pvx, pvy, bx, by, stroke);
    for (let k = 1; k < 7; k++) {
      const q = k / 7;
      circle(c, pvx + (bx - pvx) * q, pvy + (by - pvy) * q, 2.2, '#8a5a12');
    }
    circle(c, pvx, pvy, 7, '#5b3a1a');
    circle(c, pvx, pvy, 4, '#ffd84d');
  }
  // Halo de los enemigos dorados (detrás del sprite)
  for (const e of w.enemies) {
    if (!e.golden || (e.kind === 'ink_shark' && e.state === 0)) continue;
    const r = Math.max(e.w, e.h) * 0.75;
    fill.setColor(col('#ffd84d'));
    fill.setAlphaf(0.34 + Math.sin(t * 0.15 + e.idx) * 0.1);
    c.drawCircle(e.x + e.w / 2, e.y + e.h / 2, r, fill);
    fill.setAlphaf(1);
    ring(c, e.x + e.w / 2, e.y + e.h / 2, r, '#fbbf24', 1.5);
  }
  // R-16: bichos dormidos por la canción de cuna (índices)
  const asleep = new Set(w.sleepers.map((s) => s[0]));
  // R-25: the critters of the other layer are only a faint picture
  const faintBatch = new Batch(a);
  const faintCritter = (k: string) =>
    w.realm === 'reverie' && (w.eyesClosed ? k === 'floatie_telly' || k === 'pool_ducky' : k === 'daydream_moth' || k === 'doorling');
  for (const e of w.enemies) {
    if (e.hurt > 0 && Math.floor(t / 2) % 2 === 0) continue;
    // El tiburón sumergido sólo asoma la aleta (se dibuja sobre el mar)
    if (e.kind === 'ink_shark' && e.state === 0) continue;
    // R-32: under the house lights a shadow hound fades to two faint eyes
    if (e.kind === 'shadow_hound' && e.state === 9) continue;
    // R-24: a fossil scarab is drawn by its stone tile
    if (e.kind === 'sun_scarab' && e.state === 9) {
      const fc = Math.floor((e.x + e.w / 2) / TS);
      const fr0 = Math.floor((e.y + e.h - 1) / TS);
      if (w.tiles[fr0 * w.cols + fc] === T.FOSSIL) continue;
    }
    const flap = (period: number) => Math.floor(e.tick / period) % 2;
    let fr: number;
    switch (e.kind) {
      case 'puffer':
      case 'inkling':
      case 'chomper':
      case 'turret':
      case 'storm_cloud':
        fr = e.state ? 1 : 0;
        break;
      case 'gargoyle':
        fr = e.state === 0 ? 0 : 1;
        break;
      case 'hawk':
        fr = e.state === 1 ? 1 : flap(7);
        break;
      case 'pendulum':
        fr = flap(3);
        break;
      case 'cuckoo':
        fr = e.state === 1 ? 1 : 0;
        break;
      case 'windup':
        fr = flap(e.state === 1 ? 4 : 7);
        break;
      case 'note_hopper':
      case 'cymbal':
      case 'penguin':
      case 'snowman':
      case 'salamander':
        fr = e.state;
        break;
      case 'icicle':
        fr = 0;
        break;
      case 'mimic':
        // Corre a tu ritmo cuando te copia
        fr = e.state === 1 ? flap(5) : flap(12);
        break;
      case 'prism':
      case 'urchin':
      case 'bubble_fish':
        fr = e.state;
        break;
      case 'moth':
        // Aletea más rápido cuando persigue un farol o a ti
        fr = flap(e.state === 0 ? 6 : 3);
        break;
      case 'shadeling':
        fr = e.state === 1 ? 1 : 0;
        break;
      case 'ant':
        // Corre con las patitas más rápido cuando te ve
        fr = flap(e.state === 1 ? 3 : 6);
        break;
      case 'ladybug':
        fr = flap(e.state === 1 ? 2 : 4);
        break;
      case 'snail':
        fr = e.state === 1 ? 2 : flap(20);
        break;
      case 'selenite':
        // Vive en el techo: dada vuelta, salvo que una estrella la voltee
        fr = (e.state & 1 ? 0 : 2) + flap(8);
        break;
      case 'meteorin': {
        // Por el techo cuando su gravedad está invertida; brilla antes de voltearse
        const inv = (e.state & 1) !== 0;
        fr = e.state & 4 ? (inv ? 5 : 4) : (inv ? 2 : 0) + flap(7);
        break;
      }
      case 'sand_fish':
        // Bajo la arena sólo asoma la aleta; en el aire se arquea; en tierra coletea
        fr = e.state === 0 ? 3 : e.state === 1 ? flap(6) : 2;
        break;
      case 'roller_beetle':
        // Camina, rueda hecho bola o queda mareado panza arriba
        fr = e.state === 1 ? 2 + flap(4) : e.state === 2 ? 4 : flap(10);
        break;
      case 'vulture':
        // Aletea; con las garras abiertas cuando suelta un terrón
        fr = e.state === 1 ? 2 : flap(8);
        break;
      case 'dream_sheep':
        // Parada, saltando o dormida sobre su nube
        fr = asleep.has(e.idx) ? 2 : e.state === 1 ? 1 : 0;
        break;
      case 'nightmare':
        // Aletea, se lanza en picada o duerme flotando
        fr = asleep.has(e.idx) ? 3 : e.state === 1 ? 2 : flap(6);
        break;
      case 'alarm_clock':
        // Camina, suena o duerme
        fr = asleep.has(e.idx) ? 3 : e.state === 1 ? 2 : flap(9);
        break;
      case 'paper_crane':
        // Aletea; en picada recoge las alas
        fr = e.state === 1 ? 2 : flap(7);
        break;
      case 'paper_frog':
        // Sentada, agachada (está por saltar) o en el aire
        fr = e.state;
        break;
      case 'paper_plane':
        // Con la punta baja cuando acelera hacia ti
        fr = e.state === 1 ? 1 : 0;
        break;
      case 'firecracker':
        // Camina; con la mecha encendida corre; tiznado tras explotar
        fr = e.state === 2 ? 3 : e.state === 1 ? 2 : flap(8);
        break;
      case 'spark_sprite':
        fr = flap(4);
        break;
      case 'pinwheel':
        // Rueda (aspas que giran rápido) o se marea quieto
        fr = e.state === 1 ? 2 + flap(14) : flap(3);
        break;
      case 'rail_runner':
        // Bombea la palanca y giran las ruedas
        fr = Math.floor(t / 4) % 4;
        break;
      case 'coal_imp':
        // Camina o salta hacia ti
        fr = e.state === 1 ? 2 : flap(8);
        break;
      case 'smoke_puff':
        fr = flap(14);
        break;
      case 'mudskipper':
        // Se arrastra, salta (en el aire) o nada con las aletas abiertas
        fr = e.state === 1 ? 3 : e.state === 2 ? 2 : flap(10);
        break;
      case 'tidestar':
        // Bajo el agua gira con las púas afuera; en seco se arrastra
        fr = e.state === 1 ? 2 + flap(3) : flap(16);
        break;
      case 'sawfish':
        // Nada, embiste o queda varado coleteando
        fr = e.state === 3 ? 3 : e.state === 2 ? 2 : flap(10);
        break;
      case 'bumblebee':
        // Revolotea, se lanza en picada o duerme en invierno
        fr = e.state === 2 ? 2 : e.state === 1 ? 3 : flap(3);
        break;
      case 'hedgehog':
        // Camina; en otoño rueda hecho bola; en invierno hiberna
        fr = e.state === 1 ? 2 : e.state === 2 ? 3 : flap(10);
        break;
      case 'frostling':
        // Medio derretido fuera del invierno; en invierno patina o lanza
        fr = e.state === 1 ? 2 : e.state === 2 ? 3 : flap(18);
        break;
      case 'sled_hare':
        // Hops; on a tilted globe it rides its sled downhill
        fr = e.state === 1 ? 2 + flap(5) : flap(10);
        break;
      case 'gumdrop':
        // Wobbles, crouches before a hop, stretches in the air
        fr = e.state === 2 ? 3 : e.state === 1 ? 2 : flap(14);
        break;
      case 'snow_sprite':
        // Swirls; swept downhill by the tilt
        fr = (e.state === 1 ? 2 : 0) + flap(8);
        break;
      case 'mist_frog':
        // Breathes, crouches before a hop, legs out in the air
        fr = e.state === 2 ? 3 : e.state === 1 ? 2 : flap(18);
        break;
      case 'kite_sparrow':
        // Glides flapping; swoops with its wings folded
        fr = e.state === 1 ? 2 + flap(4) : flap(8);
        break;
      case 'nut_monkey':
        // Sits swaying its tail, throws an acorn or lies dazed
        fr = e.state === 2 ? 3 : e.state === 1 ? 2 : flap(20);
        break;
      case 'rattle_armor':
        // Clanks along, charges with red eyes, or stands dazed (just left)
        fr = e.state === 9 ? 3 : e.state === 1 ? (Math.floor(t / 5) % 3 === 0 ? 2 : flap(5)) : flap(10);
        break;
      case 'belfry_bat':
        // Hangs upside down, flaps, or flutters dazed
        fr = e.state === 9 ? (Math.floor(t / 10) % 2 === 0 ? 3 : 1) : e.state === 0 ? 0 : 1 + flap(4);
        break;
      case 'sheet_specter':
        // Drifts, chases with its arms out, or flees from a ghost
        fr = e.state === 2 ? 3 : e.state === 1 ? 2 : flap(14);
        break;
      case 'sun_scarab':
        // Scuttles, rolls as a ball, sits dizzy, or is an egg or a fossil
        fr = e.state === 8 ? 4 : e.state === 9 ? 5 : e.state === 1 ? 2 : e.state === 2 ? 3 : flap(8);
        break;
      case 'dust_mummy':
        // Shuffles, lunges with its arms out, or waddles as a little mummy
        fr = e.state === 8 ? 3 + flap(8) : e.state === 1 ? 2 : flap(14);
        break;
      case 'drone_bee':
        fr = flap(6);
        break;
      case 'wax_grub':
        fr = flap(10);
        break;
      case 'pollen_mite':
        fr = flap(6);
        break;
      case 'wasp_guard':
        fr = e.state === 1 ? 2 : flap(5);
        break;
      case 'puffer_orb':
        fr = e.state === 1 ? 1 : 0;
        break;
      case 'reef_shrimp':
        fr = flap(7);
        break;
      case 'vent_crab':
        fr = flap(9);
        break;
      case 'anemone_jelly':
        fr = flap(10);
        break;
      case 'glass_moth':
        fr = flap(6);
        break;
      case 'gargoyle_imp':
        fr = flap(8);
        break;
      case 'bell_wisp':
        fr = flap(9);
        break;
      case 'shard_knight':
        fr = flap(9);
        break;
      case 'flask_slime':
        fr = flap(8);
        break;
      case 'homunculus':
        fr = flap(7);
        break;
      case 'fume_bat':
        fr = flap(6);
        break;
      case 'mortar_golem':
        fr = flap(10);
        break;
      case 'pin_hog':
      case 'stamp_roller':
      case 'ammonite':
        // Trots, stops when it sees you, and charges
        fr = e.state === 1 ? 0 : flap(e.state === 2 ? 4 : 9);
        break;
      case 'button_bug':
      case 'box_hopper':
      case 'raptorling':
        // Squats, and stretches in the air
        fr = e.state === 1 ? 1 : 0;
        break;
      case 'wool_moth':
      case 'letter_owl':
      case 'pterling':
        fr = flap(e.kind === 'pterling' ? 14 : 8);
        break;
      case 'tube_mouse':
        fr = e.state === 1 ? 2 : flap(5);
        break;
      case 'sock_snake':
      case 'tar_blob':
        fr = e.state === 1 ? 0 : flap(10);
        break;
      case 'meerkat':
        // Scampers, or stands up on its hind legs to look around
        fr = e.state === 1 ? 2 : flap(5);
        break;
      case 'hornbill':
        fr = e.state === 1 ? 0 : flap(9);
        break;
      case 'warthog':
        fr = e.state === 2 ? 2 : e.state === 1 ? 0 : flap(8);
        break;
      case 'termite_soldier':
        fr = flap(9);
        break;
      case 'spark_mite':
        fr = flap(3);
        break;
      case 'cog_crab':
        fr = flap(10);
        break;
      case 'steam_imp':
        fr = flap(14);
        break;
      case 'rivet_bat':
        // Hangs from its girder, or flaps when it swoops
        fr = e.state === 0 ? 0 : 1 + flap(4);
        break;
      case 'shadow_hound':
        // Runs on its shadow legs; now and then it stretches into a leap
        fr = e.tick % 50 < 10 ? 2 : flap(6);
        break;
      case 'stage_rat':
        fr = flap(5);
        break;
      case 'marionette':
        // Dangles waving its arms, or clatters in a heap on the boards
        fr = e.state === 2 ? 2 : flap(16);
        break;
      case 'spotlight_moth':
        fr = flap(4);
        break;
      case 'tumbleweed':
        // Rolls: faster frames when the wind pushes it
        fr = Math.floor(e.tick / (w.wind !== 0 ? 3 : 8)) % 4;
        break;
      case 'kestrel':
        // Hovers with quick wingbeats, or dives with its wings folded
        fr = e.state === 1 ? 2 : flap(5);
        break;
      case 'woolly_ram':
        // Trots, lowers its head, charges, or sits dizzy after a headwind
        fr = e.state === 3 ? 4 : e.state === 2 ? 3 : e.state === 1 ? 2 : flap(12);
        break;
      case 'glyph_hawk':
        // Flaps, dives, hops as a chick or hobbles along as an old hawk
        fr = e.state === 8 ? 3 + flap(10) : e.state === 9 ? 5 + flap(14) : e.state === 1 ? 2 : flap(6);
        break;
      case 'floatie_telly':
        // Bobs with soft static; the screen fills with static before a spark
        fr = e.state === 1 ? 2 : flap(16);
        break;
      case 'pool_ducky':
        // Waddles, hops with its wings up
        fr = e.state === 1 ? 2 : flap(10);
        break;
      case 'daydream_moth':
        fr = flap(7);
        break;
      case 'flicker_tube':
        // Buzzes on the ceiling; lies dazed on the floor once it fell
        fr = e.state === 1 ? 2 : flap(5);
        break;
      case 'swivel_chair':
        // Still in the light; its wheels spin as it rolls in the dark
        fr = e.state === 1 ? 1 + flap(4) : 0;
        break;
      case 'caution_hopper':
        fr = e.state === 1 ? 2 : w.lightsOff ? 0 : flap(18);
        break;
      case 'buzzfly':
        fr = flap(4);
        break;
      case 'pixel_mite':
        // Stops dead, scuttles or dashes; tucks its legs in mid-hop
        fr = e.state === 0 ? 0 : flap(e.state === 2 ? 3 : 6);
        break;
      case 'lag_ghost':
        // Splits wide apart for a moment when it snaps back
        fr = e.state === 1 ? 1 : 0;
        break;
      case 'checker_slime':
        // Whole (squash and stretch) or one of the two small blobs
        fr = (e.state === 1 ? 2 : 0) + flap(e.state === 1 ? 7 : 12);
        break;
      case 'scanline_bat':
        // Flaps while its line is lit; only a dim picture while it's off
        fr = e.state === 1 ? flap(5) : 2;
        break;
      case 'balloon_hound':
        // Hopping full size, or popped small and scampering
        fr = e.state === 1 ? 2 + flap(4) : flap(7);
        break;
      case 'jack_crate':
        // Shut in its crate (it rattles now and then), or sprung up
        fr = e.state === 1 ? 2 + flap(6) : Math.floor(e.tick / 5) % 12 === 0 ? 1 : 0;
        break;
      case 'streamer_snake':
        // Wriggling up and down its wall, or lashing out its tongue
        fr = e.state === 1 ? 2 : flap(8);
        break;
      case 'bouncy_ball':
        // Its stripes turn as it rolls
        fr = Math.floor(e.tick / 5) % 4;
        break;
      case 'tilt_gremlin':
        // Scurrying, or twitching a flipper (arms up, sparks)
        fr = e.state === 1 ? 2 + flap(4) : flap(6);
        break;
      case 'pop_bug':
        // Plodding, or its shell flashing as it pops you away
        fr = e.state === 1 ? 2 + flap(3) : flap(9);
        break;
      case 'rail_roller':
        // Its band turns as it rolls (fast on the rails)
        fr = Math.floor(e.tick / (e.state === 1 ? 2 : 5)) % 4;
        break;
      case 'score_sprite':
        // Hovering (its number changes), or swooping with its wings back
        fr = e.state === 1 ? 2 + flap(4) : flap(20);
        break;
      case 'runaway_cart':
        // Wheels turning, or tipped over on its side
        fr = e.state === 1 ? 2 : flap(4);
        break;
      case 'floor_sweeper':
        fr = flap(3);
        break;
      case 'mannequin':
        // Frozen in its pose while you look at it, shuffling otherwise
        fr = e.state === 1 ? 0 : 1 + flap(9);
        break;
      case 'court_gull':
        // Circling, swooping, or off home with your orbs in its beak
        fr = e.state === 1 ? 2 : e.state === 2 ? 3 : flap(7);
        break;
      case 'doorling':
        // Toddles, creaks open, charges with the door ajar
        fr = e.state === 1 ? 2 : e.state === 2 ? 3 : flap(10);
        break;
      case 'orbiter':
        // Se enoja (y gira más rápido) cuando estás cerca
        fr = (e.state === 1 ? 2 : 0) + flap(e.state === 1 ? 4 : 8);
        break;
      case 'gull':
      case 'bat':
        fr = flap(8);
        break;
      case 'eel':
      case 'ink_shark':
        fr = flap(10);
        break;
      default:
        fr = flap(12);
    }
    const name = `e_${e.kind}${fr}${e.dir < 0 ? '_l' : ''}`;
    const cx = e.x + e.w / 2;
    if (faintCritter(e.kind)) {
      if (e.kind === 'pool_ducky' || e.kind === 'doorling') faintBatch.foot(name, cx, e.y + e.h + 2);
      else faintBatch.center(name, cx, e.y + e.h / 2);
    } else if (e.kind === 'sand_fish' && e.state === 0) {
      // R-15: la aleta asoma justo sobre la superficie de la arena
      batch.foot(name, cx, e.y - 4);
    } else if (
      e.kind === 'roller_beetle' ||
      e.kind === 'dream_sheep' ||
      e.kind === 'alarm_clock' ||
      (e.kind === 'sand_fish' && e.state === 2)
    ) {
      batch.foot(name, cx, e.y + e.h + 2);
    } else if (
      e.kind === 'chomper' ||
      e.kind === 'turret' ||
      e.kind === 'mole' ||
      e.kind === 'beetle' ||
      e.kind === 'crab' ||
      e.kind === 'eraser' ||
      e.kind === 'inkling' ||
      e.kind === 'windup' ||
      e.kind === 'note_hopper' ||
      e.kind === 'penguin' ||
      e.kind === 'snowman' ||
      e.kind === 'salamander' ||
      e.kind === 'mimic' ||
      e.kind === 'urchin' ||
      e.kind === 'shadeling' ||
      e.kind === 'ant' ||
      e.kind === 'snail' ||
      e.kind === 'paper_frog' ||
      e.kind === 'firecracker' ||
      e.kind === 'pinwheel' ||
      e.kind === 'rail_runner' ||
      e.kind === 'coal_imp' ||
      e.kind === 'hedgehog' ||
      e.kind === 'frostling' ||
      e.kind === 'sled_hare' ||
      e.kind === 'gumdrop' ||
      e.kind === 'mist_frog' ||
      e.kind === 'nut_monkey' ||
      e.kind === 'rattle_armor' ||
      e.kind === 'sun_scarab' ||
      e.kind === 'dust_mummy' ||
      e.kind === 'pool_ducky' ||
      e.kind === 'doorling' ||
      e.kind === 'swivel_chair' ||
      e.kind === 'caution_hopper' ||
      e.kind === 'pixel_mite' ||
      e.kind === 'checker_slime' ||
      e.kind === 'runaway_cart' ||
      e.kind === 'floor_sweeper' ||
      e.kind === 'mannequin' ||
      e.kind === 'balloon_hound' ||
      e.kind === 'jack_crate' ||
      e.kind === 'tilt_gremlin' ||
      e.kind === 'pop_bug' ||
      e.kind === 'rail_roller' ||
      (e.kind === 'flicker_tube' && e.state === 1) ||
      (e.kind === 'glyph_hawk' && e.state >= 8) ||
      e.kind === 'tumbleweed' ||
      e.kind === 'woolly_ram' ||
      e.kind === 'shadow_hound' ||
      e.kind === 'spark_mite' ||
      e.kind === 'meerkat' ||
      e.kind === 'warthog' ||
      e.kind === 'termite_soldier' ||
      e.kind === 'cog_crab' ||
      e.kind === 'stage_rat' ||
      e.kind === 'wax_grub' ||
      e.kind === 'pollen_mite' ||
      e.kind === 'reef_shrimp' ||
      e.kind === 'vent_crab' ||
      e.kind === 'gargoyle_imp' ||
      e.kind === 'shard_knight' ||
      e.kind === 'flask_slime' ||
      e.kind === 'homunculus' ||
      e.kind === 'mortar_golem' ||
      e.kind === 'pin_hog' ||
      e.kind === 'button_bug' ||
      e.kind === 'sock_snake' ||
      e.kind === 'box_hopper' ||
      e.kind === 'stamp_roller' ||
      e.kind === 'tube_mouse' ||
      e.kind === 'raptorling' ||
      e.kind === 'ammonite' ||
      e.kind === 'tar_blob' ||
      (e.kind === 'bumblebee' && e.state === 2)
    ) {
      batch.foot(name, cx, e.y + e.h + 2);
    } else {
      batch.center(name, cx, e.y + e.h / 2);
    }
  }
  // R-28: your shopping cart (its wheels turn while it rolls), with a pink
  // ring while you ride it
  if (w.realm === 'plaza' && w.cart) {
    const [kx, ky, kvx] = w.cart;
    if (inView(kx + 14, ky + 12, 40)) {
      const f = Math.abs(kvx) > 0.3 ? Math.floor(t / 4) % 2 : 0;
      batch.foot(`o_trolley${f}${kvx < -0.3 ? '_l' : ''}`, kx + 14, ky + 24 + 2);
      if (w.ridingCart) {
        batch.flush(c);
        ring(c, kx + 14, ky + 12, 20 + Math.sin(t * 0.2) * 2, '#f472b6', 1.5);
      }
    }
  }
  // R-29: the balloon platforms (a board hanging from a balloon that is
  // limp, round or stretched tight), and the streamer snakes' tongues
  if (w.ferries.length) {
    batch.flush(c);
    drawFerryPaths(c, w, t, inView);
    drawFerries(c, w, t, inView);
  }
  if (w.realm === 'fair') {
    batch.flush(c);
    drawFairBalloons(c, w, t, inView);
    for (const e of w.enemies) {
      if (e.kind !== 'streamer_snake' || e.state !== 1) continue;
      const k = e.tick;
      const full = 4.5 * TS;
      const len = k <= 9 ? (full * (k + 1)) / 10 : k <= 25 ? full : k <= 35 ? (full * (36 - k)) / 10 : 0;
      if (len < 2) continue;
      const ty = e.y + e.h / 2;
      const x0 = e.dir > 0 ? e.x + e.w : e.x;
      const x1 = x0 + e.dir * len;
      // A ribbon that ripples as it shoots out, with a curl at the tip
      stroke.setColor(col('#f472b6'));
      stroke.setStrokeWidth(4);
      const path = Skia.PathBuilder.Make();
      path.moveTo(x0, ty);
      const segs = 8;
      for (let i = 1; i <= segs; i++) {
        const f = i / segs;
        path.lineTo(x0 + (x1 - x0) * f, ty + Math.sin(f * 9 + t * 0.6) * 2.5 * (1 - f * 0.5));
      }
      c.drawPath(path.build(), stroke);
      stroke.setColor(col('#facc15'));
      stroke.setStrokeWidth(1.5);
      c.drawPath(path.build(), stroke);
      circle(c, x1, ty, 3.5, '#f472b6');
      circle(c, x1, ty, 1.5, '#fef9c3');
    }
  }
  batch.flush(c);
  if (faintBatch.srcs.length) {
    a.spritePaint.setAlphaf(0.28 + Math.sin(t * 0.08) * 0.06);
    faintBatch.flush(c);
    a.spritePaint.setAlphaf(1);
  }
  // Coronita y destellos de los enemigos dorados
  for (const e of w.enemies) {
    if (!e.golden || (e.kind === 'ink_shark' && e.state === 0)) continue;
    if (e.hurt > 0 && Math.floor(t / 2) % 2 === 0) continue;
    const ex = e.x + e.w / 2;
    batch.foot('o_crown', ex, e.y - 1 + (Math.floor((t + e.idx * 5) / 12) % 2));
    if ((t + e.idx * 7) % 24 < 8) {
      const k = ((t + e.idx * 13) % 24) / 8;
      const sx = e.x + ((e.idx * 37 + Math.floor(t / 24) * 11) % Math.max(1, Math.round(e.w)));
      circle(c, sx, e.y + e.h * 0.3 - k * 6, 1.6 * (1 - k * 0.5), '#fff7c2');
    }
  }
  batch.flush(c);
  for (const e of w.enemies) {
    const ex = e.x + e.w / 2;
    const ey = e.y + e.h / 2;
    if (e.kind === 'prism' && e.state === 1) {
      // A punto de disparar: el prisma se enciende
      fill.setColor(col('#a5f3fc'));
      fill.setAlphaf(0.2 + (t % 6 < 3 ? 0.12 : 0));
      c.drawCircle(ex, ey, 20, fill);
      fill.setAlphaf(1);
      ring(c, ex, ey, 16 + (t % 12) * 0.6, '#e0f2fe', 1.5);
    } else if (e.kind === 'shade') {
      fill.setColor(col('#a855f7'));
      fill.setAlphaf(0.18);
      c.drawCircle(ex, ey, 22, fill);
      fill.setAlphaf(1);
    } else if (e.kind === 'eel' && e.state === 2) {
      // Descarga eléctrica: no la pises
      fill.setColor(col('#fde047'));
      fill.setAlphaf(0.22 + (t % 4 < 2 ? 0.12 : 0));
      c.drawCircle(ex, ey, 24, fill);
      fill.setAlphaf(1);
      if (t % 3 === 0) bolt(c, ex - 18, ey - 10, ey + 10, t + e.idx, 1.5, '#fef08a', 0.9);
      if (t % 3 === 1) bolt(c, ex + 18, ey - 10, ey + 10, t + e.idx * 3, 1.5, '#fef08a', 0.9);
    } else if (e.kind === 'cuckoo' && e.state === 1 && w.timeFreeze <= 0) {
      fill.setColor(col('#fdba74'));
      fill.setAlphaf(0.16 + (t % 6 < 3 ? 0.1 : 0));
      c.drawCircle(ex, ey, 20, fill);
      fill.setAlphaf(1);
    } else if (e.kind === 'cymbal' && e.state > 0) {
      if (e.state === 1) {
        // Aviso: se abren y vibran
        ring(c, ex, ey, 30 + (t % 6), '#fde68a', 1.5);
      } else {
        fill.setColor(col('#fde047'));
        fill.setAlphaf(0.3);
        c.drawCircle(ex, ey, 64, fill);
        fill.setAlphaf(1);
        ring(c, ex, ey, 64, '#fef08a', 3);
      }
    } else if (e.kind === 'icicle' && e.state === 1) {
      // Carámbano a punto de caer: brillo de aviso
      ring(c, ex, ey + 8, 12 + (t % 6), '#e0f2fe', 1.5);
    } else if (e.kind === 'penguin' && e.state === 1 && t % 3 === 0) {
      fill.setColor(col('#e0f2fe'));
      fill.setAlphaf(0.5);
      c.drawCircle(ex - e.dir * 14, e.y + e.h - 2, 3, fill);
      fill.setAlphaf(1);
    } else if (e.kind === 'windup' && e.state === 1 && w.timeFreeze <= 0) {
      const lbl = 'zzz';
      if (font) text(c, font, lbl, ex + 8, e.y - 4 - (t % 30) * 0.3, '#fde68a', 0.34);
    } else if ((e.kind === 'storm_cloud' || e.kind === 'turret' || e.kind === 'chomper') && e.state === 1) {
      fill.setColor(col(e.kind === 'chomper' ? '#86efac' : e.kind === 'turret' ? '#fca5a5' : '#fde047'));
      fill.setAlphaf(0.18 + (t % 6 < 3 ? 0.1 : 0));
      c.drawCircle(ex, ey, e.kind === 'storm_cloud' ? 26 : 18, fill);
      fill.setAlphaf(1);
    }
  }

  if (w.realm === 'dreams') {
    // R-16: Zzz sobre los dormidos y el sueño que les queda; los despertadores
    // que suenan tiemblan con ondas
    for (const s of w.sleepers) {
      const e = w.enemies.find((en) => en.idx === s[0]);
      if (!e) continue;
      const ex = e.x + e.w / 2;
      const k = ((t + s[0] * 9) % 60) / 60;
      if (font) {
        text(c, font, 'z', ex + 8 + k * 6, e.y - 2 - k * 14, '#e0e7ff', 0.3 + k * 0.1);
        text(c, font, 'Z', ex + 14 + k * 4, e.y - 12 - k * 10, '#c7d2fe', 0.36);
      }
      if (s[3] < 120 && t % 10 < 5) arc(c, ex, e.y - 8, 5, '#fbbf24', 2, (s[3] / 120) * 360);
    }
    for (const e of w.enemies) {
      if (e.kind === 'alarm_clock' && e.state === 1 && !asleep.has(e.idx)) {
        const ex = e.x + e.w / 2;
        const ey = e.y + e.h / 2;
        ring(c, ex, ey, 14 + (t % 12) * 2, '#fde047', 1.5);
        ring(c, ex, ey, 6 + (t % 12) * 3, '#fef08a', 1);
      }
    }
    // Notas de la canción de cuna: corcheas rosadas que brillan
    for (const n of w.lullabies) {
      const [, nx, ny] = n;
      fill.setColor(col('#f9a8d4'));
      fill.setAlphaf(0.35);
      c.drawCircle(nx, ny, 10, fill);
      fill.setAlphaf(1);
      fill.setAntiAlias(true);
      fill.setColor(col('#f472b6'));
      c.drawOval(Skia.XYWHRect(nx - 5, ny + 1, 7, 5), fill);
      fill.setAntiAlias(false);
      rect(c, nx + 1, ny - 9, 1.5, 12, '#f472b6');
      rect(c, nx + 1, ny - 9, 5, 2, '#f472b6');
      circle(c, nx - 3, ny + 2, 1, '#fff1f2');
    }
  }

  if (w.timeFreeze > 0) {
    // Todo lo congelado lleva un halo de escarcha azul
    for (const e of w.enemies) {
      const ex = e.x + e.w / 2;
      const ey = e.y + e.h / 2;
      if (!inView(ex, ey, 40)) continue;
      fill.setColor(col('#bae6fd'));
      fill.setAlphaf(0.22);
      c.drawCircle(ex, ey, Math.max(e.w, e.h) * 0.75, fill);
      fill.setAlphaf(1);
      ring(c, ex, ey, Math.max(e.w, e.h) * 0.75, '#e0f2fe', 1.2);
    }
  }

  const g = w.guardian;
  if (g && g.active && !g.defeated) {
    const gx = g.x + g.w / 2;
    const flash = g.hurtTimer > 0 && Math.floor(t / 2) % 2 === 0;
    if (w.fury) {
      // 3.16: revancha: aura roja que late y chispas de furia que suben
      const gy = g.y + g.h / 2;
      const r0 = Math.max(g.w, g.h) * 0.62;
      for (let i = 0; i < 3; i++) {
        fill.setColor(col(i === 0 ? '#7f1d1d' : i === 1 ? '#dc2626' : '#f97316'));
        fill.setAlphaf(0.16 - i * 0.04);
        c.drawCircle(gx, gy, r0 + 10 - i * 6 + Math.sin(t * 0.2 + i) * 3, fill);
      }
      fill.setAlphaf(1);
      for (let i = 0; i < 6; i++) {
        const k = ((t * 1.6 + i * 23) % 60) / 60;
        const sx = gx + Math.sin(i * 2.1 + t * 0.05) * g.w * 0.45;
        const sy = g.y + g.h - k * (g.h + 24);
        fill.setColor(col(k < 0.5 ? '#fb923c' : '#ef4444'));
        fill.setAlphaf(1 - k);
        c.drawRect(Skia.XYWHRect(Math.round(sx), Math.round(sy), 3, 3), fill);
      }
      fill.setAlphaf(1);
    }
    // El Escarabajo (R-12) mira hacia donde camina o embiste; los demás, hacia ti
    const left = (g.kind === 'armored_beetle' || g.kind === 'wandering_comet' || g.kind === 'paper_monarch' || g.kind === 'hourglass_scorpion' || g.kind === 'powder_phoenix') && g.vx !== undefined && g.stun <= 0 ? (g.vx < 0 ? '_l' : '') : w.player.x + 10 < gx ? '_l' : '';
    if (g.kind === 'chroma_kraken') {
      const aura = g.neededColor === 1 ? '#3b82f6' : g.neededColor === 2 ? '#f97316' : '#22c55e';
      fill.setColor(col(aura));
      fill.setAlphaf(0.25);
      c.drawCircle(gx, g.y + g.h / 2, 46 + Math.sin(t * 0.15) * 4, fill);
      fill.setAlphaf(1);
      ring(c, gx, g.y + g.h / 2, 44 + Math.sin(t * 0.15) * 4, aura, 3);
    }
    if (g.kind === 'magnet_leviathan') {
      const polHex = g.polarity === 1 ? '#ef4444' : '#3b82f6';
      fill.setColor(col(polHex));
      fill.setAlphaf(0.22);
      c.drawCircle(gx, g.y + g.h / 2, 50, fill);
      fill.setAlphaf(1);
    }
    if (g.kind === 'clock_master') {
      const gy = g.y + g.h / 2;
      if (w.timeFreeze <= 0) {
        // Escudo del tiempo: 12 marcas doradas girando
        for (let i = 0; i < 12; i++) {
          const ang = t * 0.03 + (i / 12) * Math.PI * 2;
          const r2 = 58 + Math.sin(t * 0.1 + i) * 2;
          circle(c, gx + Math.cos(ang) * r2, gy + Math.sin(ang) * r2, i % 3 === 0 ? 4 : 2.2, '#fbbf24');
        }
        fill.setColor(col('#fde68a'));
        fill.setAlphaf(0.1 + Math.sin(t * 0.2) * 0.04);
        c.drawCircle(gx, gy, 58, fill);
        fill.setAlphaf(1);
      } else {
        // Congelado: escarcha y el tiempo que te queda para golpearlo
        fill.setColor(col('#bae6fd'));
        fill.setAlphaf(0.25);
        c.drawCircle(gx, gy, 50, fill);
        fill.setAlphaf(1);
        arc(c, gx, g.y - 16, 12, '#e0f2fe', 3, (w.timeFreeze / 210) * 360);
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.12 + i * 2.1;
          circle(c, gx + Math.cos(ang) * 26, g.y + 2 + Math.sin(ang) * 6, 3, '#e0f2fe');
        }
      }
    }
    if (g.kind === 'maestro') {
      const gy = g.y + g.h / 2;
      if (g.stun <= 0) {
        // Notas girando a su alrededor: está protegido
        for (let i = 0; i < 8; i++) {
          const ang = t * 0.04 + (i / 8) * Math.PI * 2;
          const nx = gx + Math.cos(ang) * 58;
          const ny = gy + Math.sin(ang) * 50;
          fill.setColor(col(i % 2 ? '#f9a8d4' : '#c4b5fd'));
          c.drawOval(Skia.XYWHRect(nx - 4, ny - 3, 8, 6), fill);
          c.drawRect(Skia.XYWHRect(nx + 3, ny - 12, 1.5, 12), fill);
        }
      } else {
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.12 + i * 2.1;
          circle(c, gx + Math.cos(ang) * 24, g.y + 2 + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, g.y - 16, 12, '#fde047', 3, Math.min(1, g.stun / 260) * 360);
      }
    }
    if (g.kind === 'yeti') {
      const gy = g.y + g.h / 2;
      if (g.stun <= 0) {
        // Armadura de escarcha: cristales de hielo girando y brillo frío
        fill.setColor(col('#bae6fd'));
        fill.setAlphaf(0.12 + Math.sin(t * 0.2) * 0.04);
        c.drawCircle(gx, gy, 46, fill);
        fill.setAlphaf(1);
        for (let i = 0; i < 6; i++) {
          const ang = t * 0.05 + (i / 6) * Math.PI * 2;
          const sx = gx + Math.cos(ang) * 44;
          const sy = gy + Math.sin(ang) * 38;
          stroke.setColor(col('#e0f2fe'));
          stroke.setStrokeWidth(1.5);
          c.drawLine(sx - 4, sy, sx + 4, sy, stroke);
          c.drawLine(sx, sy - 4, sx, sy + 4, stroke);
        }
      } else {
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.12 + i * 2.1;
          circle(c, gx + Math.cos(ang) * 24, g.y - 2 + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, g.y - 18, 12, '#fb923c', 3, Math.min(1, g.stun / 300) * 360);
      }
    }
    if (g.kind === 'magma_colossus') {
      const gy = g.y + g.h / 2;
      if (g.stun <= 0) {
        // Coraza de magma: resplandor y llamitas que suben del cuerpo
        fill.setColor(col('#ff7a12'));
        fill.setAlphaf(0.14 + Math.sin(t * 0.2) * 0.05);
        c.drawCircle(gx, gy, 48, fill);
        fill.setAlphaf(1);
        for (let i = 0; i < 5; i++) {
          const k = ((t + i * 11) % 40) / 40;
          circle(c, gx - 24 + i * 12, g.y + 10 - k * 30, 3 * (1 - k) + 0.8, i % 2 ? '#ffd34d' : '#ff7a12');
        }
        // En el aire es vulnerable a la Erupción: aviso parpadeante
        if (g.state === 1 && t % 10 < 5) ring(c, gx, g.y + g.h + 6, 20, '#fde047', 2);
      } else {
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.12 + i * 2.1;
          circle(c, gx + Math.cos(ang) * 24, g.y - 2 + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, g.y - 18, 12, '#ff7a12', 3, Math.min(1, g.stun / 210) * 360);
      }
    }
    if (g.kind === 'glass_harlequin') {
      const gy = g.y + g.h / 2;
      if (g.stun <= 0) {
        // Escudo de cristal: un halo prismático que gira
        const hues = ['#f87171', '#fbbf24', '#4ade80', '#60a5fa', '#c084fc'];
        fill.setColor(col('#c4b5fd'));
        fill.setAlphaf(0.12 + Math.sin(t * 0.15) * 0.04);
        c.drawCircle(gx, gy, 46, fill);
        fill.setAlphaf(1);
        for (let i = 0; i < 5; i++) {
          const ang = t * 0.05 + (i / 5) * Math.PI * 2;
          const px = gx + Math.cos(ang) * 40;
          const py = gy + Math.sin(ang) * 14;
          diamond(c, px, py, 4, hues[i]);
        }
        // Al apuntar (estado 2) un destello avisa de dónde sale el rayo
        if (g.state === 2 && t % 8 < 4) ring(c, gx + (left ? -30 : 30), gy, 9, '#a5f3fc', 2);
      } else {
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.12 + i * 2.1;
          circle(c, gx + Math.cos(ang) * 24, g.y - 2 + Math.sin(ang) * 6, 3, '#e0f2fe');
        }
        arc(c, gx, g.y - 18, 12, '#a5f3fc', 3, Math.min(1, g.stun / 220) * 360);
      }
    }
    if (g.kind === 'eclipse_owl') {
      const gy = g.y + g.h / 2;
      if (g.stun <= 0) {
        // Halo de eclipse: un anillo oscuro con corona dorada
        fill.setColor(col('#1e1b4b'));
        fill.setAlphaf(0.35);
        c.drawCircle(gx, gy, 44, fill);
        fill.setAlphaf(1);
        ring(c, gx, gy, 44 + Math.sin(t * 0.12) * 2, '#fbbf24', 1.5);
        // Antes de la picada clava la mirada: aviso
        if (g.state === 1 && t % 8 < 5) {
          ring(c, gx, gy, 30 + (t % 8) * 2, '#fde68a', 3);
        }
      } else {
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.12 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 26, g.y - 2 + Math.sin(ang) * 6, 3, '#fde68a');
        }
        arc(c, gx, g.y - 18, 12, '#fbbf24', 3, Math.min(1, g.stun / 170) * 360);
      }
    }
    if (g.kind === 'wandering_comet') {
      const gy = g.y + g.h / 2;
      if (g.stun > 0) {
        // Aturdido: estrellitas y el tiempo que le queda en el suelo (o en el techo)
        const top = g.polarity < 0;
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 26, (top ? g.y + g.h + 2 : g.y - 2) + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, top ? g.y + g.h + 18 : g.y - 18, 12, '#fde047', 3, Math.min(1, g.stun / 200) * 360);
      } else {
        // Encendido: un halo de fuego y chispas que se desprenden de la cola
        fill.setColor(col(g.phase === 2 ? '#f87171' : '#fdba74'));
        fill.setAlphaf(0.16 + (t % 8 < 4 ? 0.06 : 0));
        c.drawCircle(gx, gy, 32, fill);
        fill.setAlphaf(1);
        const back = (g.vx ?? 1) < 0 ? 1 : -1;
        for (let i = 0; i < 6; i++) {
          const k = ((t * 2 + i * 11) % 30) / 30;
          circle(c, gx + back * (22 + k * 44), gy + Math.sin(i * 2.3 + t * 0.1) * 12 * k, 2.5 * (1 - k) + 0.5, i % 2 ? '#fde047' : '#fb923c');
        }
        if (g.state === 1 && t % 6 < 3) ring(c, gx, gy, 30, '#fde047', 2);
        if (g.state === 2 && t % 8 < 5) text(c, font, '!', gx - 3, g.y - 10, '#ef4444', 0.9);
      }
    }
    if (g.kind === 'insomniac') {
      if (g.state === 4) {
        // Dormido: Zzz, la burbuja que crece y el sueño que le queda
        for (let i = 0; i < 3; i++) {
          const k = ((t + i * 20) % 60) / 60;
          text(c, font, 'Z', gx + 26 + k * 14, g.y - 4 - k * 26, '#e0e7ff', 0.4 + k * 0.25);
        }
        arc(c, gx, g.y - 18, 12, '#a5b4fc', 3, Math.min(1, g.stun / 260) * 360);
      } else if (g.state === 2) {
        // Bostezo: la boca abierta brilla (¡cántale ahora!)
        fill.setColor(col('#f9a8d4'));
        fill.setAlphaf(0.25 + (t % 10 < 5 ? 0.15 : 0));
        c.drawCircle(gx, g.y + g.h * 0.78, 20, fill);
        fill.setAlphaf(1);
        if (t % 12 < 7) text(c, font, '♪', gx - 6, g.y - 14, '#f472b6', 0.8);
      } else if (g.state === 1 && t % 6 < 3) {
        text(c, font, '!', gx - 3, g.y - 12, '#c4b5fd', 0.9);
      }
    }
    if (g.kind === 'hourglass_scorpion') {
      if (g.stun > 0) {
        // Atascado y aturdido: estrellitas, granitos de arena y su tiempo
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 30, g.y - 4 + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, g.y - 20, 12, '#fbbf24', 3, Math.min(1, g.stun / 230) * 360);
      } else if (g.state === 1 && t % 6 < 3) {
        // Se está por enterrar: prepara la arena (Y)
        text(c, font, '!', gx - 3, g.y - 12, '#ef4444', 0.9);
      }
    }
    if (g.kind === 'iron_express') {
      if (g.stun > 0) {
        // Volcado: estrellitas, vapor que escapa y el tiempo que le queda
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 34, g.y + 18 + Math.sin(ang) * 6, 3, '#fde047');
        }
        fill.setColor(col('#e2e8f0'));
        for (let i = 0; i < 4; i++) {
          const k = ((t + i * 11) % 44) / 44;
          fill.setAlphaf(0.55 * (1 - k));
          c.drawCircle(gx - 24 + i * 16, g.y + 18 - k * 30, 4 + k * 6, fill);
        }
        fill.setAlphaf(1);
        arc(c, gx, g.y, 12, '#38bdf8', 3, Math.min(1, g.stun / 200) * 360);
      } else if (g.state === 1) {
        // Embiste: chispas bajo las ruedas
        for (let i = 0; i < 4; i++) {
          const k = ((t * 2 + i * 7) % 20) / 20;
          fill.setColor(col(k < 0.5 ? '#fde047' : '#f97316'));
          fill.setAlphaf(1 - k);
          c.drawRect(Skia.XYWHRect(Math.round(gx - w.expressDir * (20 + k * 30) + i * 6 - 12), Math.round(g.y + g.h - 2 - k * 10), 2.5, 2.5), fill);
        }
        fill.setAlphaf(1);
      }
    }
    if (g.kind === 'bellshell_king') {
      if (g.stun > 0) {
        // Varado patas arriba: estrellitas, la panza que brilla y el tiempo que le queda
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 32, g.y + 6 + Math.sin(ang) * 6, 3, '#fde047');
        }
        stroke.setColor(col('#fde047'));
        stroke.setStrokeWidth(2);
        stroke.setAlphaf(t % 10 < 5 ? 1 : 0.5);
        c.drawOval(Skia.XYWHRect(gx - 6, g.y + 8, 36, 14), stroke);
        stroke.setAlphaf(1);
        arc(c, gx, g.y - 12, 12, '#2dd4bf', 3, Math.min(1, g.stun / 240) * 360);
      } else if (g.state === 2) {
        // Toca la campana: ondas que se abren
        for (let i = 0; i < 3; i++) {
          const k = ((t + i * 10) % 30) / 30;
          stroke.setColor(col('#fde68a'));
          stroke.setAlphaf(1 - k);
          stroke.setStrokeWidth(2);
          c.drawCircle(gx - 10, g.y + 20, 16 + k * 50, stroke);
        }
        stroke.setAlphaf(1);
      } else if (g.state === 0 && g.y + g.h * 0.5 > w.tideRow * TS) {
        // Nada: burbujas que suben (bajo el agua no se le puede pisar)
        fill.setColor(col('#e0f2fe'));
        for (let i = 0; i < 4; i++) {
          const k = ((t + i * 9) % 36) / 36;
          fill.setAlphaf(0.7 * (1 - k));
          c.drawCircle(gx - 20 + i * 12 + Math.sin(t * 0.2 + i) * 3, g.y - k * 40, 2 + (i % 2), fill);
        }
        fill.setAlphaf(1);
      }
    }
    if (g.kind === 'phantom_duke') {
      const gy = g.y + g.h / 2;
      if (g.state === 3) {
        // Solid with fright on the floor: stars and the time before he rises
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 20, g.y - 2 + Math.sin(ang) * 5, 3, '#fde047');
        }
        arc(c, gx, g.y - 16, 12, '#a78bfa', 3, Math.min(1, g.stun / 260) * 360);
      } else {
        // A cold ghostly glow; brighter when he is about to swoop
        fill.setColor(col('#a7f3d0'));
        fill.setAlphaf((g.state === 2 ? 0.06 : 0.12) + Math.sin(t * 0.12) * 0.03);
        c.drawCircle(gx, gy, 40, fill);
        fill.setAlphaf(1);
        if (g.state === 1 && t % 10 < 6) text(c, font, '!', gx - 3, g.y - 10, '#c4b5fd', 0.9);
      }
    }
    if (g.kind === 'royal_hornet') {
      if (g.state === 3) {
        // R-35: honey-gummed on the floor: dizzy stars and stun arc
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.16 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 22, g.y + 2 + Math.sin(ang) * 5, 3, '#fde047');
        }
        arc(c, gx, g.y - 10, 12, '#f59e0b', 3, Math.min(1, g.stun / 200) * 360);
      } else if (g.state === 1) {
        // About to dive
        if (t % 10 < 6) text(c, font, '!', gx - 3, g.y - 12, '#f87171', 0.9);
      } else if (g.state === 5) {
        // Its sting glows: a fan of stingers is coming
        const k = (t % 16) / 16;
        fill.setColor(col('#fde047'));
        fill.setAlphaf(0.2 + 0.4 * k);
        c.drawCircle(gx, g.y + g.h, 4 + k * 9, fill);
        fill.setAlphaf(1);
        if (t % 10 < 6) text(c, font, '!', gx - 3, g.y - 12, '#fde047', 0.9);
      }
      // Honey stuck to its wings
      for (let i = 0; i < w.hornetGum; i++) {
        circle(c, gx - 12 + i * 12, g.y + 8, 6, '#f59e0b');
        circle(c, gx - 14 + i * 12, g.y + 6, 2, '#fde68a');
        rect(c, gx - 13 + i * 12, g.y + 12, 3, 5 + ((t >> 3) + i) % 4, '#f59e0b');
      }
      // Its bees, all round it: smoke them out
      if (w.hornetBees) {
        for (let i = 0; i < 14; i++) {
          const a = t * 0.07 + (i / 14) * Math.PI * 2;
          const bx = gx + Math.cos(a) * (42 + (i % 3) * 5);
          const by = g.y + g.h / 2 + Math.sin(a * 1.3 + i) * 30;
          rect(c, bx - 3, by - 2, 6, 4, '#facc15');
          rect(c, bx - 1, by - 2, 2, 4, '#292524');
          rect(c, bx - 2, by - 4 - (t + i) % 2, 4, 2, '#f8fafc');
        }
      }
    }
    if (g.kind === 'steam_nautilus') {
      if (g.state === 3) {
        // R-36: flipped by a geyser plume: stars and stun arc
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.16 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 24, g.y + 4 + Math.sin(ang) * 5, 3, '#fde047');
        }
        arc(c, gx, g.y - 10, 12, '#38bdf8', 3, Math.min(1, g.stun / 200) * 360);
      } else if (g.state === 1 || g.state === 6) {
        // About to roll (red), or to spit foam (blue)
        if (t % 10 < 6) text(c, font, '!', gx - 3, g.y - 12, g.state === 1 ? '#f87171' : '#38bdf8', 0.9);
        if (g.state === 6) ring(c, gx, g.y + g.h / 2, 30 + (t % 16), '#a5f3fc', 2);
      } else if (g.state === 7) {
        // Coral on its way to the vents
        for (let i = 0; i < 4; i++) {
          const ang = t * 0.2 + i * 1.57;
          diamond(c, gx + Math.cos(ang) * 40, g.y + g.h / 2 + Math.sin(ang) * 26, 5, '#f472b6');
        }
      } else if (g.state === 2) {
        // Rolling: streaks round the shell
        for (let i = 0; i < 3; i++) arc(c, gx, g.y + g.h / 2, 34 + i * 4, i % 2 ? '#e0f2fe' : '#67e8f9', 2, 70);
      }
    }
    if (g.kind === 'prism_gargoyle') {
      if (g.state === 3) {
        // R-37: prism shield shattered: dizzy stars and stun arc
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.16 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 24, g.y + 2 + Math.sin(ang) * 5, 3, '#fde047');
        }
        arc(c, gx, g.y - 12, 12, '#c084fc', 3, Math.min(1, g.stun / 210) * 360);
      } else {
        // One halo per shield layer in the color to match, with the mark of
        // that glass hanging below. White while it reforms; it flickers when
        // the color is about to change
        const sh = w.gargoyleColor === 2 ? '#10b981' : w.gargoyleColor === 3 ? '#3b82f6' : '#f43f5e';
        const cy = g.y + g.h / 2;
        if (g.state === 4) {
          if (t % 8 < 5) ring(c, gx, cy, 40, '#e2e8f0', 2);
        } else {
          const blink = w.gargoyleFlicker && t % 8 < 4;
          for (let k = 0; k < w.gargoyleLayers; k++) ring(c, gx, cy, 42 + k * 8 + Math.sin(t * 0.18) * 3, blink ? '#ffffff' : sh, 3);
          lensMark(c, gx, cy + 42 + w.gargoyleLayers * 4, 10, w.gargoyleColor, blink ? '#ffffff' : sh, '#ffffff');
          if ((g.state === 1 || g.state === 2) && t % 8 < 5) text(c, font, '!', gx + 50, cy + 6, '#fde047', 1);
        }
      }
    }
    if (g.kind === 'king_tangle' || g.kind === 'grand_franker' || g.kind === 'bonehorn') drawBeyondFoe(c, font, w, g, t);
    if (g.kind === 'grand_alembic') {
      if (g.state === 3) {
        // R-38: foaming over dizzy: emerald bubbles, stars and stun arc
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.16 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 24, g.y + 2 + Math.sin(ang) * 5, 3, '#4ade80');
        }
        arc(c, gx, g.y - 12, 12, '#4ade80', 3, Math.min(1, g.stun / 210) * 360);
      } else if (g.state === 5) {
        // The lid rattles: get ready
        for (const side of [-1, 1]) circle(c, gx + side * (12 + (t % 8)), g.y - 2 - (t % 8), 3, '#e2e8f0');
        if (t % 8 < 5) text(c, font, '!', gx - 3, g.y - 14, '#fde047', 1);
      } else if (g.state === 1) {
        // Open: an arrow into its mouth
        const ay = g.y - 26 + Math.sin(t * 0.25) * 4;
        rect(c, gx - 2, ay - 8, 4, 8, '#4ade80');
        for (let k = 0; k < 6; k++) rect(c, gx - 6 + k, ay + k, 12 - k * 2, 1, '#4ade80');
      }
      // The flasks it still takes
      if (g.state !== 3 && g.state !== 4) for (let k = 0; k < w.alembicRoom; k++) circle(c, gx + (k - (w.alembicRoom - 1) / 2) * 14, g.y + g.h + 8, 4, '#4ade80');
    }
    if (g.kind === 'thunder_rhino') {
      if (g.state === 3) {
        // R-34: dizzy under the log: stars, and the time it stays so
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.16 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 22, g.y + 2 + Math.sin(ang) * 5, 3, '#fde047');
        }
        arc(c, gx, g.y - 10, 12, '#facc15', 3, Math.min(1, g.stun / 200) * 360);
      } else if (g.state === 1) {
        // Pawing: dust kicks up, then the charge
        for (let i = 0; i < 3; i++) circle(c, gx - w.rhinoDir * 30 - i * 6, g.y + g.h - 4 - ((t + i * 5) % 12), 3, '#d6a35c');
        if (t % 10 < 6) text(c, font, '!', gx - 3, g.y - 12, '#f87171', 0.9);
      } else if (g.state === 4) {
        // Rearing up: sparks climb round its horn before the thunder
        const hx = gx + w.rhinoDir * 32;
        for (let i = 0; i < 4; i++) diamond(c, hx + Math.sin(t * 0.4 + i * 1.7) * 9, g.y + 14 - ((t * 1.5 + i * 8) % 30), 3, i % 2 ? '#fde047' : '#93c5fd');
        if (t % 10 < 6) text(c, font, '!', gx - 3, g.y - 12, '#fde047', 0.9);
      } else if (g.state === 5) {
        // Galloping off after a stomp: only dust, no danger
        for (let i = 0; i < 3; i++) circle(c, gx - w.rhinoDir * 32 - i * 8, g.y + g.h - 3 - ((t + i * 4) % 9), 3, '#d6a35c');
      }
    }
    if (g.kind === 'brass_colossus' && g.state === 3) {
      // R-33: dazed: stars round its dented head, and the time it stays so
      for (let i = 0; i < 3; i++) {
        const ang = t * 0.16 + i * 2.1;
        diamond(c, gx + Math.cos(ang) * 22, g.y + 6 + Math.sin(ang) * 5, 3, '#fde047');
      }
      arc(c, gx, g.y - 8, 12, '#fb923c', 3, Math.min(1, g.stun / 220) * 360);
    } else if (g.kind === 'brass_colossus' && g.state === 1 && t % 10 < 6) {
      text(c, font, '!', gx - 3, g.y - 12, '#f87171', 0.9);
    }
    if (g.kind === 'grand_marionette') {
      // R-32: its strings run up into the flies; slack and wavy while it
      // slumps (with the time before it's pulled back up), taut otherwise
      stroke.setColor(col('#e5e7eb'));
      stroke.setStrokeWidth(1);
      stroke.setAlphaf(0.7);
      const top = Math.max(w.cameraY - 10, g.y - 9 * TS);
      for (const dx of [-26, -8, 8, 26]) {
        const hx = gx + dx;
        const hy = g.y + (Math.abs(dx) > 10 ? 30 : 4);
        if (g.state === 3) {
          let px = hx;
          let py = top;
          for (let k = 1; k <= 8; k++) {
            const ny = top + ((hy - top) * k) / 8;
            const nx = hx + Math.sin(k * 1.3 + t * 0.05 + dx) * 7;
            c.drawLine(px, py, nx, ny, stroke);
            px = nx;
            py = ny;
          }
        } else {
          c.drawLine(hx, top, hx, hy, stroke);
        }
      }
      stroke.setAlphaf(1);
      if (g.state === 3) {
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 22, g.y + 30 + Math.sin(ang) * 5, 3, '#c4b5fd');
        }
        arc(c, gx, g.y + 20, 12, '#a78bfa', 3, Math.min(1, g.stun / 210) * 360);
      } else if (g.state === 1 && t % 10 < 6) {
        text(c, font, '!', gx - 3, g.y - 12, '#f87171', 0.9);
      }
    }
    if (g.kind === 'tempest_kite') {
      if (g.state === 3) {
        // Grounded: stars, and the time before it takes off again
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 30, g.y + 10 + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, g.y - 4, 12, '#7dd3fc', 3, Math.min(1, g.stun / 240) * 360);
      } else if (g.state === 1 && t % 10 < 6) {
        text(c, font, '!', gx - 3, g.y - 12, '#f87171', 0.9);
      }
    }
    if (g.kind === 'eon_sphinx') {
      if (g.state === 3) {
        // Stuck in the pit: stars and the time before it leaps out
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 26, g.y - 4 + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, g.y - 20, 12, '#fbbf24', 3, Math.min(1, g.stun / 260) * 360);
      } else {
        if (g.state === 1 && t % 10 < 6) text(c, font, '!', gx - 3, g.y - 12, '#fbbf24', 0.9);
        // While it prowls over the plank bridge, the planks glow: age them!
        const onBridge = g.state === 0 && gx > 238 * TS && gx < 244 * TS;
        if (onBridge && w.tiles[66 * w.cols + 240] === T.PLANKS) {
          stroke.setColor(col('#fbbf24'));
          stroke.setStrokeWidth(2);
          stroke.setAlphaf(t % 16 < 8 ? 1 : 0.4);
          c.drawRect(Skia.XYWHRect(238 * TS, 66 * TS, 6 * TS, 10), stroke);
          stroke.setAlphaf(1);
        }
      }
    }
    if (g.kind === 'jade_mantis') {
      const dir = w.mantisDir < 0 ? -1 : 1;
      if (g.state === 3) {
        // On its back: stars and the time left before it gets up
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + dir * 26 + Math.cos(ang) * 18, g.y + 2 + Math.sin(ang) * 5, 3, '#fde047');
        }
        arc(c, gx, g.y - 14, 12, '#22c55e', 3, Math.min(1, g.stun / 240) * 360);
      } else if (g.state === 1) {
        // Scythes raised: a glint warns of the slash
        const k = (t % 8) / 8;
        diamond(c, gx + dir * 26, g.y + 6, 3 + k * 4, '#f0fdf4');
      }
      if (g.state === 2 && mantisSlash.state !== 2) mantisSlash.start = t;
      mantisSlash.state = g.state;
      if (g.state === 2 && t - mantisSlash.start < 10) {
        // The slash: a green crescent in front of it
        stroke.setColor(col('#bbf7d0'));
        stroke.setAlphaf(1 - (t - mantisSlash.start) / 10);
        stroke.setStrokeWidth(4);
        stroke.setAntiAlias(true);
        const sx = gx + dir * 40;
        const path = Skia.PathBuilder.Make();
        path.moveTo(sx - dir * 6, g.y + 4);
        path.quadTo(sx + dir * 46, g.y + g.h * 0.45, sx - dir * 6, g.y + g.h - 6);
        c.drawPath(path.build(), stroke);
        stroke.setAlphaf(1);
      }
    }
    if (g.kind === 'gingerbread_golem') {
      if (g.state === 3) {
        // Flat on its back: stars and the time left before it gets up
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + w.golemDir * 34 + Math.cos(ang) * 22, g.y + 2 + Math.sin(ang) * 5, 3, '#fde047');
        }
        arc(c, gx, g.y - 14, 12, '#f472b6', 3, Math.min(1, g.stun / 240) * 360);
      } else if (g.state === 1) {
        // The lifted foot shakes: a warning to jump
        const k = (t % 10) / 10;
        stroke.setColor(col('#fde68a'));
        stroke.setAlphaf(0.8 * (1 - k));
        stroke.setStrokeWidth(2);
        c.drawCircle(gx, g.y + g.h - 4, 10 + k * 20, stroke);
        stroke.setAlphaf(1);
      }
      if (g.state === 2 && golemStomp.state !== 2) golemStomp.start = t;
      golemStomp.state = g.state;
      if (g.state === 2 && t - golemStomp.start < 22) {
        // The stomp: a shockwave runs along the floor to both sides
        const k = (t - golemStomp.start) / 22;
        for (const dir of [-1, 1]) {
          for (let i = 0; i < 4; i++) {
            const x = gx + dir * (20 + k * 190 - i * 9);
            fill.setColor(col(i % 2 ? '#f8fafc' : '#fbcfe8'));
            fill.setAlphaf(0.85 * (1 - k) * (1 - i * 0.2));
            c.drawRect(Skia.XYWHRect(Math.round(x - 3), Math.round(g.y + g.h - 8 - (3 - i) * 2), 6, 8 + (3 - i) * 2), fill);
          }
        }
        fill.setAlphaf(1);
      }
    }
    if (g.kind === 'elder_stag') {
      if (g.stun > 0 || g.state === 3) {
        // Caído sobre el hielo: estrellitas y el tiempo que le queda
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 30, g.y + 10 + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, g.y - 6, 12, '#a3e635', 3, Math.min(1, g.stun / 230) * 360);
      } else if (g.state === 2) {
        // Resbala: esquirlas de hielo bajo las pezuñas
        for (let i = 0; i < 5; i++) {
          const k = ((t * 2 + i * 7) % 18) / 18;
          fill.setColor(col(i % 2 ? '#e0f2fe' : '#bae6fd'));
          fill.setAlphaf(1 - k);
          c.drawRect(Skia.XYWHRect(Math.round(gx - w.stagDir * (18 + k * 34) + i * 5 - 10), Math.round(g.y + g.h - 3 - k * 12), 3, 3), fill);
        }
        fill.setAlphaf(1);
      } else if (g.state === 1) {
        // Embiste: polvo y hojas que levanta
        for (let i = 0; i < 4; i++) {
          const k = ((t + i * 9) % 26) / 26;
          fill.setColor(col('#a8a29e'));
          fill.setAlphaf(0.6 * (1 - k));
          c.drawCircle(gx - w.stagDir * (26 + k * 28), g.y + g.h - 6 - k * 14, 4 + k * 5, fill);
        }
        fill.setAlphaf(1);
      } else if (g.state === 4) {
        // Brama: el aliento y ondas que cambian la estación
        for (let i = 0; i < 3; i++) {
          const k = ((t + i * 10) % 30) / 30;
          stroke.setColor(col('#fde68a'));
          stroke.setAlphaf(1 - k);
          stroke.setStrokeWidth(2);
          c.drawCircle(gx + w.stagDir * 30, g.y + 18, 12 + k * 60, stroke);
        }
        stroke.setAlphaf(1);
      }
    }
    if (g.kind === 'powder_phoenix') {
      if (g.stun > 0) {
        // Derribado en el suelo: estrellitas, humo y el tiempo que le queda
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 26, g.y + 8 + Math.sin(ang) * 6, 3, '#fde047');
        }
        fill.setColor(col('#64748b'));
        for (let i = 0; i < 3; i++) {
          const k = ((t + i * 13) % 40) / 40;
          fill.setAlphaf(0.5 * (1 - k));
          c.drawCircle(gx - 10 + i * 10, g.y + 10 - k * 26, 4 + k * 5, fill);
        }
        fill.setAlphaf(1);
        arc(c, gx, g.y - 10, 12, '#fb923c', 3, Math.min(1, g.stun / 230) * 360);
      } else if (g.state === 0) {
        // Posado: un aro marca el mortero de su torre (enciende su mecha)
        const k = (t % 40) / 40;
        stroke.setColor(col('#fde047'));
        stroke.setStrokeWidth(2);
        stroke.setAlphaf(0.8 * (1 - k));
        c.drawCircle(gx, g.y + g.h + 16, 10 + k * 14, stroke);
        stroke.setAlphaf(1);
        if (g.phase === 2 && t % 70 > 50) ring(c, gx, g.y + g.h / 2, 30, '#fb923c', 2);
      } else if (g.state === 2 && t % 6 < 3) {
        text(c, font, '!', gx - 3, g.y - 10, '#ef4444', 0.9);
      }
      if (g.state === 1 || g.state === 2) {
        // Estela de chispas al volar
        for (let i = 0; i < 6; i++) {
          const k = ((t * 2 + i * 7) % 30) / 30;
          fill.setColor(col(i % 2 ? '#facc15' : '#fb923c'));
          fill.setAlphaf(1 - k);
          c.drawRect(Skia.XYWHRect(gx - (g.vx ?? 1) * (20 + k * 30) + Math.sin(i * 2.3) * 8, g.y + g.h / 2 + k * 18, 3, 3), fill);
        }
        fill.setAlphaf(1);
      }
    }
    if (g.kind === 'paper_monarch') {
      if (g.stun > 0) {
        // Arrugada en el suelo: estrellitas y el tiempo que le queda
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 28, g.y - 2 + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, g.y - 18, 12, '#fde047', 3, Math.min(1, g.stun / 220) * 360);
      } else {
        if (g.state === 1 && t % 6 < 3) text(c, font, '!', gx - 3, g.y - 10, '#ef4444', 0.9);
        if (g.state === 2) {
          // Vuelo rasante: rayas de viento detrás
          const back = (g.vx ?? 1) < 0 ? 1 : -1;
          stroke.setColor(col('#ffffff'));
          stroke.setStrokeWidth(2);
          for (let i = 0; i < 4; i++) {
            const k = ((t * 3 + i * 9) % 24) / 24;
            stroke.setAlphaf(0.7 * (1 - k));
            const yy = g.y + 6 + i * 8;
            c.drawLine(gx + back * (30 + k * 30), yy, gx + back * (46 + k * 40), yy, stroke);
          }
          stroke.setAlphaf(1);
        }
      }
    }
    if (g.kind === 'armored_beetle') {
      if (g.stun > 0) {
        // Panza arriba: estrellitas y el tiempo que le queda volteado
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.14 + i * 2.1;
          diamond(c, gx + Math.cos(ang) * 28, g.y - 2 + Math.sin(ang) * 6, 3, '#fde047');
        }
        arc(c, gx, g.y - 18, 12, '#fde047', 3, Math.min(1, g.stun / 180) * 360);
      } else if (g.state === 1) {
        // Escarba antes de embestir: polvo y un aviso
        const dir = (g.vx ?? 0) < 0 ? -1 : 1;
        for (let i = 0; i < 3; i++) {
          fill.setColor(col('#d6c7a1'));
          fill.setAlphaf(0.6 - i * 0.15);
          c.drawCircle(gx - dir * (24 + i * 8) + ((t + i * 3) % 6), g.y + g.h - 4 - i * 3, 5 - i, fill);
        }
        fill.setAlphaf(1);
        if (t % 8 < 5) text(c, font, '!', gx - 3, g.y - 8, '#ef4444', 0.9);
      } else if (g.state === 2) {
        // Embestida: líneas de velocidad
        const dir = (g.vx ?? 0) < 0 ? -1 : 1;
        stroke.setColor(col('#ffffff'));
        stroke.setStrokeWidth(2);
        stroke.setAlphaf(0.7);
        for (let i = 0; i < 4; i++) {
          const yy = g.y + 8 + i * 9;
          const x0 = gx - dir * (34 + ((t * 5 + i * 13) % 20));
          c.drawLine(x0, yy, x0 - dir * 18, yy, stroke);
        }
        stroke.setAlphaf(1);
      }
    }
    if (g.kind === 'foam_whale') {
      const gy = g.y + g.h / 2;
      // Espuma que gotea de la panza mientras nada en lo alto
      if (g.state === 0) {
        for (let i = 0; i < 4; i++) {
          const k = ((t + i * 13) % 36) / 36;
          circle(c, gx - 30 + i * 20, g.y + g.h - 4 + k * 22, 3.5 * (1 - k) + 1, '#f0f9ff');
        }
      }
      // Se sacude antes de picar: aviso
      if (g.state === 1) {
        ring(c, gx, gy, 54 + (t % 8), '#1e3a8a', 4);
        ring(c, gx, gy, 54 + (t % 8), '#ffffff', 2);
      }
    }
    if (g.kind === 'storm_titan') {
      const gy = g.y + g.h / 2;
      if (g.stun <= 0) {
        // Escudo de trueno: anillo chisporroteante
        fill.setColor(col('#a5f3fc'));
        fill.setAlphaf(0.14 + Math.sin(t * 0.3) * 0.05);
        c.drawCircle(gx, gy, 54, fill);
        fill.setAlphaf(1);
        ring(c, gx, gy, 52 + Math.sin(t * 0.25) * 2, '#67e8f9', 2);
        if (t % 5 < 2) bolt(c, gx - 52, gy - 10, gy + 30, t, 1.5, '#e0f2fe', 0.8);
        if (t % 7 < 2) bolt(c, gx + 52, gy - 30, gy + 10, t + 9, 1.5, '#e0f2fe', 0.8);
      } else {
        // Aturdido: estrellitas girando sobre la cabeza
        for (let i = 0; i < 3; i++) {
          const ang = t * 0.12 + i * 2.1;
          circle(c, gx + Math.cos(ang) * 24, g.y + 4 + Math.sin(ang) * 6, 3, '#fde047');
        }
        const k = Math.min(1, g.stun / 60);
        arc(c, gx, g.y - 14, 10, '#fde047', 3, k * 360);
      }
    }
    if (!flash) {
      const name =
        g.kind === 'king_mole'
          ? `b_king_mole0${left}`
          : g.kind === 'chroma_kraken'
            ? `b_kraken${Math.floor(t / 16) % 2}${left}`
            : g.kind === 'storm_titan'
              ? `b_titan${g.stun > 0 ? 1 : 0}${left}`
              : g.kind === 'clock_master'
                ? `b_clock_master${w.timeFreeze > 0 ? 1 : 0}${left}`
                : g.kind === 'maestro'
                  ? `b_maestro${g.stun > 0 ? 1 : 0}${left}`
                  : g.kind === 'yeti'
                    ? `b_yeti${g.stun > 0 ? 1 : 0}${left}`
                    : g.kind === 'magma_colossus'
                      ? `b_magma_colossus${g.stun > 0 ? 1 : 0}${left}`
                      : g.kind === 'glass_harlequin'
                        ? `b_glass_harlequin${g.stun > 0 ? 1 : 0}${left}`
                        : g.kind === 'foam_whale'
                          ? `b_foam_whale${g.state === 1 || g.state === 2 ? 1 : 0}${left}`
                          : g.kind === 'eclipse_owl'
                            ? `b_eclipse_owl${g.stun > 0 ? 1 : g.state === 2 || g.state === 6 ? 2 : 0}${left}`
                            : g.kind === 'armored_beetle'
                              ? `b_armored_beetle${g.stun > 0 ? 3 : g.state === 2 || g.state === 1 ? 2 : Math.floor(t / 8) % 2}${left}`
                              : g.kind === 'wandering_comet'
                                ? `b_wandering_comet${g.stun > 0 ? (g.polarity < 0 ? 3 : 2) : Math.floor(t / 5) % 2}${left}`
                                : g.kind === 'paper_monarch'
                                  ? `b_paper_monarch${g.stun > 0 ? 3 : g.state === 2 ? 2 : Math.floor(t / 7) % 2}${left}`
                                  : g.kind === 'insomniac'
                                    ? `b_insomniac${g.state === 4 ? 3 : g.state === 2 ? 2 : Math.floor(t / 20) % 2}${left}`
                                  : g.kind === 'hourglass_scorpion'
                                    ? `b_hourglass_scorpion${g.stun > 0 ? 3 : g.state === 3 ? 2 : Math.floor(t / 9) % 2}${left}`
                                    : g.kind === 'powder_phoenix'
                                    ? `b_powder_phoenix${g.state >= 3 ? 3 : g.state === 1 || g.state === 2 ? 2 : Math.floor(t / 12) % 2}${left}`
                                    : g.kind === 'iron_express'
                                    ? `b_iron_express${g.state === 4 ? 3 : g.state === 1 || g.state === 3 ? 2 : Math.floor(t / 14) % 2}${w.expressDir < 0 ? '_l' : ''}`
                                    : g.kind === 'bellshell_king'
                                    ? `b_bellshell_king${g.stun > 0 || g.state === 1 ? 2 : g.state === 2 ? 3 : Math.floor(t / 12) % 2}${w.kingDir < 0 ? '_l' : ''}`
                                    : g.kind === 'elder_stag'
                                    ? `b_elder_stag${g.stun > 0 || g.state === 3 ? 2 : g.state === 4 ? 3 : g.state === 1 || g.state === 5 ? 1 : Math.floor(t / 20) % 2}${w.stagDir < 0 ? '_l' : ''}`
                                    : g.kind === 'gingerbread_golem'
                                    ? `b_golem${g.state === 3 ? 3 : g.state === 1 ? 2 : g.state === 0 ? Math.floor(t / 16) % 2 : 0}${w.golemDir < 0 ? '_l' : ''}`
                                    : g.kind === 'jade_mantis'
                                    ? `b_mantis${g.state === 3 ? 4 : g.state === 2 ? 3 : g.state === 1 ? 2 : g.state === 0 ? Math.floor(t / 12) % 2 : 0}${w.mantisDir < 0 ? '_l' : ''}`
                                    : g.kind === 'phantom_duke'
                                    ? `b_duke${g.state === 3 ? 3 : g.state === 1 ? 2 : Math.floor(t / 16) % 2}${w.dukeDir < 0 ? '_l' : ''}`
                                    : g.kind === 'eon_sphinx'
                                    ? `b_sphinx${g.state === 3 ? 4 : g.state === 1 ? 2 : g.state === 2 || g.state === 4 ? 3 : Math.floor(t / 14) % 2}${w.sphinxDir < 0 ? '_l' : ''}`
                                    : g.kind === 'dreaming_set'
                                    ? `b_dreaming_set${g.hurtTimer > 0 ? 3 : g.state === 1 ? 2 : Math.floor(t / 10) % 2}${w.setDir < 0 ? '_l' : ''}`
                                    : g.kind === 'old_flicker'
                                    ? `b_old_flicker${g.hurtTimer > 0 ? 4 : g.state === 3 || g.state === 4 ? 3 : g.state === 1 || g.state === 2 ? 2 : Math.floor(t / 7) % 9 === 0 ? 1 : 0}${w.flickerDir < 0 ? '_l' : ''}`
                                    : g.kind === 'fragmented_sprite'
                                    ? `b_fragmented_sprite${g.hurtTimer > 0 ? 3 : w.clipboard === 4 ? 2 : Math.floor(t / 9) % 3 === 0 ? 1 : 0}${(g.vx ?? 1) < 0 ? '_l' : ''}`
                                    : g.kind === 'marble_bust'
                                    ? `b_marble_bust${g.hurtTimer > 0 ? 3 : g.state === 1 || g.state === 2 ? 2 : Math.floor(Math.abs(g.x) / 9) % 2}${(g.vx ?? 1) < 0 ? '_l' : ''}`
                                    : g.kind === 'grand_puff'
                                    ? `b_grand_puff${g.hurtTimer > 0 || g.state === 4 ? 4 : g.state === 1 ? 1 : g.state === 2 ? 2 : g.state === 3 ? 3 : g.state === 5 ? 5 : 0}${w.puffFace < 0 ? '_l' : ''}`
                                    : g.kind === 'jackpot_warden'
                                    ? `b_jackpot_warden${g.hurtTimer > 0 ? 2 : w.warden && w.warden.relight > 0 ? 3 : Math.floor(t / 12) % 2}${w.player.x + w.player.w / 2 < gx ? '_l' : ''}`
                                    : g.kind === 'royal_hornet'
                                    ? `b_royal_hornet${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 || g.state === 2 || g.state === 5 ? 2 : Math.floor(t / 6) % 2}${w.hornetDir < 0 ? '_l' : ''}`
                                    : g.kind === 'steam_nautilus'
                                    ? `b_steam_nautilus${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 || g.state === 2 || g.state >= 6 ? 2 : Math.floor(t / 12) % 2}${w.nautilusDir < 0 ? '_l' : ''}`
                                    : g.kind === 'prism_gargoyle'
                                    ? `b_prism_gargoyle${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 || g.state === 2 ? 2 : Math.floor(t / 10) % 2}${w.gargoyleDir < 0 ? '_l' : ''}`
                                    : g.kind === 'grand_alembic'
                                    ? `b_grand_alembic${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 ? 2 : Math.floor(t / 12) % 2}${w.alembicDir < 0 ? '_l' : ''}`
                                    : g.kind === 'king_tangle'
                                    ? `b_king_tangle${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 ? 2 : g.state === 6 || g.state === 5 ? Math.floor(t / 4) % 2 : 0}${w.tangleDir < 0 ? '_l' : ''}`
                                    : g.kind === 'grand_franker'
                                    ? `b_grand_franker${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 || g.state === 2 ? 2 : Math.floor(t / 9) % 2}`
                                    : g.kind === 'bonehorn'
                                    ? `b_bonehorn${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 || g.state === 2 || g.state === 5 ? 2 : Math.floor(t / 12) % 2}${w.boneDir < 0 ? '_l' : ''}`
                                    : g.kind === 'thunder_rhino'
                                    ? `b_thunder_rhino${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 || g.state === 4 ? 2 : Math.floor(t / (g.state === 2 || g.state === 5 ? 4 : 12)) % 2}${w.rhinoDir < 0 ? '_l' : ''}`
                                    : g.kind === 'brass_colossus'
                                    ? `b_brass_colossus${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 ? 2 : Math.floor(t / 16) % 2}${w.colossusDir < 0 ? '_l' : ''}`
                                    : g.kind === 'grand_marionette'
                                    ? `b_grand_marionette${g.hurtTimer > 0 ? 4 : g.state === 3 ? 3 : g.state === 1 || g.state === 2 ? 2 : Math.floor(t / 14) % 2}${w.puppetDir < 0 ? '_l' : ''}`
                                    : g.kind === 'tempest_kite'
                                    ? `b_kite${g.state === 3 || g.state === 5 ? 4 : g.state === 1 ? 2 : g.state === 2 ? 3 : Math.floor(t / 12) % 2}${w.kiteDir < 0 ? '_l' : ''}`
                                    : 'b_leviathan0';
      if (g.kind === 'king_mole') {
        batch.flush(c);
        drawMole(c, batch, g, name, t);
      } else if (g.kind === 'magnet_leviathan') {
        c.save();
        c.translate(gx, g.y + g.h / 2);
        // It spins on the spot before the ring, and rolls along the ground
        const turn = g.state === 1 ? t * 14 : g.state === 3 ? g.x * 1.6 : g.state === 4 ? 12 * Math.sin(t * 0.2) : t * 2;
        c.rotate(turn % 360, 0, 0);
        batch.center(name, 0, 0);
        batch.flush(c);
        c.restore();
        const polHex = g.polarity === 1 ? '#ef4444' : '#3b82f6';
        circle(c, gx, g.y + g.h / 2, 11, polHex);
        circle(c, gx - 3, g.y + g.h / 2 - 3, 4, '#ffffff');
      } else if (g.kind === 'dreaming_set' && w.eyesClosed) {
        // R-25: the Set only exists in the waking world; in the dream it is a
        // faint picture you can't touch
        batch.flush(c);
        ghostLayer.setAlphaf(0.3);
        c.saveLayer(ghostLayer);
        batch.foot(name, gx, g.y + g.h + 4);
        batch.flush(c);
        c.restore();
      } else if (g.kind === 'phantom_duke' && g.state !== 3) {
        // R-23: the Duke is a ghost: see-through, and barely visible while
        // he hides inside a haunted pillar
        batch.flush(c);
        ghostLayer.setAlphaf(g.state === 2 ? 0.28 : 0.78);
        c.saveLayer(ghostLayer);
        batch.foot(name, gx, g.y + g.h + 4 + Math.sin(t * 0.08) * 2);
        batch.flush(c);
        c.restore();
      } else if (g.kind === 'hourglass_scorpion' && g.state === 2) {
        // R-15: bajo la arena sólo se ve el montículo que avanza
        drawScorpionMound(c, gx, Math.floor((g.y - 4) / TS) * TS, t);
      } else if (g.kind === 'hourglass_scorpion' && g.state === 1) {
        // Se entierra: se recorta lo que ya quedó bajo la arena
        const floorY = Math.floor((g.y + g.h - 1) / TS) * TS + (g.y + g.h >= 80 * TS ? 0 : TS);
        c.save();
        c.clipRect(Skia.XYWHRect(gx - 90, g.y - 90, 180, Math.max(0, Math.min(80 * TS, floorY) - (g.y - 90))), 1, true);
        batch.foot(name, gx, g.y + g.h + 4);
        batch.flush(c);
        c.restore();
      } else {
        batch.foot(name, gx, g.y + g.h + 4);
      }
    }
    batch.flush(c);
    drawElderSigns(c, g, t);
    if (g.kind === 'jackpot_warden' && w.warden && !g.defeated) {
      // R-30: its three chest targets (lit, or dimmed by a steel ball) and
      // the sliding shield in front of them; while they are all dim a ring
      // counts down to when they light again
      fill.setAntiAlias(true);
      for (const tg of w.warden.targets) {
        if (tg.lit) {
          fill.setColor(col('#facc15'));
          fill.setAlphaf(0.3 + 0.15 * Math.sin(t * 0.2 + tg.x));
          c.drawCircle(tg.x, tg.y, 17, fill);
          fill.setAlphaf(1);
        }
        circle(c, tg.x, tg.y, 11, tg.lit ? '#facc15' : '#334155');
        circle(c, tg.x, tg.y, 6, tg.lit ? '#fef9c3' : '#1e293b');
        if (tg.lit) circle(c, tg.x, tg.y, 2.5, '#ef4444');
      }
      const ty = w.warden.targets.length ? w.warden.targets[0].y : g.y + g.h - 16;
      fill.setColor(col('#22d3ee'));
      fill.setAlphaf(0.45);
      c.drawRect(Skia.XYWHRect(w.warden.shield - 22, ty - 16, 44, 32), fill);
      fill.setAlphaf(1);
      rect(c, w.warden.shield - 22, ty - 16, 44, 3, '#a5f3fc');
      rect(c, w.warden.shield - 22, ty + 13, 44, 3, '#0e7490');
      rect(c, w.warden.shield - 22, ty - 16, 3, 32, '#cbd5e1');
      rect(c, w.warden.shield + 19, ty - 16, 3, 32, '#cbd5e1');
      if (w.warden.relight > 0) arc(c, gx, g.y + 30, 18, '#facc15', 2.5, (w.warden.relight / 90) * 360);
      fill.setAntiAlias(false);
    }
    if (g.kind === 'grand_puff' && g.state === 3 && !g.defeated) {
      // R-29: sitting dazed after a big bounce, its tail valve glows: pump
      // it (X) three times. The pips show the pumps so far
      const vx = w.puffFace > 0 ? g.x + 10 : g.x + g.w - 10;
      const vy = g.y + g.h - 18;
      fill.setColor(col('#facc15'));
      fill.setAlphaf(0.25 + Math.sin(t * 0.3) * 0.1);
      fill.setAntiAlias(true);
      c.drawCircle(vx, vy, 13, fill);
      fill.setAlphaf(1);
      fill.setAntiAlias(false);
      ring(c, vx, vy, 10 + (t % 16) * 0.5, '#fef08a', 1.5);
      for (let k = 0; k < 3; k++) circle(c, vx - 10 + k * 10, vy - 22, 3, k < Math.max(0, g.polarity ?? 0) ? '#facc15' : '#475569');
    }
    if (g.kind === 'fragmented_sprite') {
      // R-27: its three shards: orbiting it, scattered after a blink,
      // riding over your head (copied) or sitting in the altar (restored)
      fill.setAntiAlias(true);
      w.shards.forEach(([sx, sy, st], i) => {
        if (!inView(sx, sy, 40)) return;
        const bob = st === 0 ? Math.sin(t * 0.15 + i * 2) * 2 : 0;
        fill.setColor(col(st === 2 ? '#22d3ee' : '#e040fb'));
        fill.setAlphaf(0.18 + Math.sin(t * 0.25 + i) * 0.06);
        c.drawCircle(sx, sy + bob, 16, fill);
        fill.setAlphaf(1);
        batch.center('o_glitch_shard', sx, sy + bob);
        if (st === 0 && Math.floor(t / 3 + i) % 5 === 0) rect(c, sx + 9, sy - 6 + bob, 3, 2, '#22d3ee');
      });
      batch.flush(c);
    }
    if (g.kind === 'foam_whale' && (g.state === 2 || g.state === 3)) {
      // En la picada y al volver a subir su lomo queda a tu alcance: la corona
      // de espuma brilla y una flecha te indica dónde pisar (sobre el sprite,
      // para que la barra del jefe no la tape)
      const cx = gx + (left ? -2 : 2);
      stroke.setColor(col('#fde047'));
      stroke.setStrokeWidth(2);
      stroke.setAlphaf(t % 10 < 5 ? 1 : 0.55);
      stroke.setAntiAlias(true);
      c.drawOval(Skia.XYWHRect(cx - 28, g.y + 1, 56, 18), stroke);
      stroke.setAlphaf(1);
      const ay = g.y + 4 + Math.sin(t * 0.3) * 2;
      const tri = Skia.PathBuilder.Make();
      tri.moveTo(cx - 7, ay - 8);
      tri.lineTo(cx + 7, ay - 8);
      tri.lineTo(cx, ay + 1);
      tri.close();
      const triPath = tri.build();
      fill.setColor(col('#fde047'));
      fill.setAntiAlias(true);
      c.drawPath(triPath, fill);
      fill.setAntiAlias(false);
      stroke.setColor(col('#7c2d12'));
      stroke.setStrokeWidth(1.5);
      c.drawPath(triPath, stroke);
    }
    if (g.phase === 2 && Math.floor(t / 6) % 2 === 0) {
      fill.setColor(col('#ef4444'));
      fill.setAlphaf(0.18);
      c.drawCircle(gx, g.y + g.h / 2, 40, fill);
      fill.setAlphaf(1);
    }
  }

  // 8. Eco del pasado y silueta de a dónde te lleva el rebobinado
  if (w.realm === 'clock') {
    const p = w.player;
    if (w.rewindTo && Math.hypot(w.rewindTo[0] - p.x, w.rewindTo[1] - p.y) > 24) {
      const rx = w.rewindTo[0] + p.w / 2;
      const ry = w.rewindTo[1] + p.h;
      a.spritePaint.setAlphaf(0.22 + Math.sin(t * 0.15) * 0.06);
      batch.foot(`p_idle0${p.facing < 0 ? '_l' : ''}`, rx, ry + 2);
      batch.flush(c);
      a.spritePaint.setAlphaf(1);
      ring(c, rx, ry - 2, 8 + (t % 20) * 0.3, '#c4b5fd', 1.2);
    }
    if (w.echo) {
      const [ex, ey, et] = w.echo;
      const ecx = ex + p.w / 2;
      fill.setColor(col('#a855f7'));
      fill.setAlphaf(0.22 + Math.sin(t * 0.25) * 0.06);
      c.drawCircle(ecx, ey + p.h / 2, 24, fill);
      fill.setAlphaf(1);
      a.spritePaint.setAlphaf(et < 60 && t % 6 < 3 ? 0.25 : 0.55);
      batch.foot(`p_idle${Math.floor(t / 20) % 2}${p.facing < 0 ? '_l' : ''}`, ecx, ey + p.h + 2);
      batch.flush(c);
      a.spritePaint.setAlphaf(1);
      arc(c, ecx, ey - 12, 7, '#d8b4fe', 2.5, (et / 300) * 360);
    }
  }

  // 8b. Pompas de R-10 (delante de los enemigos atrapados, detrás del jugador)
  if (w.realm === 'bubble') drawPompas(c, w, t);
  // 8c. Faroles de R-11 y el destello
  if (w.realm === 'lantern') drawFaroles(c, batch, w, t);

  if (w.smash) drawSmash(c, w, w.smash, t);

  // 9. Jugador
  {
    const p = w.player;
    const blink = p.starTimer <= 0 && p.invuln > 0 && p.deathTimer === 0 && Math.floor(t / 3) % 2 === 0;
    const pcx = p.x + p.w / 2;
    const foot = p.y + p.h;
    if (p.starTimer > 0) {
      // Estrella Prisma: aura de arcoíris (parpadea cuando está por acabarse)
      const ending = p.starTimer < 120 && Math.floor(t / 4) % 2 === 0;
      if (!ending) {
        const pcy = p.y + p.h / 2;
        for (let i = 0; i < 3; i++) {
          fill.setColor(col(PRISM[(Math.floor(t / 3) + i * 2) % PRISM.length]));
          fill.setAlphaf(0.2 - i * 0.05);
          c.drawCircle(pcx, pcy, 20 + i * 7, fill);
        }
        fill.setAlphaf(1);
        for (let i = 0; i < 6; i++) {
          const ang = t * 0.15 + (i * Math.PI) / 3;
          circle(c, pcx + Math.cos(ang) * 22, pcy + Math.sin(ang) * 24, 2, PRISM[i]);
        }
      }
    }
    if (w.realm === 'magnet') {
      fill.setColor(col(p.polarity === 1 ? '#ef4444' : '#3b82f6'));
      fill.setAlphaf(0.2);
      c.drawCircle(pcx, p.y + p.h / 2, 22, fill);
      fill.setAlphaf(1);
    }
    if (p.dashTimer > 0) {
      for (let i = 1; i <= 3; i++) {
        fill.setColor(col('#38bdf8'));
        fill.setAlphaf(0.35 / i);
        c.drawRect(Skia.XYWHRect(p.x - p.facing * 10 * i, p.y + 4, p.w, p.h - 8), fill);
      }
      fill.setAlphaf(1);
    }
    if (p.drillUp > 0) {
      // Super Taladro: estela de bronce bajo el jugador
      for (let i = 1; i <= 3; i++) {
        fill.setColor(col('#f59e0b'));
        fill.setAlphaf(0.4 / i);
        c.drawRect(Skia.XYWHRect(p.x + 3, p.y + 10 * i, p.w - 6, p.h - 6), fill);
      }
      fill.setAlphaf(1);
    }
    if (p.hooked) {
      // Cuerda del gancho
      const hx = pcx + p.facing * 6;
      const hy = p.y + 10;
      stroke.setColor(col('#3b2a1a'));
      stroke.setStrokeWidth(3);
      c.drawLine(hx, hy, p.hookX, p.hookY, stroke);
      stroke.setColor(col('#d6a35c'));
      stroke.setStrokeWidth(1.5);
      c.drawLine(hx, hy, p.hookX, p.hookY, stroke);
      circle(c, p.hookX, p.hookY, 4, '#9aa6b8');
      circle(c, p.hookX - 1, p.hookY - 1, 1.5, '#ffffff');
    }
    if (w.fishing) {
      const spot = w.fishingSpots[w.fishing[0]];
      if (spot) {
        const state = w.fishing[1];
        const dir = spot.bobX > pcx ? 1 : -1;
        const tipX = pcx + dir * 22;
        const tipY = p.y - 10;
        const dip = state === 2 ? 4 + (t % 6 < 3 ? 2 : 0) : Math.sin(t * 0.08) * 1.5;
        const bx = spot.bobX;
        const by = spot.bobY + dip - 3;
        // Caña
        stroke.setColor(col('#8b5a2b'));
        stroke.setStrokeWidth(2.5);
        c.drawLine(pcx + dir * 4, p.y + 14, tipX, tipY, stroke);
        // Sedal con algo de curva
        const path = Skia.PathBuilder.Make();
        path.moveTo(tipX, tipY);
        path.quadTo((tipX + bx) / 2, Math.max(tipY, by) + 18, bx, by);
        stroke.setColor(col('#e2e8f0'));
        stroke.setStrokeWidth(1);
        stroke.setAlphaf(0.85);
        c.drawPath(path.build(), stroke);
        stroke.setAlphaf(1);
        if (state < 3) {
          circle(c, bx, by, 4, '#ffffff');
          circle(c, bx, by - 2, 3, '#ef4444');
        }
        if (state === 2) {
          const k = (t % 20) / 20;
          ring(c, bx, by + 3, 6 + k * 14, '#ffffff', 2 * (1 - k) + 0.5);
          const label = 'BITE! (A)';
          if (t % 10 < 7) text(c, font, label, pcx - textWidth(font, label, 0.5) / 2, p.y - 18, '#fde047', 0.5);
        }
      }
    } else if (p.onGround) {
      if (!w.activeBrawl) {
        for (const b of w.brawls) {
          if (Math.abs(b.x - pcx) < 34 && Math.abs(b.y - foot) < 24) {
            const label = b.won ? '▲: REMATCH' : '▲: COMBAT CHALLENGE';
            text(c, font, label, pcx - textWidth(font, label, 0.42) / 2, p.y - 12 + Math.sin(t * 0.12) * 2, '#fca5a5', 0.42);
          }
        }
      }
      if (w.gongX > 0 && !w.fury && w.guardian?.defeated && Math.abs(w.gongX - pcx) < 34 && Math.abs(w.gongY - foot) < 30) {
        const label = '▲: REMATCH GONG';
        text(c, font, label, pcx - textWidth(font, label, 0.42) / 2, p.y - 12 + Math.sin(t * 0.12) * 2, '#fb923c', 0.42);
        if (w.furyBest > 0) {
          const rec = trf('BEST {0}', formatFury(w.furyBest));
          text(c, font, rec, pcx - textWidth(font, rec, 0.36) / 2, p.y - 26 + Math.sin(t * 0.12) * 2, '#fde68a', 0.36);
        }
      }
      for (const f of w.fishingSpots) {
        if (Math.abs(f.x - pcx) < 30 && Math.abs(f.y - foot) < 20) {
          const label = 'X: FISH';
          text(c, font, label, pcx - textWidth(font, label, 0.42) / 2, p.y - 12 + Math.sin(t * 0.12) * 2, '#a5f3fc', 0.42);
        }
      }
    }
    if (w.realm === 'dunes' && w.sandCarry > 0 && p.onGround) {
      // R-15: dónde caería el puñado de arena con Y (delante de ti)
      const fc = p.facing >= 0 ? Math.floor((p.x + p.w - 1) / TS) + 1 : Math.floor(p.x / TS) - 1;
      let br = Math.floor((p.y + p.h - 1) / TS);
      const at = (cc: number, rr: number) => (cc > 0 && cc < w.cols && rr > 0 && rr < w.rows ? w.tiles[rr * w.cols + cc] : T.BEDROCK);
      while (br > 0 && at(fc, br) !== T.AIR && at(fc, br) !== T.QUICKSAND && br > Math.floor(p.y / TS) - 2) br--;
      if (at(fc, br) === T.AIR || at(fc, br) === T.QUICKSAND) {
        const x0 = fc * TS + 2;
        const y0 = br * TS + 2;
        const side = TS - 4;
        stroke.setColor(col('#fbbf24'));
        stroke.setStrokeWidth(1.5);
        stroke.setAlphaf(0.5 + 0.25 * Math.sin(t * 0.15));
        for (let k = 0; k < side; k += 6) {
          const e = Math.min(side, k + 3);
          c.drawLine(x0 + k, y0, x0 + e, y0, stroke);
          c.drawLine(x0 + k, y0 + side, x0 + e, y0 + side, stroke);
          c.drawLine(x0, y0 + k, x0, y0 + e, stroke);
          c.drawLine(x0 + side, y0 + k, x0 + side, y0 + e, stroke);
        }
        stroke.setAlphaf(1);
      }
    }
    if (w.realm === 'workshop' && w.paperCarry > 0 && p.onGround) {
      // R-14: dónde pegarías la hoja con Y (delante de ti, a la altura del cuerpo)
      const fc = p.facing >= 0 ? Math.floor((p.x + p.w - 1) / TS) + 1 : Math.floor(p.x / TS) - 1;
      const br = Math.floor((p.y + p.h - 1) / TS);
      if (fc > 0 && fc < w.cols && br > 0 && br < w.rows && w.tiles[br * w.cols + fc] === T.AIR) {
        const x0 = fc * TS + 2;
        const y0 = br * TS + 2;
        const side = TS - 4;
        stroke.setColor(col('#f472b6'));
        stroke.setStrokeWidth(1.5);
        stroke.setAlphaf(0.5 + 0.25 * Math.sin(t * 0.15));
        for (let k = 0; k < side; k += 6) {
          const e = Math.min(side, k + 3);
          c.drawLine(x0 + k, y0, x0 + e, y0, stroke);
          c.drawLine(x0 + k, y0 + side, x0 + e, y0 + side, stroke);
          c.drawLine(x0, y0 + k, x0, y0 + e, stroke);
          c.drawLine(x0 + side, y0 + k, x0 + side, y0 + e, stroke);
        }
        stroke.setAlphaf(1);
      }
    }
    if (!blink) {
      // R-31: the pinwheel glider spins over your head while it is open
      if (w.realm === 'highlands' && w.glider) batch.foot(`tool_pinwheel${Math.floor(t / (p.gliding ? 3 : 8)) % 2}`, pcx + p.facing * 4, p.y + 4);
      else if (p.gliding) batch.foot(`tool_glider${p.facing < 0 ? '_l' : ''}`, pcx, p.y + 4);
      // R-12: el sprite crece y se encoge con el jugador (20 px = tamaño normal)
      const k = p.w / 20;
      if (w.realm === 'garden' && w.sizeState > 0) {
        // Gigante: un aura cálida; parpadea cuando se está por acabar
        const ending = w.giantTimer < 120 && Math.floor(t / 4) % 2 === 0;
        fill.setColor(col(ending ? '#fca5a5' : '#fde68a'));
        fill.setAlphaf(0.22);
        c.drawCircle(pcx, p.y + p.h / 2, p.h * 0.75, fill);
        fill.setAlphaf(1);
      }
      if (w.realm === 'observatory' && w.gravInv) {
        // R-13: con la gravedad invertida, el jugador camina cabeza abajo
        batch.flush(c);
        const my = p.y + p.h / 2;
        c.save();
        c.translate(pcx, my);
        c.scale(1, -1);
        c.translate(-pcx, -my);
        batch.foot(playerFrame(w), pcx, foot + 2 * k, SC * k);
        batch.flush(c);
        c.restore();
      } else if (w.realm === 'manor' && w.possess > 0) {
        // R-23: you move inside the critter you possess (its eyes glow green)
        const l = p.facing < 0 ? '_l' : '';
        if (w.possess === 1) {
          const walking = p.onGround && Math.abs(p.vx) > 0.3;
          batch.foot(`o_host_armor${walking ? Math.floor(t / 9) % 2 : 0}${l}`, pcx, foot + 2);
        } else {
          batch.center(`o_host_bat${Math.floor(t / (p.vy < 0 ? 3 : 7)) % 2}${l}`, pcx, p.y + p.h / 2);
        }
      } else if (w.realm === 'manor' && w.ghostTimer > 0) {
        // R-23: a see-through, ghost-green Rumbo that bobs as he floats; he
        // flickers when the ghost form is about to end
        batch.flush(c);
        const fading = w.ghostTimer < 90 && Math.floor(t / 4) % 2 === 0;
        fill.setColor(col('#a7f3d0'));
        fill.setAlphaf(0.2 + Math.sin(t * 0.15) * 0.05);
        c.drawCircle(pcx, p.y + p.h / 2, 26, fill);
        fill.setAlphaf(0.12);
        c.drawCircle(pcx, p.y + p.h / 2, 36, fill);
        fill.setAlphaf(1);
        ghostTint.setAlphaf(fading ? 0.4 : 0.8);
        c.saveLayer(ghostTint);
        batch.foot(playerFrame(w), pcx, foot + 2 * k + Math.sin(t * 0.1) * 2, SC * k);
        batch.flush(c);
        c.restore();
      } else if (w.cartOn) {
        // R-18: de pie en la vagoneta, se te ve de la cintura para arriba
        batch.foot(playerFrame(w), pcx, foot - 8, SC * k);
        batch.foot('o_cart', pcx, foot + 2);
      } else if (w.nubOn) {
        // R-41: riding Nub, his legs behind its back
        const l = p.facing < 0 ? '_l' : '';
        const run = Math.abs(p.vx) > 0.4 && p.onGround;
        const nf = w.nubCharge > 0 ? 2 : !p.onGround ? 3 : run ? Math.floor(t / 5) % 2 : 0;
        const bob = run ? (Math.floor(t / 5) % 2) * 2 : 0;
        batch.foot(`p_${w.nubCharge > 0 ? 'shoot' : p.onGround ? 'idle0' : 'jump'}${l}`, pcx - p.facing * 5, foot - 18 - bob, SC);
        batch.foot(`o_nub${nf}${l}`, pcx + p.facing * 4, foot + 2);
      } else {
        // R-41: its egg travels on his back (it peeks out when it hides)
        if (w.realm === 'fossil' && (w.home?.inside ?? -1) < 0) batch.foot(`o_nub_egg${w.nubCool > 0 && t % 12 < 6 ? 1 : 0}`, pcx - p.facing * 13, foot - 8, SC * 0.62);
        batch.foot(playerFrame(w), pcx, foot + 2 * k, SC * k);
      }
      // Broca del Super Taladro: arriba (B + ▲) o delante durante el dash
      const spin = Math.floor(t / 2) % 2;
      if (p.drillUp > 0) batch.center(`o_sdrill_up${spin}`, pcx + (t % 2) - 0.5, p.y - 9);
      else if (p.dashTimer > 0) batch.center(`o_sdrill${spin}${p.facing < 0 ? '_l' : ''}`, pcx + p.facing * 21, p.y + p.h * 0.55);
      if (p.drilling > 0 && w.realm === 'roots') {
        const jitter = (t % 2) * 2;
        batch.center(`tool_drill${p.facing < 0 ? '_l' : ''}`, pcx + p.facing * (18 + jitter), p.y + p.h * 0.55);
      }
      if (p.shooting > 0 && w.realm === 'ink') batch.center(`tool_blaster${p.facing < 0 ? '_l' : ''}`, pcx + p.facing * 16, p.y + p.h * 0.5);
    }
    batch.flush(c);
    if (p.slamming) ring(c, pcx, p.y + p.h / 2, 20, '#facc15', 3);
    if (w.smash) text(c, font, `${w.smash.count}`, pcx - 4 * `${w.smash.count}`.length, p.y - 14, '#fde68a', 0.6);
    if (w.returnHold > 10) arc(c, pcx, p.y + p.h / 2, 24, '#fde047', 3, (w.returnHold / 100) * 360);
    if (w.realm === 'bubble' && w.floatTimer > 0 && (w.floatTimer > 24 || t % 4 < 2)) {
      // Burbuja (Y): la tuya es celeste; la del Pez Pompero, violeta (A para salir)
      drawBubble(c, pcx, p.y + p.h / 2, 22, t, w.floatForced ? HOSTILE_BUBBLE : FLOAT_BUBBLE);
      if (w.floatForced && t % 20 < 14) text(c, font, 'A', pcx - 4, p.y - 26, '#f5d0fe', 0.45);
    }
    if (p.swimming && p.oxygen < p.maxOxygen) {
      const n = Math.ceil((p.oxygen / p.maxOxygen) * 6);
      for (let i = 0; i < 6; i++) ring(c, pcx - 20 + i * 8, p.y - 10, 3, i < n ? '#d8f4ff' : '#334155', 1.5);
    }
  }

  // R-23: as a ghost, the critter you could possess (Y) glows and says so
  if (w.realm === 'manor' && w.ghostTimer > 0 && w.possess === 0) {
    const pcx = w.player.x + w.player.w / 2;
    const pcy = w.player.y + w.player.h / 2;
    let best: (typeof w.enemies)[number] | null = null;
    let bd = 64;
    for (const e of w.enemies) {
      if (e.kind !== 'rattle_armor' && e.kind !== 'belfry_bat') continue;
      const d = Math.hypot(e.x + e.w / 2 - pcx, e.y + e.h / 2 - pcy);
      if (d < bd) {
        bd = d;
        best = e;
      }
    }
    if (best) {
      const ex = best.x + best.w / 2;
      const ey = best.y + best.h / 2;
      ring(c, ex, ey, 20 + Math.sin(t * 0.2) * 3, '#a78bfa', 2);
      const label = 'Y: POSSESS';
      if (t % 30 < 24) text(c, font, label, ex - textWidth(font, label, 0.4) / 2, best.y - 10, '#c4b5fd', 0.4);
    }
  }

  // 10. Proyectiles
  for (const pr of w.projectiles) {
    if (pr.kind === 'pulse' || pr.kind === 'shockwave') {
      const k = 1 - pr.life / Math.max(1, pr.maxLife);
      ring(c, pr.x, pr.y, 10 + k * pr.radius, pr.kind === 'shockwave' ? '#facc15' : '#7dd3fc', 4 * (1 - k) + 1);
    } else if (pr.kind === 'rock') {
      circle(c, pr.x, pr.y, 8, '#5e3417');
      circle(c, pr.x - 2, pr.y - 2, 4, '#9a5b2e');
    } else if (pr.kind === 'star') {
      // Estrella fugaz con estela
      stroke.setColor(col('#fde68a'));
      stroke.setStrokeWidth(2);
      stroke.setAlphaf(0.5);
      c.drawLine(pr.x, pr.y, pr.x + 17, pr.y - 31, stroke);
      stroke.setAlphaf(1);
      fill.setColor(col('#fef08a'));
      fill.setAlphaf(0.35);
      c.drawCircle(pr.x, pr.y, 10, fill);
      fill.setAlphaf(1);
      const path = Skia.PathBuilder.Make();
      for (let i = 0; i < 10; i++) {
        const r = i % 2 === 0 ? 7 : 3;
        const ang = -Math.PI / 2 + (i * Math.PI) / 5 + t * 0.08;
        const x = pr.x + Math.cos(ang) * r;
        const y = pr.y + Math.sin(ang) * r;
        if (i === 0) path.moveTo(x, y);
        else path.lineTo(x, y);
      }
      path.close();
      fill.setColor(col('#facc15'));
      c.drawPath(path.build(), fill);
      circle(c, pr.x - 1, pr.y - 1, 1.5, '#ffffff');
    } else if (pr.kind === 'bolt') {
      bolt(c, pr.x, pr.y - 14, pr.y + 6, pr.id + Math.floor(t / 3), 2.5, '#fde047', 1);
      bolt(c, pr.x, pr.y - 14, pr.y + 6, pr.id + Math.floor(t / 3), 1, '#ffffff', 1);
    } else if (pr.kind === 'note') {
      // Tus notas son pastel; las del Maestro (color >= 4) son moradas oscuras
      const hexN = pr.color >= 4 ? '#86198f' : ['#f9a8d4', '#c4b5fd', '#93c5fd', '#fde68a'][pr.color % 4];
      fill.setColor(col(hexN));
      fill.setAlphaf(0.3);
      c.drawCircle(pr.x, pr.y, 11, fill);
      fill.setAlphaf(1);
      const wob = Math.sin(t * 0.4 + pr.id) * 2;
      c.drawOval(Skia.XYWHRect(pr.x - 5, pr.y - 3 + wob, 9, 7), fill);
      c.drawRect(Skia.XYWHRect(pr.x + 3, pr.y - 13 + wob, 2, 13), fill);
      c.drawRect(Skia.XYWHRect(pr.x + 3, pr.y - 13 + wob, 6, 2), fill);
      circle(c, pr.x - 2, pr.y - 1 + wob, 1.2, '#ffffff');
    } else if (pr.kind === 'ice') {
      // Esquirla de hielo: rombo celeste que gira con estela
      fill.setColor(col('#bae6fd'));
      fill.setAlphaf(0.35);
      c.drawCircle(pr.x - pr.vx * 1.5, pr.y, 6, fill);
      fill.setAlphaf(1);
      c.save();
      c.translate(pr.x, pr.y);
      c.rotate((t * 18 + pr.id * 40) % 360, 0, 0);
      const pb = Skia.PathBuilder.Make();
      pb.moveTo(0, -8);
      pb.lineTo(5, 0);
      pb.lineTo(0, 8);
      pb.lineTo(-5, 0);
      pb.close();
      fill.setColor(col('#7dd3fc'));
      c.drawPath(pb.build(), fill);
      c.restore();
      circle(c, pr.x - 1, pr.y - 2, 1.6, '#ffffff');
    } else if (pr.kind === 'magma') {
      // Bola de magma: núcleo amarillo, costra naranja y estela de humo
      fill.setColor(col('#ff7a12'));
      fill.setAlphaf(0.3);
      c.drawCircle(pr.x - pr.vx * 1.5, pr.y + 3, 9, fill);
      fill.setAlphaf(1);
      circle(c, pr.x, pr.y, 8, '#c2410c');
      circle(c, pr.x, pr.y, 6, '#ff7a12');
      circle(c, pr.x - 1, pr.y - 1, 3.2, '#ffd34d');
      circle(c, pr.x - 2, pr.y - 2, 1.2, '#ffffff');
    } else if (pr.kind === 'tilt_spark') {
      // R-30: a tilt spark from the Jackpot Warden: a crackling orange
      // star with a white-hot core
      fill.setColor(col('#fb923c'));
      fill.setAlphaf(0.3);
      c.drawCircle(pr.x, pr.y, 10, fill);
      fill.setAlphaf(1);
      stroke.setColor(col('#facc15'));
      stroke.setStrokeWidth(2);
      for (let k = 0; k < 4; k++) {
        const ang = t * 0.3 + pr.id + (k * Math.PI) / 4;
        const len = 7 + ((k + Math.floor(t / 3)) % 2) * 3;
        c.drawLine(pr.x - Math.cos(ang) * len, pr.y - Math.sin(ang) * len, pr.x + Math.cos(ang) * len, pr.y + Math.sin(ang) * len, stroke);
      }
      circle(c, pr.x, pr.y, 3.5, '#ffffff');
    } else if (pr.kind === 'confetti') {
      // R-29: a puff of confetti from Grand Puff's fury: little paper squares
      // in every colour, tumbling
      const cols = ['#ef4444', '#facc15', '#3b82f6', '#22c55e', '#f472b6', '#ffffff'];
      fill.setColor(col('#fef9c3'));
      fill.setAlphaf(0.22);
      c.drawCircle(pr.x, pr.y, 9, fill);
      fill.setAlphaf(1);
      for (let k = 0; k < 5; k++) {
        const ang = t * 0.2 + pr.id + k * 1.26;
        const fx = pr.x + Math.cos(ang) * (3 + k);
        const fy = pr.y + Math.sin(ang * 1.3) * (2 + k * 0.6);
        const flip = Math.abs(Math.sin(t * 0.3 + k + pr.id));
        rect(c, fx - 2, fy - 1.5 * flip, 4, Math.max(1, 3 * flip), cols[(k + pr.id) % cols.length]);
      }
    } else if (pr.kind === 'glitch_pixel') {
      // R-27: a glitch pixel: a square that can't decide on its colour
      const k = Math.floor(t / 3 + pr.id) % 3;
      fill.setColor(col(k === 0 ? '#e040fb' : k === 1 ? '#22d3ee' : '#ffffff'));
      fill.setAlphaf(0.3);
      c.drawRect(Skia.XYWHRect(pr.x - 8, pr.y - 8, 16, 16), fill);
      fill.setAlphaf(1);
      rect(c, pr.x - 5, pr.y - 5, 10, 10, k === 0 ? '#e040fb' : k === 1 ? '#22d3ee' : '#f5b8ff');
      rect(c, pr.x - 5, pr.y - 5, 5, 5, '#0b0814');
      rect(c, pr.x - 11 + k * 2, pr.y + 3, 3, 2, '#e040fb');
    } else if (pr.kind === 'buzz_spark') {
      // R-26: a falling spark of fluorescent light, crackling
      fill.setColor(col('#fef08a'));
      fill.setAlphaf(0.3 + Math.sin(t * 0.6 + pr.id) * 0.1);
      c.drawCircle(pr.x, pr.y, 9, fill);
      fill.setAlphaf(1);
      circle(c, pr.x, pr.y, 4, '#fde047');
      circle(c, pr.x, pr.y, 2, '#ffffff');
      const jit = Math.floor(t / 2 + pr.id) % 3;
      rect(c, pr.x - 6 + jit, pr.y - 1, 2, 1, '#ffffff');
      rect(c, pr.x + 3 - jit, pr.y + 2, 2, 1, '#fef9c3');
    } else if (pr.kind === 'static_spark') {
      // R-25: a slow, soft spark of pastel static (it drifts through walls)
      fill.setColor(col('#f9a8d4'));
      fill.setAlphaf(0.28 + Math.sin(t * 0.4 + pr.id) * 0.08);
      c.drawCircle(pr.x, pr.y, 11, fill);
      fill.setAlphaf(1);
      circle(c, pr.x, pr.y, 6, '#fbcfe8');
      const jit = Math.floor(t / 3 + pr.id) % 4;
      rect(c, pr.x - 4 + jit, pr.y - 2, 2, 2, '#ffffff');
      rect(c, pr.x + 2 - jit, pr.y + 1, 2, 2, '#a5f3fc');
      rect(c, pr.x - 1, pr.y - 4 + (jit % 2) * 5, 2, 2, '#ddd6fe');
    } else if (pr.kind === 'ghost_flame') {
      // A wisp of cold green fire thrown by the Phantom Duke (it drifts
      // through walls, and it is the one thing that can burn a ghost)
      const flick = Math.sin(t * 0.5 + pr.id) * 1.5;
      fill.setColor(col('#34d399'));
      fill.setAlphaf(0.3);
      c.drawCircle(pr.x, pr.y, 12, fill);
      fill.setAlphaf(1);
      const flame = Skia.PathBuilder.Make();
      flame.moveTo(pr.x + flick, pr.y - 13);
      flame.quadTo(pr.x + 8, pr.y - 2, pr.x + 5, pr.y + 5);
      flame.quadTo(pr.x, pr.y + 9, pr.x - 5, pr.y + 5);
      flame.quadTo(pr.x - 8, pr.y - 2, pr.x + flick, pr.y - 13);
      flame.close();
      fill.setColor(col('#6ee7b7'));
      fill.setAntiAlias(true);
      c.drawPath(flame.build(), fill);
      circle(c, pr.x, pr.y + 2, 3.4, '#ecfdf5');
    } else if (pr.kind === 'leaf_blade') {
      // A spinning bamboo leaf thrown by the Jade Mantis in its fury
      c.save();
      c.translate(pr.x, pr.y);
      c.rotate((t * 24 + pr.id * 40) % 360, 0, 0);
      fill.setColor(col('#65a30d'));
      fill.setAntiAlias(true);
      c.drawOval(Skia.XYWHRect(-10, -3, 20, 6), fill);
      fill.setColor(col('#bef264'));
      c.drawRect(Skia.XYWHRect(-8, -0.6, 16, 1.2), fill);
      c.restore();
    } else if (pr.kind === 'candy') {
      // Peppermint candy that rains on the arena in the Golem's fury
      c.save();
      c.translate(pr.x, pr.y);
      c.rotate((t * 12 + pr.id * 50) % 360, 0, 0);
      circle(c, 0, 0, 7, '#f8fafc');
      fill.setColor(col('#dc2626'));
      for (let k = 0; k < 3; k++) {
        c.save();
        c.rotate(k * 120, 0, 0);
        c.drawRect(Skia.XYWHRect(-1.5, -7, 3, 7), fill);
        c.restore();
      }
      circle(c, 0, 0, 2, '#fecaca');
      c.restore();
    } else if (pr.kind === 'acorn') {
      // Bellota que cae girando de las copas
      c.save();
      c.translate(pr.x, pr.y);
      c.rotate((t * 9 + pr.id * 40) % 360, 0, 0);
      fill.setColor(col('#92400e'));
      c.drawOval(Skia.XYWHRect(-5, -3, 10, 10), fill);
      fill.setColor(col('#b45309'));
      c.drawOval(Skia.XYWHRect(-4, -2, 7, 8), fill);
      rect(c, -6, -5, 12, 4, '#78350f');
      rect(c, -1, -8, 2, 3, '#422006');
      c.restore();
    } else if (pr.kind === 'snowball') {
      circle(c, pr.x + 1, pr.y + 2, 8, '#94a3b8');
      circle(c, pr.x, pr.y, 8, '#f8fafc');
      circle(c, pr.x - 3, pr.y - 3, 2.5, '#ffffff');
    } else if (pr.kind === 'gear') {
      const rot = w.timeFreeze > 0 ? pr.id : t * 0.3 + pr.id;
      for (let i = 0; i < 8; i++) {
        const ang = rot + (i / 8) * Math.PI * 2;
        circle(c, pr.x + Math.cos(ang) * 8, pr.y + Math.sin(ang) * 8, 2.6, '#8a5a12');
      }
      circle(c, pr.x, pr.y, 7.5, '#d19a1c');
      circle(c, pr.x - 1.5, pr.y - 1.5, 4, '#ffd84d');
      circle(c, pr.x, pr.y, 2, '#5b3a1a');
    } else if (pr.kind === 'light') {
      // Rayo de luz: cian si es hostil, dorado si lo reflejaste (color 1).
      // El radio trae la velocidad vertical.
      const mine = pr.color === 1;
      const vy = pr.radius;
      const sp = Math.max(0.01, Math.hypot(pr.vx, vy));
      const ux = pr.vx / sp;
      const uy = vy / sp;
      const glowHex = mine ? '#fde047' : '#67e8f9';
      stroke.setColor(col(glowHex));
      stroke.setAlphaf(0.35);
      stroke.setStrokeWidth(9);
      c.drawLine(pr.x - ux * 26, pr.y - uy * 26, pr.x, pr.y, stroke);
      stroke.setAlphaf(1);
      stroke.setStrokeWidth(4);
      c.drawLine(pr.x - ux * 22, pr.y - uy * 22, pr.x, pr.y, stroke);
      stroke.setColor(col('#ffffff'));
      stroke.setStrokeWidth(1.6);
      c.drawLine(pr.x - ux * 18, pr.y - uy * 18, pr.x, pr.y, stroke);
      circle(c, pr.x, pr.y, 4, '#ffffff');
      if (t % 4 < 2) diamond(c, pr.x - ux * 30, pr.y - uy * 30, 2, glowHex);
    } else if (pr.kind === 'feather') {
      // Pluma de sombra del Búho: cae meciéndose con un filo dorado
      const ang = Math.sin(t * 0.15 + pr.x * 0.05) * 0.6;
      c.save();
      c.translate(pr.x, pr.y);
      c.rotate((ang * 180) / Math.PI, 0, 0);
      fill.setColor(col('#312e81'));
      fill.setAntiAlias(true);
      c.drawOval(Skia.XYWHRect(-4, -9, 8, 18), fill);
      fill.setColor(col('#6366f1'));
      c.drawOval(Skia.XYWHRect(-2, -8, 3, 14), fill);
      fill.setAntiAlias(false);
      stroke.setColor(col('#fbbf24'));
      stroke.setStrokeWidth(1.2);
      c.drawLine(0, -9, 0, 10, stroke);
      c.restore();
    } else if (pr.kind === 'foam') {
      // Gota de espuma de la ballena: racimo de burbujas con estela
      fill.setColor(col('#e0f2fe'));
      fill.setAlphaf(0.35);
      c.drawCircle(pr.x - pr.vx * 1.5, pr.y - 6, 5, fill);
      fill.setAlphaf(1);
      circle(c, pr.x, pr.y, 7.5, '#bae6fd');
      circle(c, pr.x - 4, pr.y - 3, 4.5, '#f0f9ff');
      circle(c, pr.x + 3, pr.y + 2, 4, '#e0f2fe');
      circle(c, pr.x - 2, pr.y - 3, 1.6, '#ffffff');
    } else if (pr.kind === 'shard') {
      // Esquirla del Cometa: un trocito de roca encendida con su estela
      fill.setColor(col('#fb923c'));
      fill.setAlphaf(0.35);
      c.drawCircle(pr.x - pr.vx * 2, pr.y, 5, fill);
      fill.setAlphaf(1);
      diamond(c, pr.x, pr.y, 6, '#7c2d12');
      diamond(c, pr.x, pr.y, 4, t % 6 < 3 ? '#fde047' : '#fb923c');
      diamond(c, pr.x, pr.y, 1.5, '#ffffff');
    } else if (pr.kind === 'nightmare_orb') {
      // Pesadilla del Insomne: una bola de humo violeta con ojos rojos
      fill.setColor(col('#7c3aed'));
      fill.setAlphaf(0.35);
      c.drawCircle(pr.x, pr.y, 12 + Math.sin(t * 0.4) * 1.5, fill);
      fill.setAlphaf(1);
      circle(c, pr.x, pr.y, 8, '#3b0764');
      circle(c, pr.x - 2, pr.y - 2, 3, '#6d28d9');
      circle(c, pr.x - 3, pr.y + 1, 1.3, '#ef4444');
      circle(c, pr.x + 3, pr.y + 1, 1.3, '#ef4444');
      for (let i = 0; i < 3; i++) circle(c, pr.x - pr.vx * (i + 1) * 2.5 + Math.sin(t * 0.3 + i) * 2, pr.y - 3 + (i + 1) * 2 + Math.cos(t * 0.3 + i) * 2, 4 - i, '#4c1d95');
    } else if (pr.kind === 'sand_clump') {
      // Terrón del buitre: una bola de arena que se desgrana al caer
      circle(c, pr.x, pr.y, 7, '#92400e');
      circle(c, pr.x, pr.y, 5.5, '#f7c552');
      circle(c, pr.x - 2, pr.y - 2, 2, '#fde68a');
      for (let i = 0; i < 3; i++) circle(c, pr.x + (i - 1) * 4, pr.y - 8 - ((t + i * 5) % 10), 1.2, '#fde68a');
    } else if (pr.kind === 'stinger') {
      // Aguijón del Escorpión: una gota de vidrio con arena que gira
      const ang = t * 0.4;
      const ux = Math.cos(ang);
      const uy = Math.sin(ang);
      const sting = Skia.PathBuilder.Make();
      sting.moveTo(pr.x + ux * 8, pr.y + uy * 8);
      sting.lineTo(pr.x - uy * 4, pr.y + ux * 4);
      sting.lineTo(pr.x - ux * 5, pr.y - uy * 5);
      sting.lineTo(pr.x + uy * 4, pr.y - ux * 4);
      sting.close();
      const stingPath = sting.build();
      fill.setColor(col('#fbbf24'));
      c.drawPath(stingPath, fill);
      stroke.setColor(col('#78350f'));
      stroke.setStrokeWidth(1.2);
      c.drawPath(stingPath, stroke);
      circle(c, pr.x, pr.y, 1.6, '#fff7d6');
    } else if (pr.kind === 'pearl') {
      // Perla del Rey Campanacha: una bola nacarada con brillo
      fill.setColor(col('#e0f2fe'));
      fill.setAlphaf(0.35);
      c.drawCircle(pr.x, pr.y, 9, fill);
      fill.setAlphaf(1);
      circle(c, pr.x, pr.y, 6.5, '#a5b4fc');
      circle(c, pr.x, pr.y, 5.5, '#f1f5f9');
      circle(c, pr.x - 2, pr.y - 2, 2, '#ffffff');
      circle(c, pr.x + 2, pr.y + 2, 1.5, t % 8 < 4 ? '#f9a8d4' : '#bae6fd');
    } else if (pr.kind === 'coal') {
      // Carbón encendido del Expreso: un terrón negro con brasas
      fill.setColor(col('#f97316'));
      fill.setAlphaf(0.3);
      c.drawCircle(pr.x, pr.y, 10, fill);
      fill.setAlphaf(1);
      circle(c, pr.x, pr.y, 7, '#18181b');
      circle(c, pr.x - 2, pr.y - 2, 2.5, '#52525b');
      fill.setColor(col(t % 6 < 3 ? '#fb923c' : '#facc15'));
      c.drawRect(Skia.XYWHRect(Math.round(pr.x + 1), Math.round(pr.y), 3, 2), fill);
      c.drawRect(Skia.XYWHRect(Math.round(pr.x - 4), Math.round(pr.y + 2), 2, 2), fill);
    } else if (pr.kind === 'ember') {
      // Brasa del Fénix: una bola de fuego con su halo
      fill.setColor(col('#f97316'));
      fill.setAlphaf(0.35);
      c.drawCircle(pr.x - pr.vx * 1.5, pr.y - 2, 7, fill);
      fill.setAlphaf(1);
      circle(c, pr.x, pr.y, 6, '#c2410c');
      circle(c, pr.x, pr.y, 4.5, t % 6 < 3 ? '#fb923c' : '#facc15');
      circle(c, pr.x - 1, pr.y - 1, 2, '#fef9c3');
    } else if (pr.kind === 'paper_dart') {
      // Dardo de papel de la Grulla Monarca: un triángulo blanco que apunta adonde va
      // (la vista no trae vy: apunta hacia adelante, un poco hacia abajo)
      const dx = pr.vx === 0 ? 1 : Math.sign(pr.vx);
      const ux = dx * 0.94;
      const uy = 0.34;
      const dart = Skia.PathBuilder.Make();
      dart.moveTo(pr.x + ux * 8, pr.y + uy * 8);
      dart.lineTo(pr.x - ux * 6 - uy * 5, pr.y - uy * 6 + ux * 5);
      dart.lineTo(pr.x - ux * 3, pr.y - uy * 3);
      dart.lineTo(pr.x - ux * 6 + uy * 5, pr.y - uy * 6 - ux * 5);
      dart.close();
      const dartPath = dart.build();
      fill.setColor(col('#ffffff'));
      c.drawPath(dartPath, fill);
      stroke.setColor(col('#9d174d'));
      stroke.setStrokeWidth(1);
      c.drawPath(dartPath, stroke);
    } else if (pr.kind === 'seed') {
      circle(c, pr.x, pr.y, 6, '#22783a');
      circle(c, pr.x - 1, pr.y - 1, 4, '#4cc45a');
      rect(c, pr.x - 1, pr.y - 9, 2, 4, '#a6f08a');
    } else {
      const hex = pr.color === 1 ? '#3b82f6' : pr.color === 2 ? '#f97316' : '#22c55e';
      if (pr.kind === 'boss_orb') {
        fill.setColor(col(hex));
        fill.setAlphaf(0.35);
        c.drawCircle(pr.x, pr.y, 13, fill);
        fill.setAlphaf(1);
        circle(c, pr.x, pr.y, 7, hex);
        circle(c, pr.x - 2, pr.y - 2, 3, '#ffffff');
      } else {
        circle(c, pr.x - pr.vx * 0.6, pr.y, 4, hex);
        circle(c, pr.x, pr.y, 6, hex);
        circle(c, pr.x - 2, pr.y - 2, 2, '#ffffff');
      }
    }
  }

  // R-13: estrellas fugaces lanzadas con Y, con su estela
  for (const st of w.astroStars) {
    const [, sx, sy, svx, svy] = st;
    const sp = Math.max(0.1, Math.hypot(svx, svy));
    const ux = svx / sp;
    const uy = svy / sp;
    stroke.setColor(col('#fde68a'));
    stroke.setStrokeWidth(3);
    stroke.setAlphaf(0.45);
    c.drawLine(sx - ux * 26, sy - uy * 26, sx, sy, stroke);
    stroke.setStrokeWidth(1.5);
    stroke.setAlphaf(0.8);
    c.drawLine(sx - ux * 14, sy - uy * 14, sx, sy, stroke);
    stroke.setAlphaf(1);
    fill.setColor(col('#fef08a'));
    fill.setAlphaf(0.35);
    c.drawCircle(sx, sy, 9, fill);
    fill.setAlphaf(1);
    const path = Skia.PathBuilder.Make();
    for (let i = 0; i < 10; i++) {
      const r = i % 2 === 0 ? 7 : 3;
      const ang = -Math.PI / 2 + (i * Math.PI) / 5 + t * 0.25;
      const x = sx + Math.cos(ang) * r;
      const y = sy + Math.sin(ang) * r;
      if (i === 0) path.moveTo(x, y);
      else path.lineTo(x, y);
    }
    path.close();
    fill.setColor(col('#facc15'));
    c.drawPath(path.build(), fill);
    circle(c, sx, sy, 2, '#ffffff');
  }

  // R-17: chispas (X) y cohetes (Y) en vuelo
  for (const sh of w.fwShots) {
    const [, kind, sx, sy, svx, svy] = sh;
    if (kind === 0) {
      const sp = Math.max(0.1, Math.hypot(svx, svy));
      stroke.setColor(col('#fb923c'));
      stroke.setStrokeWidth(2);
      stroke.setAlphaf(0.6);
      c.drawLine(sx - (svx / sp) * 12, sy - (svy / sp) * 12, sx, sy, stroke);
      stroke.setAlphaf(1);
      for (let i = 0; i < 4; i++) {
        const ang = t * 0.5 + (i * Math.PI) / 2;
        fill.setColor(col(i % 2 ? '#fde047' : '#ffffff'));
        c.drawRect(Skia.XYWHRect(sx + Math.cos(ang) * 4 - 1, sy + Math.sin(ang) * 4 - 1, 2, 2), fill);
      }
      circle(c, sx, sy, 2.5, '#fef9c3');
    } else {
      // Cohete: tubo de colores con su punta y una cola de fuego
      for (let i = 0; i < 5; i++) {
        const k = ((t + i * 3) % 15) / 15;
        fill.setColor(col(i % 2 ? '#facc15' : '#f97316'));
        fill.setAlphaf(1 - k);
        c.drawRect(Skia.XYWHRect(sx - 2 + Math.sin(t * 0.9 + i) * 2, sy + 10 + k * 16, 3, 3), fill);
      }
      fill.setAlphaf(1);
      rect(c, sx - 3, sy - 6, 6, 14, '#dc2626');
      rect(c, sx - 3, sy - 2, 6, 2, '#fde047');
      rect(c, sx - 1, sy - 6, 2, 14, '#f87171');
      const nose = Skia.PathBuilder.Make();
      nose.moveTo(sx - 4, sy - 6);
      nose.lineTo(sx, sy - 12);
      nose.lineTo(sx + 4, sy - 6);
      nose.close();
      fill.setColor(col('#e2e8f0'));
      c.drawPath(nose.build(), fill);
      rect(c, sx - 1, sy + 8, 2, 4, '#78716c');
    }
  }

  // 11. Agua y mar de tinta por encima (el jugador se ve sumergido)
  const wf = Math.floor(t / 20) % 2;
  for (let r = r0; r <= r1; r++) {
    for (let cc = c0; cc <= c1; cc++) {
      const idx = r * w.cols + cc;
      const tt = w.tiles[idx];
      if (!isLiquid(tt)) continue;
      const up = r > 0 ? w.tiles[idx - w.cols] : T.AIR;
      const surface = !isLiquid(up) && !isSolidTile(up);
      let name: string;
      if (tt === T.INK_SEA) name = surface ? `t_ink_top_${wf}` : `t_ink_${wf}`;
      else if (tt === T.CLOUD_SEA) name = surface ? `t_cloud_sea_top_${(wf + cc) % 2}` : `t_cloud_sea_${wf}`;
      else if (tt === T.KELP) name = `t_kelp_${(wf + cc) % 2}`;
      else if (tt === T.LAVA) name = surface ? `t_lava_top_${(wf + cc) % 2}` : `t_lava_${wf}`;
      else name = surface ? `t_water_top_${(wf + cc) % 2}` : `t_water_${wf}`;
      batch.add(a.frames.get(name), cc * TS, r * TS);
    }
  }
  batch.flush(c);

  // Resplandor y chispas sobre la superficie de la lava
  if (w.realm === 'volcano') {
    fill.setColor(col('#ff7a12'));
    for (let r = r0; r <= r1; r++) {
      for (let cc = c0; cc <= c1; cc++) {
        const idx = r * w.cols + cc;
        if (w.tiles[idx] !== T.LAVA) continue;
        const up = r > 0 ? w.tiles[idx - w.cols] : T.AIR;
        if (isLiquid(up) || isSolidTile(up)) continue;
        fill.setAlphaf(0.16 + Math.sin(t * 0.08 + cc) * 0.05);
        c.drawRect(Skia.XYWHRect(cc * TS, r * TS - 24, TS, 24), fill);
        fill.setAlphaf(0.08);
        c.drawRect(Skia.XYWHRect(cc * TS, r * TS - 48, TS, 24), fill);
        if ((cc * 7 + Math.floor(t / 30)) % 5 === 0) {
          const k = (t % 30) / 30;
          circle(c, cc * TS + 10 + ((cc * 13) % 12), r * TS - k * 34, 2.2 * (1 - k) + 0.6, '#ffd34d');
        }
      }
    }
    fill.setAlphaf(1);
  }

  // Aletas de tiburón asomando sobre el mar de tinta
  for (const e of w.enemies) {
    if (e.kind !== 'ink_shark' || e.state !== 0) continue;
    const fx = e.x + e.w / 2;
    const surf = Math.floor(e.y / TS) * TS;
    batch.foot('o_shark_fin', fx, surf + 3);
    stroke.setColor(col('#f0abfc'));
    stroke.setAlphaf(0.6);
    stroke.setStrokeWidth(1.5);
    c.drawLine(fx - e.dir * 10, surf + 2, fx - e.dir * 22, surf + 2, stroke);
    stroke.setAlphaf(1);
  }
  batch.flush(c);

  // Rayos: aviso (columna parpadeante) y descarga
  for (const st of w.strikes) {
    if (st.x < cx0 - 60 || st.x > cx0 + viewW + 60) continue;
    if (st.warn > 0) {
      const ground = groundBelow(w, st.x, st.top);
      const blinkOn = st.warn < 24 ? t % 4 < 2 : t % 10 < 6;
      fill.setColor(col(st.fromBoss ? '#a5f3fc' : '#fde047'));
      fill.setAlphaf(blinkOn ? 0.22 : 0.08);
      c.drawRect(Skia.XYWHRect(st.x - 14, st.top, 28, ground - st.top), fill);
      fill.setAlphaf(1);
      ring(c, st.x, ground - 3, 10 + (st.warn % 12), st.fromBoss ? '#67e8f9' : '#facc15', 2);
      circle(c, st.x, st.top + 6, 6 + Math.sin(t * 0.5) * 2, '#e0e7ff');
    } else if (st.hit > 0) {
      const a2 = Math.min(1, st.hit / 8);
      bolt(c, st.x, st.top, st.bottom, st.x + st.hit, 9, '#fde047', 0.35 * a2);
      bolt(c, st.x, st.top, st.bottom, st.x + st.hit, 4, '#fef9c3', a2);
      bolt(c, st.x, st.top, st.bottom, st.x + st.hit, 1.5, '#ffffff', a2);
    }
  }

  // 12. Partículas y textos flotantes
  for (const pa of w.particles) {
    const k = pa.life / pa.maxLife;
    fill.setColor(col(pa.color));
    fill.setAlphaf(Math.min(1, k * 1.6));
    if (pa.shape === 2) {
      stroke.setColor(col(pa.color));
      stroke.setAlphaf(k);
      stroke.setStrokeWidth(3 * k + 1);
      c.drawCircle(pa.x, pa.y, pa.size + (1 - k) * 30, stroke);
      stroke.setAlphaf(1);
    } else if (pa.shape === 1) {
      const s = pa.size;
      c.drawRect(Skia.XYWHRect(pa.x - s, pa.y - 0.5, s * 2, 2), fill);
      c.drawRect(Skia.XYWHRect(pa.x - 0.5, pa.y - s, 2, s * 2), fill);
    } else {
      c.drawRect(Skia.XYWHRect(Math.round(pa.x), Math.round(pa.y), pa.size, pa.size), fill);
    }
  }
  fill.setAlphaf(1);
  if (w.realm === 'theater') {
    // R-32: the strings of the marionettes run up into the flies
    stroke.setColor(col('#e5e7eb'));
    stroke.setStrokeWidth(1);
    stroke.setAlphaf(0.55);
    for (const e of w.enemies) {
      if (e.kind === 'shadow_hound' && e.state === 9 && inView(e.x, e.y, 60)) {
        fill.setColor(col('#a78bfa'));
        fill.setAlphaf(0.25 + Math.sin(t * 0.06 + e.x) * 0.1);
        const ex = e.x + e.w / 2 + (e.dir < 0 ? -6 : 6);
        c.drawRect(Skia.XYWHRect(ex - 3, e.y + 6, 2, 2), fill);
        c.drawRect(Skia.XYWHRect(ex + 2, e.y + 6, 2, 2), fill);
        fill.setAlphaf(1);
      }
      if (e.kind !== 'marionette' || !inView(e.x, e.y, 120)) continue;
      const cx = e.x + e.w / 2;
      const top = Math.max(w.cameraY - 4, e.y - 8 * TS);
      c.drawLine(cx, top, cx, e.y + 2, stroke);
      c.drawLine(cx - 6, e.y - 10, cx - 8, e.y + (e.state === 2 ? 10 : 8), stroke);
      c.drawLine(cx + 6, e.y - 10, cx + 8, e.y + (e.state === 2 ? 10 : 8), stroke);
      c.drawLine(cx - 6, e.y - 10, cx + 6, e.y - 10, stroke);
    }
    stroke.setAlphaf(1);
  }
  if (w.realm === 'highlands') {
    // R-31: warm air rises in wisps over every vent in view
    const c0 = Math.max(1, Math.floor(w.cameraX / TS) - 1);
    const c1 = Math.min(w.cols - 2, Math.ceil((w.cameraX + viewW) / TS) + 1);
    const r0 = Math.max(1, Math.floor(w.cameraY / TS) - 1);
    const r1 = Math.min(w.rows - 1, Math.ceil((w.cameraY + viewH) / TS) + 12);
    fill.setColor(col('#ffffff'));
    for (let rr = r0; rr < r1; rr++) {
      for (let cc = c0; cc <= c1; cc++) {
        if (w.tiles[rr * w.cols + cc] !== T.UPDRAFT) continue;
        for (let i = 0; i < 3; i++) {
          const k = ((t * 1.6 + i * 37 + cc * 23) % 110) / 110;
          const wx = cc * TS + 8 + i * 8 + Math.sin(t * 0.08 + i + cc) * 4 + w.wind * k * 14;
          const wy = rr * TS - k * 320;
          fill.setAlphaf(0.35 * (1 - k));
          c.drawRect(Skia.XYWHRect(wx, wy, 2, 10), fill);
        }
      }
    }
    fill.setAlphaf(1);
  }
  for (const ft of w.floatTexts) {
    const s = 0.5;
    text(c, font, ft.text, ft.x - textWidth(font, ft.text, s) / 2, ft.y, ft.color, s);
  }

  c.restore();

  // 13. Ambiente, clima e iluminación (espacio de pantalla); no rain or
  // night inside a house (3.32)
  if (!(w.home && w.home.inside >= 0)) drawAtmosphere(c, w, viewW, viewH);
  if (w.realm === 'halls') {
    drawTenant(c, a, batch, w);
    drawSlip(c, w, viewW, viewH);
  }
  if (w.realm === 'reverie') drawDeepDream(c, w, viewW, viewH);

  // Burbujas de diálogo de aldeanos: encima del clima y la oscuridad para que
  // la lluvia, la nieve o las notas no tapen las letras
  if (w.talk >= 0 && w.talk < w.npcs.length) {
    c.save();
    c.translate(-Math.round(cx0) + shakeX, -Math.round(cy0) + shakeY);
    drawNpcBubble(c, w, font);
    c.restore();
  }
  // 3.49: the sign of the open portal
  if (w.portal.near) {
    c.save();
    c.translate(-Math.round(cx0) + shakeX, -Math.round(cy0) + shakeY);
    drawPortalSign(c, w, font);
    c.restore();
  }

  if (w.oddDoor) drawOddDoorSign(c, w);

  // Compañera luciérnaga (Imán de Orbes): brilla incluso en la oscuridad
  if (w.upgrades.orbMagnet) drawCompanion(c, w);

  if (opts.hud === false) return;
  drawHud(c, a, w, viewW, viewH, font, opts.showCompass !== false);
  if (w.introTimer > 0) drawIntro(c, w, viewW, viewH, font);
}

// ---------------------------------------------------------------------------
// Compañera, cartel de entrada y avisos de logro
// ---------------------------------------------------------------------------
const companion = { x: 0, y: 0, realm: '' as string, trail: [] as Array<{ x: number; y: number }> };
/** R-21: when the Gingerbread Golem's last stomp began (for its shockwave) */
const golemStomp = { state: 0, start: 0 };
/** R-22: when the Jade Mantis's slash began (for its crescent) */
const mantisSlash = { state: 0, start: 0 };
/** R-23: see-through layer for ghosts (you in ghost form and the Duke) */
const ghostLayer = Skia.Paint();
/** R-23: the same, tinted ghost-green */
const ghostTint = Skia.Paint();
ghostTint.setColorFilter(Skia.ColorFilter.MakeBlend(Skia.Color('#ccfbf1'), BlendMode.Modulate));
/** R-21: how far the world leans now (eases toward the tilt) */
const globeLean = { angle: 0, frame: -99 };

/** 3.41 Wonders: what they put in the world */
/** R-34: the logs hanging over the Rhino's plain, the falling ones and the
 * boomerang (spinning, with a faint trail) */
function drawSavanna(c: SkCanvas, batch: Batch, w: RealmView): void {
  const t = w.frame;
  for (let i = 0; i + 1 < w.ropeLogs.length; i += 2) {
    const sway = Math.sin(t * 0.05 + i) * 1.5;
    batch.center('o_hanging_log', w.ropeLogs[i] * TS + TS / 2 + sway, w.ropeLogs[i + 1] * TS + 10);
  }
  for (let i = 0; i + 1 < w.logs.length; i += 2) batch.center('o_hanging_log', w.logs[i], w.logs[i + 1] + 10);
  const b = w.boomerang;
  if (b) {
    fill.setColor(col('#fde68a'));
    for (let k = 1; k <= 3; k++) {
      fill.setAlphaf(0.25 / k);
      c.drawCircle(b.x - (b.back ? -1 : 1) * k * 5, b.y, 6, fill);
    }
    fill.setAlphaf(1);
    batch.center(`o_boomerang${Math.floor(b.t / 2) % 4}`, b.x, b.y);
  }
}

/** R-35: flying honey globs and the beeswax smoker cloud */
function drawApiary(c: SkCanvas, batch: Batch, w: RealmView): void {
  for (let i = 0; i + 1 < w.honeyShots.length; i += 2) {
    const sx = w.honeyShots[i];
    const sy = w.honeyShots[i + 1];
    fill.setColor(col('#fbbf24'));
    fill.setAlphaf(0.3);
    c.drawCircle(sx, sy, 10, fill);
    fill.setAlphaf(1);
    batch.center('o_honey_glob', sx, sy);
  }
  if (w.honeyShots.length) batch.flush(c);
  if (w.smokeTimer > 0) {
    const p = w.player;
    const cx = p.x + p.w / 2;
    const cy = p.y + p.h / 2;
    const k = (18 - w.smokeTimer) / 18;
    const rad = 24 + k * 76;
    stroke.setColor(col('#f8fafc'));
    stroke.setAlphaf(Math.max(0, 0.7 * (1 - k)));
    stroke.setStrokeWidth(4);
    c.drawCircle(cx, cy, rad, stroke);
    fill.setColor(col('#e2e8f0'));
    fill.setAlphaf(Math.max(0, 0.2 * (1 - k)));
    c.drawCircle(cx, cy, rad * 0.85, fill);
    stroke.setAlphaf(1);
    fill.setAlphaf(1);
  }
}

/** R-36: turquoise thermal jet wake behind Rumbo */
function drawCaldera(c: SkCanvas, w: RealmView): void {
  const g = w.guardian;
  if (g?.active && !g.defeated && !w.pressure) {
    // The arena vents: how much steam has built up. They boil over when an
    // eruption can flip the Nautilus
    const row = Math.max(1, Math.floor(w.cameraY / TS));
    const k = Math.min(1, w.steam / 90);
    for (let r = row; r < Math.min(w.mapRows, row + 14); r++) {
      for (let cc = Math.max(0, Math.floor(w.cameraX / TS) - 1); cc < Math.min(w.cols, Math.floor(w.cameraX / TS) + 32); cc++) {
        if (w.tiles[r * w.cols + cc] !== T.GEYSER_VENT || isSolidTile(w.tiles[(r - 1) * w.cols + cc])) continue;
        const [vx, vy] = [cc * TS + TS / 2, r * TS];
        rect(c, vx - 13, vy - 3, 26 * k, 3, k >= 1 ? '#a5f3fc' : '#0e7490');
        for (let i = 0; i < 4 && k >= 1; i++) {
          const q = ((w.frame + i * 9) % 36) / 36;
          fill.setColor(col('#e0f2fe'));
          fill.setAlphaf(0.7 * (1 - q));
          c.drawCircle(vx + Math.sin(i * 2.4 + w.frame * 0.1) * 8, vy - 4 - q * 30, 2 + q * 4, fill);
        }
        fill.setAlphaf(1);
      }
    }
  }
  if (w.jetTimer > 0) {
    const p = w.player;
    const cx = p.x + p.w / 2;
    const cy = p.y + p.h / 2;
    for (let i = 0; i < 3; i++) {
      const k = ((w.frame + i * 3) % 9) / 9;
      stroke.setColor(col(i % 2 === 0 ? '#67e8f9' : '#e0f2fe'));
      stroke.setAlphaf(0.75 * (1 - k));
      stroke.setStrokeWidth(2.5);
      c.drawCircle(cx - p.vx * (1.2 + i * 1.4), cy - p.vy * (1.2 + i * 1.4), 10 + k * 14, stroke);
    }
    stroke.setAlphaf(1);
  }
}

/** R-37: colored prism rays traveling from Rumbo */
function drawCitadel(c: SkCanvas, w: RealmView): void {
  for (let i = 0; i + 2 < w.prismRays.length; i += 3) {
    const rx = w.prismRays[i];
    const ry = w.prismRays[i + 1];
    const rc = w.prismRays[i + 2];
    const hex = rc === 2 ? '#10b981' : rc === 3 ? '#3b82f6' : '#f43f5e';
    const lit = rc === 2 ? '#a7f3d0' : rc === 3 ? '#bfdbfe' : '#fecdd3';
    fill.setColor(col(hex));
    fill.setAlphaf(0.32);
    c.drawCircle(rx, ry, 13, fill);
    fill.setAlphaf(1);
    diamond(c, rx, ry, 7, hex);
    diamond(c, rx, ry, 3.5, lit);
  }
}

/** R-38: arcing transmutation flasks and emerald Fizz Boost rings */
function drawAlchemy(c: SkCanvas, batch: Batch, w: RealmView): void {
  for (let i = 0; i + 1 < w.flasks.length; i += 2) {
    const fx = w.flasks[i];
    const fy = w.flasks[i + 1];
    fill.setColor(col('#4ade80'));
    fill.setAlphaf(0.28);
    c.drawCircle(fx, fy, 10, fill);
    fill.setAlphaf(1);
    batch.center('o_transmute_flask', fx, fy);
  }
  if (w.flasks.length) batch.flush(c);
  if (w.fizzTimer > 0) {
    const p = w.player;
    const cx = p.x + p.w / 2;
    const cy = p.y + p.h;
    const k = (14 - w.fizzTimer) / 14;
    stroke.setColor(col('#4ade80'));
    stroke.setAlphaf(Math.max(0, 0.8 * (1 - k)));
    stroke.setStrokeWidth(3);
    c.drawOval(Skia.XYWHRect(cx - (14 + k * 24), cy - 4 + k * 8, 28 + k * 48, 10), stroke);
    stroke.setAlphaf(1);
  }
}

/** The rooms of R-39 to R-41 that have a wall behind (first column, first
 * row, last column, last row) */
const BEYOND_ROOMS: Partial<Record<RealmView['realm'], Array<[number, number, number, number]>>> = {
  yarn: [[146, 11, 181, 49], [141, 58, 232, 65], [190, 51, 194, 57], [108, 37, 121, 40], [305, 46, 317, 49]],
  post: [[80, 23, 190, 83], [94, 20, 100, 22], [240, 55, 300, 83], [243, 52, 249, 54]],
  fossil: [[106, 50, 214, 57], [160, 41, 164, 49], [110, 36, 128, 39], [197, 39, 207, 39], [306, 36, 326, 39]],
};

/** R-39: the thread you throw, with a little hook at its end */
function drawYarn(c: SkCanvas, w: RealmView): void {
  if (w.threadTimer <= 0 || w.thread.length < 4) return;
  const [x0, y0, x1, y1] = w.thread;
  // It goes out, and then comes back taut
  const k = Math.min(1, (14 - w.threadTimer) / 5);
  const ex = x0 + (x1 - x0) * Math.max(0.2, k);
  const ey = y0 + (y1 - y0) * Math.max(0.2, k);
  for (const [hex, width] of [['#7a2230', 4], ['#ff5d6c', 2]] as Array<[string, number]>) {
    stroke.setColor(col(hex));
    stroke.setStrokeWidth(width);
    c.drawLine(x0, y0, ex, ey, stroke);
  }
  circle(c, ex, ey, 4, '#7a2230');
  circle(c, ex, ey, 2.5, '#fff1dc');
}

/** R-40: parcels, your stamp in the air and what wears it */
function drawPost(c: SkCanvas, batch: Batch, w: RealmView, viewW: number): void {
  const t = w.frame;
  let mark: [number, number, number] | null = null;
  for (let i = 0; i + 2 < w.parcels.length; i += 3) {
    const x = w.parcels[i];
    const y = w.parcels[i + 1];
    const on = w.parcels[i + 2] > 0;
    if (on) mark = [x, y - 14, 19];
    if (x < w.cameraX - 40 || x > w.cameraX + viewW + 40) continue;
    batch.foot(on ? 'o_parcel1' : 'o_parcel0', x, y + 2);
  }
  if (w.stampedCritter >= 0) {
    const e = w.enemies.find((v) => v.idx === w.stampedCritter);
    if (e) {
      mark = [e.x + e.w / 2, e.y + e.h / 2, 21];
      batch.center('o_stamp', e.x + e.w / 2, e.y - 10 + Math.sin(t * 0.12) * 2);
    }
  }
  for (let i = 0; i + 1 < w.stampShots.length; i += 2) batch.center('o_stamp', w.stampShots[i], w.stampShots[i + 1]);
  batch.flush(c);
  if (!mark) return;
  // Where you would go: a blue ring and a dotted trail from you to it
  const [mx, my, mr] = mark;
  const ready = w.swapCool === 0;
  ring(c, mx, my, mr + Math.sin(t * 0.15) * 1.5, ready ? '#7fa8ff' : '#94a3b8', 2);
  const px = w.player.x + w.player.w / 2;
  const py = w.player.y + w.player.h / 2;
  const d = Math.hypot(mx - px, my - py);
  if (d < 50) return;
  const n = Math.min(24, Math.floor(d / 22));
  fill.setColor(col('#c7d8ff'));
  fill.setAlphaf(ready ? 0.5 : 0.2);
  for (let i = 1; i < n; i++) {
    const k = (i + ((t / 24) % 1)) / (n + 1);
    c.drawCircle(px + (mx - px) * k, py + (my - py) * k, 1.8, fill);
  }
  fill.setAlphaf(1);
}

/** R-41: pebbles in the air, and the dust of Nub's charge */
function drawFossil(c: SkCanvas, batch: Batch, w: RealmView): void {
  for (let i = 0; i + 1 < w.pebbles.length; i += 2) batch.center('o_pebble', w.pebbles[i], w.pebbles[i + 1]);
  if (w.pebbles.length) batch.flush(c);
  if (w.nubOn && w.nubCharge > 0) {
    const p = w.player;
    const back = p.facing > 0 ? p.x - 6 : p.x + p.w + 6;
    for (let k = 0; k < 4; k++) {
      const s = ((w.frame * 3 + k * 9) % 30) / 30;
      fill.setColor(col('#f3d9a8'));
      fill.setAlphaf(0.6 * (1 - s));
      c.drawCircle(back - p.facing * s * 26, p.y + p.h - 5 - s * 8, 3 + s * 5, fill);
    }
    fill.setAlphaf(1);
  }
}

/** Guardians of R-39 to R-41: the warning, the opening and the time it stays */
function drawBeyondFoe(c: SkCanvas, font: SkFont | null | undefined, w: RealmView, g: NonNullable<RealmView['guardian']>, t: number): void {
  if (g.defeated) return;
  const gx = g.x + g.w / 2;
  const bang = (x: number, y: number) => {
    if (t % 8 < 5) text(c, font, '!', x - 3, y, '#fde047', 1);
  };
  if (g.state === 3) {
    // Knocked over: stars, and the time left to stomp it
    for (let i = 0; i < 3; i++) {
      const ang = t * 0.16 + i * 2.1;
      diamond(c, gx + Math.cos(ang) * 28, g.y + 6 + Math.sin(ang) * 6, 3, '#fde047');
    }
    arc(c, gx, g.y - 14, 12, '#fde047', 3, Math.min(1, g.stun / 200) * 360);
    return;
  }
  if (g.kind === 'king_tangle') {
    if (g.state === 1) {
      // Its loose end is out: pull it
      const dir = w.tangleDir < 0 ? -1 : 1;
      const x0 = gx + dir * (g.w / 2 - 6);
      const y0 = g.y + g.h - 18;
      for (const [hex, width] of [['#7a2230', 6], ['#ffe08a', 3]] as Array<[string, number]>) {
        stroke.setColor(col(hex));
        stroke.setStrokeWidth(width);
        let px = x0;
        let py = y0;
        for (let i = 1; i <= 7; i++) {
          const nx = x0 + dir * i * 7;
          const ny = y0 + Math.sin(i * 0.9 + t * 0.2) * (2 + i * 0.8);
          c.drawLine(px, py, nx, ny, stroke);
          px = nx;
          py = ny;
        }
      }
      ring(c, x0 + dir * 49, y0, 9 + Math.sin(t * 0.25) * 3, '#fde047', 2);
      bang(gx, g.y - 12);
    }
    // The pulls it still takes
    if (g.state !== 4) for (let k = 0; k < w.tanglePulls; k++) circle(c, gx + (k - (w.tanglePulls - 1) / 2) * 14, g.y + g.h + 10, 4, '#ffe08a');
  } else if (g.kind === 'grand_franker') {
    if (g.state === 1 || g.state === 2) {
      // What it is about to press
      let y = g.y + g.h;
      const cc = Math.floor(gx / TS);
      while (y < g.y + 16 * TS && !isSolidTile(w.tiles[Math.floor(y / TS) * w.cols + cc] ?? T.AIR)) y += TS;
      y = Math.floor(y / TS) * TS;
      fill.setColor(col('#d6404a'));
      fill.setAlphaf(0.16 + (t % 10 < 5 ? 0.1 : 0));
      c.drawRect(Skia.XYWHRect(g.x + 6, g.y + g.h, g.w - 12, Math.max(0, y - g.y - g.h)), fill);
      fill.setAlphaf(1);
      rect(c, g.x + 4, y - 3, g.w - 8, 3, t % 10 < 5 ? '#fde047' : '#d6404a');
      if (g.state === 1) bang(gx, g.y - 10);
    }
  } else if (g.kind === 'bonehorn') {
    const dir = w.boneDir < 0 ? -1 : 1;
    if (g.state === 1) {
      // Pawing the ground: here it comes
      for (let k = 0; k < 3; k++) {
        const s = ((t * 2 + k * 10) % 30) / 30;
        fill.setColor(col('#f3d9a8'));
        fill.setAlphaf(0.7 * (1 - s));
        c.drawCircle(gx - dir * (20 + s * 30), g.y + g.h - 6 - s * 10, 4 + s * 5, fill);
      }
      fill.setAlphaf(1);
      bang(gx + dir * 26, g.y - 10);
    } else if (g.state === 5) {
      // Horns stuck: ram it from behind
      const ax = gx - dir * (g.w / 2 + 18 + Math.sin(t * 0.25) * 4);
      for (let k = 0; k < 8; k++) rect(c, ax + dir * k - 1, g.y + g.h / 2 - (8 - k), 2, (8 - k) * 2, '#d9a4ff');
      rect(c, Math.min(ax, ax - dir * 12), g.y + g.h / 2 - 3, 12, 6, '#d9a4ff');
      for (const s of [-1, 1]) if (t % 12 < 7) circle(c, gx + dir * (g.w / 2), g.y + 14 + s * 10, 3, '#e2e8f0');
    }
    if (g.state !== 4) for (let k = 0; k < w.boneRams; k++) circle(c, gx + (k - (w.boneRams - 1) / 2) * 14, g.y + g.h + 10, 4, '#d9a4ff');
  }
}

function drawWonders(c: SkCanvas, batch: Batch, w: RealmView, viewW: number, viewH: number): void {
  const t = w.frame;
  const x0 = w.cameraX - 40;
  const x1 = w.cameraX + viewW + 40;
  const y0 = w.cameraY - 60;
  const y1 = w.cameraY + viewH + 40;
  // Golden orbs of an Orb Shower (they blink before they fade)
  for (const o of w.wonderOrbs) {
    if (o.x < x0 || o.x > x1 || o.y < y0 || o.y > y1) continue;
    if (o.life < 90 && Math.floor(t / 4) % 2 === 0) continue;
    fill.setColor(col('#fde68a'));
    fill.setAlphaf(0.3);
    c.drawCircle(o.x, o.y, 10, fill);
    fill.setAlphaf(1);
    circle(c, o.x, o.y, 6, '#f59e0b');
    circle(c, o.x, o.y, 4.5, '#fbbf24');
    circle(c, o.x - 1.5, o.y - 1.5, 1.6, '#fffbeb');
  }
  // The Guiding Wisp: a mint glow with a trail, and a little arrow toward
  // what it found
  const wp = w.wisp;
  if (wp) {
    for (let i = 4; i >= 1; i--) {
      const k = i / 5;
      const tx = wp.x - Math.cos(t * 0.1 - i * 0.5) * 6 * k;
      const ty = wp.y + i * 3 + Math.sin(t * 0.13 + i) * 2;
      fill.setColor(col('#a7f3d0'));
      fill.setAlphaf(0.25 * (1 - k));
      c.drawCircle(tx, ty, 5 - i * 0.7, fill);
    }
    fill.setColor(col('#6ee7b7'));
    fill.setAlphaf(0.22 + Math.sin(t * 0.2) * 0.06);
    c.drawCircle(wp.x, wp.y, 16, fill);
    fill.setAlphaf(1);
    circle(c, wp.x, wp.y, 6, '#d1fae5');
    circle(c, wp.x, wp.y, 3.5, '#ffffff');
    const ang = Math.atan2(wp.ty - wp.y, wp.tx - wp.x);
    const ax = wp.x + Math.cos(ang) * 14;
    const ay = wp.y + Math.sin(ang) * 14;
    stroke.setColor(col('#ecfdf5'));
    stroke.setStrokeWidth(2);
    c.drawLine(ax, ay, ax - Math.cos(ang - 0.6) * 6, ay - Math.sin(ang - 0.6) * 6, stroke);
    c.drawLine(ax, ay, ax - Math.cos(ang + 0.6) * 6, ay - Math.sin(ang + 0.6) * 6, stroke);
  }
  // The Wishing Star: falls with a long tail, then waits on the ground
  const st = w.wishStar;
  if (st && st.x > x0 && st.x < x1 && st.y > y0 - 200 && st.y < y1) {
    if (!st.landed) {
      for (let i = 1; i <= 8; i++) {
        fill.setColor(col(PRISM[(i + Math.floor(t / 4)) % PRISM.length]));
        fill.setAlphaf(0.5 * (1 - i / 9));
        c.drawCircle(st.x, st.y - i * 9, 5 - i * 0.4, fill);
      }
      fill.setAlphaf(1);
    }
    const fading = st.landed && st.life < 150 && Math.floor(t / 5) % 2 === 0;
    if (!fading) {
      fill.setColor(col('#fef08a'));
      fill.setAlphaf(0.28 + Math.sin(t * 0.25) * 0.08);
      c.drawCircle(st.x, st.y, 22, fill);
      fill.setAlphaf(1);
      batch.center(Math.floor(t / 6) % 2 ? 'o_super_star1' : 'o_super_star0', st.x, st.y + (st.landed ? Math.sin(t * 0.12) * 2 : 0));
      batch.flush(c);
    }
  }
}

const WONDER_LABEL = ['', 'ORB SHOWER', 'MOON HOP', 'GUIDING WISP', 'LUCKY HOUR', 'WISHING STAR'];
const WONDER_COLOR = ['', '#fbbf24', '#c7d2fe', '#6ee7b7', '#facc15', '#fde047'];

function drawCompanion(c: SkCanvas, w: RealmView): void {
  const p = w.player;
  const t = w.frame;
  const tx = p.x + p.w / 2 - p.facing * 26 + Math.cos(t * 0.05) * 8;
  const ty = p.y - 14 + Math.sin(t * 0.09) * 6;
  if (companion.realm !== w.realm + w.cols || Math.hypot(companion.x - tx, companion.y - ty) > 400) {
    companion.x = tx;
    companion.y = ty;
    companion.realm = w.realm + w.cols;
    companion.trail = [];
  }
  companion.x += (tx - companion.x) * 0.1;
  companion.y += (ty - companion.y) * 0.1;
  if (t % 3 === 0) {
    companion.trail.push({ x: companion.x, y: companion.y });
    if (companion.trail.length > 8) companion.trail.shift();
  }
  const sx = companion.x - w.cameraX;
  const sy = companion.y - w.cameraY;
  companion.trail.forEach((pt, i) => {
    fill.setColor(col('#fff6a0'));
    fill.setAlphaf((i / companion.trail.length) * 0.35);
    c.drawRect(Skia.XYWHRect(Math.round(pt.x - w.cameraX), Math.round(pt.y - w.cameraY), 2, 2), fill);
  });
  fill.setColor(col('#fde047'));
  fill.setAlphaf(0.16 + Math.sin(t * 0.2) * 0.05);
  c.drawCircle(sx, sy, 22, fill);
  fill.setAlphaf(0.3);
  c.drawCircle(sx, sy, 10, fill);
  fill.setAlphaf(1);
  const flap = Math.floor(t / 4) % 2 === 0;
  rect(c, Math.round(sx) - 5, Math.round(sy) - (flap ? 5 : 3), 4, flap ? 3 : 2, '#e0f2fe');
  rect(c, Math.round(sx) + 1, Math.round(sy) - (flap ? 5 : 3), 4, flap ? 3 : 2, '#e0f2fe');
  rect(c, Math.round(sx) - 2, Math.round(sy) - 2, 4, 4, '#fff6a0');
  rect(c, Math.round(sx) - 1, Math.round(sy) - 1, 2, 2, '#ffffff');
}

function drawIntro(c: SkCanvas, w: RealmView, viewW: number, viewH: number, font: SkFont | null | undefined): void {
  const k = w.introTimer;
  if (k > 205) {
    fill.setColor(col('#05030f'));
    fill.setAlphaf(Math.min(1, (k - 205) / 35));
    c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
    fill.setAlphaf(1);
  }
  const alpha = Math.min(1, k / 40, (240 - k) / 25);
  if (alpha <= 0) return;
  const title = w.name;
  const sub = w.code + (w.engineBackend === 'native' ? '' : '');
  const tw = textWidth(font, title, 0.9);
  const y = viewH * 0.3;
  fill.setColor(col('#05030f'));
  fill.setAlphaf(0.55 * alpha);
  c.drawRect(Skia.XYWHRect(0, y - 34, viewW, 56), fill);
  fill.setAlphaf(1);
  const layerPaint = Skia.Paint();
  layerPaint.setAlphaf(alpha);
  c.saveLayer(layerPaint);
  text(c, font, sub, viewW / 2 - textWidth(font, sub, 0.5) / 2, y - 16, '#fde047', 0.5);
  text(c, font, title, viewW / 2 - tw / 2, y + 12, '#ffffff', 0.9);
  c.restore();
}

export interface Toast {
  title: string;
  desc: string;
  /** Fotogramas restantes */
  t: number;
  /** 3.19: sprite en lugar del trofeo y otra etiqueta (Bestiario) */
  sprite?: string;
  tag?: string;
  /** Vestuario: traje recién ganado (se dibuja a Rumbo con él) */
  outfit?: string;
}

/** Aviso de logro desbloqueado (espacio de pantalla, sobre el HUD). */
export function drawToast(c: SkCanvas, font: SkFont | null | undefined, viewW: number, toast: Toast): void {
  initPaints();
  const slide = Math.min(1, (180 - toast.t) / 12, toast.t / 12);
  const s1 = 0.48;
  const s2 = 0.38;
  const head = tl(toast.tag ?? 'ACHIEVEMENT! ') + tl(toast.title);
  const w = Math.max(textWidth(font, head, s1), textWidth(font, toast.desc, s2)) + 62;
  const x = (viewW - w) / 2;
  const y = -48 + slide * 104;
  rrect(c, x, y, w, 40, 10, '#0f172a');
  stroke.setColor(col(toast.outfit ? '#f472b6' : toast.sprite ? '#4ade80' : '#facc15'));
  stroke.setStrokeWidth(2);
  c.drawRRect(Skia.RRectXY(Skia.XYWHRect(x, y, w, 40), 10, 10), stroke);
  const a = toast.sprite || toast.outfit ? getRenderAssets() : null;
  const f = toast.sprite ? a?.frames.get(toast.sprite) : undefined;
  if (a && toast.outfit) {
    // Rumbo con el traje nuevo, a 2x
    const img = outfitImage(toast.outfit);
    c.drawImageRectOptions(img.image, Skia.XYWHRect(0, 0, img.w, img.h), Skia.XYWHRect(x + 21 - img.w, y + 20 - img.h, img.w * 2, img.h * 2), a.sampling.filter, a.sampling.mipmap, a.spritePaint);
  } else if (a && f) {
    // 3.19: la especie recién descubierta, dentro de un cuadrito de 30 px
    const k = Math.min(30 / f.w, 30 / f.h, 2);
    c.drawImageRectOptions(a.atlas, f.src, Skia.XYWHRect(x + 21 - (f.w * k) / 2, y + 20 - (f.h * k) / 2, f.w * k, f.h * k), a.sampling.filter, a.sampling.mipmap, a.spritePaint);
  } else {
    // Trofeo
    rect(c, x + 14, y + 10, 14, 10, '#facc15');
    rect(c, x + 11, y + 11, 3, 5, '#facc15');
    rect(c, x + 28, y + 11, 3, 5, '#facc15');
    rect(c, x + 19, y + 20, 4, 6, '#ca8a04');
    rect(c, x + 15, y + 26, 12, 3, '#ca8a04');
    rect(c, x + 16, y + 12, 3, 4, '#fff7c0');
  }
  text(c, font, head, x + 40, y + 17, toast.outfit ? '#f9a8d4' : toast.sprite ? '#86efac' : '#fde047', s1);
  text(c, font, toast.desc, x + 40, y + 32, '#e2e8f0', s2);
}

/** The ponds of R-34 to R-41: first column, the one after the last, and the
 * row of the water */
const PONDS: Partial<Record<RealmView['realm'], Array<[number, number, number]>>> = {
  savanna: [[148, 152, 74], [195, 201, 92]],
  apiary: [[46, 51, 110], [202, 208, 38], [332, 339, 110]],
  caldera: [[2, 7, 40], [209, 213, 108], [322, 328, 44]],
  citadel: [[133, 137, 74], [338, 343, 74]],
  alchemy: [[28, 32, 16], [341, 346, 78]],
  yarn: [[31, 35, 50], [280, 284, 50]],
  post: [[26, 30, 84], [200, 204, 84]],
  fossil: [[31, 35, 40], [279, 283, 40]],
};

/** Cardúmenes deterministas: sólo se dibujan si caen en agua dentro de la vista. */
function drawFish(c: SkCanvas, batch: Batch, w: RealmView, viewW: number, viewH: number): void {
  const t = w.frame;
  let x0 = 0;
  let x1 = 0;
  let y0 = 0;
  let y1 = 0;
  let n = 0;
  if (w.realm === 'magnet' && w.waterRow > 0) {
    x0 = 2 * TS;
    x1 = (w.cols - 2) * TS;
    y0 = (w.waterRow + 2) * TS;
    y1 = (w.mapRows - 8) * TS;
    n = 70;
  } else if (w.realm === 'tides') {
    // R-19: peces en el puerto (sólo donde la marea dejó agua)
    x0 = 44 * TS;
    x1 = 296 * TS;
    y0 = 80 * TS;
    y1 = 89.5 * TS;
    n = 46;
  } else if (PONDS[w.realm]) {
    // R-34..R-38: fish in the pond nearest to the camera
    const mid = w.cameraX / TS + 12;
    const [c0, c1, top] = PONDS[w.realm]!.reduce((a, b) => (Math.abs(b[0] - mid) < Math.abs(a[0] - mid) ? b : a));
    x0 = (c0 + 0.3) * TS;
    x1 = (c1 - 0.3) * TS;
    y0 = (top + 0.4) * TS;
    y1 = (top + 1.8) * TS;
    n = 3;
  } else if (w.realm === 'foundry') {
    // R-33: catfish in the quench tank and in the pond of the Cooling Yard
    const west = w.cameraX < 200 * TS;
    x0 = (west ? 40.3 : 330.3) * TS;
    x1 = (west ? 43.7 : 334.7) * TS;
    y0 = 74.4 * TS;
    y1 = 76.6 * TS;
    n = 3;
  } else if (w.realm === 'theater') {
    // R-32: koi in the foyer fountain
    x0 = 40.3 * TS;
    x1 = 43.7 * TS;
    y0 = 74.4 * TS;
    y1 = 76.6 * TS;
    n = 3;
  } else if (w.realm === 'highlands') {
    // R-31: trout in the village pond and in the hamlet's pond
    const west = w.cameraX < 200 * TS;
    x0 = (west ? 38.3 : 349.3) * TS;
    x1 = (west ? 42.7 : 354.7) * TS;
    y0 = (west ? 74.4 : 66.4) * TS;
    y1 = (west ? 76.6 : 68.6) * TS;
    n = 4;
  } else if (w.realm === 'temple') {
    // R-24: little golden fish in the two oasis ponds
    const west = w.cameraX < 200 * TS;
    x0 = (west ? 43.3 : 349.3) * TS;
    x1 = (west ? 48.7 : 354.7) * TS;
    y0 = (west ? 74.4 : 66.4) * TS;
    y1 = (west ? 76.6 : 68.6) * TS;
    n = 4;
  } else if (w.realm === 'manor') {
    // R-23: pale fish in the moonlit garden pond
    x0 = 324.3 * TS;
    x1 = 331.7 * TS;
    y0 = 72.4 * TS;
    y1 = 75.6 * TS;
    n = 4;
  } else if (w.realm === 'bamboo') {
    // R-22: koi in the Tea House pond
    x0 = 186.3 * TS;
    x1 = 192.7 * TS;
    y0 = 64.4 * TS;
    y1 = 67.6 * TS;
    n = 5;
  } else if (w.realm === 'globe') {
    // R-21: fish in the Toy Market pool
    x0 = 340.3 * TS;
    x1 = 347.7 * TS;
    y0 = 70.4 * TS;
    y1 = 73.6 * TS;
    n = 5;
  } else if (w.realm === 'seasons') {
    // R-20: peces en el estanque del campamento (bajo el hielo en invierno no se ven)
    if (w.season === 3) return;
    x0 = 343.3 * TS;
    x1 = 350.7 * TS;
    y0 = 70.4 * TS;
    y1 = 73.6 * TS;
    n = 5;
  } else if (w.realm === 'roots') {
    x0 = 216 * TS;
    x1 = 256 * TS;
    y0 = 75 * TS;
    y1 = 78.5 * TS;
    n = 8;
  } else return;
  for (let i = 0; i < n; i++) {
    const bx = x0 + ((i * 7919) % 1000) / 1000 * (x1 - x0);
    const by = y0 + ((i * 6271) % 1000) / 1000 * (y1 - y0);
    const sp = 0.004 + (i % 5) * 0.0015;
    const ph = Math.sin(t * sp + i * 1.7);
    const x = bx + ph * 90;
    const y = by + Math.sin(t * 0.03 + i) * 10;
    if (x < w.cameraX - 20 || x > w.cameraX + viewW + 20 || y < w.cameraY - 20 || y > w.cameraY + viewH + 20) continue;
    const tile = w.tiles[Math.floor(y / TS) * w.cols + Math.floor(x / TS)];
    if (tile !== T.WATER && tile !== T.KELP) continue;
    const right = Math.cos(t * sp + i * 1.7) > 0;
    const kind = i % 3 === 0 ? 'a' : 'b';
    // El arte base mira a la izquierda; la versión _l (espejada) mira a la derecha
    batch.center(`o_fish_${kind}${Math.floor((t + i * 5) / 10) % 2}${right ? '_l' : ''}`, x, y, 2);
  }
  batch.flush(c);
}

/** 3.49: while ▲ goes in, what the next medal still needs, so you know it
 *  before you leave. At the foot of the portal: over it the HUD would hide it */
function drawPortalSign(c: SkCanvas, w: RealmView, font: SkFont | null | undefined): void {
  const s = 0.42;
  const next = nextMedal(w);
  const head = '▲: ENTER THE PORTAL';
  const goal = next ? trf('NEXT MEDAL: {0}', tl(MEDAL_NAME[next.tier])) : 'GOLD MEDAL: nothing left to find!';
  const lines = [goal, ...(next?.missing ?? [])];
  const bw = Math.max(textWidth(font, head, s), ...lines.map((l) => textWidth(font, l, s))) + 20;
  const bh = 22 + lines.length * 12;
  const bx = Math.round(w.portal.x - bw / 2);
  const by = Math.round(w.portal.y + 12);
  rrect(c, bx, by, bw, bh, 6, '#0f172a');
  stroke.setAntiAlias(true);
  stroke.setColor(col('#38bdf8'));
  stroke.setStrokeWidth(2);
  c.drawRRect(Skia.RRectXY(Skia.XYWHRect(bx, by, bw, bh), 6, 6), stroke);
  text(c, font, head, bx + 10, by + 14, '#7dd3fc', s);
  lines.forEach((l, i) => text(c, font, l, bx + 10, by + 28 + i * 12, i === 0 ? '#fde047' : '#f8fafc', s));
}

function drawNpcBubble(c: SkCanvas, w: RealmView, font: SkFont | null | undefined): void {
  const n = w.npcs[w.talk];
  const s = 0.42;
  let lines: string[];
  let header = n.name;
  let accent = '#fde047';
  if (n.kind === 'merchant' && n.shop.length > 0) {
    const idx = n.shop.findIndex((_, i) => (n.soldMask & (1 << i)) === 0);
    if (idx < 0) {
      lines = ['You\'ve bought everything! Thanks.'];
    } else {
      const it = n.shop[idx];
      const ok = w.orbs >= it.price;
      lines = [trf('{0} — {1} orbs', tl(it.label), it.price), ok ? '▲ to buy' : trf('You need {0} more orbs', it.price - w.orbs)];
      accent = ok ? '#86efac' : '#fca5a5';
    }
    header = trf('{0} • SHOP', tl(n.name));
  } else if (n.kind === 'miner' && n.shop.some((_, i) => (n.soldMask & (1 << i)) === 0)) {
    // La Minera (3.11): un consejo que va rotando y la mejora del taladro que vende
    const idx = n.shop.findIndex((_, i) => (n.soldMask & (1 << i)) === 0);
    const it = n.shop[idx];
    const ok = w.orbs >= it.price;
    const tip = n.lines.length ? n.lines[Math.floor(w.frame / 300) % n.lines.length] : '';
    lines = [...wrap(font, tip, 230, s), trf('{0} — {1} orbs', tl(it.label), it.price), ok ? '▲ to buy' : trf('You need {0} more orbs', it.price - w.orbs)];
    accent = ok ? '#86efac' : '#fca5a5';
    header = trf('{0} • VEINS', tl(n.name));
  } else if (w.quest && w.quest.npc === w.talk && w.questState < 3) {
    const strip = (x: string) => x.replace(/^[^:]+:\s*/, '');
    header = trf('{0} • QUEST', tl(n.name));
    accent = '#fb923c';
    if (w.questState === 2) {
      lines = wrap(font, trf('You found {0}!', tl(w.quest.item).toLowerCase()), 230, s);
      lines.push('▲ hand it over');
    } else if (w.questState === 1) {
      lines = wrap(font, strip(tl(w.quest.waiting)), 230, s);
    } else {
      lines = wrap(font, strip(tl(w.quest.offer)), 230, s);
      lines.push('▲ accept quest');
    }
  } else if (oddLine(w)) {
    // R-25 dreaming, R-26 in the dark: they say other things
    lines = wrap(font, oddLine(w), 230, s);
    accent = '#f0abfc';
    lines.push('▲ ...');
  } else {
    lines = wrap(font, n.lines[n.line % n.lines.length] ?? '', 230, s);
    lines.push(`▲ ${n.line + 1}/${n.lines.length}`);
  }
  const maxW = Math.max(textWidth(font, header, s), ...lines.map((l) => textWidth(font, l, s)));
  const bw = maxW + 20;
  const bh = 22 + lines.length * 12;
  const bx = Math.round(n.x - bw / 2);
  const by = Math.round(n.y - 52 - bh);
  rrect(c, bx, by, bw, bh, 6, '#0f172a');
  stroke.setAntiAlias(true);
  stroke.setColor(col(accent));
  stroke.setStrokeWidth(2);
  c.drawRRect(Skia.RRectXY(Skia.XYWHRect(bx, by, bw, bh), 6, 6), stroke);
  const tail = Skia.PathBuilder.Make();
  tail.moveTo(n.x - 6, by + bh);
  tail.lineTo(n.x + 6, by + bh);
  tail.lineTo(n.x, by + bh + 8);
  tail.close();
  fill.setColor(col('#0f172a'));
  c.drawPath(tail.build(), fill);
  text(c, font, header, bx + 10, by + 14, accent, s);
  const shopBubble = n.kind === 'merchant' || (n.kind === 'miner' && header.endsWith('VEINS'));
  lines.forEach((l, i) => text(c, font, l, bx + 10, by + 28 + i * 12, i === lines.length - 1 && !shopBubble ? '#94a3b8' : '#f8fafc', s));
}

// ---------------------------------------------------------------------------
// Atmósfera: luciérnagas, lluvia, polvo, burbujas y oscuridad con linterna
// ---------------------------------------------------------------------------
function drawAtmosphere(c: SkCanvas, w: RealmView, viewW: number, viewH: number): void {
  const t = w.frame;
  const p = w.player;
  const px = p.x + p.w / 2 - w.cameraX;
  const py = p.y + p.h / 2 - w.cameraY;
  const prow = (p.y + p.h / 2) / TS;
  const pcol = Math.max(0, Math.min(w.cols - 1, Math.floor((p.x + p.w / 2) / TS)));
  const below = prow - w.surface[pcol];

  if (w.realm === 'roots') {
    const phase = w.hasDayNight ? (w.clock % w.dayLength) / w.dayLength : 0;
    const raining = !w.isNight && phase > 0.18 && phase < 0.34 && below < 3;
    if (raining) {
      fill.setColor(col('#1e3a5f'));
      fill.setAlphaf(0.18);
      c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
      fill.setColor(col('#bfe3ff'));
      fill.setAlphaf(0.55);
      for (let i = 0; i < 70; i++) {
        const x = (i * 97 + t * 3 - w.cameraX * 0.5) % (viewW + 40);
        const y = (i * 53 + t * 11) % (viewH + 20);
        c.drawRect(Skia.XYWHRect((x + viewW + 40) % (viewW + 40) - 20, y - 20, 1.5, 12), fill);
      }
      fill.setAlphaf(1);
    }
    if (w.isNight && below < 4) {
      for (let i = 0; i < 18; i++) {
        const x = ((i * 131 - w.cameraX * 0.6 + Math.sin(t * 0.02 + i) * 30) % viewW + viewW) % viewW;
        const y = ((i * 71 + Math.cos(t * 0.017 + i * 2) * 24) % viewH + viewH) % viewH;
        const on = Math.sin(t * 0.08 + i * 1.7) > 0;
        if (!on) continue;
        fill.setColor(col('#fff6a0'));
        fill.setAlphaf(0.35);
        c.drawCircle(x, y, 5, fill);
        fill.setAlphaf(1);
        c.drawRect(Skia.XYWHRect(x - 1, y - 1, 2, 2), fill);
      }
    } else if (!w.isNight && below < 2 && !raining) {
      fill.setColor(col('#fff4c0'));
      fill.setAlphaf(0.7);
      for (let i = 0; i < 10; i++) {
        const x = ((i * 157 - w.cameraX * 0.4 + t * 0.4) % viewW + viewW) % viewW;
        const y = ((i * 89 + t * 0.35 + Math.sin(t * 0.03 + i) * 10) % viewH + viewH) % viewH;
        c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
      }
      fill.setAlphaf(1);
    }
    let dark = 0;
    if (below > 2) dark = Math.min(0.72, 0.3 + (below - 2) * 0.012);
    if (w.isNight) dark = Math.max(dark, 0.42);
    if (dark > 0) darkness(c, viewW, viewH, px, py, dark, below > 2 ? 170 : 210);
    return;
  }
  if (w.realm === 'magnet') {
    const depth = prow - w.waterRow;
    if (depth > 0) {
      fill.setColor(col('#d8f4ff'));
      fill.setAlphaf(0.5);
      for (let i = 0; i < 14; i++) {
        const x = ((i * 113 - w.cameraX * 0.3 + Math.sin(t * 0.03 + i) * 8) % viewW + viewW) % viewW;
        const y = viewH - ((t * (0.6 + (i % 3) * 0.3) + i * 67) % (viewH + 20));
        stroke.setColor(col('#d8f4ff'));
        stroke.setAlphaf(0.45);
        stroke.setStrokeWidth(1);
        c.drawCircle(x, y, 2 + (i % 3), stroke);
      }
      stroke.setAlphaf(1);
      fill.setAlphaf(1);
      const dark = Math.min(0.78, depth * 0.012);
      if (dark > 0.05) darkness(c, viewW, viewH, px, py, dark, 190, '#020a1e');
    }
    return;
  }
  if (w.realm === 'storm') {
    const flash = w.strikes.reduce((m, s2) => Math.max(m, s2.hit), 0);
    if (flash > 8) {
      fill.setColor(col('#f5f3ff'));
      fill.setAlphaf(((flash - 8) / 6) * 0.35);
      c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
      fill.setAlphaf(1);
    }
    // Brillos de viento
    fill.setColor(col('#e0e7ff'));
    fill.setAlphaf(0.5);
    for (let i = 0; i < 10; i++) {
      const x = ((i * 173 - w.cameraX * 0.6 - t * 1.6) % viewW + viewW) % viewW;
      const y = ((i * 97 + Math.sin(t * 0.03 + i) * 16) % viewH + viewH) % viewH;
      c.drawRect(Skia.XYWHRect(x, y, 8, 1), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'clock') {
    // Polvo dorado flotando en la luz del atardecer (quieto si el tiempo está detenido)
    const tt = w.timeFreeze > 0 ? w.frame - (210 - w.timeFreeze) : t;
    fill.setColor(col('#ffe9b0'));
    fill.setAlphaf(0.55);
    for (let i = 0; i < 14; i++) {
      const x = ((i * 151 - w.cameraX * 0.5 + tt * 0.4) % viewW + viewW) % viewW;
      const y = ((i * 89 + Math.sin(tt * 0.02 + i) * 18 - tt * 0.2) % viewH + viewH) % viewH;
      c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
    }
    fill.setAlphaf(1);
    if (w.timeFreeze > 0) {
      // Mundo en pausa: velo azulado, viñeta y un gran reloj fantasma
      const k = Math.min(1, (210 - w.timeFreeze) / 12, w.timeFreeze / 20);
      fill.setColor(col('#93c5fd'));
      fill.setAlphaf(0.14 * k);
      c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
      fill.setAlphaf(1);
      darkness(c, viewW, viewH, viewW / 2, viewH / 2, 0.35 * k, Math.max(viewW, viewH) * 0.42, '#0b1530');
      const cx = viewW / 2;
      const cy = viewH / 2;
      const R = Math.min(viewW, viewH) * 0.42;
      stroke.setColor(col('#e0f2fe'));
      stroke.setAlphaf(0.16 * k);
      stroke.setStrokeWidth(3);
      c.drawCircle(cx, cy, R, stroke);
      for (let i = 0; i < 12; i++) {
        const ang = (i / 12) * Math.PI * 2;
        c.drawLine(cx + Math.cos(ang) * (R - 12), cy + Math.sin(ang) * (R - 12), cx + Math.cos(ang) * R, cy + Math.sin(ang) * R, stroke);
      }
      stroke.setAlphaf(1);
      arc(c, cx, cy, R + 6, '#bae6fd', 4, (w.timeFreeze / 210) * 360);
    }
    return;
  }
  if (w.realm === 'ice') {
    // Copos de nieve que caen meciéndose
    fill.setColor(col('#ffffff'));
    for (let i = 0; i < 26; i++) {
      const sp = 0.4 + (i % 4) * 0.18;
      const x = ((i * 131 - w.cameraX * (0.3 + (i % 3) * 0.15) + Math.sin(t * 0.03 + i) * 18) % viewW + viewW) % viewW;
      const y = ((i * 89 + t * sp) % viewH + viewH) % viewH;
      fill.setAlphaf(0.45 + (i % 3) * 0.15);
      c.drawCircle(x, y, 1 + (i % 3) * 0.6, fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'music') {
    // Notitas que flotan y suben con el ritmo
    for (let i = 0; i < 10; i++) {
      const x = ((i * 173 - w.cameraX * 0.4 + Math.sin(t * 0.02 + i) * 20) % viewW + viewW) % viewW;
      const y = (((i * 97 - t * (0.5 + (i % 3) * 0.2)) % viewH) + viewH) % viewH;
      fill.setColor(col(i % 2 ? '#fbcfe8' : '#ddd6fe'));
      fill.setAlphaf(0.4);
      c.drawOval(Skia.XYWHRect(x - 3, y - 2, 6, 4), fill);
      c.drawRect(Skia.XYWHRect(x + 2, y - 9, 1, 9), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'lantern') {
    drawLanternDark(c, w, viewW, viewH, px, py, below);
    return;
  }
  if (w.realm === 'dreams') {
    if (below > 3) return;
    // Burbujas de sueño que suben despacio y estrellitas que titilan
    for (let i = 0; i < 16; i++) {
      const x = ((i * 157 - w.cameraX * (0.3 + (i % 3) * 0.15) + Math.sin(t * 0.02 + i) * 20) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 97 - t * (0.3 + (i % 4) * 0.12) - w.cameraY * 0.2) % (viewH + 40) + viewH + 40) % (viewH + 40) - 20;
      fill.setColor(col(i % 3 === 0 ? '#f9a8d4' : '#c7d2fe'));
      fill.setAlphaf(0.25);
      c.drawCircle(x, y, 2 + (i % 4), fill);
      fill.setAlphaf(0.5);
      c.drawCircle(x - 1, y - 1, 0.8, fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'dunes') {
    if (below > 3) return;
    // Granitos de arena que el viento arrastra y un brillo de calor
    for (let i = 0; i < 22; i++) {
      const x = ((i * 131 + t * (1.6 + (i % 5) * 0.35) - w.cameraX * (0.4 + (i % 3) * 0.2)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 71 + Math.sin(t * 0.05 + i) * 18 - w.cameraY * 0.2) % viewH + viewH) % viewH;
      fill.setColor(col(i % 4 === 0 ? '#fff7d6' : '#fcd34d'));
      fill.setAlphaf(0.5);
      c.drawRect(Skia.XYWHRect(x, y, i % 3 === 0 ? 3 : 2, 1.5), fill);
    }
    fill.setAlphaf(1);
    if (w.quickSink > 0) {
      // Bajo las arenas movedizas: la pantalla se va tiñendo de arena
      fill.setColor(col('#92400e'));
      fill.setAlphaf(Math.min(0.45, w.quickSink / 110));
      c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
      fill.setAlphaf(1);
    }
    return;
  }
  if (w.realm === 'flipper') {
    // R-30: a violet neon haze over the cabinet (none in the works), and
    // sparks of light drifting up like dust in an arcade's lamps
    if (prow > 99) return;
    fill.setColor(col('#7c3aed'));
    fill.setAlphaf(0.07);
    c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
    const cols = ['#22d3ee', '#f472b6', '#facc15'];
    for (let i = 0; i < 18; i++) {
      const x = (((i * 97 + Math.sin(t * 0.015 + i) * 24 - w.cameraX * 0.3) % viewW) + viewW) % viewW;
      const y = (((i * 53 - t * (0.3 + (i % 3) * 0.1)) % viewH) + viewH) % viewH;
      fill.setColor(col(cols[i % cols.length]));
      fill.setAlphaf(0.35 + 0.25 * Math.sin(t * 0.1 + i));
      c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'fair') {
    // R-29: a warm dusk glow that cools to a deep blue as night falls, and
    // flecks of confetti drifting down over the fair (none in the works)
    if (prow > 75) return;
    const night = fairNight(w, viewW);
    fill.setColor(col(night > 0.5 ? '#1e1b4b' : '#fb923c'));
    fill.setAlphaf(night > 0.5 ? (night - 0.5) * 0.4 : (0.5 - night) * 0.16);
    c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
    const cols = ['#ef4444', '#facc15', '#3b82f6', '#22c55e', '#f472b6', '#ffffff'];
    for (let i = 0; i < 22; i++) {
      const x = (((i * 89 + Math.sin(t * 0.02 + i) * 30 - w.cameraX * 0.4) % viewW) + viewW) % viewW;
      const y = (((i * 61 + t * (0.25 + (i % 4) * 0.08)) % viewH) + viewH) % viewH;
      fill.setColor(col(cols[i % cols.length]));
      fill.setAlphaf(0.55);
      const flip = Math.abs(Math.sin(t * 0.12 + i));
      c.drawRect(Skia.XYWHRect(x, y, 3, Math.max(1, 3 * flip)), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'plaza') {
    // R-28: a warm sunset haze, deeper in the dim halls, and specks of dust
    // drifting slowly through the light of the skylights
    if (prow > 76) return;
    const dim = (pcol >= 202 && pcol <= 227 && prow >= 66) || (pcol >= 244 && pcol <= 297 && prow >= 66);
    fill.setColor(col(dim ? '#1e1b4b' : '#f472b6'));
    fill.setAlphaf(dim ? 0.22 : 0.07);
    c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
    fill.setColor(col('#fde68a'));
    for (let i = 0; i < 26; i++) {
      const x = ((((i * 97 + t * 0.15 - w.cameraX * 0.3) % viewW) + viewW) % viewW);
      const y = ((((i * 53 + t * (0.1 + (i % 3) * 0.05)) % viewH) + viewH) % viewH);
      fill.setAlphaf(0.18 + Math.sin(t * 0.05 + i) * 0.1);
      c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'cartridge') {
    // R-27: scanlines over everything, a brighter band that rolls down the
    // screen, and now and then a strip of the picture tears sideways
    fill.setColor(col('#000000'));
    fill.setAlphaf(0.1);
    for (let y = (t >> 1) % 4; y < viewH; y += 4) c.drawRect(Skia.XYWHRect(0, y, viewW, 1), fill);
    const band = ((t * 1.6) % (viewH + 120)) - 60;
    fill.setColor(col('#ffffff'));
    fill.setAlphaf(0.035);
    c.drawRect(Skia.XYWHRect(0, band, viewW, 40), fill);
    const tear = Math.floor(t / 6);
    if (noise1(tear) > 0.93) {
      const ty = noise1(tear * 3 + 1) * viewH;
      const th = 4 + noise1(tear * 5 + 2) * 10;
      fill.setColor(col(noise1(tear + 9) > 0.5 ? '#e040fb' : '#22d3ee'));
      fill.setAlphaf(0.18);
      c.drawRect(Skia.XYWHRect(0, ty, viewW, th), fill);
      fill.setColor(col('#000000'));
      fill.setAlphaf(0.25);
      c.drawRect(Skia.XYWHRect(noise1(tear * 7) * viewW, ty, 40 + noise1(tear * 11) * 80, th), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'halls') {
    if (prow > 75 && !(prow >= 79 && px + w.cameraX < 29 * TS)) return;
    if (w.lightsOff) {
      drawHallsDark(c, w, viewW, viewH, px, py);
      return;
    }
    // The lights are on: a faint warm hum over everything, and now and then
    // the whole room flickers for a moment
    fill.setColor(col('#fef3c7'));
    const flick = Math.floor(t / 4) % 97 === 0 || Math.floor(t / 3) % 211 === 1;
    if (flick) {
      fill.setColor(col('#1c1a10'));
      fill.setAlphaf(0.35);
    } else {
      fill.setAlphaf(0.05 + Math.sin(t * 0.9) * 0.012);
    }
    c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
    fill.setAlphaf(1);
    // Dust drifting in the fluorescent light
    fill.setColor(col('#fffbeb'));
    for (let i = 0; i < 12; i++) {
      const x = ((i * 151 - w.cameraX * (0.3 + (i % 3) * 0.12) + Math.sin(t * 0.013 + i) * 20) % (viewW + 20) + viewW + 20) % (viewW + 20) - 10;
      const y = ((i * 83 + t * (0.08 + (i % 4) * 0.03) - w.cameraY * 0.1) % (viewH + 20) + viewH + 20) % (viewH + 20) - 10;
      fill.setAlphaf(0.25 + 0.1 * Math.sin(t * 0.04 + i));
      c.drawRect(Skia.XYWHRect(x, y, 1.5, 1.5), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'reverie') {
    // A blink: the eyelids sweep down and back up
    if (w.blinkCool > 6) {
      const k = Math.sin(((14 - w.blinkCool) / 8) * Math.PI);
      const lid = (viewH / 2) * Math.max(0, k);
      rect(c, 0, 0, viewW, lid, '#3b2a55');
      rect(c, 0, viewH - lid, viewW, lid, '#3b2a55');
    }
    if (w.eyesClosed) {
      // Dreaming: a soft lilac haze at the edges, and drifting sparkles
      fill.setColor(col('#a78bfa'));
      for (let i = 0; i < 4; i++) {
        fill.setAlphaf(0.12 - i * 0.025);
        const m = 18 + i * 22;
        c.drawRect(Skia.XYWHRect(0, 0, viewW, m), fill);
        c.drawRect(Skia.XYWHRect(0, viewH - m, viewW, m), fill);
      }
      fill.setAlphaf(1);
    }
    fill.setAntiAlias(true);
    for (let i = 0; i < 14; i++) {
      const x = ((i * 149 + Math.sin(t * 0.018 + i * 1.9) * 36 - w.cameraX * (0.25 + (i % 3) * 0.14)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 97 - t * (0.15 + (i % 4) * 0.05) - w.cameraY * 0.12) % (viewH + 20) + viewH + 20) % (viewH + 20) - 10;
      fill.setColor(col(i % 3 === 0 ? '#fbcfe8' : i % 3 === 1 ? '#e0f2fe' : '#fef9c3'));
      fill.setAlphaf((w.eyesClosed ? 0.4 : 0.2) + 0.12 * Math.sin(t * 0.05 + i));
      c.drawCircle(x, y, 1.2 + (i % 2), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'apiary') {
    // R-35: golden pollen motes drifting through the warm hive sunlight
    fill.setColor(col('#fde047'));
    for (let i = 0; i < 16; i++) {
      const x = ((i * 139 + t * (0.25 + (i % 3) * 0.12) - w.cameraX * 0.3) % viewW + viewW) % viewW;
      const y = ((i * 73 + Math.sin(t * 0.025 + i) * 14 - w.cameraY * 0.15) % viewH + viewH) % viewH;
      fill.setAlphaf(0.35 + (i % 3) * 0.12);
      c.drawCircle(x, y, 1.4, fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'caldera') {
    // R-36: rising coral bubbles and warm turquoise shimmer
    for (let i = 0; i < 16; i++) {
      const x = ((i * 127 + Math.sin(t * 0.03 + i) * 16 - w.cameraX * 0.3) % viewW + viewW) % viewW;
      const y = viewH - (((i * 61 + t * (0.5 + (i % 4) * 0.2) + w.cameraY * 0.1) % (viewH + 20)) + viewH + 20) % (viewH + 20);
      stroke.setColor(col(w.pressure ? '#a5f3fc' : '#67e8f9'));
      stroke.setAlphaf(0.45);
      stroke.setStrokeWidth(1.2);
      c.drawCircle(x, y, 2 + (i % 3), stroke);
    }
    stroke.setAlphaf(1);
    return;
  }
  if (w.realm === 'citadel') {
    // R-37: slow prism dust tinted by the active stained-glass lens
    const tint = w.lens === 2 ? '#6ee7b7' : w.lens === 3 ? '#93c5fd' : '#fda4af';
    fill.setColor(col(tint));
    fill.setAlphaf(0.05);
    c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
    for (let i = 0; i < 16; i++) {
      const x = ((i * 151 + Math.sin(t * 0.015 + i * 1.4) * 24 - w.cameraX * 0.25) % viewW + viewW) % viewW;
      const y = ((i * 67 + t * 0.18 - w.cameraY * 0.12) % viewH + viewH) % viewH;
      fill.setAlphaf(0.32 + 0.2 * Math.sin(t * 0.06 + i));
      c.drawCircle(x, y, 1.3 + (i % 2) * 0.5, fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'yarn' || w.realm === 'post' || w.realm === 'fossil') {
    // R-39: fluff; R-40: papers that turn as they fall; R-41: warm dust
    const n = w.realm === 'post' ? 8 : 12;
    for (let i = 0; i < n; i++) {
      const sway = Math.sin(t * 0.02 + i * 1.9);
      const x = ((i * 137 + t * (w.realm === 'fossil' ? 0.7 : 0.25) + sway * 26 - w.cameraX * 0.35) % viewW + viewW) % viewW;
      const y = ((i * 71 + t * (w.realm === 'yarn' ? 0.12 : w.realm === 'post' ? 0.5 : 0.05) - w.cameraY * 0.2) % viewH + viewH) % viewH;
      fill.setAlphaf(0.35 + (i % 3) * 0.12);
      if (w.realm === 'post') {
        fill.setColor(col('#fff6e6'));
        c.drawRect(Skia.XYWHRect(x, y, 7 * Math.abs(Math.cos(t * 0.04 + i)) + 1, 5), fill);
      } else {
        fill.setColor(col(w.realm === 'fossil' ? '#ffe9bd' : ['#ffffff', '#ffd0dc', '#d9f2dc'][i % 3]));
        c.drawCircle(x, y, w.realm === 'fossil' ? 1.2 : 2 + (i % 2), fill);
      }
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'alchemy') {
    // R-38: drifting emerald and violet cellar fumes
    for (let i = 0; i < 16; i++) {
      const x = ((i * 131 + Math.sin(t * 0.02 + i * 1.7) * 22 - w.cameraX * 0.28) % viewW + viewW) % viewW;
      const y = viewH - (((i * 59 + t * (0.35 + (i % 3) * 0.15) + w.cameraY * 0.1) % (viewH + 20)) + viewH + 20) % (viewH + 20);
      fill.setColor(col(i % 3 === 0 ? '#c084fc' : '#4ade80'));
      fill.setAlphaf(0.32 + (i % 3) * 0.1);
      c.drawCircle(x, y, 1.5 + (i % 2), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'savanna') {
    // R-34: grass seeds and dust drift on the warm air
    fill.setColor(col('#fef3c7'));
    for (let i = 0; i < 12; i++) {
      const x = ((i * 149 + t * (0.4 + (i % 3) * 0.2) - w.cameraX * 0.35) % viewW + viewW) % viewW;
      const y = ((i * 83 + Math.sin(t * 0.03 + i) * 12 - w.cameraY * 0.15) % viewH + viewH) % viewH;
      fill.setAlphaf(0.35 + (i % 3) * 0.1);
      c.drawCircle(x, y, 1.2, fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'foundry') {
    // R-33: embers float up from the furnaces
    fill.setColor(col('#fb923c'));
    for (let i = 0; i < 16; i++) {
      const x = ((i * 113 + Math.sin(t * 0.02 + i * 1.7) * 24 - w.cameraX * 0.3) % viewW + viewW) % viewW;
      const y = viewH - (((i * 67 + t * (0.6 + (i % 3) * 0.3) + w.cameraY * 0.1) % (viewH + 20)) + viewH + 20) % (viewH + 20);
      fill.setAlphaf(0.35 + (i % 4) * 0.12);
      c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'theater') {
    // R-32: dust motes drift in the beam of the burning lamp (and settle
    // quietly under the house lights)
    fill.setColor(col(w.lamp === 0 ? '#fecdd3' : '#fef3c7'));
    for (let i = 0; i < 14; i++) {
      const x = ((i * 137 + Math.sin(t * 0.015 + i) * 30 - w.cameraX * 0.25) % viewW + viewW) % viewW;
      const y = ((i * 59 + t * 0.2 - w.cameraY * 0.1) % viewH + viewH) % viewH;
      const lit = w.lamp === 0 ? 0.25 : w.lamp < 0 ? 0.7 * (1 - x / viewW) : 0.7 * (x / viewW);
      fill.setAlphaf(0.15 + lit * 0.5);
      c.drawCircle(x, y, 1.1, fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'highlands') {
    // R-31: streaks of wind sweep across the screen the way it blows; in a
    // calm only a few seeds drift down
    if (w.wind !== 0) {
      stroke.setColor(col('#ffffff'));
      stroke.setStrokeWidth(1.5);
      for (let i = 0; i < 14; i++) {
        const span = viewW + 120;
        const speed = 7 + (i % 4) * 2;
        const x = (((i * 211 + t * speed * w.wind - w.cameraX * 0.4) % span) + span) % span - 60;
        const y = ((i * 97 - w.cameraY * 0.2) % viewH + viewH) % viewH;
        stroke.setAlphaf(0.18 + (i % 3) * 0.06);
        c.drawLine(x, y, x - w.wind * (24 + (i % 3) * 10), y, stroke);
      }
      stroke.setAlphaf(1);
    } else {
      fill.setColor(col('#fef9c3'));
      for (let i = 0; i < 8; i++) {
        const x = ((i * 151 + Math.sin(t * 0.02 + i) * 20 - w.cameraX * 0.3) % viewW + viewW) % viewW;
        const y = ((i * 71 + t * 0.3 - w.cameraY * 0.15) % viewH + viewH) % viewH;
        fill.setAlphaf(0.5);
        c.drawCircle(x, y, 1.2, fill);
      }
      fill.setAlphaf(1);
    }
    return;
  }
  if (w.realm === 'temple') {
    // A flash of time: sky blue when you rewind, sepia when you age
    if (w.rewindCool > 12 || w.ageCool > 12) {
      fill.setColor(col(w.rewindCool > 12 ? '#7dd3fc' : '#b45309'));
      fill.setAlphaf((Math.max(w.rewindCool, w.ageCool) - 12) * 0.03);
      c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
      fill.setAlphaf(1);
    }
    // Golden motes of dust drift through the air (and the temple's halls)
    for (let i = 0; i < 16; i++) {
      const x = ((i * 137 + Math.sin(t * 0.015 + i * 1.3) * 40 - w.cameraX * (0.3 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 83 + t * (0.12 + (i % 4) * 0.05) - w.cameraY * 0.15) % (viewH + 20) + viewH + 20) % (viewH + 20) - 10;
      fill.setColor(col(i % 3 === 0 ? '#fff7d6' : '#fcd34d'));
      fill.setAlphaf(0.25 + 0.15 * Math.sin(t * 0.04 + i));
      c.drawCircle(x, y, 1 + (i % 2), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'manor') {
    if (w.ghostTimer > 0) {
      // As a ghost the world looks cold and violet
      fill.setColor(col('#4c1d95'));
      fill.setAlphaf(w.ghostTimer < 90 && Math.floor(t / 6) % 2 === 0 ? 0.08 : 0.16);
      c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
      fill.setAlphaf(1);
    }
    // Pale wisps of ectoplasm drift slowly upwards
    fill.setAntiAlias(true);
    for (let i = 0; i < 12; i++) {
      const x = ((i * 151 + Math.sin(t * 0.02 + i * 1.7) * 30 - w.cameraX * (0.25 + (i % 3) * 0.12)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 89 - t * (0.25 + (i % 4) * 0.08) - w.cameraY * 0.12) % (viewH + 20) + viewH + 20) % (viewH + 20) - 10;
      fill.setColor(col(i % 3 === 0 ? '#c4b5fd' : '#a7f3d0'));
      fill.setAlphaf(0.18 + 0.12 * Math.sin(t * 0.05 + i));
      c.drawCircle(x, y, 2 + (i % 3), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'bamboo') {
    if (below > 3) return;
    // Bamboo leaves drift down spinning through the mist
    fill.setAntiAlias(true);
    for (let i = 0; i < 14; i++) {
      const x = ((i * 137 + t * (0.4 + (i % 3) * 0.2) + Math.sin(t * 0.03 + i * 1.3) * 20 - w.cameraX * (0.3 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 71 + t * (0.45 + (i % 4) * 0.12) - w.cameraY * 0.15) % (viewH + 20) + viewH + 20) % (viewH + 20) - 10;
      c.save();
      c.translate(x, y);
      c.rotate((t * (2 + (i % 3)) + i * 40) % 360, 0, 0);
      fill.setColor(col(i % 4 === 0 ? '#bef264' : '#65a30d'));
      fill.setAlphaf(0.75);
      c.drawOval(Skia.XYWHRect(-4, -1.3, 8, 2.6), fill);
      c.restore();
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'globe') {
    if (below > 3) return;
    // Snow inside the globe: it drifts gently, and blows sideways while the
    // globe is tilted (stronger right after a shake)
    const gust = w.tilt * (1.6 + w.tiltCool * 0.12);
    for (let i = 0; i < 40; i++) {
      const fall = 0.35 + (i % 4) * 0.2;
      const x = ((i * 131 + t * (0.15 + gust * (0.6 + (i % 3) * 0.3)) + Math.sin(t * 0.03 + i * 1.7) * 14 - w.cameraX * (0.3 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 67 + t * fall - w.cameraY * 0.15) % (viewH + 20) + viewH + 20) % (viewH + 20) - 10;
      fill.setColor(col(i % 5 === 0 ? '#fbcfe8' : '#ffffff'));
      fill.setAlphaf(0.5 + (i % 3) * 0.17);
      c.drawCircle(x, y, 1 + (i % 3) * 0.6, fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'seasons') {
    if (below > 3) return;
    const s = w.season & 3;
    if (s === 1) {
      // Verano: luciérnagas y semillas de diente de león que flotan
      for (let i = 0; i < 10; i++) {
        const x = ((i * 151 + Math.sin(t * 0.02 + i) * 30 - w.cameraX * (0.3 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
        const y = ((i * 83 - t * 0.15 + Math.sin(t * 0.04 + i * 2) * 14 - w.cameraY * 0.15) % viewH + viewH) % viewH;
        fill.setColor(col(i % 3 === 0 ? '#fef08a' : '#f8fafc'));
        fill.setAlphaf(i % 3 === 0 ? 0.4 + 0.4 * Math.sin(t * 0.12 + i) : 0.5);
        c.drawCircle(x, y, i % 3 === 0 ? 1.8 : 1.2, fill);
      }
      fill.setAlphaf(1);
      return;
    }
    // Primavera: pétalos rosados; otoño: hojas que giran; invierno: nieve
    const n = s === 3 ? 34 : 16;
    const leafCols = ['#ea580c', '#f59e0b', '#dc2626', '#b45309'];
    for (let i = 0; i < n; i++) {
      const fall = s === 3 ? 0.6 + (i % 4) * 0.25 : 0.45 + (i % 3) * 0.15;
      const drift = s === 3 ? 0.2 : 0.7 + (i % 3) * 0.2;
      const x = ((i * 137 + t * drift + Math.sin(t * 0.03 + i * 1.3) * 18 - w.cameraX * (0.3 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 71 + t * fall - w.cameraY * 0.15) % (viewH + 20) + viewH + 20) % (viewH + 20) - 10;
      if (s === 3) {
        fill.setColor(col('#ffffff'));
        fill.setAlphaf(0.55 + (i % 3) * 0.15);
        c.drawCircle(x, y, 1 + (i % 3) * 0.7, fill);
      } else {
        const spin = Math.sin(t * 0.08 + i);
        fill.setColor(col(s === 0 ? (i % 3 === 0 ? '#fce7f3' : '#f9a8d4') : leafCols[i % leafCols.length]));
        fill.setAlphaf(0.85);
        c.drawOval(Skia.XYWHRect(x - 2.5 * Math.abs(spin) - 0.5, y - 1.5, 5 * Math.abs(spin) + 1, 3), fill);
      }
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'tides') {
    if (below > 3) return;
    // Rocío de mar y alguna pluma de gaviota que pasa delante de la cámara
    for (let i = 0; i < 10; i++) {
      const x = ((i * 151 + t * (0.4 + (i % 3) * 0.15) - w.cameraX * (0.3 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 83 + Math.sin(t * 0.03 + i) * 16 - w.cameraY * 0.15) % viewH + viewH) % viewH;
      fill.setColor(col(i % 4 === 0 ? '#f8fafc' : '#bae6fd'));
      fill.setAlphaf(i % 4 === 0 ? 0.6 : 0.25 + 0.15 * Math.sin(t * 0.06 + i));
      if (i % 4 === 0) c.drawRect(Skia.XYWHRect(x, y, 3, 1.5), fill);
      else c.drawCircle(x, y, 1.5 + (i % 3), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'railway') {
    if (below > 3) return;
    // Volutas de vapor que se deshacen y alguna hoja de pino que pasa
    for (let i = 0; i < 10; i++) {
      const x = ((i * 151 + t * (0.25 + (i % 3) * 0.1) - w.cameraX * (0.3 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 79 + Math.sin(t * 0.02 + i) * 18 - w.cameraY * 0.15) % viewH + viewH) % viewH;
      if (i % 3 === 0) {
        fill.setColor(col('#166534'));
        fill.setAlphaf(0.55);
        c.drawRect(Skia.XYWHRect(x, y, 3, 1.5), fill);
      } else {
        fill.setColor(col('#f8fafc'));
        fill.setAlphaf(0.12 + 0.08 * Math.sin(t * 0.05 + i));
        c.drawCircle(x, y, 5 + (i % 4) * 2, fill);
      }
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'fireworks') {
    if (below > 3) return;
    // Pavesas y confeti de la feria que flotan delante de la cámara
    const colors = ['#fde047', '#fb923c', '#f472b6', '#38bdf8'];
    for (let i = 0; i < 14; i++) {
      const x = ((i * 137 + Math.sin(t * 0.03 + i * 1.3) * 22 - w.cameraX * (0.3 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = (((i * 71 - t * (0.3 + (i % 4) * 0.1) - w.cameraY * 0.15) % viewH) + viewH) % viewH;
      fill.setColor(col(colors[i % colors.length]));
      fill.setAlphaf(0.35 + 0.35 * Math.abs(Math.sin(t * 0.08 + i)));
      c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'workshop') {
    if (below > 3) return;
    // Recortes de papel de colores que caen girando
    const colors = ['#f472b6', '#60a5fa', '#facc15', '#34d399', '#ffffff'];
    for (let i = 0; i < 12; i++) {
      const x = ((i * 157 + Math.sin(t * 0.02 + i * 1.7) * 26 - w.cameraX * (0.3 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 89 + t * (0.4 + (i % 4) * 0.12) - w.cameraY * 0.15) % viewH + viewH) % viewH;
      const spin = Math.abs(Math.sin(t * 0.06 + i));
      fill.setColor(col(colors[i % colors.length]));
      fill.setAlphaf(0.6);
      c.drawRect(Skia.XYWHRect(x - 2 * spin, y - 1.5, 4 * spin + 0.5, 3), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'observatory') {
    if (below > 3) return;
    // Polvo de estrellas que titila delante de la cámara
    for (let i = 0; i < 14; i++) {
      const x = ((i * 149 - w.cameraX * (0.25 + (i % 3) * 0.15)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 83 + Math.sin(t * 0.015 + i) * 20 - w.cameraY * 0.12) % viewH + viewH) % viewH;
      const tw = (t + i * 17) % 50;
      if (tw > 30) continue;
      const k = 1 - Math.abs(tw - 15) / 15;
      fill.setColor(col(i % 3 === 0 ? '#c4b5fd' : '#fef9c3'));
      fill.setAlphaf(0.75 * k);
      c.drawRect(Skia.XYWHRect(x - 0.5, y - 2 * k, 1, 4 * k), fill);
      c.drawRect(Skia.XYWHRect(x - 2 * k, y - 0.5, 4 * k, 1), fill);
      fill.setAlphaf(1);
    }
    return;
  }
  if (w.realm === 'garden') {
    if (below > 3) return;
    // Vilanos de diente de león y polen que flotan con la brisa
    for (let i = 0; i < 16; i++) {
      const x = ((i * 131 + t * (0.35 + (i % 4) * 0.12) - w.cameraX * (0.3 + (i % 3) * 0.2)) % (viewW + 40) + viewW + 40) % (viewW + 40) - 20;
      const y = ((i * 71 + Math.sin(t * 0.02 + i) * 30 - w.cameraY * 0.15 - t * 0.12 * (i % 3)) % viewH + viewH) % viewH;
      if (i % 3 === 0) {
        // Vilano: un puntito con su paraguas de pelusa
        stroke.setColor(col('#ffffff'));
        stroke.setStrokeWidth(1);
        stroke.setAlphaf(0.75);
        for (let k = 0; k < 5; k++) {
          const ang = -Math.PI / 2 + (k - 2) * 0.45;
          c.drawLine(x, y, x + Math.cos(ang) * 5, y + Math.sin(ang) * 5, stroke);
        }
        stroke.setAlphaf(1);
        rect(c, x - 0.5, y, 1, 4, '#a8a29e');
      } else {
        fill.setColor(col(i % 2 ? '#fde68a' : '#fef9c3'));
        fill.setAlphaf(0.7);
        c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
        fill.setAlphaf(1);
      }
    }
    return;
  }
  if (w.realm === 'bubble') {
    // Pompitas de espuma que suben delante de la cámara
    stroke.setStrokeWidth(1.2);
    for (let i = 0; i < 12; i++) {
      const sp = 0.35 + (i % 4) * 0.15;
      const x = ((i * 149 - w.cameraX * (0.35 + (i % 3) * 0.12) + Math.sin(t * 0.03 + i * 1.7) * 14) % viewW + viewW) % viewW;
      const y = viewH + 10 - ((t * sp + i * 83) % (viewH + 20));
      stroke.setColor(col(i % 2 ? '#fbcfe8' : '#e0f2fe'));
      stroke.setAlphaf(0.5);
      c.drawCircle(x, y, 2 + (i % 3), stroke);
    }
    stroke.setAlphaf(1);
    return;
  }
  if (w.realm === 'mirror') {
    // Polvo de cristal que flota y refleja los colores del arcoíris
    const hues = ['#fbcfe8', '#fef08a', '#bbf7d0', '#a5f3fc', '#ddd6fe'];
    for (let i = 0; i < 16; i++) {
      const x = ((i * 157 - w.cameraX * (0.3 + (i % 3) * 0.15) + Math.sin(t * 0.02 + i) * 18) % viewW + viewW) % viewW;
      const y = ((i * 89 + t * (0.2 + (i % 4) * 0.08)) % (viewH + 20)) - 10;
      fill.setAlphaf(0.25 + 0.5 * Math.abs(Math.sin(t * 0.07 + i)));
      diamond(c, x, y, i % 4 === 0 ? 3 : 2, hues[i % hues.length]);
    }
    fill.setAlphaf(1);
    return;
  }
  if (w.realm === 'volcano') {
    // Brasas que suben con el calor y parpadean
    for (let i = 0; i < 18; i++) {
      const sp = 0.45 + (i % 4) * 0.2;
      const x = ((i * 139 - w.cameraX * (0.35 + (i % 3) * 0.12) + Math.sin(t * 0.025 + i * 1.3) * 16) % viewW + viewW) % viewW;
      const y = viewH + 10 - ((t * sp + i * 71) % (viewH + 20));
      fill.setColor(col(i % 3 === 0 ? '#ffd27a' : i % 3 === 1 ? '#ff8a3d' : '#ff5a2a'));
      fill.setAlphaf(0.45 + 0.4 * Math.abs(Math.sin(t * 0.08 + i * 0.7)));
      const sz = i % 4 === 0 ? 3 : 2;
      c.drawRect(Skia.XYWHRect(Math.round(x), Math.round(y), sz, sz), fill);
    }
    fill.setAlphaf(1);
    return;
  }
  // R-2: destellos de tinta en el aire
  fill.setColor(col('#ffd6f5'));
  fill.setAlphaf(0.6);
  for (let i = 0; i < 8; i++) {
    const x = ((i * 173 - w.cameraX * 0.5 + t * 0.6) % viewW + viewW) % viewW;
    const y = ((i * 97 + Math.sin(t * 0.04 + i) * 14) % viewH + viewH) % viewH;
    c.drawRect(Skia.XYWHRect(x, y, 2, 2), fill);
  }
  fill.setAlphaf(1);
}

/** R-26 with the lights off: the halls go dark. Only you, the honest exit
 *  signs, falling sparks and Old Flicker's battery light break it */
function drawHallsDark(c: SkCanvas, w: RealmView, viewW: number, viewH: number, px: number, py: number): void {
  const t = w.frame;
  if (!holePaint) {
    holePaint = Skia.Paint();
    holePaint.setBlendMode(BlendMode.DstOut);
    holePaint.setAntiAlias(true);
  }
  const holes: Array<[number, number, number, number]> = [[px, py, 120, 0.95]];
  for (const d of w.decor) {
    if (d.kind === 'exit_sign') holes.push([d.x - w.cameraX, d.y - 12 - w.cameraY, 70, 0.8]);
  }
  for (const pr of w.projectiles) {
    if (pr.kind === 'buzz_spark') holes.push([pr.x - w.cameraX, pr.y - w.cameraY, 40, 0.7]);
  }
  const g = w.guardian;
  if (g && g.active && !g.defeated) holes.push([g.x + g.w / 2 - w.cameraX, g.y + g.h / 2 - w.cameraY, 80, g.state === 3 ? 0.75 : 0.5]);
  for (const e of w.enemies) {
    // The buzzflies' bellies glow a little; fallen tubes still flicker
    if (e.kind === 'buzzfly' || e.kind === 'flicker_tube') holes.push([e.x + e.w / 2 - w.cameraX, e.y + e.h / 2 - w.cameraY, 30, 0.45]);
    else holes.push([e.x + e.w / 2 - w.cameraX, e.y + e.h / 2 - w.cameraY, 26, 0.25]);
  }
  c.saveLayer();
  fill.setColor(col('#07060a'));
  fill.setAlphaf(0.82);
  c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
  fill.setAlphaf(1);
  for (const [hx, hy, r, k] of holes) {
    if (hx < -r || hx > viewW + r || hy < -r || hy > viewH + r) continue;
    const sh = Skia.Shader.MakeRadialGradient(
      { x: hx, y: hy },
      r,
      [Skia.Color(`rgba(0,0,0,${k})`), Skia.Color(`rgba(0,0,0,${k * 0.8})`), Skia.Color('rgba(0,0,0,0)')],
      [0, 0.55, 1],
      TileMode.Clamp
    );
    holePaint.setShader(sh);
    c.drawCircle(hx, hy, r, holePaint);
  }
  c.restore();
  // The honest exit signs, glowing green through the dark
  fill.setAntiAlias(true);
  for (const d of w.decor) {
    if (d.kind !== 'exit_sign') continue;
    const x = d.x - w.cameraX;
    const y = d.y - 12 - w.cameraY;
    if (x < -40 || x > viewW + 40 || y < -40 || y > viewH + 40) continue;
    fill.setColor(col('#4ade80'));
    fill.setAlphaf(0.28 + Math.sin(t * 0.05 + d.x) * 0.06);
    c.drawCircle(x, y, 20, fill);
  }
  // Old Flicker's red battery light
  if (g && g.kind === 'old_flicker' && g.active && !g.defeated && (g.state === 1 || g.state === 2)) {
    fill.setColor(col('#ef4444'));
    fill.setAlphaf(0.6 + Math.sin(t * 0.5) * 0.3);
    c.drawCircle(g.x + g.w / 2 - w.cameraX + (w.flickerDir < 0 ? -40 : 40), g.y + 10 - w.cameraY, 6, fill);
  }
  fill.setAlphaf(1);
}

function darkness(c: SkCanvas, viewW: number, viewH: number, px: number, py: number, alpha: number, radius: number, hex = '#05030f'): void {
  const dark = Skia.Color(hex);
  const clear = Skia.Color('rgba(0,0,0,0)');
  const sh = Skia.Shader.MakeRadialGradient({ x: px, y: py }, radius * 2.2, [clear, clear, dark], [0, 0.3, 1], TileMode.Clamp);
  shaderPaint.setShader(sh);
  shaderPaint.setAlphaf(alpha);
  c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), shaderPaint);
  shaderPaint.setAlphaf(1);
}

// ---------------------------------------------------------------------------
// HUD
// ---------------------------------------------------------------------------
/** 3.16: cronómetro de la revancha (frames a m:ss) */
function formatFury(frames: number): string {
  const secs = Math.floor(Math.max(0, frames) / 60);
  return `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, '0')}`;
}

function icon(c: SkCanvas, a: RenderAssets, name: string, x: number, y: number, scale = 2, part = 1): void {
  const f = a.frames.get(name);
  if (!f) return;
  // `part`: how much of its width is drawn, from the left
  const src = part === 1 ? f.src : Skia.XYWHRect(f.src.x, f.src.y, f.src.width * part, f.src.height);
  c.drawImageRectOptions(a.atlas, src, Skia.XYWHRect(x, y, f.w * scale * part, f.h * scale), a.sampling.filter, a.sampling.mipmap, a.spritePaint);
}

/** Desplazamiento del HUD izquierdo (unidades lógicas) para los botones II / MAPA */
const HUD_LEFT_SHIFT = 16;

function drawHud(c: SkCanvas, a: RenderAssets, w: RealmView, viewW: number, viewH: number, font: SkFont | null | undefined, showCompass: boolean): void {
  const p = w.player;
  const s = 0.5;
  // Los paneles de la izquierda se corren un poco para dejar sitio a los
  // botones táctiles de PAUSA y MAPA (más grandes desde 3.8)
  c.save();
  c.translate(HUD_LEFT_SHIFT, 0);
  // Panel izquierdo: vida + contadores
  const hearts = Math.ceil(p.maxHp);
  const panelW = Math.max(176, 14 + hearts * 17);
  rrect(c, 48, 6, panelW, 44, 8, 'rgba(10, 14, 30, 0.78)');
  for (let i = 0; i < hearts; i++) {
    const name = i < p.hp ? 'h_heart_full' : 'h_heart_empty';
    const pulse = p.hp <= 2 && i < p.hp && Math.floor(w.frame / 15) % 2 === 0 ? -1 : 0;
    // Assist mode: a hit that cost no heart leaves the last one half full
    if (p.halfHeart && i === p.hp - 1) {
      icon(c, a, 'h_heart_empty', 56 + i * 17, 11 + pulse);
      icon(c, a, name, 56 + i * 17, 11 + pulse, 2, 0.5);
    } else icon(c, a, name, 56 + i * 17, 11 + pulse);
  }
  icon(c, a, 'h_orb', 56, 31);
  text(c, font, `${w.orbs}`, 70, 42, '#a5f3fc', s);
  icon(c, a, 'h_frag', 104, 30);
  text(c, font, `${fragmentsCollected(w)}/${w.fragmentsNeeded}`, 121, 42, '#fde68a', s);
  icon(c, a, 'h_relic', 160, 30);
  text(c, font, `${w.relics}/${w.relicsTotal}`, 176, 42, '#fcd34d', s);

  // Estrella Prisma: barra arcoíris con el tiempo que queda
  if (p.starTimer > 0) {
    const bw = panelW - 12;
    rrect(c, 48, 52, panelW, 14, 6, 'rgba(10, 14, 30, 0.78)');
    const fillW = bw * Math.min(1, p.starTimer / 600);
    const seg = bw / PRISM.length;
    for (let i = 0; i < PRISM.length; i++) {
      const x0 = 54 + i * seg;
      const wv = Math.min(seg, fillW - i * seg);
      if (wv <= 0) break;
      rect(c, x0, 56, wv, 6, PRISM[(i + Math.floor(w.frame / 6)) % PRISM.length]);
    }
  }

  // 3.41 Wonders: what is going on and how long it lasts
  if (w.wonder.kind > 0 && w.wonder.total > 0) {
    const wy = p.starTimer > 0 ? 68 : 52;
    const label = WONDER_LABEL[w.wonder.kind] ?? '';
    const colr = WONDER_COLOR[w.wonder.kind] ?? '#ffffff';
    rrect(c, 48, wy, panelW, 22, 6, 'rgba(10, 14, 30, 0.78)');
    // A little icon: a golden drop, a moon, a wisp, a clover or a star
    const ix = 58;
    const iy = wy + 11;
    if (w.wonder.kind === 2) {
      circle(c, ix, iy, 6, '#e0e7ff');
      circle(c, ix + 3, iy - 2, 5, 'rgba(10, 14, 30, 1)');
    } else if (w.wonder.kind === 4) {
      for (let k = 0; k < 4; k++) circle(c, ix + Math.cos((k * Math.PI) / 2) * 3, iy + Math.sin((k * Math.PI) / 2) * 3, 3, '#4ade80');
    } else {
      circle(c, ix, iy, 5.5, colr);
      circle(c, ix - 1.5, iy - 1.5, 1.8, '#ffffff');
    }
    text(c, font, label, 70, wy + 15, colr, 0.42);
    const bw = panelW - 12;
    rect(c, 54, wy + 18, bw * Math.max(0, Math.min(1, w.wonder.timer / w.wonder.total)), 2, colr);
  }

  // Herramienta del reino
  const tx = 48 + panelW + 6;
  rrect(c, tx, 6, 150, 26, 8, 'rgba(10, 14, 30, 0.78)');
  // Bloques para construir (🧱)
  icon(c, a, 'h_block', tx + 108, 12);
  text(c, font, `${p.blocks}`, tx + 124, 24, p.blocks > 0 ? '#fdba74' : '#94a3b8', s);
  if (w.realm === 'roots') {
    icon(c, a, 'h_seed', tx + 8, 13);
    text(c, font, `${p.seeds}/${p.maxSeeds}`, tx + 22, 24, '#bbf7d0', s);
    if (w.upgrades.diamondDrill) text(c, font, 'DIAM', tx + 70, 24, '#a5f3fc', 0.4);
  } else if (w.realm === 'ink') {
    const names = { 1: 'BLUE', 2: 'ORANGE', 3: 'GREEN' } as const;
    icon(c, a, `h_drop_${p.paintColor}`, tx + 8, 12);
    text(c, font, names[p.paintColor], tx + 22, 24, p.paintColor === 1 ? '#93c5fd' : p.paintColor === 2 ? '#fdba74' : '#86efac', s);
  } else if (w.realm === 'storm') {
    // Ráfagas disponibles + gancho
    const max = w.upgrades.doubleGust ? 2 : 1;
    text(c, font, 'GUST', tx + 8, 24, '#c7d2fe', 0.42);
    for (let i = 0; i < max; i++) {
      const on = i < p.gusts;
      circle(c, tx + 44 + i * 12, 19, 4.5, on ? '#a5f3fc' : '#334155');
      if (on) circle(c, tx + 43 + i * 12, 18, 1.5, '#ffffff');
    }
    if (w.upgrades.longHook) text(c, font, 'LONG', tx + 68, 24, '#fde68a', 0.36);
  } else if (w.realm === 'clock') {
    // PAUSA (X) y ECO (Y): llenos = listos; si no, la aguja marca la recarga
    const meter = (x: number, label: string, ready: number, active: boolean, hexOn: string) => {
      circle(c, x, 19, 7, '#1e293b');
      if (active) {
        circle(c, x, 19, 7, hexOn);
        circle(c, x, 19, 3, '#ffffff');
      } else if (ready >= 1) {
        circle(c, x, 19, 7, hexOn);
        circle(c, x - 2, 17, 2, '#ffffff');
      } else {
        arc(c, x, 19, 6, hexOn, 2.5, ready * 360);
      }
      text(c, font, label, x + 10, 24, active || ready >= 1 ? hexOn : '#94a3b8', 0.38);
    };
    meter(tx + 12, 'PAUSE', w.freezeCool > 0 ? 1 - w.freezeCool / 240 : 1, w.timeFreeze > 0, '#7dd3fc');
    meter(tx + 62, 'ECHO', w.echoCool > 0 ? 1 - w.echoCool / 150 : 1, w.echo !== null, '#c4b5fd');
  } else if (w.realm === 'music') {
    // Compás: 4 tiempos (el actual brilla) en el color que está sólido ahora
    const on = w.beatPhase === 0 ? '#f87171' : '#60a5fa';
    const beat = Math.floor(w.beatTimer / 30);
    for (let i = 0; i < 4; i++) {
      const cur = i === beat;
      circle(c, tx + 12 + i * 11, 19, cur ? 4.5 : 3, cur ? on : i === 3 ? '#fde68a' : '#475569');
    }
    if (w.metroCool > 0) arc(c, tx + 66, 19, 6, '#f9a8d4', 2.5, (1 - w.metroCool / 40) * 360);
    else circle(c, tx + 66, 19, 6, '#f9a8d4');
    text(c, font, 'Y', tx + 63, 23, '#1e293b', 0.36);
    text(c, font, `${w.bellsRung}/${w.bellsTotal}`, tx + 76, 24, '#fde68a', 0.4);
  } else if (w.realm === 'ice') {
    // Braseros encendidos y termómetro del agua helada
    circle(c, tx + 12, 19, 7, '#7c2d12');
    circle(c, tx + 12, 18, 5, '#fb923c');
    circle(c, tx + 12, 17, 2.5, '#fde68a');
    text(c, font, `${w.bellsRung}/${w.bellsTotal}`, tx + 24, 24, '#fdba74', 0.4);
    if (w.cold > 0) {
      const k = Math.min(1, w.cold / 90);
      rect(c, tx + 62, 12, 30, 8, '#0f172a');
      rect(c, tx + 63, 13, 28 * (1 - k), 6, k > 0.66 ? '#f87171' : '#38bdf8');
      text(c, font, 'BRRR', tx + 64, 31, '#bae6fd', 0.3);
    }
  } else if (w.realm === 'mirror') {
    // Espejos abiertos: Sol (X) y Luna (Y)
    const sol = !!w.mirrors[0];
    const luna = !!w.mirrors[1];
    ring(c, tx + 10, 19, 6, '#fbbf24', 2);
    if (sol) circle(c, tx + 10, 19, 4, '#fde68a');
    ring(c, tx + 26, 19, 6, '#22d3ee', 2);
    if (luna) circle(c, tx + 26, 19, 4, '#a5f3fc');
    text(c, font, 'MIRROR', tx + 38, 24, sol && luna ? '#e9d5ff' : '#94a3b8', 0.36);
  } else if (w.realm === 'observatory') {
    // Gravedad (X): flecha hacia el suelo o hacia el techo; gris si ya la usaste
    // en el aire. Estrella (Y): lista = llena; recargando = arco
    const gx0 = tx + 12;
    const up = w.gravInv;
    const on = w.gravReady;
    circle(c, gx0, 19, 9, on ? '#4c1d95' : '#1e293b');
    const arrow = Skia.PathBuilder.Make();
    const d = up ? -1 : 1;
    arrow.moveTo(gx0, 19 + d * 6);
    arrow.lineTo(gx0 - 5, 19 + d * 0.5);
    arrow.lineTo(gx0 - 2, 19 + d * 0.5);
    arrow.lineTo(gx0 - 2, 19 - d * 6);
    arrow.lineTo(gx0 + 2, 19 - d * 6);
    arrow.lineTo(gx0 + 2, 19 + d * 0.5);
    arrow.lineTo(gx0 + 5, 19 + d * 0.5);
    arrow.close();
    fill.setColor(col(on ? '#c4b5fd' : '#64748b'));
    c.drawPath(arrow.build(), fill);
    if (up) ring(c, gx0, 19, 10, '#a78bfa', 1.5);
    const sx0 = tx + 34;
    if (w.astroCool > 0) {
      arc(c, sx0, 19, 6, '#94a3b8', 2, (1 - w.astroCool / 30) * 360);
    } else {
      diamond(c, sx0, 19, 6, '#facc15');
      diamond(c, sx0, 19, 2.5, '#ffffff');
    }
    text(c, font, up ? 'ROOF' : 'FLOOR', tx + 46, 24, up ? '#c4b5fd' : '#94a3b8', 0.36);
  } else if (w.realm === 'dreams') {
    // Canción de cuna (X) y despertador (Y), con su enfriamiento
    const nx = tx + 10;
    if (w.lullabyCool > 0) {
      arc(c, nx, 19, 6, '#94a3b8', 2, (1 - w.lullabyCool / 22) * 360);
    } else {
      fill.setAntiAlias(true);
      fill.setColor(col('#f472b6'));
      c.drawOval(Skia.XYWHRect(nx - 6, 19, 7, 5), fill);
      fill.setAntiAlias(false);
      rect(c, nx, 10, 1.5, 12, '#f472b6');
      rect(c, nx, 10, 5, 2, '#f472b6');
    }
    const ax = tx + 30;
    if (w.alarmCool > 0) {
      arc(c, ax, 19, 6, '#94a3b8', 2, (1 - w.alarmCool / 40) * 360);
    } else {
      circle(c, ax - 5, 12, 2.5, '#fbbf24');
      circle(c, ax + 5, 12, 2.5, '#fbbf24');
      circle(c, ax, 19, 6.5, '#dc2626');
      circle(c, ax, 19, 4.5, '#fef9c3');
      rect(c, ax - 0.5, 16, 1, 3.5, '#000000');
    }
    const n = w.sleepers.length;
    text(c, font, n > 0 ? `Zzz ${n}` : 'SLEEP', tx + 42, 24, n > 0 ? '#c7d2fe' : '#94a3b8', 0.36);
  } else if (w.realm === 'dunes') {
    // Puñados de arena que llevas (5 montoncitos) y la pala (X)
    for (let i = 0; i < 5; i++) {
      const x = tx + 4 + i * 8;
      const full = i < w.sandCarry;
      fill.setAntiAlias(true);
      fill.setColor(col(full ? '#f7c552' : '#334155'));
      const heap = Skia.PathBuilder.Make();
      heap.moveTo(x, 24);
      heap.quadTo(x + 3.5, 12, x + 7, 24);
      heap.close();
      c.drawPath(heap.build(), fill);
      fill.setAntiAlias(false);
      if (full) circle(c, x + 2.5, 19, 1, '#fff7d6');
    }
    const sx0 = tx + 52;
    if (w.digCool > 0) {
      arc(c, sx0, 19, 6, '#94a3b8', 2, (1 - w.digCool / 10) * 360);
    } else {
      // Pala: mango de madera y hoja de metal
      stroke.setColor(col('#a16207'));
      stroke.setStrokeWidth(2);
      c.drawLine(sx0 + 4, 12, sx0 - 1, 20, stroke);
      fill.setColor(col('#cbd5e1'));
      c.drawCircle(sx0 - 3, 23, 3.5, fill);
    }
    text(c, font, w.sandCarry >= 5 ? 'FULL' : 'SAND', tx + 60, 24, w.sandCarry >= 5 ? '#fcd34d' : w.sandCarry > 0 ? '#fef3c7' : '#94a3b8', 0.36);
  } else if (w.realm === 'seasons') {
    // Rueda del año (X adelanta, Y retrocede): cuatro cuartos, el de la
    // estación actual encendido, y el enfriamiento alrededor
    const sx0 = tx + 14;
    const cols = ['#f472b6', '#22c55e', '#f97316', '#e0f2fe'];
    const dim = ['#4a2236', '#163a22', '#4a2a12', '#334155'];
    for (let q = 0; q < 4; q++) {
      const pb = Skia.PathBuilder.Make();
      pb.moveTo(sx0, 19);
      for (let k = 0; k <= 6; k++) {
        const ang = ((-90 + q * 90 + k * 15) * Math.PI) / 180;
        pb.lineTo(sx0 + Math.cos(ang) * 8, 19 + Math.sin(ang) * 8);
      }
      pb.close();
      fill.setColor(col(q === w.season ? cols[q] : dim[q]));
      fill.setAntiAlias(true);
      c.drawPath(pb.build(), fill);
      fill.setAntiAlias(false);
    }
    circle(c, sx0, 19, 2.2, '#fef3c7');
    if (w.seasonCool > 0) arc(c, sx0, 19, 10, '#94a3b8', 2, (1 - w.seasonCool / 24) * 360);
    const label = ['SPRING', 'SUMMER', 'AUTUMN', 'WINTER'][w.season & 3];
    text(c, font, label, tx + 28, 24, cols[w.season & 3], 0.36);
  } else if (w.realm === 'manor') {
    // A little ghost (X) with the time left as a ghost around it, and what
    // you possess (Y): an armor's helm, a bat, or an empty swirl
    const sx0 = tx + 12;
    const on = w.ghostTimer > 0;
    const body = on ? '#a7f3d0' : '#e2e8f0';
    circle(c, sx0, 16, 5, body);
    rect(c, sx0 - 5, 16, 10, 7, body);
    for (let i = 0; i < 3; i++) rect(c, sx0 - 5 + i * 4, 23, 2, 2, body);
    rect(c, sx0 - 3, 15, 2, 2, '#1e1b4b');
    rect(c, sx0 + 1, 15, 2, 2, '#1e1b4b');
    if (on) arc(c, sx0, 19, 10, w.ghostTimer < 90 && Math.floor(w.frame / 4) % 2 === 0 ? '#f87171' : '#a78bfa', 2.5, (w.ghostTimer / 480) * 360);
    else if (w.ghostCool > 0) arc(c, sx0, 19, 10, '#94a3b8', 2, (1 - w.ghostCool / 30) * 360);
    const kx = tx + 38;
    if (w.possess === 1) {
      rect(c, kx - 5, 12, 10, 10, '#94a3b8');
      rect(c, kx - 5, 12, 10, 2, '#cbd5e1');
      rect(c, kx - 3, 16, 6, 2, '#0f172a');
      rect(c, kx - 2, 16, 1, 2, '#6ee7b7');
      rect(c, kx + 1, 16, 1, 2, '#6ee7b7');
      rect(c, kx - 2, 10, 4, 2, '#b91c1c');
    } else if (w.possess === 2) {
      const up = Math.floor(w.frame / 5) % 2 === 0;
      stroke.setColor(col('#52525b'));
      stroke.setStrokeWidth(2.5);
      c.drawLine(kx - 9, up ? 12 : 21, kx, 18, stroke);
      c.drawLine(kx, 18, kx + 9, up ? 12 : 21, stroke);
      circle(c, kx, 18, 3.5, '#3f3f46');
      rect(c, kx - 2, 16, 1, 1, '#6ee7b7');
      rect(c, kx + 1, 16, 1, 1, '#6ee7b7');
    } else {
      arc(c, kx, 18, 6, on ? '#c4b5fd' : '#64748b', 2, 270);
      circle(c, kx, 18, 1.8, on ? '#c4b5fd' : '#64748b');
    }
    text(c, font, w.possess === 1 ? 'ARMOR' : w.possess === 2 ? 'BAT' : on ? 'GHOST' : '', tx + 52, 24, w.possess > 0 ? '#6ee7b7' : '#c4b5fd', 0.36);
  } else if (w.realm === 'cartridge') {
    // The clipboard (Y copies onto it), with what is on it, and three slots
    // for your pasted copies (X: the fourth dissolves the oldest)
    const bx = tx + 14;
    rect(c, bx - 8, 8, 16, 21, '#a16207');
    rect(c, bx - 7, 10, 14, 18, '#fef3c7');
    rect(c, bx - 4, 6, 8, 4, '#94a3b8');
    rect(c, bx - 2, 5, 4, 2, '#cbd5e1');
    const CLIP = ['', '#2563eb', '#16a34a', '#64748b', '#e040fb'];
    if (w.clipboard > 0 && w.clipboard < CLIP.length) {
      if (w.clipboard === 4) {
        const k = Math.floor(w.frame / 6) % 2;
        rect(c, bx - 4, 13, 8, 8, k ? '#e040fb' : '#22d3ee');
        rect(c, bx - 2, 15, 4, 4, '#ffffff');
      } else {
        rect(c, bx - 5, 12, 10, 10, CLIP[w.clipboard]);
        rect(c, bx - 5, 12, 10, 2, '#ffffff');
      }
    } else {
      for (let k = 0; k < 3; k++) rect(c, bx - 4, 13 + k * 4, 8, 1, '#d6d3d1');
    }
    if (w.byteCopyCool > 0) arc(c, bx, 18, 15, '#94a3b8', 2, (1 - w.byteCopyCool / 14) * 360);
    const labels = ['EMPTY', 'BRICK', 'BOUNCE', 'HEAVY', 'SHARD'];
    const label = labels[Math.max(0, Math.min(labels.length - 1, w.clipboard))];
    text(c, font, label, tx + 28, 18, w.clipboard === 4 ? '#f0abfc' : w.clipboard > 0 ? '#a5f3fc' : '#94a3b8', 0.32);
    // One pip per pasted copy (the oldest dims when a fourth is coming)
    const n = Math.min(3, w.pasted.length);
    for (let k = 0; k < 3; k++) {
      const on = k < n;
      rect(c, tx + 28 + k * 9, 23, 7, 7, on ? '#22d3ee' : '#1e1b4b');
      if (on) rect(c, tx + 28 + k * 9, 23, 7, 2, '#a5f3fc');
    }
    if (w.bytePasteCool > 0) arc(c, tx + 40, 26, 9, '#94a3b8', 2, (1 - w.bytePasteCool / 14) * 360);
  } else if (w.realm === 'flipper') {
    // The two flipper buttons (X left, Y right), lit while held; the lane
    // letters (T-O-P and W-I-N) lit so far; the banks of drop targets down
    for (const [k, side] of [[0, -1], [1, 1]] as const) {
      const bx = tx + 6 + k * 20;
      const held = w.flipHeld[k];
      const dir = -side;
      const ang = held ? -0.42 : 0.42;
      const x0 = bx + (side < 0 ? 0 : 14);
      const path = Skia.PathBuilder.Make();
      path.moveTo(x0, 16);
      path.lineTo(x0 + dir * 14 * Math.cos(ang), 16 + 14 * Math.sin(ang));
      path.lineTo(x0 + dir * 14 * Math.cos(ang), 19 + 14 * Math.sin(ang));
      path.lineTo(x0, 22);
      path.close();
      fill.setAntiAlias(true);
      fill.setColor(col(held ? '#a5f3fc' : '#e2e8f0'));
      c.drawPath(path.build(), fill);
      fill.setAntiAlias(false);
      circle(c, x0, 19, 3, held ? '#22d3ee' : '#64748b');
      text(c, font, side < 0 ? 'X' : 'Y', bx + 4, 31, held ? '#a5f3fc' : '#64748b', 0.28);
    }
    const lanes = w.lanes.filter((l) => l.group !== 255);
    let row = 0;
    let colN = 0;
    let lastGroup = lanes.length ? lanes[0].group : 0;
    for (const l of lanes) {
      if (l.group !== lastGroup) {
        row++;
        colN = 0;
        lastGroup = l.group;
      }
      const lx = tx + 46 + colN * 10;
      const ly = 5 + row * 13;
      rect(c, lx, ly, 9, 11, l.lit ? '#facc15' : '#1e1b4b');
      if (l.lit) rect(c, lx, ly, 9, 2, '#fef9c3');
      text(c, font, l.letter, lx + 1.5, ly + 9, l.lit ? '#422006' : '#64748b', 0.3, false);
      colN++;
    }
    const kx = tx + 79;
    for (let k = 0; k < w.banksTotal; k++) {
      const down = k < w.banksDown;
      rect(c, kx + k * 6, down ? 23 : 11, 4, down ? 3 : 15, down ? '#be185d' : '#f472b6');
      rect(c, kx + k * 6 - 1, 26, 6, 2, '#94a3b8');
    }
  } else if (w.realm === 'fair') {
    // A hand pump (X) and a valve (Y), then what they work on now and its
    // air: three cells for flat, puffy and taut (or Grand Puff's tail valve
    // and the pumps so far)
    const px = tx + 10;
    rect(c, px - 4, 9, 8, 16, '#ef4444');
    rect(c, px - 4, 9, 8, 2, '#fecaca');
    rect(c, px - 1, 4, 2, 5, '#94a3b8');
    rect(c, px - 6, 3, 12, 2, '#475569');
    rect(c, px - 6, 25, 12, 2, '#475569');
    if (w.pumpCool > 0) arc(c, px, 15, 13, '#94a3b8', 2, (1 - w.pumpCool / 10) * 360);
    const vx = tx + 28;
    circle(c, vx, 15, 6, '#facc15');
    circle(c, vx, 15, 2, '#a16207');
    rect(c, vx - 1, 7, 2, 3, '#94a3b8');
    const [kind, stage] = w.pumpTarget;
    const names = ['', 'BLOCK', 'DOME', 'TUBE', 'BALLOON', 'TAIL VALVE'];
    const gx = tx + 40;
    if (kind === 5) {
      text(c, font, names[5], gx, 14, '#fef08a', 0.3);
      for (let k = 0; k < 3; k++) {
        const on = k < stage;
        rect(c, gx + k * 10, 19, 8, 7, on ? '#facc15' : '#1e293b');
        if (on) rect(c, gx + k * 10, 19, 8, 2, '#fef9c3');
      }
    } else if (kind >= 1 && kind <= 4) {
      const sc = ['#94a3b8', '#60a5fa', '#f472b6'];
      text(c, font, names[kind], gx, 14, '#e2e8f0', 0.3);
      for (let k = 0; k < 3; k++) {
        const on = k <= stage;
        rect(c, gx + k * 10, 19, 8, 7, on ? sc[stage] : '#1e293b');
        if (on) rect(c, gx + k * 10, 19, 8, 2, '#ffffff');
      }
      text(c, font, stage === 2 ? 'TAUT' : stage === 1 ? 'PUFFY' : 'FLAT', gx + 34, 26, sc[stage], 0.28);
    } else {
      text(c, font, 'NO TARGET', gx, 18, '#64748b', 0.3);
    }
  } else if (w.realm === 'plaza') {
    // An escalator sign with the way they run now (X flips them) and your
    // shopping cart (Y), lit while it is out
    const ex = tx + 14;
    rect(c, ex - 9, 8, 18, 18, '#1e1b4b');
    rect(c, ex - 9, 8, 18, 2, '#2dd4bf');
    const up = !w.escalatorsFlipped;
    // Stairs with an arrow
    for (let k = 0; k < 3; k++) rect(c, ex - 6 + k * 4, 21 - k * 4, 4, 2 + k * 4, '#94a3b8');
    const ay = up ? 13 : 21;
    const dy = up ? -1 : 1;
    for (let k = 0; k < 4; k++) rect(c, ex - 2 + k, ay + dy * k, 2, 2, '#facc15');
    if (w.flipCool > 0) arc(c, ex, 17, 14, '#94a3b8', 2, (1 - w.flipCool / 36) * 360);
    text(c, font, up ? 'UP' : 'DOWN', tx + 28, 18, up ? '#99f6e4' : '#f9a8d4', 0.32);
    // The cart
    const kx = tx + 30;
    const out = !!w.cart;
    const kc = out ? '#f472b6' : '#64748b';
    rect(c, kx, 22, 10, 5, kc);
    rect(c, kx - 2, 21, 3, 1, kc);
    circle(c, kx + 2, 29, 1.5, kc);
    circle(c, kx + 8, 29, 1.5, kc);
    text(c, font, w.ridingCart ? 'RIDING' : out ? 'CART OUT' : 'CART', tx + 44, 28, out ? '#fbcfe8' : '#94a3b8', 0.3);
    if (w.cartCool > 0) arc(c, kx + 5, 25, 9, '#94a3b8', 2, (1 - w.cartCool / 16) * 360);
  } else if (w.realm === 'halls') {
    // A light switch (X: up when the lights are on) and a stick of chalk (Y)
    const sx = tx + 14;
    rect(c, sx - 7, 7, 14, 22, '#f5f0dc');
    rect(c, sx - 7, 7, 14, 1, '#ffffff');
    rect(c, sx - 3, 11, 6, 14, '#c9c2a8');
    rect(c, sx - 2, w.lightsOff ? 18 : 12, 4, 6, w.lightsOff ? '#64748b' : '#fde047');
    if (w.switchCool > 0) arc(c, sx, 18, 14, '#94a3b8', 2, (1 - w.switchCool / 20) * 360);
    const kx = tx + 42;
    stroke.setColor(col('#f5f5f4'));
    stroke.setStrokeWidth(5);
    c.drawLine(kx - 7, 25, kx + 6, 11, stroke);
    stroke.setColor(col('#d6d3d1'));
    stroke.setStrokeWidth(2);
    c.drawLine(kx - 6, 26, kx - 2, 21, stroke);
    if (w.chalkCool > 0) arc(c, kx, 18, 13, '#94a3b8', 2, (1 - w.chalkCool / 16) * 360);
    text(c, font, w.lightsOff ? 'DARK' : 'LIT', tx + 60, 24, w.lightsOff ? '#a5b4fc' : '#fde047', 0.36);
  } else if (w.realm === 'reverie') {
    // An eye (X: open or closed) and a little memory door (Y: planted or not)
    const ex = tx + 14;
    if (w.eyesClosed) {
      stroke.setColor(col('#c4b5fd'));
      stroke.setStrokeWidth(2.5);
      c.drawLine(ex - 9, 16, ex, 21, stroke);
      c.drawLine(ex, 21, ex + 9, 16, stroke);
      for (let i = -1; i <= 1; i++) c.drawLine(ex + i * 5, 20 - Math.abs(i), ex + i * 6, 24, stroke);
    } else {
      circle(c, ex, 18, 8, '#fdf4ff');
      circle(c, ex, 18, 4.5, '#f9a8d4');
      circle(c, ex, 18, 2.2, '#4c1d95');
      rect(c, ex + 1, 15, 2, 2, '#ffffff');
    }
    // 3.54: the ring fills while you hold X, and empties in the deep dream
    if (w.deep > 0) arc(c, ex, 18, 13, '#e879f9', 3, (w.deep / 600) * 360);
    else if (w.deepHold > 4) arc(c, ex, 18, 13, '#e879f9', 3, (w.deepHold / 30) * 360);
    else if (w.blinkCool > 0) arc(c, ex, 18, 12, '#94a3b8', 2, (1 - w.blinkCool / 14) * 360);
    const dx = tx + 40;
    const planted = w.doorC >= 0;
    rect(c, dx - 6, 8, 12, 20, planted ? '#a78bfa' : '#64748b');
    rect(c, dx - 4, 10, 8, 18, planted ? '#fbcfe8' : '#94a3b8');
    rect(c, dx + 1, 18, 2, 2, planted ? '#f59e0b' : '#475569');
    if (w.doorCool > 0) arc(c, dx, 18, 13, '#94a3b8', 2, (1 - w.doorCool / 24) * 360);
  } else if (w.realm === 'savanna') {
    // The boomerang: in your hand (bright) or in the air (a faint outline)
    const bx = tx + 18;
    const out = w.boomerang !== null;
    const cA = out ? '#64748b' : '#d6a35c';
    const cB = out ? '#475569' : '#7c4a26';
    for (let k = 0; k < 7; k++) {
      rect(c, bx - 9 + k * 1.5, 22 - k * 1.5, 3, 3, cA);
      rect(c, bx + 9 - k * 1.5, 22 - k * 1.5, 3, 3, cA);
    }
    rect(c, bx - 1, 12, 3, 3, cB);
    if (w.boomCool > 0 && !out) arc(c, bx, 18, 13, '#94a3b8', 2, (1 - w.boomCool / 10) * 360);
    text(c, font, out ? 'AWAY' : 'READY', tx + 36, 24, out ? '#94a3b8' : '#fde68a', 0.36);
  } else if (w.realm === 'apiary') {
    const bx = tx + 18;
    circle(c, bx, 18, 7, w.honeyCool > 0 ? '#92400e' : '#f59e0b');
    circle(c, bx - 2, 16, 2.5, '#fef08a');
    if (w.honeyCool > 0) arc(c, bx, 18, 11, '#fde047', 2, (1 - w.honeyCool / 14) * 360);
    text(c, font, w.honeyCling ? 'CLING' : w.smokeTimer > 0 ? 'SMOKE' : 'HONEY', tx + 34, 24, '#fde047', 0.36);
  } else if (w.realm === 'caldera') {
    const bx = tx + 18;
    circle(c, bx, 18, 7, w.pressure ? '#06b6d4' : '#334155');
    circle(c, bx, 18, 3.5, w.pressure ? '#a5f3fc' : '#64748b');
    // (the jet: one per jump, until the ground or a geyser)
    circle(c, bx + 7, 11, 3, w.jetReady ? '#fde047' : '#475569');
    if (w.jetCool > 0) arc(c, bx, 18, 11, '#67e8f9', 2, (1 - w.jetCool / 20) * 360);
    text(c, font, w.pressure ? 'GEYSER' : 'CALM', tx + 34, 24, w.pressure ? '#67e8f9' : '#94a3b8', 0.36);
  } else if (w.realm === 'citadel') {
    const bx = tx + 18;
    const lc = w.lens === 1 ? '#f43f5e' : w.lens === 2 ? '#10b981' : '#3b82f6';
    const ln = w.lens === 1 ? 'RUBY' : w.lens === 2 ? 'EMER.' : 'SAPPH.';
    lensMark(c, bx, 18, 8, w.lens, lc, '#ffffff');
    if (w.prismCool > 0) arc(c, bx, 18, 11, lc, 2, (1 - w.prismCool / 16) * 360);
    text(c, font, ln, tx + 34, 24, lc, 0.36);
  } else if (w.realm === 'alchemy') {
    const bx = tx + 18;
    circle(c, bx, 20, 6, '#10b981');
    rect(c, bx - 2, 11, 4, 4, '#d97706');
    circle(c, bx - 2, 19, 2, '#a7f3d0');
    if (w.flaskCool > 0) arc(c, bx, 18, 11, '#34d399', 2, (1 - w.flaskCool / 16) * 360);
    text(c, font, w.fizzUsed ? 'FIZZ..' : 'READY', tx + 34, 24, w.fizzUsed ? '#94a3b8' : '#a7f3d0', 0.36);
  } else if (w.realm === 'yarn') {
    // A ball of wool, and a circle that fills again after each bridge
    const bx = tx + 18;
    circle(c, bx, 18, 8, '#e5484d');
    for (const k of [-4, 0, 4]) rect(c, bx - 5, 17 + k, 10, 1, '#9f2430');
    rect(c, bx + 6, 23, 6, 2, '#e5484d');
    if (w.yarnCool > 0) arc(c, bx, 18, 12, '#ffd2b0', 2, (1 - w.yarnCool / 12) * 360);
    text(c, font, w.threadTimer > 0 ? 'PULL' : 'KNIT', tx + 36, 24, '#ffd2b0', 0.36);
  } else if (w.realm === 'post') {
    // Your stamp: bright when something wears it (Y will trade places)
    const bx = tx + 18;
    rect(c, bx - 8, 10, 16, 16, w.stampOn ? '#ffffff' : '#94a3b8');
    rect(c, bx - 5, 13, 10, 10, w.stampOn ? '#34508c' : '#475569');
    rect(c, bx, 15, 3, 3, w.stampOn ? '#fde047' : '#94a3b8');
    const cool = w.stampOn ? w.swapCool / 20 : w.stampCool / 14;
    if (cool > 0) arc(c, bx, 18, 13, '#7fa8ff', 2, (1 - cool) * 360);
    text(c, font, w.stampOn ? 'SWAP: Y' : 'STAMP: X', tx + 36, 24, w.stampOn ? '#c7d8ff' : '#94a3b8', 0.32);
  } else if (w.realm === 'fossil') {
    // Nub's egg: cracked while you ride it, filling up while it hides
    const bx = tx + 18;
    circle(c, bx, 19, 7, '#fff3dc');
    circle(c, bx, 15, 5, '#fff3dc');
    for (const [dx, dy] of [[-3, 16], [3, 20], [-2, 22]]) circle(c, bx + dx, dy, 1.6, '#9a5bc4');
    if (w.nubOn) rect(c, bx - 6, 16, 12, 2, '#3b2414');
    if (w.nubCool > 0) arc(c, bx, 18, 12, '#d9a4ff', 2, (1 - Math.min(1, w.nubCool / 180)) * 360);
    else if (w.nubOn && w.nubChargeCool > 0) arc(c, bx, 18, 12, '#f08a3c', 2, (1 - w.nubChargeCool / 34) * 360);
    text(c, font, w.nubCool > 0 ? 'HIDING' : w.nubOn ? 'RIDING' : 'READY', tx + 36, 24, w.nubCool > 0 ? '#94a3b8' : '#e9c8ff', 0.36);
  } else if (w.realm === 'foundry') {
    // A brass gear that shows its last quarter turn, with the cooldown
    const gxh = tx + 18;
    const ang = (w.rotorTurns % 4) * (Math.PI / 2);
    for (let k = 0; k < 8; k++) {
      const a2 = ang + (k * Math.PI) / 4;
      rect(c, gxh + Math.cos(a2) * 9 - 2, 18 + Math.sin(a2) * 9 - 2, 4, 4, '#d4a017');
    }
    circle(c, gxh, 18, 7, '#d4a017');
    circle(c, gxh, 18, 3, '#374151');
    rect(c, gxh + Math.cos(ang) * 3 - 1, 18 + Math.sin(ang) * 3 - 1, 2, 2, '#fde68a');
    if (w.rotorCool > 0) arc(c, gxh, 18, 13, '#94a3b8', 2, (1 - w.rotorCool / 14) * 360);
    text(c, font, `${w.rotorTurns}`, tx + 36, 24, '#fde68a', 0.36);
  } else if (w.realm === 'theater') {
    // Two little stage lamps: the left wing (X) and the right wing (Y); the
    // burning one glows, with the cooldown of switching
    for (const side of [-1, 1]) {
      const lx = tx + (side < 0 ? 12 : 36);
      const on = w.lamp === side;
      if (on) {
        fill.setColor(col('#fde68a'));
        fill.setAlphaf(0.3);
        c.drawCircle(lx, 16, 11, fill);
        fill.setAlphaf(1);
      }
      rect(c, lx - 5, 11, 10, 8, on ? '#fbbf24' : '#64748b');
      rect(c, lx - 3, 19, 6, 2, '#334155');
      rect(c, lx - 1, 21, 2, 7, '#334155');
      circle(c, lx + side * 5, 15, 2.5, on ? '#fff7d6' : '#94a3b8');
    }
    if (w.lampCool > 0) arc(c, tx + 24, 18, 8, '#94a3b8', 2, (1 - w.lampCool / 16) * 360);
    text(c, font, w.lamp < 0 ? 'LEFT' : w.lamp > 0 ? 'RIGHT' : 'HOUSE', tx + 50, 24, w.lamp === 0 ? '#fecdd3' : '#fde68a', 0.36);
  } else if (w.realm === 'highlands') {
    // A weather vane (Y) shows the wind with its cooldown, and a pinwheel (X)
    // lights up while the glider is open
    const vx = tx + 12;
    rect(c, vx - 1, 12, 2, 16, '#94a3b8');
    rect(c, vx - 5, 27, 10, 2, '#64748b');
    if (w.wind === 0) {
      circle(c, vx, 14, 4, '#e2e8f0');
    } else {
      const d = w.wind;
      stroke.setColor(col('#7dd3fc'));
      stroke.setStrokeWidth(2.5);
      c.drawLine(vx - d * 8, 14, vx + d * 8, 14, stroke);
      c.drawLine(vx + d * 8, 14, vx + d * 4, 10, stroke);
      c.drawLine(vx + d * 8, 14, vx + d * 4, 18, stroke);
      rect(c, vx - d * 9 - 1, 11, 3, 7, '#facc15');
    }
    if (w.windCool > 0) arc(c, vx, 19, 12, '#94a3b8', 2, (1 - w.windCool / 24) * 360);
    const px = tx + 36;
    const on = w.glider;
    const blades = on ? ['#ef4444', '#facc15', '#38bdf8', '#22c55e'] : ['#64748b', '#94a3b8', '#64748b', '#94a3b8'];
    const spin = on ? w.frame * 0.3 : 0;
    for (let k = 0; k < 4; k++) {
      const ang = spin + (k * Math.PI) / 2;
      circle(c, px + Math.cos(ang) * 4, 17 + Math.sin(ang) * 4, 3, blades[k]);
    }
    circle(c, px, 17, 1.5, '#ffffff');
    rect(c, px - 0.5, 19, 1.5, 9, '#78350f');
    text(c, font, w.wind < 0 ? 'WEST' : w.wind > 0 ? 'EAST' : 'CALM', tx + 50, 24, w.wind === 0 ? '#e2e8f0' : '#7dd3fc', 0.36);
  } else if (w.realm === 'temple') {
    // Two little hourglasses: rewind (X, the sand climbs back up, sky blue)
    // and age (Y, the sand runs down, amber), each with its cooldown
    for (let k = 0; k < 2; k++) {
      const hx = tx + 12 + k * 24;
      const sand = k === 0 ? '#7dd3fc' : '#fbbf24';
      rect(c, hx - 6, 9, 12, 2, '#a16207');
      rect(c, hx - 6, 27, 12, 2, '#a16207');
      for (let i = 0; i < 7; i++) {
        const half = 5 - Math.floor(i * 0.7);
        rect(c, hx - half, 11 + i, half * 2, 1, '#fef3c7');
        rect(c, hx - half, 26 - i, half * 2, 1, '#fef3c7');
      }
      // Sand: on top while rewinding, at the bottom while ageing
      const top = k === 0;
      for (let i = 0; i < 3; i++) {
        const half = top ? 4 - i : 2 + i;
        rect(c, hx - half, top ? 12 + i : 23 + i, half * 2, 1, sand);
      }
      if ((w.frame >> 2) % 2 === 0) rect(c, hx, 17, 1, 5, sand);
      const cool = k === 0 ? w.rewindCool : w.ageCool;
      if (cool > 0) arc(c, hx, 19, 12, '#94a3b8', 2, (1 - cool / 18) * 360);
    }
  } else if (w.realm === 'bamboo') {
    // Watering can (X) and sickle (Y), each with its cooldown around it  } else if (w.realm === 'bamboo') {
    // Watering can (X) and sickle (Y), each with its cooldown around it
    const sx0 = tx + 12;
    rect(c, sx0 - 6, 15, 10, 8, '#0ea5e9');
    rect(c, sx0 - 6, 15, 10, 2, '#7dd3fc');
    rect(c, sx0 + 4, 14, 5, 2, '#0284c7');
    rect(c, sx0 - 4, 11, 6, 2, '#0369a1');
    if (w.waterCool > 0) arc(c, sx0, 19, 10, '#94a3b8', 2, (1 - w.waterCool / 20) * 360);
    const kx = tx + 36;
    arc(c, kx, 18, 6, '#e5e7eb', 2.5, 200);
    rect(c, kx - 1, 19, 2, 7, '#a16207');
    if (w.cutCool > 0) arc(c, kx, 19, 10, '#94a3b8', 2, (1 - w.cutCool / 22) * 360);
  } else if (w.realm === 'globe') {
    // Little snow globe (X tilts left, Y tilts right): the snow inside leans
    // with the tilt, and the cooldown runs around the glass
    const sx0 = tx + 14;
    rect(c, sx0 - 8, 26, 16, 4, '#92400e');
    rect(c, sx0 - 6, 25, 12, 1, '#b45309');
    circle(c, sx0, 18, 8, '#c7d2fe');
    c.save();
    c.translate(sx0, 18);
    c.rotate(w.tilt * 18, 0, 0);
    fill.setColor(col('#f8fafc'));
    c.drawRect(Skia.XYWHRect(-7, 2, 14, 5), fill);
    rect(c, -1, -2, 3, 4, '#f472b6');
    c.restore();
    circle(c, sx0 - 3, 15, 1.4, '#ffffff');
    if (w.tiltCool > 0) arc(c, sx0, 18, 10, '#94a3b8', 2, (1 - w.tiltCool / 18) * 360);
    const label = w.tilt < 0 ? 'LEFT' : w.tilt > 0 ? 'RIGHT' : 'LEVEL';
    text(c, font, label, tx + 28, 24, w.tilt === 0 ? '#e0e7ff' : '#f472b6', 0.36);
  } else if (w.realm === 'tides') {
    // Caracola (X sube, Y baja): enfriamiento y el nivel de la marea (baja, media, alta)
    const sx0 = tx + 10;
    if (w.tideCool > 0) {
      arc(c, sx0, 19, 6, '#94a3b8', 2, (1 - w.tideCool / 20) * 360);
    } else {
      // Caracola espiral nacarada
      circle(c, sx0, 19, 6.5, '#fbcfe8');
      circle(c, sx0 + 1, 18, 4, '#f9a8d4');
      circle(c, sx0 + 2, 17, 1.8, '#fdf2f8');
      rect(c, sx0 - 7, 21, 4, 2, '#f472b6');
    }
    // Indicador de marea: tres franjas que se llenan de abajo hacia arriba
    const gx = tx + 24;
    rect(c, gx, 11, 16, 16, '#0f172a');
    for (let lv = 0; lv < 3; lv++) {
      const y = 22 - lv * 5;
      const on = lv <= w.tideLevel;
      rect(c, gx + 2, y, 12, 4, on ? (lv === 2 ? '#22d3ee' : lv === 1 ? '#0ea5e9' : '#0369a1') : '#1e293b');
    }
    rect(c, gx + 2, 22 - w.tideLevel * 5, 12, 1, '#e0f2fe');
    const label = w.tideLevel >= 2 ? 'HIGH' : w.tideLevel === 1 ? 'MID' : 'LOW';
    text(c, font, label, tx + 44, 24, w.tideLevel >= 2 ? '#67e8f9' : w.tideLevel === 1 ? '#7dd3fc' : '#fde68a', 0.36);
  } else if (w.realm === 'railway') {
    // Riel (X): enfriamiento y tramos tendidos (de 12); vagoneta (Y): encendida si vas arriba
    const sx0 = tx + 10;
    if (w.railCool > 0) {
      arc(c, sx0, 19, 6, '#94a3b8', 2, (1 - w.railCool / 14) * 360);
    } else {
      rect(c, sx0 - 7, 15, 14, 2, '#e2e8f0');
      rect(c, sx0 - 7, 17, 14, 1, '#64748b');
      rect(c, sx0 - 5, 18, 3, 4, '#b45309');
      rect(c, sx0 + 2, 18, 3, 4, '#b45309');
    }
    const cx0 = tx + 32;
    const on = w.cartOn !== 0;
    rect(c, cx0 - 7, 14, 14, 6, on ? '#b45309' : '#57534e');
    rect(c, cx0 - 7, 14, 14, 1, on ? '#fbbf24' : '#78716c');
    circle(c, cx0 - 4, 22, 2.2, on ? '#e2e8f0' : '#64748b');
    circle(c, cx0 + 4, 22, 2.2, on ? '#e2e8f0' : '#64748b');
    for (let i = 0; i < 12; i++) rect(c, tx + 44 + (i % 6) * 4, 13 + Math.floor(i / 6) * 4, 3, 3, i < 12 - w.railsOut ? '#cbd5e1' : '#334155');
    text(c, font, on ? 'TRACK' : 'RAIL', tx + 72, 24, on ? '#fbbf24' : '#cbd5e1', 0.36);
  } else if (w.realm === 'fireworks') {
    // Chispa (X) y cohete (Y): listos = llenos; recargando = arco
    const sx0 = tx + 10;
    if (w.sparkCool > 0) {
      arc(c, sx0, 19, 6, '#94a3b8', 2, (1 - w.sparkCool / 16) * 360);
    } else {
      for (let i = 0; i < 4; i++) {
        const ang = (i * Math.PI) / 2 + w.frame * 0.1;
        diamond(c, sx0 + Math.cos(ang) * 4, 19 + Math.sin(ang) * 4, 2, i % 2 ? '#fde047' : '#fb923c');
      }
      circle(c, sx0, 19, 2.5, '#fef9c3');
    }
    const rx0 = tx + 30;
    if (w.rocketCool > 0) {
      arc(c, rx0, 19, 6, '#94a3b8', 2, (1 - w.rocketCool / 34) * 360);
    } else {
      rect(c, rx0 - 2, 14, 4, 9, '#dc2626');
      rect(c, rx0 - 2, 17, 4, 1, '#fde047');
      const nose = Skia.PathBuilder.Make();
      nose.moveTo(rx0 - 3, 14);
      nose.lineTo(rx0, 9);
      nose.lineTo(rx0 + 3, 14);
      nose.close();
      fill.setColor(col('#e2e8f0'));
      c.drawPath(nose.build(), fill);
      rect(c, rx0 - 1, 23, 2, 3, w.frame % 6 < 3 ? '#facc15' : '#fb923c');
    }
    text(c, font, 'FIRE', tx + 42, 24, w.sparkCool === 0 && w.rocketCool === 0 ? '#fdba74' : '#94a3b8', 0.36);
  } else if (w.realm === 'workshop') {
    // Hojas que llevas (3 casillas: llenas = papel), tijeras (X) y pegamento (Y)
    for (let i = 0; i < 3; i++) {
      const x = tx + 4 + i * 11;
      const full = i < w.paperCarry;
      rect(c, x, 12, 9, 13, full ? '#fffdf7' : '#334155');
      if (full) {
        rect(c, x, 16, 9, 1, '#bfdbfe');
        rect(c, x, 20, 9, 1, '#bfdbfe');
        rect(c, x + 2, 12, 1, 13, '#fca5a5');
      }
    }
    const sx0 = tx + 44;
    if (w.snipCool > 0) {
      arc(c, sx0, 19, 6, '#94a3b8', 2, (1 - w.snipCool / 12) * 360);
    } else {
      // Tijeras: dos ojitos y dos hojas cruzadas
      ring(c, sx0 - 3, 23, 2.2, '#f472b6', 1.5);
      ring(c, sx0 + 3, 23, 2.2, '#f472b6', 1.5);
      stroke.setColor(col('#e2e8f0'));
      stroke.setStrokeWidth(1.8);
      c.drawLine(sx0 - 2, 21, sx0 + 4, 13, stroke);
      c.drawLine(sx0 + 2, 21, sx0 - 4, 13, stroke);
    }
    text(c, font, w.paperCarry >= 3 ? 'FULL' : 'PAPER', tx + 54, 24, w.paperCarry >= 3 ? '#f9a8d4' : w.paperCarry > 0 ? '#fdf2f8' : '#94a3b8', 0.36);
  } else if (w.realm === 'garden') {
    // Tamaño: diminuto / normal / gigante; gigante con su tiempo y su recarga
    const sizes: Array<[number, number]> = [[-1, 3], [0, 5], [1, 7.5]];
    sizes.forEach(([s, r], i) => {
      const x = tx + 9 + i * 15;
      const on = w.sizeState === s;
      circle(c, x, 19, r, on ? '#22c55e' : '#334155');
      if (on) circle(c, x - r * 0.3, 19 - r * 0.3, Math.max(1, r * 0.35), '#bbf7d0');
    });
    const gx = tx + 54;
    if (w.sizeState > 0) {
      arc(c, gx, 19, 6, w.giantTimer < 120 ? '#f87171' : '#fde68a', 2.5, (w.giantTimer / 480) * 360);
    } else if (w.giantCool > 0) {
      arc(c, gx, 19, 6, '#94a3b8', 2, (1 - w.giantCool / 180) * 360);
    } else {
      circle(c, gx, 19, 6, '#fde68a');
      circle(c, gx, 19, 2.5, '#ffffff');
    }
    text(c, font, w.sizeState < 0 ? 'MINI' : w.sizeState > 0 ? 'GIGA' : 'SIZE', tx + 64, 24, w.sizeState > 0 ? '#fde68a' : w.sizeState < 0 ? '#bbf7d0' : '#94a3b8', 0.36);
  } else if (w.realm === 'lantern') {
    // Faroles (X) que te quedan por lanzar y Destello (Y): listo = lleno;
    // recargando = arco; gastado en el aire = apagado
    for (let i = 0; i < 2; i++) {
      const free = i < 2 - w.faroles.length;
      rect(c, tx + 5 + i * 11, 13, 7, 11, free ? '#f59e0b' : '#334155');
      rect(c, tx + 5 + i * 11, 13, 7, 2, free ? '#fde68a' : '#475569');
      if (free) rect(c, tx + 7 + i * 11, 17, 3, 4, '#fff7c2');
    }
    const bx = tx + 40;
    if (w.flashCool > 0) arc(c, bx, 19, 6, '#fde68a', 2.5, (1 - w.flashCool / 150) * 360);
    else if (!w.flashSpent) {
      circle(c, bx, 19, 6.5, '#fde68a');
      circle(c, bx, 19, 3, '#ffffff');
    } else ring(c, bx, 19, 6, '#475569', 1.6);
    text(c, font, 'LIGHT', tx + 50, 24, w.flashCool > 0 || w.flashSpent ? '#94a3b8' : '#fde68a', 0.36);
  } else if (w.realm === 'bubble') {
    // Pompas (X) disponibles y Burbuja (Y): lista = llena; en uso = arco; gastada = apagada
    let shots = 0;
    for (const pm of w.pompas) if (pm[1] === POMPA.SHOT) shots++;
    for (let i = 0; i < 3; i++) {
      const free = i < 3 - shots;
      ring(c, tx + 8 + i * 11, 19, 4.5, free ? '#7dd3fc' : '#475569', 1.6);
      if (free) circle(c, tx + 6.5 + i * 11, 17.5, 1.3, '#ffffff');
    }
    const bx = tx + 50;
    if (w.floatTimer > 0) arc(c, bx, 19, 6, w.floatForced ? '#c084fc' : '#f9a8d4', 2.5, (w.floatTimer / 100) * 360);
    else if (!w.floatSpent) {
      circle(c, bx, 19, 6.5, '#fbcfe8');
      circle(c, bx - 2, 17, 1.8, '#ffffff');
    } else ring(c, bx, 19, 6, '#475569', 1.6);
    text(c, font, 'FLOAT', tx + 60, 24, w.floatSpent ? '#94a3b8' : '#fbcfe8', 0.36);
  } else if (w.realm === 'volcano') {
    // Erupción (Y): lista = llena; recargando = arco; gastada en el aire = apagada
    const ready = p.gusts > 0 && w.metroCool <= 0;
    circle(c, tx + 12, 19, 7, '#1e293b');
    if (ready) {
      circle(c, tx + 12, 19, 7, '#ff7a12');
      circle(c, tx + 12, 18, 3.5, '#ffd34d');
    } else if (w.metroCool > 0) {
      arc(c, tx + 12, 19, 6, '#ff7a12', 2.5, (1 - w.metroCool / 28) * 360);
    }
    text(c, font, 'ERUP', tx + 24, 24, ready ? '#fdba74' : '#94a3b8', 0.4);
  } else {
    icon(c, a, p.polarity === 1 ? 'h_pol_n' : 'h_pol_s', tx + 8, 12);
    const ox = Math.round((p.oxygen / p.maxOxygen) * 100);
    icon(c, a, 'h_bubble', tx + 30, 12);
    text(c, font, `${ox}%`, tx + 46, 24, ox < 30 ? '#fca5a5' : '#bae6fd', s);
  }
  text(c, font, `${w.score}`.padStart(7, '0'), tx + 6, 46, '#e2e8f0', 0.42);
  // Mejoras del taladro (3.11), junto al puntaje
  const badges: Array<[string, string]> = [];
  if (w.upgrades.wideDrill) badges.push(['WIDE', '#fdba74']);
  if (w.upgrades.veinSense) badges.push(['SENSE', '#5eead4']);
  if (w.upgrades.turboDrill) badges.push(['TURBO', '#67e8f9']);
  badges.forEach(([label, hex], i) => text(c, font, label, tx + 62 + i * 30, 45, hex, 0.3));

  // Brújula hacia el objetivo más cercano (3.32: not inside a house)
  if (showCompass && !(w.home && w.home.inside >= 0)) {
    let tx2: number | null = null;
    let ty2: number | null = null;
    let label = '';
    const pcx = p.x + p.w / 2;
    const pcy = p.y + p.h / 2;
    if (w.portal.open) {
      tx2 = w.portal.x;
      ty2 = w.portal.y;
      label = 'PORTAL';
    } else if (w.guardian?.active && !w.guardian.defeated) {
      tx2 = w.guardian.x + w.guardian.w / 2;
      ty2 = w.guardian.y + w.guardian.h / 2;
      label = 'BOSS';
    } else {
      let best = Infinity;
      for (const f of w.fragments) {
        if (f.taken) continue;
        const d = Math.hypot(f.x - pcx, f.y - pcy);
        if (d < best) {
          best = d;
          tx2 = f.x;
          ty2 = f.y;
          label = 'FRAG';
        }
      }
      for (const b of w.beacons) {
        if (b.lit) continue;
        const d = Math.hypot(b.x - pcx, b.y - pcy);
        if (d < best) {
          best = d;
          tx2 = b.x;
          ty2 = b.y;
          label = 'BEACON';
        }
      }
      for (const r of w.rods) {
        if (r.charged || r.arena) continue;
        const d = Math.hypot(r.x - pcx, r.y - pcy);
        if (d < best) {
          best = d;
          tx2 = r.x;
          ty2 = r.y;
          label = 'ROD';
        }
      }
    }
    if (tx2 != null && ty2 != null) {
      const ang = Math.atan2(ty2 - pcy, tx2 - pcx);
      const bx = tx + 174;
      const by = 19;
      circle(c, bx, by, 13, 'rgba(10, 14, 30, 0.85)');
      ring(c, bx, by, 13, '#38bdf8', 1.5);
      const path = Skia.PathBuilder.Make();
      path.moveTo(bx + Math.cos(ang) * 10, by + Math.sin(ang) * 10);
      path.lineTo(bx + Math.cos(ang + 2.5) * 6, by + Math.sin(ang + 2.5) * 6);
      path.lineTo(bx + Math.cos(ang - 2.5) * 6, by + Math.sin(ang - 2.5) * 6);
      path.close();
      fill.setColor(col('#facc15'));
      fill.setAntiAlias(true);
      c.drawPath(path.build(), fill);
      fill.setAntiAlias(false);
      text(c, font, label, bx - textWidth(font, label, 0.36) / 2, by + 24, '#e2e8f0', 0.36);
    }
  }
  c.restore();

  // Minimapa (3.32: hidden inside a house; it shows only the realm's rows)
  const indoors = w.home !== null && w.home.inside >= 0;
  const mm = indoors ? null : getMinimap(w);
  const mw = 112;
  const mh = indoors ? 0 : Math.round((w.mapRows / w.cols) * mw);
  const mx = viewW - mw - 10;
  const my = 8;
  if (!indoors) {
    rrect(c, mx - 3, my - 3, mw + 6, mh + 6, 6, 'rgba(2, 6, 23, 0.85)');
    if (mm) {
      c.drawImageRectOptions(mm, Skia.XYWHRect(0, 0, w.cols, w.mapRows), Skia.XYWHRect(mx, my, mw, mh), a.sampling.filter, a.sampling.mipmap, a.spritePaint);
    }
    const sx = mw / (w.cols * TS);
    const sy = mh / (w.mapRows * TS);
    for (const sh of w.shrines) if (sh.active) rect(c, mx + sh.x * sx - 1.5, my + sh.y * sy - 3, 3, 3, '#facc15');
    if (w.upgrades.treasureMap) {
      for (const ch of w.chests) if (!ch.opened) rect(c, mx + ch.x * sx - 1, my + ch.y * sy - 2, 2, 2, '#f59e0b');
      for (const pk of w.pickups) if (pk.kind === 'relic' && !pk.taken) rect(c, mx + pk.x * sx - 1, my + pk.y * sy - 1, 2, 2, '#fde047');
    }
    if (Math.floor(w.frame / 15) % 2 === 0) rect(c, mx + (p.x + 10) * sx - 2, my + (p.y + 14) * sy - 2, 4, 4, '#4ade80');
    // Ventana de la cámara en el minimapa
    stroke.setColor(col('rgba(255,255,255,0.4)'));
    stroke.setStrokeWidth(1);
    c.drawRect(Skia.XYWHRect(mx + w.cameraX * sx, my + w.cameraY * sy, viewW * sx, viewH * sy), stroke);
  }

  // Barra del guardián
  const g = w.guardian;
  if (g && g.active && !g.defeated) {
    const bw = 240;
    const bx = (viewW - bw) / 2;
    const by = 58;
    rrect(c, bx - 8, by - 6, bw + 16, 30, 8, w.fury ? 'rgba(69, 10, 10, 0.92)' : 'rgba(2, 6, 23, 0.88)');
    if (w.fury) {
      // 3.16: revancha: trofeo de furia, nombre y cronómetro
      icon(c, a, 'h_fury', bx - 38, by - 5);
      const clock = formatFury(w.furyTime);
      const clockRight = bx + bw - (g.kind === 'chroma_kraken' ? 96 : 0);
      text(c, font, trf('{0}  REMATCH', tl(g.name)), bx, by + 6, '#fca5a5', 0.42);
      text(c, font, clock, clockRight - textWidth(font, clock, 0.42), by + 6, '#fde68a', 0.42);
    } else {
      text(c, font, tl(g.name) + (g.phase === 2 ? '  ' + tl('FURY!') : ''), bx, by + 6, g.phase === 2 ? '#fca5a5' : '#fde047', 0.42);
    }
    rect(c, bx, by + 12, bw, 8, '#1e293b');
    const ratio = Math.max(0, Math.min(1, g.hp / g.maxHp));
    rect(c, bx, by + 12, bw * ratio, 8, w.fury ? '#b91c1c' : g.phase === 2 ? '#ef4444' : '#f97316');
    rect(c, bx, by + 12, bw * ratio, 2, w.fury ? '#fb923c' : g.phase === 2 ? '#fca5a5' : '#fdba74');
    if (g.kind === 'chroma_kraken') {
      const hex = g.neededColor === 1 ? '#3b82f6' : g.neededColor === 2 ? '#f97316' : '#22c55e';
      text(c, font, 'COLOR:', bx + bw - 86, by + 6, '#e2e8f0', 0.36);
      rect(c, bx + bw - 26, by - 2, 22, 9, hex);
    }
  }

  // Temporizador de desafío
  if (w.activeTrial) {
    const tr = w.trials[w.activeTrial.idx];
    const secs = Math.max(0, w.activeTrial.timer / 60);
    let got = 0;
    for (let i = 0; i < tr.rings.length; i++) if (w.activeTrial.mask & (1 << i)) got++;
    const label = `${tl(tr.name)}  ${secs.toFixed(1)}s  ◯ ${got}/${tr.rings.length}`;
    const lw = textWidth(font, label, 0.44) + 24;
    const lx = (viewW - lw) / 2;
    rrect(c, lx, 58, lw, 24, 8, secs < 5 ? 'rgba(127, 29, 29, 0.9)' : 'rgba(10, 14, 30, 0.88)');
    text(c, font, label, lx + 12, 75, secs < 5 ? '#fecaca' : '#fef08a', 0.44);
  }

  // Desafío de Combate: oleada, tiempo y enemigos que quedan
  if (w.activeBrawl) {
    const ab = w.activeBrawl;
    const br = w.brawls[ab.idx];
    const secs = Math.max(0, ab.timer / 60);
    const label = trf('{0}  WAVE {1}/3  {2}s  LEFT {3}', tl(br?.name ?? ''), ab.wave, secs.toFixed(1), ab.left);
    const lw = textWidth(font, label, 0.44) + 24;
    const lx = (viewW - lw) / 2;
    rrect(c, lx, 58, lw, 24, 8, secs < 10 ? 'rgba(127, 29, 29, 0.9)' : 'rgba(40, 12, 12, 0.88)');
    text(c, font, label, lx + 12, 75, secs < 10 ? '#fecaca' : '#fdba74', 0.44);
    if (ab.pause > 0) {
      const big = trf('WAVE {0}!', ab.wave);
      const k = 1 + Math.max(0, ab.pause - 50) / 40;
      text(c, font, big, viewW / 2 - textWidth(font, big, 0.9 * k) / 2, viewH * 0.36, ab.pause % 10 < 6 ? '#fb923c' : '#fde68a', 0.9 * k);
    }
  }

  // Combo
  if (w.combo >= 2) {
    const label = `COMBO x${w.combo}`;
    text(c, font, label, viewW / 2 - textWidth(font, label, 0.6) / 2, 110, ['#fde047', '#fb923c', '#f472b6'][w.frame % 3], 0.6);
  }

  // Pista
  if (w.hintTimer > 0 && w.hint && !w.cleared) {
    const sc = 0.44;
    const lines = wrap(font, w.hint, viewW - 80, sc);
    const hw = Math.min(viewW - 40, Math.max(...lines.map((l) => textWidth(font, l, sc))) + 24);
    const hh = 12 + lines.length * 13;
    const hx = (viewW - hw) / 2;
    const hy = viewH - 18 - hh;
    fill.setAlphaf(Math.min(1, w.hintTimer / 20));
    rrect(c, hx, hy, hw, hh, 8, 'rgba(10, 14, 30, 0.9)');
    lines.forEach((l, i) => text(c, font, l, hx + 12, hy + 16 + i * 13, '#fef08a', sc));
    fill.setAlphaf(1);
  }

  // Pantalla de reino completado
  if (w.cleared) {
    const k = Math.min(1, w.clearTimer / 40);
    fill.setColor(col('#05030f'));
    fill.setAlphaf(0.7 * k);
    c.drawRect(Skia.XYWHRect(0, 0, viewW, viewH), fill);
    fill.setAlphaf(1);
    const line = (l: string, y: number, hex: string, s: number) => text(c, font, l, viewW / 2 - textWidth(font, l, s) / 2, y, hex, s);
    line('REALM COMPLETE!', viewH / 2 - 52, '#fde047', 0.9);
    const stats = [
      trf('SCORE {0}', w.score),
      trf('RELICS {0}/{1}   SECRETS {2}/{3}', w.relics, w.relicsTotal, w.secretsFound, w.secrets.length),
      trf('CHESTS {0}/{1}   ORBS {2}', w.chestsOpened, w.chests.length, w.orbs),
    ];
    stats.forEach((l, i) => line(l, viewH / 2 - 26 + i * 16, '#f8fafc', 0.5));
    // 3.49: what the next medal still needs, and that you can come back for it
    const next = nextMedal(w);
    line(next ? trf('NEXT MEDAL: {0}', tl(MEDAL_NAME[next.tier])) : 'GOLD MEDAL: nothing left to find!', viewH / 2 + 34, '#fde047', 0.5);
    next?.missing.forEach((l, i) => line(l, viewH / 2 + 50 + i * 14, '#fdba74', 0.46));
    line('This game is saved: come back whenever you want', viewH / 2 + 104, '#86efac', 0.42);
    if (w.clearTimer > 40) {
      line('A: NEXT REALM', viewH / 2 + 126, '#7dd3fc', 0.5);
      line('B: KEEP PLAYING HERE', viewH / 2 + 142, '#7dd3fc', 0.5);
    }
  }
}

