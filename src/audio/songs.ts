// ============================================================================
// Banda sonora original de Reinos Abiertos (composiciones propias).
// Cada compás tiene 16 pasos (semicorcheas). Ver chiptune.ts para la notación.
// ============================================================================

import { noteToMidi, seq, type Instrument, type Song } from './chiptune';
import type { BgmTrackId } from '../game/types';

const STEPS = 16;

/** Valida y concatena compases de 16 pasos. */
function bars(...src: string[]): string[] {
  return barsOf(STEPS, ...src);
}

/** Bars of any length (a waltz bar in 3/4 has 12 steps) */
function barsOf(n: number, ...src: string[]): string[] {
  const out: string[] = [];
  src.forEach((b, i) => {
    const t = seq(b);
    if (t.length !== n) throw new Error(`bar ${i} has ${t.length} steps: ${b}`);
    out.push(...t);
  });
  return out;
}

function midiName(m: number): string {
  const names = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
  return names[((m % 12) + 12) % 12] + (Math.floor(m / 12) - 1);
}

const QUALITY: Record<string, number[]> = {
  '': [0, 4, 7],
  m: [0, 3, 7],
  '7': [0, 4, 7, 10],
  m7: [0, 3, 7, 10],
  maj7: [0, 4, 7, 11],
  dim: [0, 3, 6],
  sus4: [0, 5, 7],
  add9: [0, 4, 7, 14],
};

/** "F#m7" -> notas MIDI del acorde a partir de la octava dada. */
function chord(name: string, octave: number): number[] {
  const m = /^([A-G][#b]?)(.*)$/.exec(name)!;
  const root = noteToMidi(m[1] + octave)!;
  return (QUALITY[m[2]] ?? QUALITY['']).map((i) => root + i);
}

/** Bajo: R raíz, 5 quinta, 8 octava, 3 tercera, b7 séptima; '.' y '-' como siempre. */
function bassLine(chords: string[], pattern: string, octave = 2, n = STEPS): string[] {
  const pat = seq(pattern);
  if (pat.length !== n) throw new Error(`bass pattern must have ${n} steps`);
  const out: string[] = [];
  for (const ch of chords) {
    const notes = chord(ch, octave);
    const root = notes[0];
    for (const p of pat) {
      if (p === '.' || p === '-') out.push(p);
      else if (p === 'R') out.push(midiName(root));
      else if (p === '5') out.push(midiName(root + 7));
      else if (p === '8') out.push(midiName(root + 12));
      else if (p === '3') out.push(midiName(notes[1]));
      else if (p === 'b7') out.push(midiName(root + 10));
      else out.push('-');
    }
  }
  return out;
}

/** Arpegio: los dígitos indexan notas del acorde (0 = grave); '+' sube una octava. */
function arp(chords: string[], pattern: string, octave = 4, n = STEPS): string[] {
  const pat = seq(pattern);
  if (pat.length !== n) throw new Error(`arpeggio pattern must have ${n} steps`);
  const out: string[] = [];
  for (const ch of chords) {
    const notes = chord(ch, octave);
    for (const p of pat) {
      if (p === '.' || p === '-') {
        out.push(p);
        continue;
      }
      const up = p.endsWith('+');
      const idx = parseInt(p, 10) % notes.length;
      out.push(midiName(notes[idx] + (up ? 12 : 0)));
    }
  }
  return out;
}

function drumLoop(pattern: string, barsN: number, fill?: string): string[] {
  const p = seq(pattern);
  const f = fill ? seq(fill) : p;
  const out: string[] = [];
  for (let i = 0; i < barsN; i++) out.push(...(i % 8 === 7 ? f : p));
  return out;
}

// Instrumentos
const LEAD: Instrument = { duty: 0.25, gain: 0.2, attack: 0.004, decay: 0.12, sustain: 0.7, release: 0.06, vibrato: 0.35, vibratoRate: 5.5 };
const LEAD_SOFT: Instrument = { duty: 0.5, gain: 0.15, attack: 0.01, decay: 0.2, sustain: 0.6, release: 0.18, vibrato: 0.3, vibratoRate: 4.5, echo: 0.3 };
const LEAD_BRIGHT: Instrument = { duty: 0.125, gain: 0.17, attack: 0.003, decay: 0.08, sustain: 0.65, release: 0.05, vibrato: 0.25, slide: 0.6 };
const ARP: Instrument = { duty: 0.125, gain: 0.075, attack: 0.002, decay: 0.06, sustain: 0.35, release: 0.03 };
const ARP_ECHO: Instrument = { duty: 0.125, gain: 0.07, attack: 0.002, decay: 0.08, sustain: 0.3, release: 0.05, echo: 0.45 };
const PAD: Instrument = { duty: 0.5, gain: 0.06, attack: 0.08, decay: 0.3, sustain: 0.8, release: 0.3 };
const BASS: Instrument = { duty: 'tri', gain: 0.32, attack: 0.002, decay: 0.05, sustain: 0.85, release: 0.03 };
const BASS_LONG: Instrument = { duty: 'tri', gain: 0.3, attack: 0.01, decay: 0.2, sustain: 0.8, release: 0.2 };

// ---------------------------------------------------------------------------
// TÍTULO — "Reinos Abiertos" (re mayor, heroico)
// ---------------------------------------------------------------------------
function titleSong(): Song {
  const chA = ['D', 'A', 'Bm', 'G', 'D', 'A', 'G', 'D'];
  const chB = ['G', 'A', 'F#m', 'Bm', 'G', 'A', 'Bm', 'D'];
  const lead = bars(
    'D5 . . . A4 . D5 . F#5 . . . E5 . D5 .',
    'E5 . . . C#5 . A4 . E5 . F#5 . E5 . C#5 .',
    'D5 . . . B4 . D5 . F#5 . . . A5 . . .',
    'G5 . F#5 . E5 . D5 . E5 . . . - . . .',
    'D5 . . . A4 . D5 . F#5 . . . A5 . F#5 .',
    'A5 . . . G5 . F#5 . E5 . . . C#5 . E5 .',
    'D5 . B4 . D5 . G5 . F#5 . E5 . A5 . . .',
    'D6 . . . . . . . A5 . F#5 . D5 . - .',
    'B5 . . . A5 . G5 . A5 . B5 . D6 . . .',
    'C#6 . . . B5 . A5 . E5 . . . A5 . . .',
    'A5 . G5 . F#5 . E5 . F#5 . . . C#5 . . .',
    'D5 . E5 . F#5 . B5 . A5 . . . F#5 . . .',
    'G5 . . . B5 . D6 . B5 . G5 . D5 . . .',
    'E5 . F#5 . G5 . A5 . C#6 . . . E6 . . .',
    'D6 . . . C#6 . B5 . A5 . . . G5 . F#5 .',
    'D5 . . . . . . . - . . . - . . .'
  );
  const chords = [...chA, ...chB];
  return {
    bpm: 140,
    stepsPerBeat: 4,
    lead: { inst: LEAD, steps: lead },
    harmony: { inst: ARP, steps: arp(chords, '0 1 2 0+ 2 1 0 1 0 1 2 0+ 2 1 2 1') },
    bass: { inst: BASS, steps: bassLine(chords, 'R . . 8 R . 5 . R . . 8 5 . 8 .') },
    drums: { steps: drumLoop('K . H . S . H . K . K H S . H .', 16, 'K . H . S . H . K S K S S S S S'), gain: 0.16 },
  };
}

// ---------------------------------------------------------------------------
// R-1 DÍA — "Pradera de Raíces" (sol mayor, pastoral y saltarín)
// ---------------------------------------------------------------------------
function rootsDaySong(): Song {
  const chA = ['G', 'C', 'G', 'D', 'G', 'C', 'Am', 'G'];
  const chB = ['Em', 'C', 'G', 'D', 'Em', 'C', 'Am', 'D'];
  const lead = bars(
    'B4 . D5 . G5 . . . F#5 . E5 . D5 . . .',
    'E5 . G5 . C6 . . . B5 . A5 . G5 . . .',
    'D5 . G5 . B5 . A5 . G5 . D5 . B4 . D5 .',
    'A4 . . . D5 . F#5 . A5 . . . - . . .',
    'B4 . D5 . G5 . . . A5 . B5 . G5 . . .',
    'C6 . B5 . A5 . G5 . E5 . . . C5 . E5 .',
    'A5 . G5 . E5 . C5 . D5 . F#5 . A5 . C6 .',
    'B5 . . . G5 . . . G4 . . . - . . .',
    'E5 . . . B4 . E5 . G5 . . . F#5 . E5 .',
    'E5 . . . C5 . E5 . G5 . A5 . G5 . E5 .',
    'D5 . . . B4 . D5 . G5 . . . A5 . B5 .',
    'A5 . . . F#5 . D5 . A4 . . . D5 . F#5 .',
    'G5 . . . E5 . G5 . B5 . . . A5 . G5 .',
    'E5 . G5 . C6 . . . B5 . G5 . E5 . . .',
    'C5 . E5 . A5 . . . G5 . E5 . C5 . . .',
    'D5 . . . F#5 . . . A5 . . . C6 . . .'
  );
  const chords = [...chA, ...chB];
  return {
    bpm: 128,
    stepsPerBeat: 4,
    lead: { inst: LEAD, steps: lead },
    harmony: { inst: ARP, steps: arp(chords, '0 . 2 . 1 . 2 . 0 . 2 . 1 . 2 .') },
    bass: { inst: BASS, steps: bassLine(chords, 'R . 8 . 5 . 8 . R . 8 . 5 . 8 .') },
    drums: { steps: drumLoop('K . H . S . H . K . H K S . H H', 16, 'K . H . S . H . K . S . S T T T'), gain: 0.14 },
  };
}

// ---------------------------------------------------------------------------
// R-1 NOCHE — "Luciérnagas" (mi menor, sereno)
// ---------------------------------------------------------------------------
function rootsNightSong(): Song {
  const ch = ['Em', 'C', 'Am', 'B7', 'Em', 'C', 'Am', 'B7'];
  const lead = bars(
    'B4 . . . . . E5 . G5 . . . F#5 . E5 .',
    'E5 . . . . . G5 . C5 . . . . . - .',
    'C5 . . . E5 . A5 . G5 . . . E5 . . .',
    'D#5 . . . F#5 . . . B4 . . . - . . .',
    'G5 . . . F#5 . E5 . B4 . . . E5 . G5 .',
    'A5 . . . G5 . E5 . C5 . . . E5 . . .',
    'A4 . C5 . E5 . A5 . B5 . A5 . G5 . E5 .',
    'F#5 . . . D#5 . . . B4 . . . . . . .'
  );
  return {
    bpm: 92,
    stepsPerBeat: 4,
    lead: { inst: LEAD_SOFT, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 1 2 1+ 2 1 0 1 0 1 2 1+ 2 1 0 1') },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . . . 5 . . . . . . .') },
    drums: { steps: drumLoop('- . . . . . . . H . . . . . H .', 8), gain: 0.07 },
  };
}

// ---------------------------------------------------------------------------
// CUEVAS — "Ecos de Cristal" (la menor, misterioso con eco)
// ---------------------------------------------------------------------------
function cavesSong(): Song {
  const ch = ['Am', 'Am', 'F', 'G', 'Am', 'Am', 'Dm', 'E'];
  const lead = bars(
    'A5 . . . . . . . E5 . . . . . . .',
    'C6 . . . B5 . . . A5 . . . . . . .',
    'F5 . . . . . A5 . C6 . . . . . . .',
    'B5 . . . G5 . . . D5 . . . . . . .',
    'A5 . . . . . . . E6 . . . D6 . C6 .',
    'B5 . . . A5 . . . G5 . . . E5 . . .',
    'F5 . . . A5 . . . D6 . . . C6 . . .',
    'B5 . . . G#5 . . . E5 . . . . . . .'
  );
  return {
    bpm: 104,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, duty: 0.25, echo: 0.42 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 - 2 - 1+ - 2 - 0 - 2 - 1 - 2 -', 4) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . R . . . R . . . 5 . . .') },
    drums: { steps: drumLoop('K . . . . . H . . . K . S . . .', 8), gain: 0.1 },
  };
}

// ---------------------------------------------------------------------------
// R-2 — "Calipso de Tinta" (fa mayor, tropical y sincopado)
// ---------------------------------------------------------------------------
function inkSong(): Song {
  const chA = ['F', 'Bb', 'C', 'F', 'F', 'Bb', 'C', 'F'];
  const chB = ['Dm', 'Gm', 'C', 'F', 'Dm', 'Gm', 'C7', 'F'];
  const lead = bars(
    'C5 . F5 . A5 . . F5 . A5 . C6 . A5 . .',
    'D6 . . Bb5 . . F5 . D5 . F5 . Bb5 . . .',
    'C6 . . G5 . . E5 . C5 . E5 . G5 . Bb5 .',
    'A5 . . . F5 . . . - . . . C5 . . .',
    'C5 . F5 . A5 . . F5 . A5 . C6 . A5 . .',
    'D6 . . C6 . . Bb5 . A5 . . G5 . F5 . .',
    'E5 . G5 . C6 . . Bb5 . A5 . G5 . E5 . .',
    'F5 . . . . . . . - . . . - . . .',
    'A5 . . F5 . . D5 . F5 . A5 . D6 . . .',
    'Bb5 . . G5 . . D5 . G5 . Bb5 . D6 . . .',
    'C6 . . G5 . . E5 . G5 . C6 . E6 . . .',
    'F6 . . . C6 . . . A5 . . . F5 . . .',
    'A5 . . F5 . . D5 . F5 . A5 . D6 . . .',
    'Bb5 . D6 . F6 . . D6 . Bb5 . G5 . . . .',
    'E5 . G5 . Bb5 . C6 . E6 . . . G6 . . .',
    'F6 . . . . . . . F5 . . . - . . .'
  );
  const chords = [...chA, ...chB];
  return {
    bpm: 120,
    stepsPerBeat: 4,
    lead: { inst: LEAD, steps: lead },
    harmony: { inst: ARP, steps: arp(chords, '- . 0+ . - 1+ . 2 - . 0+ . - 1+ . 2') },
    bass: { inst: BASS, steps: bassLine(chords, 'R . . 5 . . R . 8 . . 5 . . R .') },
    drums: { steps: drumLoop('K . T . S T . T K . T . S . T T', 16, 'K . T . S T . T K T T T S S S S'), gain: 0.13 },
  };
}

