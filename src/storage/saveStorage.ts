import AsyncStorage from '@react-native-async-storage/async-storage';
import { sanitizeBestiary } from '../game/bestiary';
import { hasPlayed } from '../game/journey';
import { REALM_COUNT, type GameSettings, type RealmRecord, type SaveProgress } from '../game/types';

const PROGRESS_KEY = '@reinos_abiertos_rust_progress_v3';
const SETTINGS_KEY = '@reinos_abiertos_rust_settings_v2';
const REALM_SAVE_KEY = '@reinos_abiertos_partida_v1_';

/** Partida en curso de un reino (texto del motor Rust). */
export async function loadRealmSave(idx: number): Promise<string | null> {
  try {
    return await AsyncStorage.getItem(REALM_SAVE_KEY + idx);
  } catch {
    return null;
  }
}

export async function saveRealmSave(idx: number, data: string): Promise<void> {
  try {
    await AsyncStorage.setItem(REALM_SAVE_KEY + idx, data);
  } catch {
    // Sin espacio: se intentará en el próximo autoguardado
  }
}

export async function clearRealmSave(idx: number): Promise<void> {
  try {
    await AsyncStorage.removeItem(REALM_SAVE_KEY + idx);
  } catch {
    // Ignorar
  }
}

export async function listRealmSaves(): Promise<boolean[]> {
  const out: boolean[] = [];
  for (let i = 0; i < REALM_COUNT; i++) out.push((await loadRealmSave(i)) != null);
  return out;
}

function emptyRecord(): RealmRecord {
  return { cleared: false, bestScore: 0, bestTimeFrames: null, bestExploredPct: 0, bestRelics: 0, bestSecrets: 0, medal: 0 };
}

export const DEFAULT_PROGRESS: SaveProgress = {
  achievements: [],
  stats: { chests: 0, blocks: 0, buys: 0, quests: 0, bosses: 0, rings: 0, fish: 0, goldenFish: 0, stars: 0, hooks: 0, freezes: 0, echoOpens: 0, pianoNotes: 0, frozen: 0, eruptions: 0, starKills: 0, goldenKills: 0, brawls: 0, drills: 0, veins: 0, gems: 0, warps: 0, reflects: 0, traps: 0, rides: 0, faroles: 0, shades: 0, cookies: 0, crushes: 0, flipped: 0, meteors: 0, papers: 0, origami: 0, sandDug: 0, buried: 0, sleeps: 0, launches: 0, powder: 0, cannonLaunches: 0, coal: 0, switches: 0, tides: 0, rafts: 0, seasons: 0, leaves: 0, tilts: 0, gifts: 0, waters: 0, cuts: 0, ghosts: 0, possessions: 0, rewinds: 0, ages: 0, blinks: 0, doorTrips: 0, lightFlips: 0, chalkStrokes: 0, pastes: 0, byteCrushes: 0, escFlips: 0, cartKnocks: 0, fairPumps: 0, houndPops: 0, flips: 0, bumperPops: 0, winds: 0, updrafts: 0, wonders: 0, showerOrbs: 0, wishStars: 0, lamps: 0, gearTurns: 0, gearJams: 0, throws: 0, fetched: 0, honeyShots: 0, smokePuffs: 0, thermalJets: 0, coralsBroken: 0, lensShifts: 0, prismsLit: 0, acidCured: 0, fizzBoosts: 0 },
  highScore: 0,
  totalOrbs: 0,
  lastRealmIndex: 0,
  realms: Object.fromEntries(Array.from({ length: REALM_COUNT }, (_, i) => [i, emptyRecord()])),
};

export const DEFAULT_SETTINGS: GameSettings = {
  soundEnabled: true,
  musicEnabled: true,
  hapticsEnabled: true,
  controlScale: 1.0,
  showCompass: true,
  outfit: 'clasico',
  language: 'en',
};

