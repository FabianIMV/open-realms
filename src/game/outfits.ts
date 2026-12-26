// ============================================================================
// Vestuario: trajes de Rumbo. Un traje solo cambia los colores de la
// gorra, la bufanda, la chaqueta, el pantalón y las botas (la cara y las
// gafas no cambian).
// Hay uno por reino, que se gana al vencer a su guardián, y cuatro especiales.
// Para no gastar memoria, el traje puesto se repinta dentro del mismo atlas:
// los cuadros de Rumbo tienen el mismo tamaño en todos los trajes.
// ============================================================================

import { BEASTS, speciesSeen } from './bestiary';
import { PLAYER } from './sprites/art';
import { fromAscii, type AtlasData } from './sprites/atlas';
import { PLAYER_PAL } from './sprites/palette';
import { PixelCanvas, hex, type RGBA } from './sprites/pixels';
import { REALM_COUNT, type SaveProgress } from './types';

/** Letras del arte ASCII de Rumbo que un traje puede recolorear */
export type OutfitPart = 'r' | 'R' | 'w' | 'y' | 'Y' | 'b' | 'B' | 'u';
export const OUTFIT_PARTS: OutfitPart[] = ['r', 'R', 'w', 'y', 'Y', 'b', 'B', 'u'];

export interface Outfit {
  id: string;
  name: string;
  /** Reino cuyo guardián lo regala (-1: traje especial) */
  realm: number;
  /** Cómo se consigue (se muestra en el Vestuario mientras está bloqueado) */
  how: string;
  /** r/R gorra, w brillo de la gorra, y/Y bufanda, b chaqueta, B pantalón y cierre, u botas */
  colors: Partial<Record<OutfitPart, string>>;
}

export const DEFAULT_OUTFIT = 'clasico';
/** Especies que pide el traje Naturalista */
export const NATURALIST_SPECIES = 30;
/** Medallas de oro que pide el traje Dorado */
export const GOLD_FOR_OUTFIT = 5;