// ---------------------------------------------------------------------------
// CIELO — "Vuelo de Nubes" (si bemol lidio, aéreo)
// ---------------------------------------------------------------------------
function skySong(): Song {
  const ch = ['Bb', 'C', 'Dm', 'C', 'Bb', 'C', 'F', 'F'];
  const lead = bars(
    'F5 . . . Bb5 . . . D6 . . . C6 . . .',
    'E6 . . . D6 . C6 . G5 . . . . . . .',
    'A5 . . . F5 . A5 . D6 . . . F6 . . .',
    'E6 . . . . . . . C6 . . . . . . .',
    'D6 . . . C6 . Bb5 . F5 . . . Bb5 . D6 .',
    'G6 . . . E6 . . . C6 . . . E6 . . .',
    'F6 . . . . . . . C6 . . . A5 . . .',
    'F5 . . . . . . . - . . . - . . .'
  );
  return {
    bpm: 108,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, duty: 0.125, echo: 0.35 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 2 1+ 2 0+ 2 1+ 2 0 2 1+ 2 0+ 2 1+ 2') },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . 5 . 8 . . . . . 5 .') },
    drums: { steps: drumLoop('K . . . H . . . S . . . H . . H', 8), gain: 0.09 },
  };
}

// ---------------------------------------------------------------------------
// R-3 — "Fosa Industrial" (mi menor, motor a toda máquina)
// ---------------------------------------------------------------------------
function magnetSong(): Song {
  const ch = ['Em', 'Em', 'C', 'D', 'Em', 'Em', 'C', 'B', 'Am', 'Em', 'C', 'D', 'Am', 'Em', 'C', 'B7'];
  const lead = bars(
    'E5 . . E5 . . G5 . . . A5 . B5 . . .',
    'D6 . . B5 . . G5 . A5 . . . - . . .',
    'C6 . . G5 . . E5 . G5 . C6 . E6 . . .',
    'D6 . . A5 . . F#5 . A5 . D6 . F#6 . . .',
    'E6 . . . B5 . . . G5 . . . E5 . . .',
    'G5 . A5 . B5 . . . D6 . . . B5 . . .',
    'C6 . . . B5 . . . G5 . . . E5 . G5 .',
    'F#5 . . . D#5 . . . B4 . . . . . . .',
    'A5 . . . C6 . . . E6 . . . D6 . C6 .',
    'B5 . . . G5 . . . E5 . . . G5 . B5 .',
    'C6 . . . E6 . . . G6 . . . E6 . C6 .',
    'D6 . . . F#6 . . . A6 . . . F#6 . D6 .',
    'C6 . B5 . A5 . . . E5 . . . A5 . C6 .',
    'B5 . A5 . G5 . . . E5 . . . G5 . B5 .',
    'E6 . . . D6 . C6 . B5 . . . A5 . G5 .',
    'F#5 . . . . . . . B5 . . . - . . .'
  );
  return {
    bpm: 150,
    stepsPerBeat: 4,
    lead: { inst: LEAD_BRIGHT, steps: lead },
    harmony: { inst: PAD, steps: arp(ch, '0 . . . . . . . 1 . . . . . . .') },
    bass: { inst: BASS, steps: bassLine(ch, 'R R 8 R R 8 R R R R 8 R 5 R 8 R') },
    drums: { steps: drumLoop('K . H . S . H K K . H . S . H H', 16, 'K . S . S . S S K S S S S S S S'), gain: 0.15 },
  };
}

// ---------------------------------------------------------------------------
// ABISMO — "Bajo la Fosa" (do menor, lento y profundo)
// ---------------------------------------------------------------------------
function abyssSong(): Song {
  const ch = ['Cm', 'Ab', 'Fm', 'G', 'Cm', 'Ab', 'Fm', 'G7'];
  const lead = bars(
    'G5 . . . . . . . Eb5 . . . . . . .',
    'Ab5 . . . G5 . . . Eb5 . . . C5 . . .',
    'F5 . . . . . Ab5 . C6 . . . . . . .',
    'B5 . . . . . . . G5 . . . . . . .',
    'C6 . . . . . Bb5 . G5 . . . . . . .',
    'Ab5 . . . Bb5 . . . C6 . . . Eb6 . . .',
    'D6 . . . C6 . . . Ab5 . . . F5 . . .',
    'G5 . . . . . . . - . . . . . . .'
  );
  return {
    bpm: 76,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.13, echo: 0.5 }, steps: lead },
    harmony: { inst: PAD, steps: arp(ch, '0 . . . 1 . . . 2 . . . 1 . . .', 3) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . . . . . . . 5 . . .', 1) },
    drums: { steps: drumLoop('K . . . . . . . . . . . . . . .', 8), gain: 0.08 },
  };
}

// ---------------------------------------------------------------------------
// JEFE — "Guardián Despierto" (re menor, frenético)
// ---------------------------------------------------------------------------
function bossSong(): Song {
  const ch = ['Dm', 'Dm', 'Bb', 'C', 'Dm', 'Dm', 'Bb', 'A', 'Gm', 'Dm', 'Bb', 'C', 'Gm', 'Dm', 'Bb', 'A7'];
  const lead = bars(
    'D5 . D5 . F5 . D5 . A5 . . . G5 . F5 .',
    'E5 . F5 . G5 . A5 . D6 . . . C6 . A5 .',
    'Bb5 . . . A5 . . . G5 . . . F5 . D5 .',
    'C5 . E5 . G5 . C6 . E6 . . . - . . .',
    'D6 . . . A5 . . . F5 . . . D5 . F5 .',
    'A5 . G5 . F5 . E5 . D5 . . . A4 . . .',
    'Bb4 . D5 . F5 . Bb5 . D6 . . . Bb5 . F5 .',
    'A5 . C#6 . E6 . A6 . G6 . F6 . E6 . C#6 .',
    'G5 . . . Bb5 . . . D6 . . . C6 . Bb5 .',
    'A5 . . . F5 . . . D5 . . . F5 . A5 .',
    'Bb5 . . . D6 . . . F6 . . . D6 . Bb5 .',
    'C6 . . . E6 . . . G6 . . . E6 . C6 .',
    'D6 . C6 . Bb5 . A5 . G5 . . . Bb5 . D6 .',
    'F6 . E6 . D6 . C6 . A5 . . . F5 . A5 .',
    'Bb5 . . . A5 . . . G5 . . . F5 . . .',
    'E5 . . . C#5 . . . A4 . . . . . . .'
  );
  return {
    bpm: 168,
    stepsPerBeat: 4,
    lead: { inst: LEAD, steps: lead },
    harmony: { inst: ARP, steps: arp(ch, '0 1 2 1 0 1 2 1 0+ 2 1 2 0+ 2 1 2') },
    bass: { inst: BASS, steps: bassLine(ch, 'R . R 8 R . R 8 R . R 8 5 . 8 .') },
    drums: { steps: drumLoop('K . H K S . H . K . H K S . H H', 16, 'K K S K S S S S K K S S S S S S'), gain: 0.16 },
  };
}

// ---------------------------------------------------------------------------
// TORMENTA — "Cumbres del Trueno" (mi menor, épico y con viento)
// ---------------------------------------------------------------------------
function stormSong(): Song {
  const ch = ['Em', 'C', 'D', 'B7', 'Em', 'C', 'Am', 'B7', 'C', 'D', 'Em', 'Em', 'Am', 'C', 'B7', 'B7'];
  const lead = bars(
    'E5 . . . B4 . E5 . G5 . . . F#5 . E5 .',
    'G5 . . . E5 . . . C5 . . . E5 . G5 .',
    'A5 . . . F#5 . . . D5 . . . F#5 . A5 .',
    'B5 . . . . . A5 . F#5 . . . D#5 . . .',
    'E5 . G5 . B5 . . . E6 . . . D6 . B5 .',
    'C6 . . . G5 . . . E5 . . . G5 . C6 .',
    'A5 . . . C6 . . . E6 . . . C6 . A5 .',
    'B5 . . . D#6 . . . F#6 . . . - . . .',
    'G6 . . . E6 . . . C6 . . . E6 . G6 .',
    'F#6 . . . D6 . . . A5 . . . D6 . F#6 .',
    'G6 . F#6 . E6 . . . B5 . . . G5 . B5 .',
    'E6 . . . . . . . - . . . B5 . . .',
    'C6 . . . B5 . . . A5 . . . E5 . A5 .',
    'G5 . . . A5 . . . C6 . . . E6 . . .',
    'D#6 . . . C6 . . . B5 . . . A5 . F#5 .',
    'D#5 . . . F#5 . . . B5 . . . - . . .'
  );
  return {
    bpm: 152,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, echo: 0.35 }, steps: lead },
    harmony: { inst: ARP, steps: arp(ch, '0 1 2 0+ 2 1 0 1 0 1 2 0+ 2 1 2 1', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . R R 8 . R . R . R R 5 . 8 .') },
    drums: { steps: drumLoop('K . H . S . H K K K H . S . H H', 16, 'K . S S K . S S K S K S S S S S'), gain: 0.15 },
  };
}

// ---------------------------------------------------------------------------
// RELOJERÍA — "Relojería Eterna" (la menor, caja de música con tic-tac)
// ---------------------------------------------------------------------------
function clockSong(): Song {
  const ch = ['Am', 'Fmaj7', 'C', 'G', 'Am', 'Fmaj7', 'Dm', 'E7', 'F', 'G', 'Em', 'Am', 'Dm', 'G', 'Esus4', 'E7'];
  const lead = bars(
    'A5 . C6 . E6 . C6 . A5 . E5 . A5 . B5 .',
    'C6 . . . A5 . F5 . E5 . F5 . A5 . . .',
    'G5 . E5 . C5 . E5 . G5 . C6 . E6 . D6 .',
    'D6 . . . B5 . G5 . D5 . . . - . . .',
    'A5 . C6 . E6 . A6 . G6 . E6 . C6 . E6 .',
    'F6 . E6 . C6 . A5 . C6 . . . A5 . . .',
    'D6 . F6 . A6 . F6 . D6 . A5 . F5 . A5 .',
    'G#5 . . . B5 . . . D6 . . . E6 . . .',
    'F6 . . . C6 . . . A5 . C6 . F6 . A6 .',
    'G6 . . . D6 . . . B5 . D6 . G6 . B5 .',
    'E6 . D6 . B5 . G5 . E5 . G5 . B5 . D6 .',
    'C6 . . . A5 . . . E5 . . . - . . .',
    'F5 . A5 . D6 . F6 . A6 . . . F6 . D6 .',
    'G6 . . . F6 . D6 . B5 . G5 . B5 . D6 .',
    'E6 . . . A5 . . . B5 . . . E6 . . .',
    'G#5 . B5 . D6 . E6 . G#6 . . . - . . .'
  );
  return {
    bpm: 128,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.14, echo: 0.42 }, steps: lead },
    harmony: { inst: ARP, steps: arp(ch, '0 . 1 . 2 . 1 . 0+ . 2 . 1 . 2 .', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . 5 . . . R . . . 5 . 8 .') },
    drums: { steps: drumLoop('K . H . S . H . K . H . S . H .', 16), gain: 0.1 },
  };
}

/**
 * R-6 Sinfonía Celeste: marcha alegre en Re mayor a 120 bpm. Un compás dura
 * exactamente 2 s, lo mismo que tarda en cambiar el compás de los bloques.
 */
function symphonySong(): Song {
  const ch = ['D', 'A', 'Bm', 'F#m', 'G', 'D', 'G', 'A', 'D', 'F#m', 'Bm', 'G', 'Em', 'A', 'D', 'A7'];
  const lead = bars(
    'D5 . F#5 . A5 . D6 . . . A5 . F#5 . A5 .',
    'E6 . . . C#6 . A5 . E5 . A5 . C#6 . . .',
    'D6 . B5 . F#5 . B5 . D6 . F#6 . E6 . D6 .',
    'C#6 . . . A5 . F#5 . C#5 . . . - . . .',
    'B5 . D6 . G6 . . . F#6 . E6 . D6 . B5 .',
    'A5 . . . F#5 . A5 . D6 . . . A5 . . .',
    'G5 . B5 . D6 . G6 . F#6 . D6 . B5 . D6 .',
    'E6 . . . A5 . C#6 . E6 . . . - . . .',
    'F#6 . E6 . D6 . A5 . F#5 . A5 . D6 . F#6 .',
    'E6 . . . C#6 . A5 . F#5 . . . A5 . C#6 .',
    'D6 . . . B5 . F#5 . D5 . F#5 . B5 . D6 .',
    'G6 . F#6 . E6 . D6 . B5 . . . G5 . . .',
    'E5 . G5 . B5 . E6 . G6 . . . E6 . B5 .',
    'C#6 . E6 . A6 . . . G6 . E6 . C#6 . A5 .',
    'D6 . . . F#6 . . . A6 . . . F#6 . . .',
    'E6 . G6 . E6 . C#6 . A5 . . . - . . .'
  );
  return {
    bpm: 120,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.17, echo: 0.25 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 . 2 . 1+ . 2 . 0+ . 2 . 1+ . 2 .', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . 5 . R . 8 . . . 5 . 3 .') },
    drums: { steps: drumLoop('K . . . S . . H K . K . S . H .', 16), gain: 0.12 },
  };
}