export function sanitizeProgress(parsed: Partial<SaveProgress> = {}): SaveProgress {
  const realms: SaveProgress['realms'] = { ...DEFAULT_PROGRESS.realms };
  for (let idx = 0; idx < REALM_COUNT; idx++) {
    const r = parsed.realms?.[idx];
    if (r) {
      realms[idx] = {
        cleared: Boolean(r.cleared),
        bestScore: typeof r.bestScore === 'number' ? r.bestScore : 0,
        bestTimeFrames: typeof r.bestTimeFrames === 'number' ? r.bestTimeFrames : null,
        bestExploredPct: typeof r.bestExploredPct === 'number' ? r.bestExploredPct : 0,
        bestRelics: typeof r.bestRelics === 'number' ? r.bestRelics : 0,
        bestSecrets: typeof r.bestSecrets === 'number' ? r.bestSecrets : 0,
        medal: typeof r.medal === 'number' ? Math.max(0, Math.min(3, Math.floor(r.medal))) : 0,
        ...(r.fury === true ? { fury: true } : {}),
      };
    }
  }
  return {
    highScore: typeof parsed.highScore === 'number' ? parsed.highScore : 0,
    totalOrbs: typeof parsed.totalOrbs === 'number' ? parsed.totalOrbs : 0,
    lastRealmIndex:
      typeof parsed.lastRealmIndex === 'number' &&
      Number.isInteger(parsed.lastRealmIndex) &&
      parsed.lastRealmIndex >= 0 &&
      parsed.lastRealmIndex < REALM_COUNT
        ? parsed.lastRealmIndex
        : 0,
    realms,
    achievements: Array.isArray(parsed.achievements) ? parsed.achievements.filter((a) => typeof a === 'string') : [],
    stats: { ...DEFAULT_PROGRESS.stats, ...(parsed.stats ?? {}) },
    bestiary: sanitizeBestiary(parsed.bestiary),
    ...(sanitizeHome(parsed.home) ? { home: sanitizeHome(parsed.home) } : {}),
    ...(sanitizeSeen(parsed.seen) ? { seen: sanitizeSeen(parsed.seen) } : {}),
  };
}

/** 3.49: what was already shown once (the ending and the first steps) */
function sanitizeSeen(v: unknown): SaveProgress['seen'] {
  if (!v || typeof v !== 'object') return undefined;
  const { ending, firstSteps } = v as { ending?: unknown; firstSteps?: unknown };
  const step = firstSteps === 'done' ? 'done' : typeof firstSteps === 'number' && firstSteps >= 0 ? Math.floor(firstSteps) : undefined;
  if (ending !== true && step === undefined) return undefined;
  return { ...(ending === true ? { ending: true } : {}), ...(step !== undefined ? { firstSteps: step } : {}) };
}

/** Joins what two phones already showed. If either player is past the first
 *  steps (finished them, or played before they existed), they are done. */
function mergeSeen(a: SaveProgress, b: SaveProgress): SaveProgress['seen'] {
  const past = (p: SaveProgress): boolean => p.seen?.firstSteps === 'done' || (p.seen?.firstSteps === undefined && hasPlayed(p, []));
  const steps = [a.seen?.firstSteps, b.seen?.firstSteps].filter((s): s is number => typeof s === 'number');
  return sanitizeSeen({
    ending: a.seen?.ending || b.seen?.ending,
    firstSteps: past(a) || past(b) ? 'done' : steps.length ? Math.max(...steps) : undefined,
  });
}

/** A line of the houses' text: `homea`/`homeb` (R-1), `home<n>` for the house of
 *  realm R-n (3.33, with a letter from a realm's second house on) or `homeown` */
const HOME_LINE = /^home([ab]|\d{1,2}[a-d]?)=[0-9.]{1,60}$|^homeown=\d{1,10}$/;

/** 3.32: keeps only the houses' lines of an engine text (`homea`, `homeb`,
 *  3.33: `home2`…`home24`, and `homeown`); a key that repeats keeps its last line */
export function sanitizeHome(v: unknown): string | undefined {
  if (typeof v !== 'string' || v.length > 4000) return undefined;
  const byKey = new Map<string, string>();
  for (const l of v.split('\n')) if (HOME_LINE.test(l)) byKey.set(l.slice(0, l.indexOf('=')), l);
  return byKey.size ? [...byKey.values()].join('\n') + '\n' : undefined;
}

