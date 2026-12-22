// Graba clips cortos y reales del juego (motor Rust JS + renderer Skia) para el
// README. Cada clip se guarda como PNG numerados en preview/clips/<clip>/ y
// clips.sh los une en GIF con ffmpeg.
// Uso: npm run preview:clips [filtro]
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { jsEngine } from '../../src/engine/jsEngine';
import * as Engine from '../../src/engine/generated/reinosEngine';
import {
  createRealmSession,
  stepRealmSession,
  teleportRealmSession,
  type RealmSession,
} from '../../src/game/realmBridge';
import { drawRealm } from '../../src/game/render/renderer';
import type { InputState } from '../../src/game/types';
import { Skia, type SkFont } from '@shopify/react-native-skia';

const VW = 780;
const VH = 360;
/** Un fotograma del GIF cada EVERY pasos de simulación (60 Hz / 4 = 15 fps) */
const EVERY = 4;

type Step = [Partial<InputState>, number];
type Clip = {
  name: string;
  realm: number;
  shrine?: number;
  pos?: [number, number];
  diamond?: boolean;
  /** Pasos previos que no se graban */
  warm?: Step[];
  /** Preparación especial antes de grabar */
  setup?: (s: RealmSession) => void;
  rec: Step[];
};

function blank(p: Partial<InputState> = {}): InputState {
  return { left: false, right: false, up: false, down: false, jump: false, run: false, fire: false, spin: false, build: false, smash: false, ...p };
}

let font: SkFont | null = null;
function getFont(): SkFont | null {
  if (font) return font;
  const data = (globalThis as { __FONT__?: Uint8Array }).__FONT__;
  if (!data) return null;
  const tf = Skia.Typeface.MakeFreeTypeFaceFromData(Skia.Data.fromBytes(data));
  font = tf ? Skia.Font(tf, 16) : null;
  return font;
}

function step(s: RealmSession, inp: Partial<InputState>): void {
  stepRealmSession(s, blank(inp), VW, VH);
  s.world.introTimer = 0;
}

function placeAt(s: RealmSession, c: number, r: number): void {
  Engine.pe_debug(s.handle, 5, (c << 16) | r);
  for (let f = 0; f < 20; f++) step(s, {});
}

/** Coloca al jugador bajo un anillo del gancho y se engancha (R-4) */
function hookSetup(s: RealmSession): void {
  const w = s.world;
  const at = (c: number, r: number) => w.tiles[r * w.cols + c];
  for (let i = 0; i < w.tiles.length; i++) {
    if (w.tiles[i] !== 29) continue;
    const c = i % w.cols;
    const r = Math.floor(i / w.cols);
    for (let g = r + 2; g <= r + 5; g++) {
      if (at(c - 2, g) === 0 || at(c - 2, g - 1) !== 0 || at(c - 2, g - 2) !== 0) continue;
      Engine.pe_debug(s.handle, 5, ((c - 2) << 16) | g);
      for (let f = 0; f < 10; f++) step(s, {});
      step(s, { fire: true });
      if (w.player.hooked) return;
    }
  }
}

const buildRight: Step[] = [];
for (let k = 0; k < 4; k++) buildRight.push([{ build: true }, 1], [{}, 1], [{ build: true }, 1], [{}, 1], [{ right: true }, 20]);

const clips: Clip[] = [
  {
    name: 'village',
    realm: 0,
    warm: [[{}, 20]],
    rec: [[{ right: true }, 36], [{ right: true, jump: true }, 14], [{ right: true }, 40]],
  },
  {
    name: 'drill',
    realm: 0,
    diamond: true,
    pos: [195, 92],
    rec: [[{}, 6], [{ up: true, run: true }, 1], [{}, 44], [{ left: true }, 1], [{}, 4], [{ left: true, run: true }, 1], [{ left: true }, 22]],
  },
  {
    name: 'bridge',
    realm: 1,
    pos: [64, 60],
    rec: buildRight,
  },
  {
    name: 'hook',
    realm: 3,
    setup: hookSetup,
    rec: [[{ right: true }, 40], [{ jump: true }, 1], [{ right: true }, 30]],
  },
  {
    name: 'freeze',
    realm: 4,
    pos: [101, 80],
    rec: [[{}, 8], [{ fire: true }, 1], [{}, 56]],
  },
  {
    name: 'piano',
    realm: 5,
    shrine: 2,
    warm: [[{}, 10]],
    rec: [[{ right: true }, 50], [{ right: true, jump: true }, 12], [{ right: true }, 26]],
  },
  {
    name: 'ice',
    realm: 6,
    pos: [73, 79],
    rec: [[{ right: true }, 1], [{ fire: true }, 1], [{}, 34], [{ fire: true, up: true }, 1], [{}, 30]],
  },
  {
    name: 'star',
    realm: 0,
    shrine: 2,
    rec: [[{ jump: true }, 14], [{}, 18], [{ right: true, run: true }, 46]],
  },
];

const only = process.argv[3];
const surface = Skia.Surface.MakeOffscreen(VW, VH)!;
for (const clip of clips) {
  if (only && !clip.name.includes(only)) continue;
  const dir = `preview/clips/${clip.name}`;
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const s = createRealmSession(clip.realm, jsEngine);
  Engine.pe_debug(s.handle, 1, 0);
  for (let f = 0; f < 10; f++) step(s, {});
  if (clip.shrine != null && !teleportRealmSession(s, clip.shrine)) console.warn('no se pudo viajar a', clip.shrine);
  if (clip.diamond) Engine.pe_debug(s.handle, 7, 1);
  if (clip.pos) placeAt(s, clip.pos[0], clip.pos[1]);
  for (const [inp, n] of clip.warm ?? []) for (let f = 0; f < n; f++) step(s, inp);
  clip.setup?.(s);
  let n = 0;
  let k = 0;
  for (const [inp, steps] of clip.rec) {
    for (let f = 0; f < steps; f++, k++) {
      step(s, inp);
      if (k % EVERY !== 0) continue;
      const canvas = surface.getCanvas();
      canvas.clear(Skia.Color('black'));
      drawRealm(canvas, s.world, VW, VH, getFont(), { hud: true, showCompass: true });
      surface.flush();
      const img = surface.makeImageSnapshot();
      writeFileSync(`${dir}/${String(n++).padStart(4, '0')}.png`, Buffer.from(img.encodeToBytes()));
    }
  }
  console.log(`${dir}: ${n} fotogramas`);
}