/**
 * R-7 Glaciar Aurora: vals de cristal en Mi menor, lento y brillante, con
 * campanitas en eco como copos de nieve bajo la aurora.
 */
function auroraSong(): Song {
  const ch = ['Em', 'Cmaj7', 'G', 'D', 'Em', 'Cmaj7', 'Am', 'B7', 'C', 'G', 'D', 'Em', 'Am', 'Em', 'B7', 'Em'];
  const lead = bars(
    'B5 . . . E6 . . . G6 . F#6 . E6 . . .',
    'G6 . . . E6 . . . B5 . . . C6 . B5 .',
    'D6 . . . B5 . G5 . D6 . . . G6 . . .',
    'F#6 . . . E6 . D6 . A5 . . . - . . .',
    'E6 . . . G6 . . . B6 . A6 . G6 . . .',
    'E6 . . . G6 . . . C6 . . . B5 . . .',
    'A5 . C6 . E6 . . . A6 . . . G6 . E6 .',
    'F#6 . . . D#6 . . . B5 . . . - . . .',
    'E6 . G6 . . . E6 . C6 . . . E6 . G6 .',
    'D6 . . . B5 . . . G5 . B5 . D6 . . .',
    'F#6 . . . A6 . . . F#6 . E6 . D6 . . .',
    'E6 . . . B5 . . . G5 . . . - . . .',
    'C6 . . . E6 . . . A6 . . . G6 . E6 .',
    'G6 . . . F#6 . . . E6 . . . B5 . . .',
    'D#6 . F#6 . A6 . . . B6 . A6 . F#6 . D#6 .',
    'E6 . . . . . . . B5 . . . E5 . . .'
  );
  return {
    bpm: 96,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.14, echo: 0.45 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 . 1 . 2 . 0+ . 1+ . 2 . 1+ . 2 .', 4) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . 5 . R . . . 8 . . .') },
    drums: { steps: drumLoop('K . . . H . . . S . . . H . . H', 16), gain: 0.07 },
  };
}

/**
 * R-8 Forja de Magma: "Yunque de Magma", galope en Re menor a 132 bpm. El bajo
 * martilla como un herrero y el riff sube y baja como la lava del cráter.
 */
function forgeSong(): Song {
  const ch = ['Dm', 'Dm', 'A#', 'A7', 'Dm', 'Gm', 'A#', 'A7', 'Gm', 'Dm', 'A#', 'C', 'Dm', 'A#', 'A7', 'Dm'];
  const lead = bars(
    'D5 . . D5 F5 . D5 . A5 . . . G5 . F5 .',
    'E5 . . . D5 . . . A4 . . . - . . .',
    'D5 . . D5 F5 . D5 . A#5 . . . A5 . G5 .',
    'A5 . . . C#6 . . . E6 . . . - . . .',
    'F5 . E5 . D5 . A4 . D5 . F5 . A5 . D6 .',
    'D6 . . . A#5 . G5 . D5 . . . G5 . A#5 .',
    'A#5 . A5 . F5 . D5 . F5 . A#5 . D6 . . .',
    'C#6 . . . A5 . E5 . C#5 . . . - . . .',
    'G5 . . . A#5 . . . D6 . . . A#5 . G5 .',
    'F5 . . . A5 . . . D6 . . . A5 . F5 .',
    'F5 . A#5 . D6 . F6 . D6 . A#5 . F5 . D5 .',
    'E5 . G5 . C6 . E6 . G6 . . . E6 . C6 .',
    'D6 . . D6 F6 . D6 . A6 . . . G6 . F6 .',
    'F6 . E6 . D6 . A#5 . F5 . . . A#5 . D6 .',
    'C#6 . E6 . A6 . . . G6 . E6 . C#6 . A5 .',
    'D6 . . . A5 . . . D5 . . . - . . .'
  );
  return {
    bpm: 132,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.18, echo: 0.2 }, steps: lead },
    harmony: { inst: ARP, steps: arp(ch, '0 . 2 . 0+ . 2 . 0 . 2 . 0+ . 2 1', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . R 8 R . R 8 R . R 8 5 . 8 .') },
    drums: { steps: drumLoop('K . H K S . H . K K H . S . H K', 16, 'K . S S K S S S K S K S S S S S'), gain: 0.14 },
  };
}

/** Invierte el orden de las notas de un compás conservando su ritmo (frase espejo). */
function mirrorBar(bar: string): string {
  const t = bar.trim().split(/\s+/);
  const notes = t.filter((x) => x !== '.' && x !== '-').reverse();
  let i = 0;
  return t.map((x) => (x === '.' || x === '-' ? x : notes[i++])).join(' ');
}

/**
 * R-9 Palacio de los Espejos: "Reflejos de Azogue", mi menor a 104 bpm. La
 * segunda mitad es el reflejo exacto de la primera: los acordes van al revés y
 * cada compás repite sus notas en orden inverso, como visto en un espejo.
 */
function mirrorSong(): Song {
  const half = ['Em', 'Cmaj7', 'Am', 'B7', 'Em', 'Cmaj7', 'D', 'G'];
  const ch = [...half, ...[...half].reverse()];
  const front = [
    'E5 . G5 . B5 . . . E6 . . . D#6 . B5 .',
    'C6 . . . B5 . G5 . E5 . . . G5 . B5 .',
    'A5 . . . C6 . E6 . . . D6 . C6 . . .',
    'B5 . . . D#6 . F#6 . A6 . . . - . . .',
    'G6 . . . F#6 . E6 . B5 . . . E6 . G6 .',
    'B6 . . . G6 . E6 . C6 . . . E6 . . .',
    'F#6 . . . A6 . F#6 . D6 . . . A5 . . .',
    'B5 . . . D6 . . . G6 . . . - . . .',
  ];
  const lead = bars(...front, ...[...front].reverse().map(mirrorBar));
  return {
    bpm: 104,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.15, echo: 0.4 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 . 1 . 2 . 0+ . 1+ . 0+ . 2 . 1 .', 4) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . 5 . . . 8 . . . 5 . . .') },
    drums: { steps: drumLoop('K . . . H . . H S . . . H . . .', 16, 'K . . . H . H H S . S . H S S S'), gain: 0.06 },
  };
}

/**
 * R-10 Laguna de Pompas: "Pompas al Sol", fa mayor a 120 bpm. Melodía
 * saltarina en notas sueltas, como pompas que suben y revientan; el arpegio
 * sube en escalera y la batería apenas golpea, con un chasquido a contratiempo.
 */
function bubbleSong(): Song {
  const ch = ['F', 'Am', 'A#', 'C', 'F', 'Dm', 'Gm7', 'C7', 'F', 'A7', 'Dm', 'A#', 'F', 'C', 'A#', 'F'];
  const lead = bars(
    'C5 . F5 . A5 . C6 . . . A5 . C6 . F6 .',
    'E6 . . . C6 . A5 . E5 . A5 . C6 . . .',
    'D6 . . . F6 . D6 . A#5 . . . F5 . A#5 .',
    'C6 . E6 . G6 . . . E6 . C6 . - . . .',
    'A5 . C6 . F6 . . . E6 . F6 . A6 . . .',
    'F6 . . . D6 . A5 . F5 . A5 . D6 . . .',
    'G5 . A#5 . D6 . F6 . . . D6 . A#5 . . .',
    'C6 . E6 . G6 . A#6 . G6 . E6 . C6 . . .',
    'F6 . . . C6 . A5 . C6 . F6 . A6 . . .',
    'G6 . . . E6 . C#6 . A5 . C#6 . E6 . . .',
    'F6 . E6 . D6 . A5 . D6 . . . F6 . . .',
    'D6 . F6 . A#6 . . . A6 . G6 . F6 . . .',
    'A5 . C6 . F6 . . . C6 . A5 . F5 . . .',
    'G5 . C6 . E6 . G6 . . . E6 . C6 . . .',
    'A#5 . D6 . F6 . D6 . A#5 . . . A5 . G5 .',
    'F5 . . . A5 . C6 . F6 . . . - . . .'
  );
  return {
    bpm: 120,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.15, slide: 0, echo: 0.25 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 . 1 . 2 . 0+ . 1+ . 2+ . 1+ . 0+ .', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . 5 . . 8 . R . . 5 . . 3 .') },
    drums: { steps: drumLoop('K . . H . . S . K . H . . . S H', 16, 'K . . H . . S . K . S . S S S S'), gain: 0.07 },
  };
}

/**
 * R-11 Bosque de Faroles: "Faroles en la Niebla", re dórico a 96 bpm. Notas
 * largas que se encienden y se apagan como faroles entre los árboles; el
 * arpegio titila arriba y la batería apenas marca el paso.
 */
function lanternSong(): Song {
  const ch = ['Dm', 'G', 'Dm', 'C', 'Am', 'G', 'F', 'A7', 'Dm', 'G', 'Bb', 'C', 'Dm', 'G', 'A7', 'Dm'];
  const lead = bars(
    'D5 . . . F5 . A5 . . . G5 . F5 . . .',
    'B4 . . . D5 . G5 . . . . . B5 . A5 .',
    'A5 . . . . . F5 . D5 . . . E5 . F5 .',
    'G5 . . . E5 . C5 . . . . . - . . .',
    'E5 . . . A5 . C6 . . . B5 . A5 . . .',
    'D6 . . . B5 . G5 . . . A5 . B5 . . .',
    'C6 . . . A5 . F5 . . . G5 . A5 . . .',
    'C#6 . . . . . E6 . . . - . . . . .',
    'D6 . . . . . A5 . F5 . . . A5 . D6 .',
    'B5 . . . G5 . . . D5 . . . G5 . B5 .',
    'A#5 . . . D6 . F6 . . . D6 . A#5 . . .',
    'C6 . . . E6 . G6 . . . E6 . C6 . . .',
    'F6 . . . E6 . D6 . A5 . . . F5 . . .',
    'G5 . B5 . D6 . . . B5 . G5 . . . . .',
    'A5 . C#6 . E6 . . . G6 . E6 . C#6 . . .',
    'D6 . . . . . . . - . . . . . . .'
  );
  return {
    bpm: 96,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.15, echo: 0.45 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '2+ . . 1+ . . 0+ . 2 . . 1 . . 0 .', 4) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . 5 . R . . . 8 . . .') },
    drums: { steps: drumLoop('K . . . . . H . . . S . . . H .', 16, 'K . . . . . H . S . S . H S S S'), gain: 0.06 },
  };
}

/**
 * R-12 Jardín del Gigante: "Té en el Jardín", sol mayor a 126 bpm. La melodía
 * salta de octava, como tú cuando te encoges y te agrandas; el bajo da pasitos
 * de hormiga y la batería suena a cucharitas.
 */
function gardenSong(): Song {
  const ch = ['G', 'Em', 'C', 'D', 'G', 'B7', 'Em', 'D', 'C', 'D', 'G', 'Em', 'Am', 'D7', 'G', 'G'];
  const lead = bars(
    'G5 . B5 . D6 . . . G5 . . . D5 . . .',
    'E5 . G5 . B5 . . . E6 . . . B5 . G5 .',
    'C6 . . . E6 . C6 . G5 . . . E5 . G5 .',
    'F#5 . A5 . D6 . . . A5 . F#5 . D5 . . .',
    'G5 . G6 . G5 . G6 . D6 . B5 . G5 . . .',
    'D#6 . F#6 . B5 . . . F#5 . A5 . D#6 . . .',
    'E6 . . . B5 . G5 . E5 . G5 . B5 . E6 .',
    'D6 . C6 . B5 . A5 . F#5 . . . - . . .',
    'C6 . E6 . G6 . . . E6 . C6 . G5 . . .',
    'D6 . F#6 . A6 . . . F#6 . D6 . A5 . . .',
    'B5 . D6 . G6 . . . D6 . B5 . G5 . . .',
    'E6 . . . G6 . E6 . B5 . . . G5 . . .',
    'A5 . C6 . E6 . . . A5 . . . A4 . . .',
    'D5 . F#5 . A5 . C6 . F#6 . . . A6 . . .',
    'G6 . . . D6 . B5 . G5 . B5 . D6 . . .',
    'G5 . . . . . . . - . . . . . . .'
  );
  return {
    bpm: 126,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.15, slide: 0.2, echo: 0.2 }, steps: lead },
    harmony: { inst: ARP, steps: arp(ch, '0 . 2 . 1+ . 2 . 0+ . 2 . 1+ . 2 .', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . 5 . . . R . . . 5 . 3 .') },
    drums: { steps: drumLoop('K . . . S . . H K . H . S . . H', 16, 'K . . H S . H . K . S . S S S S'), gain: 0.065 },
  };
}

/**
 * R-13 Observatorio Invertido: "Órbitas al Revés", mi menor a 112 bpm. La
 * primera mitad de la melodía sube hacia el techo y la segunda baja como su
 * reflejo, igual que la gravedad; el arpegio gira como un planetario.
 */
function observatorySong(): Song {
  const ch = ['Em', 'C', 'G', 'D', 'Em', 'Am', 'B7', 'Em', 'C', 'G', 'Am', 'Em', 'Am', 'D', 'B7', 'Em'];
  const lead = bars(
    'E5 . G5 . B5 . E6 . . . D6 . B5 . . .',
    'C6 . . . E6 . G6 . . . E6 . C6 . . .',
    'B5 . D6 . G6 . . . F#6 . D6 . B5 . . .',
    'A5 . . . D6 . F#6 . A6 . . . - . . .',
    'G6 . F#6 . E6 . . . B5 . . . G5 . E5 .',
    'A5 . C6 . E6 . . . C6 . A5 . E5 . . .',
    'D#6 . F#6 . A6 . . . F#6 . D#6 . B5 . . .',
    'E6 . . . . . . . - . . . . . . .',
    'G6 . E6 . C6 . G5 . . . A5 . C6 . . .',
    'D6 . B5 . G5 . . . A5 . B5 . D6 . . .',
    'E6 . C6 . A5 . . . E5 . . . A5 . . .',
    'B5 . G5 . E5 . . . G5 . B5 . E6 . . .',
    'C6 . . . A5 . E5 . C5 . E5 . A5 . . .',
    'F#5 . A5 . D6 . . . C6 . A5 . F#5 . . .',
    'F#5 . D#5 . B4 . . . D#5 . F#5 . A5 . . .',
    'E5 . . . . . . . - . . . . . . .'
  );
  return {
    bpm: 112,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.15, echo: 0.35 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 . 1 . 2 . 1+ . 0+ . 2 . 1 . 2 .', 4) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . 5 . R . . . 8 . . .') },
    drums: { steps: drumLoop('K . . H . . S . K . H . S . . H', 16, 'K . . H S . S . K . S S S . S S'), gain: 0.055 },
  };
}