/** The houses' lines by key */
function homeLines(t: string | undefined): Map<string, string> {
  const out = new Map<string, string>();
  for (const l of (sanitizeHome(t) ?? '').split('\n')) if (l) out.set(l.slice(0, l.indexOf('=')), l);
  return out;
}

/** 3.32: joins two houses' texts: each house's layout from `b` (from `a` when
 *  `b` has none: 3.33, every realm keeps its own house), and the furniture
 *  bought in either */
function mergeHome(a: string | undefined, b: string | undefined): string | undefined {
  const la = homeLines(a);
  const lb = homeLines(b);
  if (!la.size && !lb.size) return undefined;
  const own = (m: Map<string, string>): number => Number(m.get('homeown')?.slice(8) ?? 0);
  const owned = (own(la) | own(lb)) >>> 0;
  const out = new Map(la);
  for (const [k, l] of lb) out.set(k, l);
  out.delete('homeown');
  return sanitizeHome([...out.values(), `homeown=${owned}`].join('\n'));
}

/** 3.33: what the engine sends when a house changes (that realm's lines and
 *  `homeown`) goes over the houses' text the player keeps: the other realms'
 *  houses stay as they were, and bought furniture is never lost */
export function updateHome(kept: string | undefined, fromEngine: string | undefined): string | undefined {
  return mergeHome(kept, fromEngine);
}

export function recordRealmClear(
  prog: SaveProgress,
  realmIndex: number,
  score: number,
  orbs: number,
  relics: number,
  exploredPct: number,
  timeFrames: number,
  secrets = 0
): SaveProgress {
  const prev = prog.realms[realmIndex] ?? DEFAULT_PROGRESS.realms[0];
  return {
    ...prog,
    highScore: Math.max(prog.highScore, score),
    totalOrbs: prog.totalOrbs + orbs,
    lastRealmIndex: realmIndex,
    realms: {
      ...prog.realms,
      [realmIndex]: {
        cleared: true,
        bestScore: Math.max(prev.bestScore, score),
        bestTimeFrames: prev.bestTimeFrames == null ? timeFrames : Math.min(prev.bestTimeFrames, timeFrames),
        bestExploredPct: Math.max(prev.bestExploredPct, exploredPct),
        bestRelics: Math.max(prev.bestRelics, relics),
        bestSecrets: Math.max(prev.bestSecrets ?? 0, secrets),
        medal: prev.medal ?? 0,
        ...(prev.fury ? { fury: true } : {}),
      },
    },
  };
}

export async function loadProgress(): Promise<SaveProgress> {
  try {
    const raw = await AsyncStorage.getItem(PROGRESS_KEY);
    if (!raw) return { ...DEFAULT_PROGRESS };
    return sanitizeProgress(JSON.parse(raw) as Partial<SaveProgress>);
  } catch {
    return { ...DEFAULT_PROGRESS };
  }
}

export async function saveProgress(progress: SaveProgress): Promise<void> {
  try {
    await AsyncStorage.setItem(PROGRESS_KEY, JSON.stringify(progress));
  } catch {
    // Ignore storage quota errors
  }
}