export const OUTFITS: Outfit[] = [
  { id: 'clasico', name: 'Classic Explorer', realm: -1, how: 'The usual one', colors: {} },
  {
    id: 'minero',
    name: 'Root Miner',
    realm: 0,
    how: 'Beat the Drill King Mole (R-1)',
    colors: { r: '#f2c230', R: '#a87a12', w: '#fff6c8', y: '#8bd450', Y: '#4f8a1c', b: '#7c6a3c', B: '#4f4224', u: '#3d2a18' },
  },
  {
    id: 'marinero',
    name: 'Ink Sailor',
    realm: 1,
    how: 'Beat the Chromatic Kraken (R-2)',
    colors: { r: '#2b3a78', R: '#161f45', w: '#9fb4ff', y: '#f8fafc', Y: '#b8c2d6', b: '#1fa3a3', B: '#126666', u: '#2a2440' },
  },
  {
    id: 'imantado',
    name: 'Magnetized',
    realm: 2,
    how: 'Beat the Leviathan Core (R-3)',
    colors: { r: '#d83a3a', R: '#7d1a1a', w: '#ffd5d5', y: '#e2e8f0', Y: '#94a3b8', b: '#64748b', B: '#334155', u: '#1e293b' },
  },
  {
    id: 'tormenta',
    name: 'Storm Chaser',
    realm: 3,
    how: 'Beat the Thunder Titan (R-4)',
    colors: { r: '#6d5dfc', R: '#3b2f9e', w: '#e0e7ff', y: '#fff35c', Y: '#e0b400', b: '#475569', B: '#1e293b', u: '#0f172a' },
  },
  {
    id: 'relojero',
    name: 'Clockmaker',
    realm: 4,
    how: 'Beat the Grand Clockmaker (R-5)',
    colors: { r: '#7a4a2a', R: '#4a2a16', w: '#e8c66a', y: '#e8c66a', Y: '#a88232', b: '#8a2c4a', B: '#561a2e', u: '#2c1d12' },
  },
  {
    id: 'director',
    name: 'Conductor',
    realm: 5,
    how: 'Beat the Symphonic Maestro (R-6)',
    colors: { r: '#2a2440', R: '#1a1530', w: '#c4b5fd', y: '#ffffff', Y: '#cbd5e1', b: '#3b2d6b', B: '#211842', u: '#1c1630' },
  },
  {
    id: 'glaciar',
    name: 'Glacier Coat',
    realm: 6,
    how: 'Beat the Glacial Yeti (R-7)',
    colors: { r: '#e0f2fe', R: '#7dd3fc', w: '#ffffff', y: '#f87171', Y: '#b91c1c', b: '#38bdf8', B: '#0369a1', u: '#cbd5e1' },
  },
  {
    id: 'magma',
    name: 'Magma Forger',
    realm: 7,
    how: 'Beat the Magma Colossus (R-8)',
    colors: { r: '#3f3f46', R: '#18181b', w: '#fb923c', y: '#ff7a1a', Y: '#c2410c', b: '#dc2626', B: '#7f1d1d', u: '#27272a' },
  },
  {
    id: 'espejo',
    name: 'Reflection',
    realm: 8,
    how: 'Beat the Glass Harlequin (R-9)',
    colors: { r: '#e2e8f0', R: '#94a3b8', w: '#ffffff', y: '#a5f3fc', Y: '#22d3ee', b: '#a78bfa', B: '#6d28d9', u: '#475569' },
  },
  {
    id: 'pompas',
    name: 'Bubbler',
    realm: 9,
    how: 'Beat the Foam Whale (R-10)',
    colors: { r: '#f9a8d4', R: '#db2777', w: '#ffffff', y: '#99f6e4', Y: '#2dd4bf', b: '#67e8f9', B: '#0891b2', u: '#be185d' },
  },
  {
    id: 'farolero',
    name: 'Lamplighter',
    realm: 10,
    how: 'Beat the Eclipse Owl (R-11)',
    colors: { r: '#166534', R: '#0b3d1f', w: '#fde68a', y: '#fdba74', Y: '#ea580c', b: '#1e3a8a', B: '#172554', u: '#3f2a14' },
  },
  {
    id: 'jardinero',
    name: 'Gardener',
    realm: 11,
    how: 'Beat the Armored Beetle (R-12)',
    colors: { r: '#f5d58a', R: '#c49a3a', w: '#fff7d6', y: '#86efac', Y: '#16a34a', b: '#4d7c0f', B: '#365314', u: '#78350f' },
  },
  {
    id: 'astronomo',
    name: 'Astronomer',
    realm: 12,
    how: 'Beat the Wandering Comet (R-13)',
    colors: { r: '#312e81', R: '#1e1b4b', w: '#fde047', y: '#fde68a', Y: '#d97706', b: '#4c1d95', B: '#2e1065', u: '#1e1b4b' },
  },
  {
    id: 'origami',
    name: 'Origamist',
    realm: 13,
    how: 'Beat the Monarch Crane (R-14)',
    colors: { r: '#f8fafc', R: '#cbd5e1', w: '#ffffff', y: '#fb7185', Y: '#e11d48', b: '#d6b98c', B: '#a88a5c', u: '#64748b' },
  },
  {
    id: 'nomada',
    name: 'Dune Nomad',
    realm: 14,
    how: 'Beat the Hourglass Scorpion (R-15)',
    colors: { r: '#fef3c7', R: '#d6b26e', w: '#fffbeb', y: '#38bdf8', Y: '#0369a1', b: '#c2410c', B: '#7c2d12', u: '#78350f' },
  },
  {
    id: 'pijama',
    name: 'Starry Pajamas',
    realm: 15,
    how: 'Beat the Insomniac (R-16)',
    colors: { r: '#c4b5fd', R: '#7c3aed', w: '#fef9c3', y: '#fde047', Y: '#ca8a04', b: '#312e81', B: '#1e1b4b', u: '#4c1d95' },
  },
  {
    id: 'artificiero',
    name: 'Pyrotechnician',
    realm: 16,
    how: 'Beat the Powder Phoenix (R-17)',
    colors: { r: '#1e1b4b', R: '#0f0a2e', w: '#fde047', y: '#fb923c', Y: '#c2410c', b: '#b91c1c', B: '#7f1d1d', u: '#292524' },
  },
  {
    id: 'ferroviario',
    name: 'Engineer',
    realm: 17,
    how: 'Beat the Iron Express (R-18)',
    colors: { r: '#1d4ed8', R: '#1e3a8a', w: '#dc2626', y: '#f1f5f9', Y: '#94a3b8', b: '#334155', B: '#0f172a', u: '#422006' },
  },
  {
    id: 'farero',
    name: 'Lighthouse Keeper',
    realm: 18,
    how: 'Beat the Bellshell King (R-19)',
    colors: { r: '#facc15', R: '#a16207', w: '#fef9c3', y: '#f8fafc', Y: '#dc2626', b: '#eab308', B: '#1e3a8a', u: '#3f3f46' },
  },
  {
    id: 'guardabosques',
    name: 'Grove Warden',
    realm: 19,
    how: 'Beat the Elder Stag (R-20)',
    colors: { r: '#4d7c0f', R: '#365314', w: '#ea580c', y: '#fef3c7', Y: '#facc15', b: '#a16207', B: '#78350f', u: '#3f2a14' },
  },
  {
    id: 'confitero',
    name: 'Candy Maker',
    realm: 20,
    how: 'Beat the Gingerbread Golem (R-21)',
    colors: { r: '#dc2626', R: '#991b1b', w: '#fecdd3', y: '#f8fafc', Y: '#f472b6', b: '#b45309', B: '#78350f', u: '#3f1d0b' },
  },
  {
    id: 'montanero',
    name: 'Peak Hiker',
    realm: 21,
    how: 'Beat the Jade Mantis (R-22)',
    colors: { r: '#15803d', R: '#14532d', w: '#facc15', y: '#fef9c3', Y: '#84cc16', b: '#a16207', B: '#713f12', u: '#365314' },
  },
  {
    id: 'cazafantasmas',
    name: 'Ghost Hunter',
    realm: 22,
    how: 'Beat the Phantom Duke (R-23)',
    colors: { r: '#6d28d9', R: '#3b0764', w: '#a7f3d0', y: '#e9d5ff', Y: '#c4b5fd', b: '#374151', B: '#111827', u: '#1e1b4b' },
  },
  {
    id: 'cronista',
    name: 'Time Keeper',
    realm: 23,
    how: 'Beat the Eon Sphinx (R-24)',
    colors: { r: '#d97706', R: '#92400e', w: '#2dd4bf', y: '#fef3c7', Y: '#fbbf24', b: '#0f766e', B: '#134e4a', u: '#451a03' },
  },
  {
    id: 'sonador',
    name: 'Daydreamer',
    realm: 24,
    how: 'Beat the Dreaming Set (R-25)',
    colors: { r: '#f9a8d4', R: '#db2777', w: '#c4b5fd', y: '#fdf2f8', Y: '#bae6fd', b: '#a5b4fc', B: '#6366f1', u: '#831843' },
  },
  {
    id: 'turno_noche',
    name: 'Night Shift',
    realm: 25,
    how: 'Beat Old Flicker (R-26)',
    colors: { r: '#facc15', R: '#a16207', w: '#e7dcb6', y: '#fef9c3', Y: '#fde047', b: '#8b7d5a', B: '#4a4130', u: '#3f3a2a' },
  },
  {
    id: 'chaqueta_glitch',
    name: 'Glitch Jacket',
    realm: 26,
    how: 'Beat the Fragmented Sprite (R-27)',
    colors: { r: '#e879f9', R: '#a21caf', w: '#22d3ee', y: '#f0abfc', Y: '#67e8f9', b: '#1e1b4b', B: '#0f0a1f', u: '#4ade80' },
  },
  {
    id: 'cortavientos_pastel',
    name: 'Pastel Windbreaker',
    realm: 27,
    how: 'Beat the Marble Bust (R-28)',
    colors: { r: '#f9a8d4', R: '#db2777', w: '#ffffff', y: '#fde7f3', Y: '#fbcfe8', b: '#5eead4', B: '#0f766e', u: '#a78bfa' },
  },
  {
    id: 'peto_fiesta',
    name: 'Party Overalls',
    realm: 28,
    how: 'Beat Grand Puff (R-29)',
    colors: { r: '#ef4444', R: '#991b1b', w: '#ffffff', y: '#fef08a', Y: '#facc15', b: '#3b82f6', B: '#1e3a8a', u: '#22c55e' },
  },
  {
    id: 'chaqueta_neon',
    name: 'Neon Racer Jacket',
    realm: 29,
    how: 'Beat the Jackpot Warden (R-30)',
    colors: { r: '#22d3ee', R: '#0e7490', w: '#fdf4ff', y: '#fde68a', Y: '#f472b6', b: '#1e1b4b', B: '#0b0820', u: '#a3e635' },
  },
  {
    id: 'ventolero',
    name: 'Windrider',
    realm: 30,
    how: 'Beat the Tempest Kite (R-31)',
    colors: { r: '#0ea5e9', R: '#075985', w: '#f8fafc', y: '#fef9c3', Y: '#facc15', b: '#15803d', B: '#14532d', u: '#0c4a6e' },
  },
  {
    id: 'titiritero',
    name: 'Puppeteer',
    realm: 31,
    how: 'Beat the Grand Marionette (R-32)',
    colors: { r: '#b91c1c', R: '#7f1d1d', w: '#fef3c7', y: '#fde68a', Y: '#fbbf24', b: '#1d4ed8', B: '#1e1b4b', u: '#a78bfa' },
  },
  {
    id: 'herrero',
    name: 'Smith',
    realm: 32,
    how: 'Beat the Brass Colossus (R-33)',
    colors: { r: '#c2662d', R: '#7c3a14', w: '#e7e5e4', y: '#fde68a', Y: '#d4a017', b: '#374151', B: '#1f2937', u: '#f97316' },
  },
  {
    id: 'rastreador',
    name: 'Tracker',
    realm: 33,
    how: 'Beat the Thunder Rhino (R-34)',
    colors: { r: '#eab308', R: '#a16207', w: '#fef3c7', y: '#fde68a', Y: '#f59e0b', b: '#7c4a26', B: '#4a2a12', u: '#65a30d' },
  },
  {
    id: 'apicultor',
    name: 'Beekeeper',
    realm: 34,
    how: 'Beat the Royal Hornet (R-35)',
    colors: { r: '#f59e0b', R: '#b45309', w: '#fffbeb', y: '#fde047', Y: '#ca8a04', b: '#451a03', B: '#290f02', u: '#92400e' },
  },
  {
    id: 'buzo',
    name: 'Reef Diver',
    realm: 35,
    how: 'Beat the Steam Nautilus (R-36)',
    colors: { r: '#06b6d4', R: '#0e7490', w: '#ecfeff', y: '#fb7185', Y: '#e11d48', b: '#1e3a8a', B: '#172554', u: '#0f766e' },
  },
  {
    id: 'vidriero',
    name: 'Glasswright',
    realm: 36,
    how: 'Beat the Prism Gargoyle (R-37)',
    colors: { r: '#7c3aed', R: '#4c1d95', w: '#f5f3ff', y: '#f43f5e', Y: '#10b981', b: '#3b82f6', B: '#1e1b4b', u: '#6d28d9' },
  },
  {
    id: 'alquimista',
    name: 'Alchemist',
    realm: 37,
    how: 'Beat the Grand Alembic (R-38)',
    colors: { r: '#10b981', R: '#065f46', w: '#d1fae5', y: '#c084fc', Y: '#7e22ce', b: '#334155', B: '#1e293b', u: '#064e3b' },
  },
  {
    id: 'tejedor',
    name: 'Woolly Jumper',
    realm: 38,
    how: 'Beat King Tangle (R-39)',
    colors: { r: '#e5484d', R: '#9f2430', w: '#fff1dc', y: '#2bb3a3', Y: '#17756b', b: '#f3d9b0', B: '#8e5bb5', u: '#7a4a2a' },
  },
  {
    id: 'cartero',
    name: 'Night Courier',
    realm: 39,
    how: 'Beat the Grand Franker (R-40)',
    colors: { r: '#34508c', R: '#1f3260', w: '#ffe6a8', y: '#d6404a', Y: '#8f2430', b: '#4a69ad', B: '#1c2a4e', u: '#6e4526' },
  },
  {
    id: 'jinete',
    name: 'Dino Rider',
    realm: 40,
    how: 'Beat Old Bonehorn (R-41)',
    colors: { r: '#9a5bc4', R: '#643488', w: '#fff3dc', y: '#4fae5a', Y: '#2c7440', b: '#d9a566', B: '#8a5f3c', u: '#5a3a26' },
  },
  {
    id: 'dorado',
    name: 'Golden Suit',
    realm: -1,
    how: `Earn ${GOLD_FOR_OUTFIT} gold medals`,
    colors: { r: '#ffd84d', R: '#d19a1c', w: '#ffffff', y: '#fff4d6', Y: '#e9c48f', b: '#f2b04a', B: '#c27a2c', u: '#8b5a2b' },
  },
  {
    id: 'furia',
    name: 'Fury',
    realm: -1,
    how: 'Win a rematch in fury mode',
    colors: { r: '#7f1d1d', R: '#450a0a', w: '#fca5a5', y: '#fb923c', Y: '#dc2626', b: '#27272a', B: '#0c0a0f', u: '#450a0a' },
  },
  {
    id: 'naturalista',
    name: 'Naturalist',
    realm: -1,
    how: `Discover ${NATURALIST_SPECIES} Bestiary species`,
    colors: { r: '#d6c08f', R: '#a08a5a', w: '#fff4d6', y: '#4cc45a', Y: '#22783a', b: '#8a7a4a', B: '#5c5030', u: '#5b3a1a' },
  },
  {
    id: 'leyenda',
    name: 'Legend of the Realms',
    realm: -1,
    how: `Beat all ${REALM_COUNT} guardians`,
    colors: { r: '#a855f7', R: '#6b21a8', w: '#fef08a', y: '#5ee0f2', Y: '#1b8aa6', b: '#f1f5f9', B: '#b6c2d4', u: '#f2b04a' },
  },
];