/**
 * R-14 Taller de Papel: "Pliegue a Pliegue", sol mayor a 132 bpm. Notas
 * cortas como tijeretazos, un arpegio que se dobla sobre sí mismo y un bajo
 * que salta como una rana de papel.
 */
function workshopSong(): Song {
  const ch = ['G', 'Em', 'C', 'D', 'G', 'Em', 'Am', 'D', 'C', 'D', 'Bm', 'Em', 'C', 'D', 'G', 'G'];
  const lead = bars(
    'G5 . B5 D6 . . B5 . G5 . A5 . B5 . . .',
    'E5 . G5 B5 . . G5 . E5 . F#5 . G5 . . .',
    'C6 . . B5 A5 . G5 . E5 . G5 . C6 . . .',
    'D6 . C6 . B5 . A5 . F#5 . A5 . D6 . - .',
    'G5 . B5 D6 . . G6 . F#6 . E6 . D6 . . .',
    'E6 . . D6 B5 . G5 . E5 . G5 . B5 . . .',
    'A5 . C6 E6 . . C6 . A5 . B5 . C6 . . .',
    'D6 . . . F#5 . A5 . D6 . . . - . . .',
    'E6 . E6 . D6 . C6 . . . G5 . C6 . E6 .',
    'F#6 . F#6 . E6 . D6 . . . A5 . D6 . F#6 .',
    'D6 . B5 . F#5 . B5 . D6 . . . B5 . . .',
    'B5 . G5 . E5 . G5 . B5 . E6 . . . - .',
    'C6 . E6 . G6 . E6 . C6 . . . G5 . . .',
    'A5 . D6 . F#6 . A6 . . . F#6 . D6 . . .',
    'G6 . D6 . B5 . G5 . A5 . B5 . D6 . . .',
    'G5 . . . . . . . - . . . . . . .'
  );
  return {
    bpm: 132,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.15, slide: 0 }, steps: lead },
    harmony: { inst: ARP, steps: arp(ch, '0 . 2 . 1 . 0+ . 2 . 1 . 0 . 2 .', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . 5 . . R . 8 . . 5 . R . .') },
    drums: { steps: drumLoop('K . H . S . H . K K H . S . H H', 16, 'K . H . S . S . K . S . S S S S'), gain: 0.06 },
  };
}

/**
 * R-15 Dunas del Reloj de Arena: "Caravana de Arena", re menor armónica a
 * 104 bpm. Una melodía que se mece como el paso de un camello, con la sexta
 * menor y la sensible (si bemol y do sostenido) que le dan aire de desierto,
 * un bajo que camina sin apuro y cascabeles de caravana en la percusión.
 */
function dunesSong(): Song {
  const ch = ['Dm', 'Dm', 'Bb', 'A', 'Dm', 'Gm', 'A7', 'Dm', 'F', 'C', 'Bb', 'A', 'Gm', 'Dm', 'A7', 'Dm'];
  const lead = bars(
    'D5 . . E5 F5 . E5 D5 C#5 . D5 . A4 . . .',
    'D5 . . E5 F5 . G5 F5 E5 . F5 . D5 . . .',
    'F5 . . G5 A5 . Bb5 A5 G5 . F5 . D5 . . .',
    'E5 . F5 E5 C#5 . E5 . A4 . . . - . . .',
    'A5 . . G5 F5 . E5 F5 D5 . . . A4 . D5 .',
    'G5 . . F5 E5 . D5 E5 Bb4 . . . G4 . Bb4 .',
    'A4 . C#5 . E5 . G5 . F5 . E5 . C#5 . . .',
    'D5 . . . . . A4 . D5 . - . . . . .',
    'C6 . . A5 F5 . A5 . C6 . D6 . C6 . A5 .',
    'G5 . . E5 C5 . E5 . G5 . A5 . G5 . E5 .',
    'F5 . . D5 Bb4 . D5 . F5 . G5 . A5 . Bb5 .',
    'A5 . . . C#6 . . . E6 . . . - . . .',
    'D6 . . C6 Bb5 . A5 Bb5 G5 . . . D5 . G5 .',
    'F5 . . E5 D5 . E5 F5 A5 . . . F5 . D5 .',
    'E5 . F5 E5 D5 . C#5 . E5 . A5 . G5 . E5 .',
    'D5 . . . . . . . - . . . . . . .'
  );
  return {
    bpm: 104,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.16, vibrato: 0.45, vibratoRate: 5 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 . . 2 . . 1+ . 0 . . 2 . 1 . .', 4) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . 5 . . R . . 8 . 5 . . .') },
    drums: { steps: drumLoop('K . . H . H S . K . . H . H S H', 16, 'K . . H S . S . K . S . S S S S'), gain: 0.05 },
  };
}

/**
 * R-16 Valle de los Sueños: "Canción de Cuna Estelar", fa mayor a 76 bpm. Una
 * nana de caja de música: la melodía sube y baja despacio como una cuna que
 * se mece, los acordes con séptima mayor le dan un brillo de sueño, el
 * arpegio tintinea una octava arriba y el bajo apenas respira.
 */
function dreamsSong(): Song {
  const ch = ['Fmaj7', 'Dm7', 'Bbmaj7', 'C', 'Fmaj7', 'Am', 'Bbmaj7', 'C7', 'Dm7', 'Am', 'Bbmaj7', 'Fmaj7', 'Gm7', 'C', 'C7', 'F'];
  const lead = bars(
    'A4 . . . C5 . . . F5 . . . E5 . D5 .',
    'D5 . . . C5 . . . A4 . . . . . . .',
    'Bb4 . . . D5 . . . F5 . . . G5 . F5 .',
    'E5 . . . . . . . C5 . . . - . . .',
    'A4 . . . C5 . . . F5 . . . A5 . G5 .',
    'E5 . . . C5 . . . A4 . . . C5 . E5 .',
    'D5 . . . F5 . . . Bb5 . . . A5 . G5 .',
    'G5 . . . . . . . E5 . . . - . . .',
    'F5 . . . A5 . . . D6 . . . C6 . A5 .',
    'C6 . . . . . B5 . A5 . . . E5 . . .',
    'D6 . . . . . C6 . Bb5 . . . F5 . . .',
    'A5 . . . . . . . . . . . - . . .',
    'G5 . . . Bb5 . . . D6 . . . C6 . Bb5 .',
    'A5 . . . G5 . . . E5 . . . C5 . . .',
    'G5 . . . F5 . E5 . D5 . . . E5 . . .',
    'F5 . . . . . . . . . . . - . . .'
  );
  return {
    bpm: 76,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.15, vibrato: 0.5, vibratoRate: 4, echo: 0.4 }, steps: lead },
    harmony: { inst: { ...ARP_ECHO, gain: 0.06, echo: 0.55 }, steps: arp(ch, '0 . 1 . 2 . 3 . 0+ . 3 . 2 . 1 .', 5) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . . . 5 . . . . . . .') },
    drums: { steps: drumLoop('K . . . . . . . H . . . . . . .', 16, 'K . . . . . . . H . . . H . H .'), gain: 0.03 },
  };
}

/**
 * R-17 Feria de Fuegos: "Noche de Pólvora", fa mayor a 144 bpm. El gancho es
 * un cohete: una escalera rápida que sube y estalla en una nota larga; la
 * melodía cae después como las chispas de una palmera, y el arpegio
 * centellea como luces de feria.
 */
function fireworksSong(): Song {
  const ch = ['F', 'C', 'Dm', 'A#', 'F', 'C', 'A#', 'C', 'A#', 'C', 'Am', 'Dm', 'Gm', 'C', 'F', 'F'];
  const lead = bars(
    'C5 D5 E5 F5 A5 . C6 . . . A5 . F5 . . .',
    'G5 . . . E5 . C5 . E5 . G5 . C6 . . .',
    'A5 . . . F5 . D5 . F5 . A5 . D6 . . .',
    'D6 . C6 . A#5 . A5 . G5 . . . - . . .',
    'C5 D5 E5 F5 A5 . C6 . . . D6 . C6 . A5 .',
    'G5 . . . C6 . E6 . . . D6 . C6 . . .',
    'D6 . F6 . D6 . A#5 . G5 . A#5 . D6 . C6 .',
    'C6 . . . . . . . E5 F5 G5 A5 A#5 B5 C6 .',
    'D6 . . . . . C6 . A#5 . A5 . A#5 . D6 .',
    'E6 . . . . . D6 . C6 . A#5 . C6 . E6 .',
    'C6 . . . A5 . E5 . A5 . C6 . E6 . . .',
    'F6 . E6 . D6 . A5 . F5 . A5 . D6 . . .',
    'G5 . A#5 . D6 . G6 . . . F6 . D6 . . .',
    'E6 . G6 . . . E6 . C6 . . . G5 . . .',
    'C5 D5 E5 F5 A5 . C6 . F6 . . . . . . .',
    'E6 C6 A5 F5 C6 A5 F5 C5 F5 . . . - . . .'
  );
  return {
    bpm: 144,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.16, vibrato: 0.3 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 . 2 . 0+ . 2 . 1 . 0+ . 2 . 1+ .', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . 8 . R . 5 . . . 8 . 5 .') },
    drums: { steps: drumLoop('K . H . S . H K K . H . S . S H', 16, 'K . S . S . S S K S S S S S S S'), gain: 0.065 },
  };
}

/**
 * R-18 Rieles del Expreso: "Vapor de las Cumbres", sol mayor a 132 bpm. El
 * gancho es el silbato del tren: dos notas largas que bajan (re-si) antes de
 * cada frase. La batería hace el traqueteo de las ruedas (bombo, chasquido y
 * dos charles), el bajo va y viene como las bielas y el arpegio, como el
 * pistón de la locomotora.
 */
function railwaySong(): Song {
  const ch = ['G', 'G', 'C', 'G', 'Em', 'C', 'D', 'D', 'G', 'G', 'C', 'A7', 'D', 'Bm', 'C', 'G'];
  const lead = bars(
    'D6 . . . B5 . . . - . G5 . A5 . B5 .',
    'D6 . B5 . G5 . B5 . D6 . . . - . . .',
    'E6 . . . C6 . . . - . E5 . G5 . C6 .',
    'B5 . A5 . G5 . A5 . B5 . . . - . . .',
    'G5 . B5 . E6 . . . D6 . B5 . G5 . . .',
    'E5 . G5 . C6 . . . B5 . A5 . G5 . . .',
    'F#5 . A5 . D6 . . . C6 . A5 . F#5 . . .',
    'A5 . . . D6 . . . F#5 G5 A5 B5 C6 . . .',
    'D6 . . . B5 . . . - . G5 . A5 . B5 .',
    'D6 . B5 . G6 . . . F#6 . E6 . D6 . . .',
    'E6 . . . G6 . E6 . C6 . . . E6 . . .',
    'C#6 . . . E6 . C#6 . A5 . G5 . A5 . . .',
    'D6 . . . F#6 . D6 . A5 . F#5 . A5 . . .',
    'B5 . . . D6 . B5 . F#5 . D5 . F#5 . . .',
    'E6 . D6 . C6 . E6 . D6 . C6 . A5 . F#5 .',
    'G5 . B5 . D6 . G6 . . . - . . . . .'
  );
  return {
    bpm: 132,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.16, vibrato: 0.4 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.06 }, steps: arp(ch, '0 . 1 . 2 . 1 . 0 . 1 . 2 . 1 .', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . 5 . R . 5 . R . 5 . 8 . 5 .') },
    drums: { steps: drumLoop('K . H H S . H H K . H H S . H H', 16, 'K . S S K . S S K S S S S S S S'), gain: 0.06 },
  };
}

/**
 * R-19 Puerto de Mareas: "Marea de Luna", re menor a 112 bpm. Una saloma de
 * puerto que se mece: la melodía, el arpegio y el bajo agrupan cada compás en
 * 3+3+2 como las olas contra el muelle, y la segunda mitad sube a fa mayor
 * como la marea alta antes de volver a re menor.
 */
function tidesSong(): Song {
  const ch = ['Dm', 'Dm', 'C', 'C', 'Dm', 'Dm', 'A7', 'A7', 'F', 'C', 'Dm', 'Am', 'A#', 'C', 'A7', 'Dm'];
  const lead = bars(
    'A4 . . D5 . . F5 . E5 . . D5 . . C5 .',
    'D5 . . . A4 . . . D5 . . F5 . . A5 .',
    'G5 . . E5 . . C5 . E5 . . G5 . . C6 .',
    'B5 . . . G5 . . . E5 . . . - . . .',
    'A5 . . F5 . . D5 . F5 . . A5 . . D6 .',
    'C6 . . A5 . . F5 . D5 . . . . . . .',
    'C#5 . . E5 . . A5 . G5 . . E5 . . C#5 .',
    'E5 . . . A4 . . . - . . . . . . .',
    'C5 . . F5 . . A5 . C6 . . A5 . . F5 .',
    'G5 . . . E5 . . . C5 . . E5 . . G5 .',
    'F5 . . D5 . . A4 . D5 . . F5 . . A5 .',
    'E5 . . . C5 . . . A4 . . . - . . .',
    'D5 . . F5 . . A#5 . D6 . . A#5 . . F5 .',
    'E5 . . G5 . . C6 . E6 . . C6 . . G5 .',
    'A5 . . G5 . . E5 . C#5 . . E5 . . G5 .',
    'F5 . . E5 . . D5 . . . . . - . . .'
  );
  return {
    bpm: 112,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.17, vibrato: 0.45, vibratoRate: 4.5 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 . . 1 . . 2 . 0+ . . 2 . . 1 .', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . 5 . . 8 . R . . 5 . . 3 .') },
    drums: { steps: drumLoop('K . . H . . S . K . . H . . S H', 16, 'K . . S . . S . K S S S S S S S'), gain: 0.06 },
  };
}

