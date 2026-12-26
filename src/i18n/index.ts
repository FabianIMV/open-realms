// ============================================================================
// Language: the game is written in English (engine and client) and this module
// translates what the player sees right before it is drawn.
//
// - `tr(text)` looks the exact English text up in the dictionary of the current
//   language. If it isn't there, it tries the templates (texts with numbers or
//   names inside) and, if nothing matches, returns the English text unchanged.
// - The engine keeps sending English: nothing here touches the saves or the
//   engine version.
// - `npm run verify` checks that every text of the engine and the client has
//   its Spanish entry in `es.ts`.
// ============================================================================

import { ES } from './es';

export type Lang = 'en' | 'es';
export const LANGS: Lang[] = ['en', 'es'];
export const LANG_LABEL: Record<Lang, string> = { en: 'English', es: 'Español' };

let current: Lang = 'en';
const listeners = new Set<() => void>();

export function getLang(): Lang {
  return current;
}

export function isLang(v: unknown): v is Lang {
  return v === 'en' || v === 'es';
}

/** Spanish if the first language that can be read is Spanish; otherwise, or if
 *  nothing can be read, English. Each source gives a locale (`es-CL`) or a
 *  list of them, the preferred one first. */
export function langFromLocales(sources: Array<() => unknown>): Lang {
  for (const read of sources) {
    try {
      const v = read();
      const locale: unknown = Array.isArray(v) ? v[0] : v;
      if (typeof locale === 'string' && /^[a-z]{2,3}([-_]|$)/i.test(locale)) return /^es([-_]|$)/i.test(locale) ? 'es' : 'en';
    } catch {
      // Not available on this phone: try the next one
    }
  }
  return 'en';
}

export function setLang(lang: Lang): void {
  if (lang === current) return;
  current = lang;
  cache.clear();
  for (const fn of listeners) fn();
}

export function subscribeLang(fn: () => void): () => void {
  listeners.add(fn);
  return () => {
    listeners.delete(fn);
  };
}

/** Spanish texts, so a text that is already translated is returned as is. */
const ES_VALUES = new Set(Object.values(ES));
const cache = new Map<string, string>();

/** `LA` and `EL` items: «Llévasela» / «Llévaselo». */
function pronoun(itemEs: string): string {
  return /^(LA|LAS) /.test(itemEs) ? 'la' : 'lo';
}

type Template = [RegExp, (m: RegExpExecArray) => string];