export function outfitById(id: string | undefined): Outfit {
  return OUTFITS.find((o) => o.id === id) ?? OUTFITS[0];
}

export function goldMedals(prog: SaveProgress): number {
  let n = 0;
  for (let i = 0; i < REALM_COUNT; i++) if ((prog.realms[i]?.medal ?? 0) >= 3) n++;
  return n;
}

export function outfitUnlocked(o: Outfit, prog: SaveProgress): boolean {
  if (o.realm >= 0) return !!prog.realms[o.realm]?.cleared;
  switch (o.id) {
    case 'dorado':
      return goldMedals(prog) >= GOLD_FOR_OUTFIT;
    case 'furia':
      return Object.values(prog.realms).some((r) => !!r?.fury);
    case 'naturalista':
      return speciesSeen(prog) >= Math.min(NATURALIST_SPECIES, BEASTS.length);
    case 'leyenda':
      for (let i = 0; i < REALM_COUNT; i++) if (!prog.realms[i]?.cleared) return false;
      return true;
    default:
      return true;
  }
}

export function unlockedOutfits(prog: SaveProgress): Outfit[] {
  return OUTFITS.filter((o) => outfitUnlocked(o, prog));
}

/** El traje que de verdad se pone: si no existe o aún está bloqueado, el clásico */
export function resolveOutfit(id: string | undefined, prog: SaveProgress): string {
  const o = OUTFITS.find((x) => x.id === id);
  return o && outfitUnlocked(o, prog) ? o.id : DEFAULT_OUTFIT;
}