/**
 * R-20 Bosque de las Estaciones: "Rueda del Año", sol mayor a 116 bpm. Cada
 * cuatro compases es una estación: la primavera salta en sol mayor, el verano
 * se abre en do con acordes de séptima mayor, el otoño cae a mi menor con
 * notas que bajan como hojas y el invierno se queda quieto, con notas largas
 * y un arpegio de campanitas, antes de volver a empezar.
 */
function seasonsSong(): Song {
  const ch = ['G', 'D', 'Em', 'C', 'Cmaj7', 'G', 'Am', 'D', 'Em', 'Bm', 'C', 'D', 'Em', 'Cmaj7', 'Am', 'D'];
  const lead = bars(
    'G4 . B4 . D5 . G5 . F#5 . D5 . B4 . D5 .',
    'A4 . . F#4 . A4 D5 . C5 . B4 . A4 . . .',
    'B4 . E5 . G5 . E5 . F#5 . G5 . B5 . G5 .',
    'E5 . . C5 . E5 G5 . C6 . . . - . . .',
    'E5 . . . G5 . . . B5 . . . A5 . G5 .',
    'D5 . . . G5 . B5 . D6 . . . B5 . . .',
    'C6 . A5 . E5 . A5 . C6 . B5 . A5 . . .',
    'F#5 . . . A5 . . . D6 . . . - . . .',
    'B5 . A5 . G5 . F#5 . E5 . . . B4 . . .',
    'D5 . C#5 . B4 . A4 . F#4 . . . - . . .',
    'G4 . A4 . B4 . C5 . E5 . D5 . C5 . . .',
    'B4 . . . A4 . . . F#4 . . . - . . .',
    'E5 . . . . . . . B4 . . . . . . .',
    'G5 . . . . . . . E5 . . . . . . .',
    'C5 . . . E5 . . . A5 . . . . . . .',
    'F#5 . . . . . . . D5 . . . - . . .'
  );
  return {
    bpm: 116,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.16 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '0 1 2 1 0+ 2 1 2 0 1 2 1 0+ 2 1 2', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . 5 . . R . 8 . . 5 . . 3 .') },
    drums: { steps: drumLoop('K . H . S . H . K . H K S . H .', 16, 'K . H . S . H . K S . S S S S S'), gain: 0.06 },
  };
}

/**
 * R-21 Snow Globe Village: "Snow Globe Waltz", F major at 152 bpm in 3/4 (bars
 * of 12 steps). A music-box melody that sways up and down like a globe tipped
 * left and right, a twinkling arpeggio, an oom-pah-pah bass and sleigh bells.
 */
function globeSong(): Song {
  const W = 12;
  const ch = ['F', 'Dm', 'Gm', 'C7', 'F', 'Am', 'A#', 'C', 'Dm', 'A7', 'Dm', 'F', 'A#', 'C7', 'F', 'F'];
  const lead = barsOf(
    W,
    'C5 . . . F5 . . . A5 . . .',
    'A5 . . . G5 . F5 . D5 . . .',
    'G4 . . . A#4 . . . D5 . . .',
    'E5 . . . . . . . - . . .',
    'C5 . . . F5 . . . A5 . . .',
    'C6 . . . A5 . . . E5 . . .',
    'F5 . . . D5 . . . A#4 . . .',
    'C5 . . . . . . . - . . .',
    'D5 . . . F5 . . . A5 . . .',
    'G5 . . . E5 . . . C#5 . . .',
    'D5 . E5 . F5 . A5 . D6 . . .',
    'C6 . . . A5 . . . F5 . . .',
    'D6 . . . A#5 . . . F5 . . .',
    'E5 . . . G5 . . . A#5 . . .',
    'A5 . . . . . G5 . F5 . . .',
    'F5 . . . . . . . - . . .'
  );
  return {
    bpm: 152,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.15, echo: 0.35 }, steps: lead },
    harmony: { inst: ARP_ECHO, steps: arp(ch, '. . . . 0+ . 2 . 1+ . 2 .', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . . . . . 5 . . .', 2, W) },
    drums: { steps: drumLoop('K . . . H . H . H . H .', 16, 'K . . . S . S . S S S S'), gain: 0.05 },
  };
}

/**
 * R-22 Bamboo Peaks: "Mist on the Terraces", A minor pentatonic at 92 bpm. A
 * breathy flute melody that climbs step by step like a growing stalk, a koto
 * that plucks the chords with a long echo, a deep slow bass and a wood block.
 */
function bambooSong(): Song {
  const ch = ['Am', 'G', 'F', 'G', 'Am', 'C', 'F', 'Em', 'C', 'G', 'F', 'Am', 'F', 'C', 'G', 'Am'];
  const lead = bars(
    'A4 . . . C5 . D5 . E5 . . . . . - .',
    'G5 . E5 . D5 . . . C5 . D5 . E5 . . .',
    'A5 . . . G5 . E5 . D5 . . . C5 . . .',
    'D5 . . . . . . . - . . . E5 . G5 .',
    'A5 . . . C6 . . . A5 . G5 . E5 . . .',
    'G5 . . . E5 . . . D5 . E5 . G5 . . .',
    'A5 . G5 . E5 . D5 . C5 . . . D5 . . .',
    'E5 . . . . . . . - . . . - . . .',
    'E5 . G5 . A5 . . . C6 . . . D6 . . .',
    'E6 . . . D6 . C6 . A5 . . . G5 . . .',
    'D6 . . . C6 . A5 . G5 . A5 . C6 . . .',
    'A5 . . . . . . . - . . . A5 . C6 .',
    'D6 . . . C6 . . . A5 . . . G5 . E5 .',
    'G5 . . . E5 . D5 . E5 . . . G5 . A5 .',
    'C6 . . . A5 . G5 . E5 . D5 . C5 . D5 .',
    'A4 . . . . . . . - . . . - . . .'
  );
  return {
    bpm: 92,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.15, vibrato: 0.45, vibratoRate: 5, echo: 0.4 }, steps: lead },
    harmony: { inst: { ...ARP_ECHO, gain: 0.08, echo: 0.5 }, steps: arp(ch, '0 . 1 . 2 . 0+ . 2 . 1 . 0+ . 2 .', 4) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . . . 5 . . . . . . .') },
    drums: { steps: drumLoop('K . . . . . H . . . K . H . . .', 16, 'K . . . H . H . K . H . S . S S'), gain: 0.05 },
  };
}

/**
 * R-23 Haunted Manor: "Midnight Waltz", D minor in 3/4 at 132 bpm. A
 * wavering theremin-like lead over a creaky harpsichord that plucks the
 * chords, a walking bass and the soft tick of a grandfather clock.
 */
function manorSong(): Song {
  const W = 12;
  const ch = ['Dm', 'A7', 'Dm', 'Gm', 'Dm', 'A#', 'Gm', 'A7', 'Dm', 'Gm', 'C', 'F', 'A#', 'Gm', 'A7', 'Dm'];
  const lead = barsOf(
    W,
    'D5 . . . F5 . . . A5 . . .',
    'C#5 . . . E5 . . . G5 . . .',
    'F5 . . . E5 . D5 . A4 . . .',
    'A#4 . . . . . . . - . . .',
    'D5 . . . F5 . . . A5 . . .',
    'D6 . . . C6 . A#5 . F5 . . .',
    'G5 . A5 . A#5 . . . D5 . . .',
    'C#5 . . . . . . . - . . .',
    'A5 . . . D6 . . . F6 . . .',
    'E6 . . . D6 . . . A#5 . . .',
    'C6 . . . G5 . . . E5 . . .',
    'F5 . . . . . . . - . . .',
    'D6 . . . A#5 . . . F5 . . .',
    'G5 . . . A#5 . . . D6 . . .',
    'C#6 . . . A5 . . . G5 . E5 .',
    'D5 . . . . . . . - . . .'
  );
  return {
    bpm: 132,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.14, vibrato: 0.8, vibratoRate: 6, echo: 0.45 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.07 }, steps: arp(ch, '. . . . 0 1 2 . 0 1 2 .', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . . . . . 5 . . .', 2, W) },
    drums: { steps: drumLoop('K . . . H . . . H . . .', 16, 'K . . . H . H . S . S S'), gain: 0.04 },
  };
}

/**
 * R-24 Temple of Ages: "Sands of the Ages", E Phrygian dominant at 112 bpm.
 * A reedy lead that winds over the old scale (with its raised G#), a plucked
 * lute that arpeggiates the chords, a droning bass and a hand-drum rhythm.
 */
function templeSong(): Song {
  const ch = ['E', 'F', 'E', 'Dm', 'E', 'F', 'G', 'E', 'Am', 'G', 'F', 'E', 'Am', 'Dm', 'F', 'E'];
  const lead = bars(
    'E5 . . . F5 . G#5 . A5 . . . G#5 . F5 .',
    'F5 . . . . . E5 . D5 . . . E5 . F5 .',
    'G#5 . . . A5 . B5 . C6 . B5 . A5 . G#5 .',
    'A5 . . . . . . . - . . . F5 . G#5 .',
    'B5 . . . C6 . B5 . A5 . . . G#5 . . .',
    'A5 . G#5 . F5 . . . E5 . F5 . G#5 . . .',
    'B5 . . . D6 . . . C6 . B5 . A5 . B5 .',
    'G#5 . . . . . . . - . . . E5 . F5 .',
    'A5 . . . C6 . . . E6 . . . D6 . C6 .',
    'B5 . . . . . A5 . G#5 . . . A5 . B5 .',
    'C6 . . . B5 . A5 . F5 . . . G#5 . A5 .',
    'G#5 . . . . . . . - . . . E5 . G#5 .',
    'A5 . . . E6 . . . C6 . . . A5 . . .',
    'F5 . . . A5 . . . D6 . C6 . B5 . A5 .',
    'G#5 . A5 . B5 . C6 . B5 . A5 . G#5 . F5 .',
    'E5 . . . . . . . - . . . - . . .'
  );
  return {
    bpm: 112,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.16, vibrato: 0.55, vibratoRate: 6.5, echo: 0.25 }, steps: lead },
    harmony: { inst: { ...ARP_ECHO, gain: 0.075 }, steps: arp(ch, '0 . 1 . 2 . 1 . 0 . 1 . 2 . 0+ .', 4) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . R . . . . . 5 . . .') },
    drums: { steps: drumLoop('K . . H . H K . . H . . K . H .', 16, 'K . . H . H K . S . S . K S S S'), gain: 0.055 },
  };
}

/**
 * R-25 Pastel Reverie: "Afternoon Nap", F Lydian at 92 bpm. A soft, wobbly
 * lead with a long echo drifts over a music-box arpeggio; the raised B of the
 * Lydian scale keeps every phrase a little bit unresolved, like a daydream.
 * A slow bass and the gentlest kick-and-hat underneath.
 */
function reverieSong(): Song {
  const ch = ['Fmaj7', 'G', 'Fmaj7', 'G', 'Am', 'G', 'Fmaj7', 'Cmaj7', 'Dm', 'G', 'Em', 'Am', 'Fmaj7', 'G', 'Cmaj7', 'Cmaj7'];
  const lead = bars(
    'A5 . . . C6 . . . E6 . . . D6 . C6 .',
    'B5 . . . . . . . D6 . . . B5 . G5 .',
    'A5 . . . F5 . . . C6 . . . E6 . . .',
    'D6 . . . . . B5 . . . . . - . . .',
    'C6 . . . A5 . E5 . A5 . . . B5 . C6 .',
    'D6 . . . B5 . G5 . D5 . . . G5 . A5 .',
    'A5 . . . . . G5 . F5 . . . E5 . F5 .',
    'G5 . . . . . . . - . . . E5 . G5 .',
    'F5 . . . A5 . . . D6 . . . C6 . A5 .',
    'B5 . . . . . . . G5 . . . B5 . D6 .',
    'E6 . . . D6 . B5 . G5 . . . E5 . G5 .',
    'A5 . . . . . . . - . . . C6 . E6 .',
    'F6 . . . E6 . C6 . A5 . . . C6 . E6 .',
    'D6 . . . B5 . . . G5 . . . A5 . B5 .',
    'C6 . . . . . . . E6 . . . G6 . . .',
    'E6 . . . . . . . - . . . - . . .'
  );
  return {
    bpm: 92,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.13, vibrato: 0.6, vibratoRate: 4, echo: 0.5 }, steps: lead },
    harmony: { inst: { ...ARP_ECHO, gain: 0.065 }, steps: arp(ch, '0 . 2 . 1+ . 2 . 0+ . 2 . 1+ . 2 .', 4) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . . . . . 5 . . . . . . .') },
    drums: { steps: drumLoop('K . . . H . . . K . . . H . . .', 16, 'K . . . H . . . K . H . S . H .'), gain: 0.035 },
  };
}

/**
 * R-26 Humming Halls: "Fluorescent Hum", D minor at 84 bpm. A thin, nasal
 * drone hums under everything like the lights; a buzzing square bass pulses
 * on every eighth. The lonely lead keeps losing its place: the same little
 * phrase comes back again and again, like a hallway you've walked before,
 * until it finally finds a way out (and loops back to the start).
 */
