// ============================================================================
// The player's settings without React or native modules, so `npm run verify`
// can test them: defaults, validation of what was saved and the volume steps.
// ============================================================================

import { isLang, type Lang } from '../i18n';
import type { GameSettings } from './types';

/** Volume steps of the settings screen (percent). 100 sounds as it always did. */
export const VOLUME_STEPS = [0, 25, 50, 75, 100] as const;

export const DEFAULT_SETTINGS: GameSettings = {
  soundEnabled: true,
  musicEnabled: true,
  soundVolume: 100,
  musicVolume: 100,
  hapticsEnabled: true,
  controlScale: 1.0,
  leftHanded: false,
  assistMode: false,
  showCompass: true,
  outfit: 'clasico',
  language: 'en',
};

function volumeStep(v: unknown, fallback: number): number {
  if (typeof v !== 'number' || !Number.isFinite(v)) return fallback;
  return VOLUME_STEPS.reduce<number>((best, s) => (Math.abs(s - v) < Math.abs(best - v) ? s : best), VOLUME_STEPS[0]);
}

/** Settings from an older version or a damaged file: what is missing or not
 *  valid gets its default. No `language` means English (older settings). */
export function sanitizeSettings(parsed: unknown): GameSettings {
  const p = (parsed && typeof parsed === 'object' && !Array.isArray(parsed) ? parsed : {}) as Partial<Record<keyof GameSettings, unknown>>;
  const d = DEFAULT_SETTINGS;
  const flag = (v: unknown, fallback: boolean): boolean => (typeof v === 'boolean' ? v : fallback);
  return {
    soundEnabled: flag(p.soundEnabled, d.soundEnabled),
    musicEnabled: flag(p.musicEnabled, d.musicEnabled),
    soundVolume: volumeStep(p.soundVolume, d.soundVolume),
    musicVolume: volumeStep(p.musicVolume, d.musicVolume),
    hapticsEnabled: flag(p.hapticsEnabled, d.hapticsEnabled),
    controlScale:
      typeof p.controlScale === 'number' && Number.isFinite(p.controlScale) ? Math.max(0.7, Math.min(1.3, p.controlScale)) : d.controlScale,
    leftHanded: flag(p.leftHanded, d.leftHanded),
    assistMode: flag(p.assistMode, d.assistMode),
    showCompass: flag(p.showCompass, d.showCompass),
    outfit: typeof p.outfit === 'string' ? p.outfit : d.outfit,
    language: isLang(p.language) ? p.language : d.language,
  };
}

/** The settings from their saved text. Without one it is the first start, and
 *  the language is the phone's; anyone who already had settings keeps theirs. */
export function settingsFromText(raw: string | null, phoneLanguage: () => Lang): GameSettings {
  if (!raw) return { ...DEFAULT_SETTINGS, language: phoneLanguage() };
  try {
    return sanitizeSettings(JSON.parse(raw));
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

export type VolumeKind = 'sound' | 'music';

/** Volume the player hears, in percent (0 while it is turned off) */
export function volumeOf(s: GameSettings, kind: VolumeKind): number {
  if (kind === 'sound') return s.soundEnabled ? s.soundVolume : 0;
  return s.musicEnabled ? s.musicVolume : 0;
}

/** One step up or down. Zero is the old OFF, so an older version of the game
 *  (or an old backup code) still understands it. */
export function changeVolume(s: GameSettings, kind: VolumeKind, dir: 1 | -1): Partial<GameSettings> {
  const at = VOLUME_STEPS.indexOf(volumeOf(s, kind) as (typeof VOLUME_STEPS)[number]);
  const next = VOLUME_STEPS[Math.max(0, Math.min(VOLUME_STEPS.length - 1, at + dir))];
  if (kind === 'sound') return next === 0 ? { soundEnabled: false } : { soundEnabled: true, soundVolume: next };
  return next === 0 ? { musicEnabled: false } : { musicEnabled: true, musicVolume: next };
}