const palettes = new Map<string, Record<string, RGBA>>();

/** Paleta de Rumbo con los colores del traje encima */
export function outfitPalette(o: Outfit): Record<string, RGBA> {
  let pal = palettes.get(o.id);
  if (!pal) {
    pal = { ...PLAYER_PAL };
    for (const part of OUTFIT_PARTS) {
      const c = o.colors[part];
      if (c) pal[part] = hex(c);
    }
    palettes.set(o.id, pal);
  }
  return pal;
}

/** Un cuadro de Rumbo con el traje puesto (por defecto, de pie) */
export function outfitSprite(o: Outfit, frame = 'idle0'): PixelCanvas {
  return fromAscii(PLAYER[frame] ?? PLAYER.idle0, true, outfitPalette(o));
}

function writeFrame(data: AtlasData, name: string, pc: PixelCanvas): boolean {
  const f = data.frames.get(name);
  if (!f || f.w !== pc.w || f.h !== pc.h) return false;
  const row = pc.w * 4;
  for (let y = 0; y < pc.h; y++) {
    data.pixels.set(pc.data.subarray(y * row, (y + 1) * row), ((f.y + y) * data.width + f.x) * 4);
  }
  return true;
}

/**
 * Repinta en el atlas todos los cuadros de Rumbo (y sus espejos `_l`) con
 * el traje dado. Devuelve cuántos cuadros cambió.
 */
export function paintOutfit(data: AtlasData, o: Outfit): number {
  const pal = outfitPalette(o);
  let n = 0;
  for (const [name, rows] of Object.entries(PLAYER)) {
    const pc = fromAscii(rows, true, pal);
    const m = new PixelCanvas(pc.w, pc.h);
    m.blit(pc, 0, 0, true);
    if (writeFrame(data, 'p_' + name, pc)) n++;
    if (writeFrame(data, 'p_' + name + '_l', m)) n++;
  }
  return n;
}