function hallsSong(): Song {
  const ch = ['Dm', 'Dm', 'A#maj7', 'A#maj7', 'Gm', 'Gm', 'A', 'A', 'Dm', 'Dm', 'A#maj7', 'Gm', 'Dm', 'Em', 'A', 'A'];
  const lead = bars(
    'D5 . . . . . . . F5 . . . E5 . . .',
    'D5 . . . . . . . - . . . . . . .',
    'D5 . . . . . . . F5 . . . E5 . . .',
    'D5 . . . . . A4 . - . . . . . . .',
    'G4 . . . A#4 . . . D5 . . . C5 . A#4 .',
    'A4 . . . . . . . - . . . G4 . A4 .',
    'C#5 . . . E5 . . . A5 . . . G5 . E5 .',
    'C#5 . . . . . . . - . . . . . . .',
    'D5 . . . . . . . F5 . . . E5 . . .',
    'D5 . . . . . . . F5 . . . E5 . . .',
    'D5 . . . . . . . F5 . . . E5 . . .',
    'D5 . . . G5 . . . A#4 . . . A4 . . .',
    'A5 . . . . . . . G5 . F5 . E5 . . .',
    'G5 . . . . . . . - . . . E5 . F5 .',
    'E5 . . . . . . . C#5 . . . A4 . . .',
    'A4 . . . . . . . - . . . . . . .'
  );
  return {
    bpm: 84,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, duty: 0.25, gain: 0.13, vibrato: 0.15, vibratoRate: 6, echo: 0.35 }, steps: lead },
    harmony: { inst: { ...PAD, duty: 0.125, gain: 0.05 }, steps: arp(ch, '0 . . . . . . . 2 . . . . . . .', 3) },
    bass: { inst: { ...BASS, duty: 0.5, gain: 0.15 }, steps: bassLine(ch, 'R . R . R . R . R . R . 5 . R .') },
    drums: { steps: drumLoop('K . . . . . . . . . H . . . . .', 16, 'K . . . . . . . K . H . . . H .'), gain: 0.03 },
  };
}

/**
 * 3.54 The strange places of R-25 and R-26: "You Have Been Here Before". A
 * music box winding down at 58 bpm over two chords that never agree (C major
 * seventh and G sharp major seventh). The tune bends out of pitch, stops in
 * the middle of a phrase and starts again as if nobody had noticed; under it
 * there is only a slow, deep breath of bass.
 */
function liminalSong(): Song {
  const ch = ['Cmaj7', 'G#maj7', 'Cmaj7', 'G#maj7', 'Am', 'Fm', 'Cmaj7', 'Cmaj7'];
  const lead = bars(
    'E5 . . . G5 . . . B5 . . . . . . .',
    'D#5 . . . G5 . . . . . . . - . . .',
    'E5 . . . G5 . . . B5 . . . C6 . . .',
    'G5 . . . . . . . - . . . . . . .',
    'C6 . . . B5 . . . A5 . . . E5 . . .',
    'G#5 . . . . . . . F5 . . . . . . .',
    'E5 . . . G5 . . . - . . . . . . .',
    '- . . . . . . . B5 . . . . . - .'
  );
  return {
    bpm: 58,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, duty: 0.125, gain: 0.12, attack: 0.002, decay: 0.5, sustain: 0.25, release: 0.4, vibrato: 0.9, vibratoRate: 1.3, echo: 0.6 }, steps: lead },
    harmony: { inst: { ...PAD, gain: 0.05, vibrato: 0.5, vibratoRate: 0.7 }, steps: arp(ch, '0 . . . . . . . 1 . . . . . . .', 3) },
    bass: { inst: { ...BASS_LONG, gain: 0.22 }, steps: bassLine(ch, 'R . . . . . . . . . . . - . . .') },
    drums: { steps: drumLoop('. . . . . . . . . . . . . . . .', 8, 'K . . . . . . . . . . . . . . .'), gain: 0.02 },
  };
}

/**
 * R-27 Corrupted Cartridge: "Bitrot Waltz", E minor in 3/4 at 144 bpm. A
 * thin chiptune waltz played off a dusty cartridge: the lead wobbles out of
 * tune and bends into its notes, it skips (a note stutters, a bar gets stuck
 * on one pitch and drops out) and the drums glitch on every eighth bar,
 * while the arpeggio and the bass keep the waltz going as if nothing
 * happened.
 */
function cartridgeSong(): Song {
  const W = 12;
  const ch = ['Em', 'Em', 'C', 'D', 'Em', 'Am', 'B7', 'B7', 'Em', 'Em', 'C', 'D', 'G', 'Am', 'B7', 'Em'];
  const lead = barsOf(
    W,
    'E5 . . . G5 . . . B5 . . .',
    'B5 . A5 . G5 . . . F#5 . . .',
    'E5 . . . G5 . . . C6 . . .',
    'B5 . . . A5 . . . F#5 . . .',
    'E5 . . . G5 . . . B5 . . .',
    'C6 . B5 . A5 . . . E5 . . .',
    'D#5 . . . F#5 . . . A5 . . .',
    'B5 . B5 B5 B5 . - . . . . .',
    'E5 . . . G5 . . . B5 . . .',
    'B5 . B5 . B5 . B5 . - . . .',
    'C6 . . . E6 . . . G5 . . .',
    'F#5 . . . A5 . . . D6 . . .',
    'B5 . . . D6 . . . G5 . . .',
    'A5 . . . C6 . . . E5 . E5 .',
    'D#5 . F#5 . A5 . . . B5 . . .',
    'E5 . . . . . . . - . . .'
  );
  return {
    bpm: 144,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.14, vibrato: 0.45, vibratoRate: 2.3, slide: 0.5, echo: 0.25 }, steps: lead },
    harmony: { inst: { ...ARP, duty: 0.25, gain: 0.065 }, steps: arp(ch, '. . . . 0 1 2 . 0 1 2 .', 4, W) },
    bass: { inst: { ...BASS, duty: 0.25, gain: 0.16 }, steps: bassLine(ch, 'R . . . . . . . 5 . . .', 2, W) },
    drums: { steps: drumLoop('K . . . H . . . H . . .', 16, 'K . K K S . . . S S . S'), gain: 0.04 },
  };
}

/**
 * R-30 Flipper Heights: "Extra Ball", E minor at 152 bpm. A fast, bright
 * chiptune: rolling arpeggios that never stop, a punchy octave bass, a
 * lead that bounces around the chords like a ball off the bumpers and,
 * every sixteen bars, a little rising jackpot fanfare (B, E, G, B).
 */
function flipperSong(): Song {
  const ch = ['Em', 'Em', 'C', 'D', 'Em', 'Em', 'C', 'B7', 'Am', 'Am', 'Em', 'Em', 'C', 'D', 'Em', 'Em'];
  const lead = bars(
    'E5 . G5 . B5 . E6 . D6 . B5 . G5 . A5 .',
    'B5 . . . G5 . E5 . F#5 . G5 . A5 . . .',
    'G5 . E5 . C5 . E5 . G5 . C6 . B5 . G5 .',
    'A5 . F#5 . D5 . F#5 . A5 . . . - . . .',
    'E5 . G5 . B5 . E6 . G6 . E6 . B5 . G5 .',
    'F#6 . E6 . D6 . B5 . E6 . . . - . . .',
    'C6 . B5 . A5 . G5 . E5 . G5 . C6 . E6 .',
    'D#6 . B5 . F#5 . A5 . B5 . . . - . . .',
    'A5 . C6 . E6 . C6 . A5 . E5 . A5 . C6 .',
    'B5 . A5 . G5 . E5 . A5 . . . - . . .',
    'G5 . B5 . E6 . B5 . G5 . E5 . G5 . B5 .',
    'E6 . . . D6 . . . B5 . . . - . . .',
    'C6 . E6 . G6 . E6 . C6 . G5 . E5 . G5 .',
    'D6 . F#6 . A6 . F#6 . D6 . A5 . F#5 . A5 .',
    'B5 B5 B5 . E6 . . . G6 . . . B6 . . .',
    'E6 . . . . . . . - . B5 . E6 . - .'
  );
  return {
    bpm: 152,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, duty: 0.25, gain: 0.13, vibrato: 0.3, vibratoRate: 7, slide: 0.15 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.065 }, steps: arp(ch, '0 1 2 1+ 0+ 2 1 2 0 1 2 1+ 0+ 2 1 2', 4) },
    bass: { inst: { ...BASS, gain: 0.3 }, steps: bassLine(ch, 'R . R 8 R . 5 . R . R 8 5 . b7 .', 2) },
    drums: { steps: drumLoop('K . H . S . H K K . H . S . H H', 16, 'K . S . S . S S K S S S S S S S'), gain: 0.12 },
  };
}

/**
 * R-29 Bounce Fair: "Air Pump Polka", G major at 116 bpm in 2/4. A bouncy
 * fairground polka: an oompah bass that thumps the root and the fifth, chord
 * stabs on the off-beats, a whistling lead that skips up and down the
 * chords, and a snare on every "pah".
 */
function fairSong(): Song {
  const W = 8;
  const ch = ['G', 'G', 'D7', 'G', 'G', 'G', 'D7', 'G', 'C', 'C', 'G', 'G', 'D7', 'D7', 'G', 'G'];
  const lead = barsOf(
    W,
    'D5 . G5 . B5 . G5 .',
    'D6 . . . B5 . G5 .',
    'A5 . F#5 . D5 . F#5 .',
    'B5 . G5 . - . D5 .',
    'G5 . B5 . D6 . B5 .',
    'E6 . D6 . B5 . G5 .',
    'A5 . C6 . F#5 . A5 .',
    'G5 . . . - . . .',
    'E5 . G5 . C6 . G5 .',
    'E6 . . . C6 . G5 .',
    'D5 . G5 . B5 . D6 .',
    'B5 . . . G5 . - .',
    'A5 . F#5 . A5 . C6 .',
    'B5 . A5 . F#5 . D5 .',
    'G5 . D5 . B4 . D5 .',
    'G5 . . . - . . .'
  );
  return {
    bpm: 116,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, duty: 0.5, gain: 0.13, vibrato: 0.5, vibratoRate: 6.5, slide: 0.25, release: 0.08 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.07 }, steps: arp(ch, '. . 1 . . . 2 .', 4, W) },
    bass: { inst: { ...BASS, gain: 0.3 }, steps: bassLine(ch, 'R . - . 5 . - .', 2, W) },
    drums: { steps: drumLoop('K . S . K . S .', 16, 'K . S . S S S S'), gain: 0.09 },
  };
}

/**
 * R-28 Dusk Plaza: "Plaza at Dusk", F major at 84 bpm. Slow lo-fi elevator
 * music for an empty mall at sunset: lazy seventh chords that drift down a
 * step at a time, a soft, sliding lead with a long echo like a pager chime
 * in a big atrium, a lazy walking bass and brushed drums that never hurry.
 */
function plazaSong(): Song {
  const W = 16;
  const ch = ['Fmaj7', 'Em7', 'Dm7', 'Cmaj7', 'A#maj7', 'Am7', 'Gm7', 'C7', 'Fmaj7', 'Em7', 'Dm7', 'Cmaj7', 'A#maj7', 'Am7', 'Gm7', 'C7'];
  const lead = barsOf(
    W,
    'A5 . . . . . G5 . E5 . . . . . . .',
    'G5 . . . . . E5 . D5 . . . . . . .',
    'F5 . . . A5 . . . C6 . . . . . A5 .',
    'G5 . . . . . . . . . . . - . . .',
    'D5 . . . F5 . . . A5 . . . . . C6 .',
    'C6 . . . . . A5 . G5 . . . . . . .',
    'A#5 . . . A5 . . . G5 . . . F5 . . .',
    'E5 . . . . . . . . . . . - . . .',
    'C6 . . . . . A5 . . . C6 . E6 . . .',
    'D6 . . . . . B5 . G5 . . . . . . .',
    'C6 . . . A5 . . . F5 . . . . . A5 .',
    'G5 . . . E5 . . . . . . . - . . .',
    'F5 . . . . . D5 . A#5 . . . . . A5 .',
    'G5 . . . . . E5 . C6 . . . . . . .',
    'A#5 . A5 . G5 . . . D5 . . . E5 . . .',
    'F5 . . . . . . . . . . . - . . .'
  );
  return {
    bpm: 84,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.13, vibrato: 0.4, vibratoRate: 3.2, slide: 0.35, echo: 0.5 }, steps: lead },
    harmony: { inst: { ...PAD, gain: 0.05 }, steps: arp(ch, '0 . . . 1 . . . 2 . . . 3 . . .', 4, W) },
    bass: { inst: { ...BASS_LONG, gain: 0.24 }, steps: bassLine(ch, 'R . . . . . . . 5 . . . 3 . . .', 2, W) },
    drums: { steps: drumLoop('K . . . H . . . S . . H . . H .', 16, 'K . . K H . . . S . S . S S . .'), gain: 0.035 },
  };
}

/**
 * R-31 Windmill Highlands: "Over the Windmill Hills", a jig in D major (6/8)
 * at 140 bpm. A whistling tin flute skips over a bouncy accordion that
 * pumps the chords, the bass turns like the sails of a windmill and a
 * bodhran keeps the lilt.
 */