/** Texts with numbers or names inside (`format!` in the engine). Names are translated too. */
const ES_TEMPLATES: Template[] = [
  [/^Game loaded • last shrine: (.+)$/, (m) => `Partida cargada • último santuario: ${tr(m[1])}`],
  [/^ODDITY (\d+)\/8 • (.+)$/, (m) => `RAREZA ${m[1]}/8 • ${tr(m[2])}`],
  [/^WAVE (\d+)\/(\d+)$/, (m) => `OLEADA ${m[1]}/${m[2]}`],
  [/^WAVE (\d+)!$/, (m) => `¡OLEADA ${m[1]}!`],
  [/^-(\d+) ORBS!$/, (m) => `¡-${m[1]} ORBES!`],
  [/^(\d+) TO GO!$/, (m) => `¡FALTAN ${m[1]}!`],
  [/^PUMP! (\d+)\/(\d+)$/, (m) => `¡BOMBEA! ${m[1]}/${m[2]}`],
  [/^(.+)! Beat (\d+) waves in (\d+) s without leaving the arena$/, (m) => `¡${tr(m[1])}! Vence ${m[2]} oleadas en ${m[3]} s sin salir de la arena`],
  [/^You beat (.+) with (\d+) s to spare! \+30 orbs and full health$/, (m) => `¡Superaste ${tr(m[1])} con ${m[2]} s de sobra! +30 orbes y vida llena`],
  [/^Challenge beaten again \((\d+) s to spare\)! \+10 orbs$/, (m) => `¡Desafío superado otra vez (${m[1]} s de sobra)! +10 orbes`],
  [/^SAND (\d+)\/(\d+)$/, (m) => `ARENA ${m[1]}/${m[2]}`],
  [/^SHEET (\d+)\/(\d+)$/, (m) => `HOJA ${m[1]}/${m[2]}`],
  [/^You're still recovering\.\.\. GIANT in (\d+) s$/, (m) => `Aún te estás recuperando... GIGANTE en ${m[1]} s`],
  [/^QUEST COMPLETE! (.+) • \+(\d+) ● and an extra heart$/, (m) => `¡MISIÓN CUMPLIDA! ${tr(m[1])} • +${m[2]} ● y corazón extra`],
  [/^NEED (\d+) ●$/, (m) => `FALTAN ${m[1]} ●`],
  // 3.32: the houses of Root Village
  [/^(.+?): (.+) • X next, Y back$/, (m) => `${tr(m[1])}: ${tr(m[2])} • X siguiente, Y anterior`],
  [/^(.+?): (.+) • (\d+) locked, next: (.+) \((.+)\)$/, (m) => `${tr(m[1])}: ${tr(m[2])} • ${m[3]} bloqueados, próximo: ${tr(m[4])} (${tr(m[5])})`],
  [/^(.+?): (.+) for (\d+) ● • ▲ buys it from the Barter Owl$/, (m) => `${tr(m[1])}: ${tr(m[2])} por ${m[3]} ● • ▲ para comprárselo al Búho Trueque`],
  [/^(.+) is yours! The Barter Owl delivered it$/, (m) => `¡Ya tienes: ${tr(m[1])}! Entrega del Búho Trueque`],
  // 3.33: the house of every realm (its name goes inside)
  [/^▲ ENTER THE (.+)$/, (m) => `▲ ENTRA A LA ${tr(m[1])}`],
  [/^(.+) • stand on a spot: X and Y change what goes there • ▲ at the door goes out$/, (m) => `${tr(m[1])} • párate en un lugar: X e Y cambian lo que va ahí • ▲ en la puerta para salir`],
  [/^RELIC (\d+)\/(\d+)$/, (m) => `RELIQUIA ${m[1]}/${m[2]}`],
  [/^ALL GOALS COMPLETE! (.+) woke up at (.+)$/, (m) => `¡OBJETIVOS COMPLETOS! ${tr(m[1])} despertó en ${tr(m[2])}`],
  [/^Goal (\d+)\/(\d+) • (\d+) left$/, (m) => `Objetivo ${m[1]}/${m[2]} • faltan ${m[3]}`],
  [/^\+(\d+) SEEDS$/, (m) => `+${m[1]} SEMILLAS`],
  [/^SECRET FOUND! \((\d+)\/(\d+)\)$/, (m) => `¡SECRETO DESCUBIERTO! (${m[1]}/${m[2]})`],
  [/^(.+)! Go through (\d+) rings in (\d+) s$/, (m) => `¡${tr(m[1])}! Cruza ${m[2]} anillos en ${m[3]} s`],
  [/^CHALLENGE BEATEN with (\d+) s to spare! \+1 Relic \((\d+)\/(\d+)\)$/, (m) => `¡DESAFÍO SUPERADO con ${m[1]} s de sobra! +1 Reliquia (${m[2]}/${m[3]})`],
  [/^Fast travel: (.+)$/, (m) => `Viaje rápido: ${tr(m[1])}`],
  [/^You wake up at the shrine • you lost (\d+) orbs$/, (m) => `Despiertas en el santuario • perdiste ${m[1]} orbes`],
  [/^(\d+) blocks smashed!$/, (m) => `¡${m[1]} bloques rotos!`],
  [/^Shrine (.+) activated • open the MAP to travel$/, (m) => `Santuario ${tr(m[1])} activado • abre el MAPA para viajar`],
  [/^(.+) returns FURIOUS! More health and its worst attacks from the start$/, (m) => `¡${tr(m[1])} vuelve FURIOSO! Más vida y sus peores ataques desde el inicio`],
  [/^You tamed (.+)'s fury in (.+)! Fury trophy, \+50 orbs and full health$/, (m) => `¡Domaste la furia de ${tr(m[1])} en ${m[2]}! Trofeo de furia, +50 orbes y vida llena`],
  [/^Fury tamed again in (.+): new record! \+15 orbs$/, (m) => `¡Furia domada otra vez en ${m[1]}: nuevo récord! +15 orbes`],
  [/^Fury tamed again in (.+)! \+15 orbs$/, (m) => `¡Furia domada otra vez en ${m[1]}! +15 orbes`],
  [
    /^You found (.+)! Take it to (.+)$/,
    (m) => {
      const item = tr(m[1]);
      return `¡Encontraste ${item}! Llévase${pronoun(item)} a ${m[2] === 'its owner' ? 'su dueño' : tr(m[2])}`;
    },
  ],
];

const TEMPLATES: Record<Lang, Template[]> = { en: [], es: ES_TEMPLATES };
const DICTS: Record<Lang, Record<string, string>> = { en: {}, es: ES };

/** Translates an English text to the current language (or returns it unchanged). */
export function tr(text: string): string {
  if (current === 'en' || !text) return text;
  const hit = DICTS[current][text];
  if (hit !== undefined) return hit;
  if (ES_VALUES.has(text)) return text;
  const cached = cache.get(text);
  if (cached !== undefined) return cached;
  let out = text;
  for (const [re, fn] of TEMPLATES[current]) {
    const m = re.exec(text);
    if (m) {
      out = fn(m);
      break;
    }
  }
  if (cache.size > 4000) cache.clear();
  cache.set(text, out);
  return out;
}

/**
 * Translates a text with numbered gaps: `trf('Start {0} from scratch?', name)`.
 * The dictionary key keeps the `{0}`, `{1}`... and so does its translation.
 */
export function trf(template: string, ...args: Array<string | number>): string {
  const t = tr(template);
  return t.replace(/\{(\d+)\}/g, (_, i: string) => String(args[Number(i)] ?? ''));
}

/** For tests and `npm run verify`: does the dictionary of `lang` cover this text? */
export function hasTranslation(lang: Lang, text: string): boolean {
  if (lang === 'en') return true;
  if (DICTS[lang][text] !== undefined) return true;
  return TEMPLATES[lang].some(([re]) => re.test(text));
}