export async function loadSettings(): Promise<GameSettings> {
  try {
    const raw = await AsyncStorage.getItem(SETTINGS_KEY);
    if (!raw) return { ...DEFAULT_SETTINGS };
    const merged = { ...DEFAULT_SETTINGS, ...(JSON.parse(raw) as Partial<GameSettings>) };
    if (typeof merged.outfit !== 'string') merged.outfit = DEFAULT_SETTINGS.outfit;
    if (merged.language !== 'en' && merged.language !== 'es') merged.language = DEFAULT_SETTINGS.language;
    return merged;
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

export async function saveSettings(settings: GameSettings): Promise<void> {
  try {
    await AsyncStorage.setItem(SETTINGS_KEY, JSON.stringify(settings));
  } catch {
    // Ignore storage quota errors
  }
}

// ---------------------------------------------------------------------------
// Save backup code: every realm's saved game, the progress (medals, records,
// achievements, stats, Bestiary) and the settings packed into one text code.
// Players send it to themselves and paste it back on another phone or after
// reinstalling. Plain JS only (no native modules), so it ships by EAS Update.
// ---------------------------------------------------------------------------

export const BACKUP_PREFIX = 'OPENREALMS-SAVE-1:';

export interface SaveBackup {
  progress: SaveProgress;
  settings: GameSettings;
  /** Realm index → the engine's saved game text */
  realms: Record<number, string>;
}

const B64 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';

function utf8Bytes(s: string): number[] {
  const out: number[] = [];
  for (const ch of s) {
    const cp = ch.codePointAt(0)!;
    if (cp < 0x80) out.push(cp);
    else if (cp < 0x800) out.push(0xc0 | (cp >> 6), 0x80 | (cp & 63));
    else if (cp < 0x10000) out.push(0xe0 | (cp >> 12), 0x80 | ((cp >> 6) & 63), 0x80 | (cp & 63));
    else out.push(0xf0 | (cp >> 18), 0x80 | ((cp >> 12) & 63), 0x80 | ((cp >> 6) & 63), 0x80 | (cp & 63));
  }
  return out;
}

function utf8String(bytes: number[]): string {
  let out = '';
  for (let i = 0; i < bytes.length; ) {
    const b = bytes[i];
    let cp: number;
    if (b < 0x80) {
      cp = b;
      i += 1;
    } else if (b < 0xe0) {
      cp = ((b & 31) << 6) | (bytes[i + 1] & 63);
      i += 2;
    } else if (b < 0xf0) {
      cp = ((b & 15) << 12) | ((bytes[i + 1] & 63) << 6) | (bytes[i + 2] & 63);
      i += 3;
    } else {
      cp = ((b & 7) << 18) | ((bytes[i + 1] & 63) << 12) | ((bytes[i + 2] & 63) << 6) | (bytes[i + 3] & 63);
      i += 4;
    }
    out += String.fromCodePoint(cp);
  }
  return out;
}

function toBase64(bytes: number[]): string {
  let out = '';
  for (let i = 0; i < bytes.length; i += 3) {
    const n = (bytes[i] << 16) | ((bytes[i + 1] ?? 0) << 8) | (bytes[i + 2] ?? 0);
    out += B64[(n >> 18) & 63] + B64[(n >> 12) & 63];
    out += i + 1 < bytes.length ? B64[(n >> 6) & 63] : '=';
    out += i + 2 < bytes.length ? B64[n & 63] : '=';
  }
  return out;
}

function fromBase64(s: string): number[] | null {
  const clean = s.replace(/=+$/, '');
  const out: number[] = [];
  let buf = 0;
  let bits = 0;
  for (const ch of clean) {
    const v = B64.indexOf(ch);
    if (v < 0) return null;
    buf = (buf << 6) | v;
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      out.push((buf >> bits) & 0xff);
    }
  }
  return out;
}

/** FNV-1a: catches a code that got cut or changed on the way */
function checksum(s: string): string {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h.toString(16).padStart(8, '0');
}

export function encodeBackup(data: SaveBackup): string {
  const json = JSON.stringify({ v: 1, progress: data.progress, settings: data.settings, realms: data.realms });
  return `${BACKUP_PREFIX}${toBase64(utf8Bytes(json))}.${checksum(json)}`;
}

/** Reads a backup code; null if it is not one or it got damaged */
export function decodeBackup(code: string): SaveBackup | null {
  const compact = code.replace(/\s+/g, '');
  const at = compact.indexOf(BACKUP_PREFIX);
  if (at < 0) return null;
  const body = compact.slice(at + BACKUP_PREFIX.length);
  const dot = body.lastIndexOf('.');
  if (dot < 0) return null;
  const bytes = fromBase64(body.slice(0, dot));
  if (!bytes) return null;
  const json = utf8String(bytes);
  if (checksum(json) !== body.slice(dot + 1).toLowerCase()) return null;
  try {
    const raw = JSON.parse(json) as { v?: number; progress?: Partial<SaveProgress>; settings?: Partial<GameSettings>; realms?: Record<string, unknown> };
    if (raw.v !== 1 || !raw.progress || typeof raw.progress !== 'object') return null;
    const realms: Record<number, string> = {};
    for (const [k, v] of Object.entries(raw.realms ?? {})) {
      const idx = Number(k);
      if (Number.isInteger(idx) && idx >= 0 && idx < REALM_COUNT && typeof v === 'string' && v.length > 0) realms[idx] = v;
    }
    const settings = { ...DEFAULT_SETTINGS, ...(raw.settings ?? {}) };
    if (typeof settings.outfit !== 'string') settings.outfit = DEFAULT_SETTINGS.outfit;
    if (settings.language !== 'en' && settings.language !== 'es') settings.language = DEFAULT_SETTINGS.language;
    return { progress: sanitizeProgress(raw.progress), settings, realms };
  } catch {
    return null;
  }
}

/** Packs everything saved on this phone into a backup code */
export async function exportBackup(): Promise<string> {
  const [progress, settings] = await Promise.all([loadProgress(), loadSettings()]);
  const realms: Record<number, string> = {};
  for (let i = 0; i < REALM_COUNT; i++) {
    const s = await loadRealmSave(i);
    if (s) realms[i] = s;
  }
  return encodeBackup({ progress, settings, realms });
}

/**
 * Joins two progress records keeping the best of each: medals, records,
 * achievements, stats and Bestiary counts never go down, so restoring a
 * backup never loses anything that was already on this phone.
 */
export function mergeProgress(a: SaveProgress, b: SaveProgress): SaveProgress {
  const realms: SaveProgress['realms'] = {};
  for (let i = 0; i < REALM_COUNT; i++) {
    const x = a.realms[i] ?? emptyRecord();
    const y = b.realms[i] ?? emptyRecord();
    const times = [x.bestTimeFrames, y.bestTimeFrames].filter((t): t is number => typeof t === 'number');
    realms[i] = {
      cleared: x.cleared || y.cleared,
      bestScore: Math.max(x.bestScore, y.bestScore),
      bestTimeFrames: times.length ? Math.min(...times) : null,
      bestExploredPct: Math.max(x.bestExploredPct, y.bestExploredPct),
      bestRelics: Math.max(x.bestRelics, y.bestRelics),
      bestSecrets: Math.max(x.bestSecrets ?? 0, y.bestSecrets ?? 0),
      medal: Math.max(x.medal ?? 0, y.medal ?? 0),
      ...(x.fury || y.fury ? { fury: true } : {}),
    };
  }
  const stats = { ...a.stats };
  for (const [k, v] of Object.entries(b.stats)) {
    const key = k as keyof SaveProgress['stats'];
    stats[key] = Math.max(stats[key] ?? 0, v ?? 0);
  }
  const bestiary: NonNullable<SaveProgress['bestiary']> = { ...(a.bestiary ?? {}) };
  for (const [kind, e] of Object.entries(b.bestiary ?? {})) {
    const prev = bestiary[kind];
    bestiary[kind] = prev ? { kills: Math.max(prev.kills, e.kills), golden: Math.max(prev.golden, e.golden) } : e;
  }
  return {
    highScore: Math.max(a.highScore, b.highScore),
    totalOrbs: Math.max(a.totalOrbs, b.totalOrbs),
    lastRealmIndex: b.lastRealmIndex,
    realms,
    achievements: Array.from(new Set([...a.achievements, ...b.achievements])),
    stats,
    bestiary,
    ...(mergeHome(a.home, b.home) ? { home: mergeHome(a.home, b.home) } : {}),
    ...(mergeSeen(a, b) ? { seen: mergeSeen(a, b) } : {}),
  };
}

/**
 * Restores a backup code. The progress is joined with this phone's (nothing
 * goes down), the settings come from the backup, and every realm saved in
 * the backup replaces that realm's game in progress. Realms the backup does
 * not have keep their game.
 */
export async function importBackup(code: string): Promise<SaveBackup | null> {
  const data = decodeBackup(code);
  if (!data) return null;
  const merged = mergeProgress(await loadProgress(), data.progress);
  await saveProgress(merged);
  await saveSettings(data.settings);
  for (const [k, v] of Object.entries(data.realms)) await saveRealmSave(Number(k), v);
  return { ...data, progress: merged };
}