function highlandsSong(): Song {
  const W = 12;
  const ch = ['D', 'G', 'D', 'A', 'D', 'G', 'A', 'D', 'Bm', 'G', 'D', 'A', 'G', 'D', 'A', 'D'];
  const lead = barsOf(
    W,
    'A4 . D5 . F#5 . A5 . F#5 . D5 .',
    'B4 . D5 . G5 . B5 . A5 . G5 .',
    'F#5 . A5 . D6 . A5 . F#5 . D5 .',
    'E5 . . . C#5 . E5 . A5 . . .',
    'A4 . D5 . F#5 . A5 . B5 . A5 .',
    'G5 . B5 . D6 . B5 . G5 . B4 .',
    'A5 . G5 . F#5 . E5 . C#5 . E5 .',
    'D5 . . . . . - . . . . .',
    'F#5 . B5 . D6 . F#6 . D6 . B5 .',
    'G5 . B5 . D6 . G6 . D6 . B5 .',
    'A5 . F#5 . D5 . F#5 . A5 . D6 .',
    'C#6 . . . A5 . E5 . . . A5 .',
    'B5 . A5 . G5 . D5 . G5 . B5 .',
    'A5 . F#5 . D5 . F#5 . A5 . F#5 .',
    'E5 . G5 . A5 . C#6 . B5 . A5 .',
    'D6 . . . A5 . D5 . . . - .'
  );
  return {
    bpm: 140,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.15, vibrato: 0.4, vibratoRate: 6, slide: 0.3 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.07, duty: 0.25 }, steps: arp(ch, '0 . 1 2 . 1 0 . 1 2 . 1', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . . . 5 . . . . .', 2, W) },
    drums: { steps: drumLoop('K . . H . . K . . H . .', 16, 'K . . H . . K . S . S S'), gain: 0.05 },
  };
}

/**
 * R-32 Shadow Playhouse: "Waltz of the Strings", a music-box waltz in A
 * minor (3/4) at 150 bpm. A celesta-like lead turns slow circles over a
 * creaky barrel-organ oom-pah-pah, and the bass steps down like a curtain
 * coming in.
 */
function theaterSong(): Song {
  const W = 12;
  const ch = ['Am', 'E', 'Am', 'Dm', 'G', 'C', 'F', 'E', 'Am', 'E', 'Am', 'Dm', 'F', 'E', 'Am', 'Am'];
  const lead = barsOf(
    W,
    'E5 . . . A5 . . . C6 . . .',
    'B5 . . . G#5 . . . E5 . . .',
    'A5 . . . C6 . . . E6 . . .',
    'D6 . . . . . C6 . B5 . A5 .',
    'B5 . . . D6 . . . G5 . . .',
    'C6 . . . E6 . . . G6 . . .',
    'F6 . . . E6 . D6 . C6 . A5 .',
    'B5 . . . . . - . . . . .',
    'E5 . A5 . C6 . E6 . . . D6 .',
    'D6 . . . B5 . . . G#5 . . .',
    'C6 . . . B5 . A5 . E5 . . .',
    'F5 . A5 . D6 . F6 . . . E6 .',
    'D6 . . . C6 . . . A5 . . .',
    'G#5 . . . B5 . . . E6 . . .',
    'A5 . . . . . E5 . A5 . C6 .',
    'A5 . . . . . - . . . . .'
  );
  return {
    bpm: 150,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.13, vibrato: 0.2, echo: 0.35 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.06, duty: 0.5 }, steps: arp(ch, '. . . . 1 . . . 2 . . .', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . . . . . . . . .', 2, W) },
    drums: { steps: drumLoop('K . . . H . . . H . . .', 16), gain: 0.035 },
  };
}

/**
 * R-33 Gearwork Foundry: "Anvil Shuffle", a swung industrial shuffle in D
 * minor at 116 bpm. A puffing tuba bass walks under stabbing chords, the
 * snare hits like an anvil on the off-beats and a factory whistle lead
 * blows its tune.
 */
function foundrySong(): Song {
  const W = 16;
  const ch = ['Dm', 'Dm', 'Gm', 'A', 'Dm', 'F', 'Gm', 'A', 'Bb', 'F', 'Gm', 'Dm', 'Bb', 'A', 'Dm', 'A'];
  const lead = barsOf(
    W,
    'D5 . . F5 . . A5 . . . G5 . F5 . E5 .',
    'D5 . . . . . - . A4 . . D5 . . F5 .',
    'G5 . . A#5 . . D6 . . . C6 . A#5 . A5 .',
    'A5 . . . C#5 . . . E5 . . . A5 . . .',
    'D5 . . F5 . . A5 . . . D6 . C6 . A5 .',
    'C6 . . . A5 . . . F5 . . . A5 . . .',
    'A#5 . . A5 . . G5 . . . D5 . E5 . F5 .',
    'E5 . . . . . - . C#5 . . . E5 . . .',
    'F5 . . D5 . . A#4 . . . D5 . F5 . A#5 .',
    'A5 . . . F5 . . . C5 . . . F5 . . .',
    'G5 . . A#5 . . D6 . . . A#5 . G5 . D5 .',
    'F5 . . . D5 . . . A4 . . . D5 . . .',
    'D6 . . A#5 . . F5 . . . A#5 . D6 . F6 .',
    'E6 . . . C#6 . . . A5 . . . E5 . . .',
    'D5 . . F5 . . A5 . . . F5 . E5 . D5 .',
    'C#5 . . . E5 . . . A5 . . . - . . .'
  );
  return {
    bpm: 116,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.14, duty: 0.5, vibrato: 0.3, slide: 0.25 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.07, duty: 0.25 }, steps: arp(ch, '. . . . 0 . 1 . . . . . 0 . 1 .', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . 5 . . . 8 . . . 5 . . .', 2, W) },
    drums: { steps: drumLoop('K . . . S . . H K . K . S . H .', 16, 'K . K . S . S . K K . . S S S S'), gain: 0.06 },
  };
}

/**
 * R-34 Boomerang Savanna: "Sun on the Grass", a warm rolling groove in F at
 * 108 bpm. A kalimba-like lead plays a call-and-answer tune over a marimba
 * bass, and the hand drums talk back and forth.
 */
function savannaSong(): Song {
  const W = 16;
  const ch = ['F', 'Bb', 'C', 'F', 'Dm', 'Bb', 'C', 'C', 'F', 'Bb', 'Gm', 'C', 'Dm', 'Bb', 'C', 'F'];
  const lead = barsOf(
    W,
    'A5 . C6 . F5 . . . A5 . G5 . F5 . . .',
    'D6 . . . Bb5 . D6 . F6 . . . D6 . . .',
    'E6 . . . C6 . G5 . E5 . . . G5 . . .',
    'F5 . A5 . C6 . . . A5 . . . - . . .',
    'D5 . F5 . A5 . . . D6 . C6 . A5 . . .',
    'Bb5 . . . F5 . . . D5 . F5 . Bb5 . . .',
    'C6 . . . G5 . E5 . C5 . E5 . G5 . . .',
    'E5 . G5 . C6 . . . - . . . G5 . . .',
    'A5 . C6 . F6 . . . C6 . A5 . F5 . . .',
    'F5 . Bb5 . D6 . . . F6 . D6 . Bb5 . . .',
    'G5 . Bb5 . D6 . . . Bb5 . G5 . D5 . . .',
    'E5 . G5 . C6 . . . E6 . . . C6 . . .',
    'D6 . . . A5 . F5 . D5 . F5 . A5 . . .',
    'Bb5 . D6 . F6 . . . D6 . Bb5 . F5 . . .',
    'G5 . . . C6 . E6 . G6 . E6 . C6 . . .',
    'F6 . . . C6 . A5 . F5 . . . - . . .'
  );
  return {
    bpm: 108,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.14, duty: 0.25, vibrato: 0.1 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.06, duty: 0.125 }, steps: arp(ch, '0 . . 1 . . 2 . 1 . . 0 . . 2 .', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . R . . 5 . . . R . 5 . . .', 2, W) },
    drums: { steps: drumLoop('K . H . . H K . H . K H . H . .', 16, 'K . H H K H H . K H . H K K H H'), gain: 0.05 },
  };
}

/**
 * R-35 Honeycomb Apiary: "Golden Comb Rag", a cheerful sunlit ragtime in G at
 * 116 bpm. A syncopated square lead hops from cell to cell over a walking bass
 * and crisp off-beat honeycomb chords.
 */
function apiarySong(): Song {
  const W = 16;
  const ch = ['G', 'D', 'Em', 'C', 'G', 'D7', 'C', 'D', 'G', 'Bm', 'C', 'G', 'Am', 'D', 'C', 'G'];
  const lead = barsOf(
    W,
    'B4 . D5 . G5 . . B5 . A5 . G5 . D5 . .',
    'F#5 . A5 . D6 . . C6 . A5 . F#5 . D5 . .',
    'E5 . G5 . B5 . . G5 . E5 . B4 . E5 . .',
    'C5 . E5 . G5 . . E5 . G5 . C6 . . . .',
    'B5 . G5 . D5 . . G5 . B5 . D6 . . . .',
    'C6 . A5 . F#5 . . A5 . C6 . A5 . F#5 . .',
    'E5 . G5 . C6 . . B5 . A5 . G5 . E5 . .',
    'D5 . F#5 . A5 . . . - . . . D5 . . .',
    'G5 . B5 . D6 . . B5 . G5 . D5 . G5 . .',
    'F#5 . B5 . D6 . . B5 . F#5 . D5 . F#5 . .',
    'E5 . G5 . C6 . . G5 . E5 . C5 . E5 . .',
    'D5 . G5 . B5 . . . G5 . . . - . . .',
    'A5 . C6 . E6 . . C6 . A5 . E5 . A5 . .',
    'D6 . . . C6 . A5 . F#5 . A5 . D6 . . .',
    'E6 . . . C6 . G5 . E5 . G5 . C6 . . .',
    'B5 . . . G5 . D5 . G5 . . . - . . .'
  );
  return {
    bpm: 116,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.15, duty: 0.25, vibrato: 0.2 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.065, duty: 0.125 }, steps: arp(ch, '. . 0 1 . . 2 . . . 0 1 . . 2 .', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . 5 . . . 3 . . . 5 . . .', 2, W) },
    drums: { steps: drumLoop('K . . H S . H . K . H . S . H .', 16, 'K . H S K . H S K H S H S . S .'), gain: 0.055 },
  };
}

/**
 * R-36 Coral Caldera: "Thermal Current", an upbeat island reef groove in D at
 * 112 bpm. A bright marimba-like lead dances above sparkling bubbling arpeggios
 * and a buoyant syncopated bass.
 */
function calderaSong(): Song {
  const W = 16;
  const ch = ['D', 'G', 'A', 'D', 'Bm', 'G', 'Em', 'A', 'D', 'F#m', 'G', 'A', 'Bm', 'G', 'A', 'D'];
  const lead = barsOf(
    W,
    'F#5 . . A5 . . D6 . A5 . F#5 . D5 . . .',
    'G5 . . B5 . . D6 . B5 . G5 . D5 . . .',
    'E5 . . A5 . . C#6 . A5 . E5 . C#5 . . .',
    'D5 . F#5 . A5 . . . D6 . . . - . . .',
    'B5 . . F#5 . . D5 . F#5 . B5 . D6 . . .',
    'G5 . . B5 . . D6 . G6 . D6 . B5 . . .',
    'E5 . . G5 . . B5 . E6 . B5 . G5 . . .',
    'A5 . . . E5 . A5 . C#6 . . . A5 . . .',
    'D6 . . A5 . . F#5 . D5 . F#5 . A5 . . .',
    'C#6 . . A5 . . F#5 . C#5 . F#5 . A5 . . .',
    'B5 . . G5 . . D5 . G5 . B5 . D6 . . .',
    'C#6 . . A5 . . E5 . A5 . C#6 . E6 . . .',
    'D6 . . B5 . . F#5 . B5 . D6 . F#6 . . .',
    'G6 . . D6 . . B5 . G5 . B5 . D6 . . .',
    'E6 . . C#6 . . A5 . E5 . A5 . C#6 . . .',
    'D6 . . . A5 . F#5 . D5 . . . - . . .'
  );
  return {
    bpm: 112,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.15, duty: 0.5, echo: 0.25 }, steps: lead },
    harmony: { inst: { ...ARP_ECHO, gain: 0.065, duty: 0.125 }, steps: arp(ch, '0 . 1 2 . 0+ . 2 1 . 0 2 . 1 0+ .', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . R . . 5 . . R . . 8 . 5 .', 2, W) },
    drums: { steps: drumLoop('K . H . . H K H . . K . S . H .', 16, 'K . H H K H S . K H K H S . S H'), gain: 0.055 },
  };
}

/**
 * R-37 Prism Citadel: "Cathedral of Light", a baroque harpsichord toccata in
 * C minor at 120 bpm. Cascading stained-glass arpeggios shimmer beneath a crisp
 * narrow-pulse melody and resonant bass pedals.
 */
function citadelSong(): Song {
  const W = 16;
  const ch = ['Cm', 'G', 'Ab', 'Eb', 'Fm', 'Cm', 'Ddim', 'G', 'Cm', 'Bb', 'Ab', 'G', 'Fm', 'Eb', 'G7', 'Cm'];
  const lead = barsOf(
    W,
    'C5 . Eb5 . G5 . C6 . B5 . G5 . Eb5 . C5 .',
    'D5 . G5 . B5 . D6 . C6 . B5 . G5 . D5 .',
    'Eb5 . Ab5 . C6 . Eb6 . D6 . C6 . Ab5 . Eb5 .',
    'G5 . . . Eb5 . Bb4 . Eb5 . G5 . Bb5 . . .',
    'F5 . Ab5 . C6 . F6 . Eb6 . C6 . Ab5 . F5 .',
    'G5 . Eb5 . C5 . G5 . Eb5 . C5 . G4 . . .',
    'F5 . D5 . Ab5 . F5 . D5 . Ab4 . D5 . F5 .',
    'G5 . . . B5 . . . D6 . . . - . . .',
    'C6 . G5 . Eb5 . C5 . G5 . Eb5 . C6 . . .',
    'Bb5 . F5 . D5 . Bb4 . F5 . D5 . Bb5 . . .',
    'Ab5 . Eb5 . C5 . Ab4 . Eb5 . C5 . Ab5 . . .',
    'G5 . D5 . B4 . G4 . B4 . D5 . G5 . . .',
    'Ab5 . . . F5 . C5 . F5 . Ab5 . C6 . . .',
    'G5 . . . Eb5 . Bb4 . Eb5 . G5 . Bb5 . . .',
    'D6 . . . B5 . G5 . F5 . D5 . B4 . G4 .',
    'C5 . . . Eb5 . G5 . C6 . . . - . . .'
  );
  return {
    bpm: 120,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.14, duty: 0.125, slide: 0 }, steps: lead },
    harmony: { inst: { ...ARP_ECHO, gain: 0.07, duty: 0.25 }, steps: arp(ch, '0 1 2 0+ 2 1 0 1 2 0+ 2 1 0 2 1 0+', 4, W) },
    bass: { inst: BASS_LONG, steps: bassLine(ch, 'R . . . - . . . 5 . . . 8 . . .', 2, W) },
    drums: { steps: drumLoop('K . . H . . H . S . . H . . H .', 16, 'K . H . S . H . K H S H S . S .'), gain: 0.045 },
  };
}

/**
 * R-38 Alchemist's Cellar: "Bubbling Flasks", a mischievous cellar groove in
 * E minor at 118 bpm. A sneaky staccato melody tips over bubbling stabs and a
 * prowling walking bass.
 */
function alchemySong(): Song {
  const W = 16;
  const ch = ['Em', 'B7', 'Em', 'D', 'C', 'G', 'Am', 'B7', 'Em', 'Am', 'D', 'G', 'C', 'Am', 'B7', 'Em'];
  const lead = barsOf(
    W,
    'E5 . . G5 . . B5 . A5 . G5 . F#5 . E5 .',
    'D#5 . . F#5 . . B5 . A5 . F#5 . D#5 . B4 .',
    'E5 . G5 . B5 . E6 . D6 . B5 . G5 . E5 .',
    'D5 . F#5 . A5 . . . F#5 . A5 . D6 . . .',
    'C6 . . G5 . . E5 . C5 . E5 . G5 . C6 .',
    'B5 . . G5 . . D5 . B4 . D5 . G5 . B5 .',
    'A5 . . E5 . . C5 . E5 . A5 . C6 . . .',
    'B5 . . . F#5 . D#5 . B4 . . . - . . .',
    'E6 . B5 . G5 . E5 . G5 . B5 . E6 . . .',
    'E6 . C6 . A5 . E5 . A5 . C6 . E6 . . .',
    'D6 . A5 . F#5 . D5 . F#5 . A5 . D6 . . .',
    'B5 . G5 . D5 . B4 . D5 . G5 . B5 . . .',
    'C6 . G5 . E5 . C5 . E5 . G5 . C6 . . .',
    'A5 . E5 . C5 . A4 . C5 . E5 . A5 . . .',
    'F#5 . A5 . B5 . D#6 . F#6 . D#6 . B5 . F#5 .',
    'E6 . . . B5 . G5 . E5 . . . - . . .'
  );
  return {
    bpm: 118,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.14, duty: 0.25, vibrato: 0.25 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.065, duty: 0.125 }, steps: arp(ch, '. 0 . 2 . 1 . 0+ . 2 . 1 . 0 . 2', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . 5 . 3 . 5 . R . 8 . 5 . 3 .', 2, W) },
    drums: { steps: drumLoop('K . H . S . H . K H . . S . H H', 16, 'K . H S K . H S K S H S S S . .'), gain: 0.055 },
  };
}

/**
 * R-39 Yarnwick: "Knit One, Swing Two", a cosy swinging tune in B flat at
 * 104 bpm. Two short phrases cross over and under each other like stitches,
 * over a strolling bass.
 */
function yarnSong(): Song {
  const W = 16;
  const ch = ['Bb', 'Gm', 'Eb', 'F', 'Bb', 'Dm', 'Eb', 'F7', 'Gm', 'Dm', 'Eb', 'Bb', 'Cm', 'F7', 'Eb', 'Bb'];
  const lead = barsOf(
    W,
    'D5 . . F5 . . D5 . Bb4 . . D5 F5 . . .',
    'G5 . . F5 . . D5 . Bb4 . . . D5 . . .',
    'Eb5 . . G5 . . Eb5 . Bb4 . . Eb5 G5 . . .',
    'F5 . . . A5 . . F5 C5 . . . - . . .',
    'F5 . . Bb5 . . F5 . D5 . . F5 Bb5 . . .',
    'A5 . . F5 . . D5 . A4 . . . D5 . . .',
    'G5 . . Bb5 . . G5 . Eb5 . . G5 Bb5 . . .',
    'A5 . . . G5 . . Eb5 C5 . . . - . . .',
    'Bb5 . . A5 . . G5 . D5 . . G5 Bb5 . . .',
    'A5 . . F5 . . D5 . F5 . . . A5 . . .',
    'G5 . . Eb5 . . G5 . Bb5 . . . C6 . . .',
    'D6 . . Bb5 . . F5 . D5 . . . - . . .',
    'Eb5 . . G5 . . C6 . G5 . . Eb5 C5 . . .',
    'F5 . . A5 . . C6 . Eb6 . . C6 A5 . . .',
    'Bb5 . . G5 . . Eb5 . G5 . . F5 Eb5 . . .',
    'D5 . . F5 . . Bb5 . . . . . - . . .'
  );
  return {
    bpm: 104,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_SOFT, gain: 0.15, duty: 0.5, vibrato: 0.15 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.06, duty: 0.25 }, steps: arp(ch, '. . 0 . 2 . . 1 . . 2 . 0+ . . 1', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . 3 . . . 5 . . . 3 . . .', 2, W) },
    drums: { steps: drumLoop('K . . H S . . H K . . H S . . H', 16, 'K . . H S . . H K . K . S . S S'), gain: 0.05 },
  };
}

/**
 * R-40 Postmark Station: "The Midnight Sorter", a busy little march in G minor
 * at 132 bpm. Quick repeated notes fall like stamps on a pile of letters, and
 * the second half opens up like the sky over the roof.
 */
function postSong(): Song {
  const W = 16;
  const ch = ['Gm', 'Cm', 'D7', 'Gm', 'Eb', 'Bb', 'Cm', 'D7', 'Bb', 'F', 'Gm', 'Eb', 'Cm', 'Gm', 'D7', 'Gm'];
  const lead = barsOf(
    W,
    'G4 G4 . Bb4 D5 . Bb4 . G5 . . . D5 . . .',
    'C5 C5 . Eb5 G5 . Eb5 . C6 . . . G5 . . .',
    'D5 D5 . F#5 A5 . F#5 . C6 . A5 . F#5 . D5 .',
    'G5 . . . Bb5 . A5 . G5 . . . - . . .',
    'Eb5 Eb5 . G5 Bb5 . G5 . Eb6 . . . Bb5 . . .',
    'D5 D5 . F5 Bb5 . F5 . D6 . . . Bb5 . . .',
    'C6 . Bb5 . G5 . Eb5 . C5 . Eb5 . G5 . C6 .',
    'A5 . . . F#5 . . . D5 . . . - . . .',
    'D6 . . . . . Bb5 . F5 . . . Bb5 . D6 .',
    'C6 . . . . . A5 . F5 . . . A5 . C6 .',
    'Bb5 . . . . . G5 . D5 . . . G5 . Bb5 .',
    'G5 . . . Bb5 . . . Eb6 . . . D6 . C6 .',
    'C6 C6 . Bb5 G5 . Eb5 . G5 . . . C6 . . .',
    'Bb5 Bb5 . A5 G5 . D5 . G5 . . . Bb5 . . .',
    'A5 A5 . G5 F#5 . D5 . A5 . C6 . F#5 . A5 .',
    'G5 . D5 . Bb4 . D5 . G5 . . . - . . .'
  );
  return {
    bpm: 132,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD, gain: 0.14, duty: 0.25, vibrato: 0.15 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.06, duty: 0.125 }, steps: arp(ch, '. . 0 2 . . 1 2 . . 0 2 . 1 0+ .', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . 5 . . . R . . . 5 . 8 .', 2, W) },
    drums: { steps: drumLoop('K . S S K . S . K . S S K . S H', 16, 'K . S S K . S S K S S S K S S S'), gain: 0.05 },
  };
}

/**
 * R-41 Fossil Hollow: "Nub's Gallop", a galloping tune in A at 126 bpm. A bone
 * xylophone rides over an oom-pah of big, happy dinosaur steps.
 */
function fossilSong(): Song {
  const W = 16;
  const ch = ['A', 'A', 'D', 'E', 'A', 'F#m', 'D', 'E', 'F#m', 'C#m', 'D', 'A', 'Bm', 'E', 'D', 'A'];
  const lead = barsOf(
    W,
    'A4 . C#5 E5 . . C#5 E5 A5 . . . E5 . . .',
    'A5 . A5 G#5 . . F#5 E5 C#5 . . . E5 . . .',
    'F#5 . F#5 A5 . . F#5 A5 D6 . . . A5 . . .',
    'B5 . G#5 E5 . . G#5 B5 E5 . . . - . . .',
    'E5 . A5 C#6 . . A5 C#6 E6 . . . C#6 . . .',
    'C#6 . A5 F#5 . . A5 F#5 C#5 . . . F#5 . . .',
    'D5 . F#5 A5 . . F#5 A5 D6 . . . F#6 . . .',
    'E6 . D6 B5 . . G#5 B5 E5 . . . - . . .',
    'F#5 . . . A5 . . . C#6 . . . B5 . A5 .',
    'G#5 . . . E5 . . . C#5 . . . E5 . G#5 .',
    'A5 . . . F#5 . . . D5 . . . F#5 . A5 .',
    'C#6 . . . E6 . . . A5 . . . - . . .',
    'D6 . B5 F#5 . . B5 D6 F#6 . . . D6 . . .',
    'E6 . B5 G#5 . . B5 E6 G#5 . . . B5 . . .',
    'A5 . F#5 D5 . . F#5 A5 D6 . . . F#5 . . .',
    'E5 . A5 C#6 . . E6 . A5 . . . - . . .'
  );
  return {
    bpm: 126,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.15, duty: 0.5, sustain: 0.25, decay: 0.14, slide: 0 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.06, duty: 0.25 }, steps: arp(ch, '. . 0 2 . . 1 2 . . 0 2 . . 1 2', 4, W) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . . . 5 . . . R . . R 5 . . .', 2, W) },
    drums: { steps: drumLoop('K . H H S . H H K . H H S . H H', 16, 'K . H H S . H H T T . T T . S S'), gain: 0.055 },
  };
}

// ---------------------------------------------------------------------------
// ESTRELLA PRISMA — "Carrera Prisma" (la menor, 168 bpm: diez segundos a toda
// velocidad; el arpegio sube como un arcoíris y el bajo salta de octava)
// ---------------------------------------------------------------------------
function powerSong(): Song {
  const ch = ['Am', 'F', 'C', 'G', 'Am', 'F', 'G', 'E7'];
  const lead = bars(
    'A4 . C5 . E5 . A5 . G5 . E5 . C5 . E5 .',
    'F5 . . . E5 . C5 . A4 . C5 . F5 . A5 .',
    'G5 . . . E5 . G5 . C6 . . . B5 . G5 .',
    'D5 . G5 . B5 . D6 . . . B5 . G5 . D5 .',
    'E5 . A5 . E5 . C5 . A4 . . . C5 . E5 .',
    'F5 . A5 . C6 . A5 . F5 . . . E5 . F5 .',
    'G5 . . . D5 . G5 . B5 . A5 . G5 . F5 .',
    'E5 . G#5 . B5 . D6 . E6 . . . - . . .'
  );
  return {
    bpm: 168,
    stepsPerBeat: 4,
    lead: { inst: { ...LEAD_BRIGHT, gain: 0.15 }, steps: lead },
    harmony: { inst: { ...ARP, gain: 0.07 }, steps: arp(ch, '0 1 2 0+ 1 2 0+ 1+ 2+ 1+ 0+ 2 1 0+ 2 1', 4) },
    bass: { inst: BASS, steps: bassLine(ch, 'R . 8 . R . 8 . R . 8 . 5 . 8 .') },
    drums: { steps: drumLoop('K . H . S . H K K . H . S . H H', 8, 'K . S . S . S S K S S S S S S S'), gain: 0.08 },
  };
}

const BUILDERS: Record<BgmTrackId, () => Song> = {
  title: titleSong,
  roots_day: rootsDaySong,
  roots_night: rootsNightSong,
  caves: cavesSong,
  ink: inkSong,
  sky: skySong,
  magnet: magnetSong,
  abyss: abyssSong,
  storm: stormSong,
  clock: clockSong,
  symphony: symphonySong,
  aurora: auroraSong,
  forge: forgeSong,
  mirror: mirrorSong,
  bubble: bubbleSong,
  lantern: lanternSong,
  garden: gardenSong,
  observatory: observatorySong,
  workshop: workshopSong,
  dunes: dunesSong,
  dreams: dreamsSong,
  fireworks: fireworksSong,
  railway: railwaySong,
  tides: tidesSong,
  seasons: seasonsSong,
  globe: globeSong,
  bamboo: bambooSong,
  manor: manorSong,
  temple: templeSong,
  reverie: reverieSong,
  halls: hallsSong,
  cartridge: cartridgeSong,
  plaza: plazaSong,
  fair: fairSong,
  flipper: flipperSong,
  highlands: highlandsSong,
  theater: theaterSong,
  foundry: foundrySong,
  savanna: savannaSong,
  apiary: apiarySong,
  caldera: calderaSong,
  citadel: citadelSong,
  alchemy: alchemySong,
  yarn: yarnSong,
  post: postSong,
  fossil: fossilSong,
  liminal: liminalSong,
  power: powerSong,
  boss: bossSong,
};

export function getSong(track: BgmTrackId): Song {
  return BUILDERS[track]();
}
