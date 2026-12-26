import type { SfxId } from '../game/types';

const SAMPLE_RATE = 22050;

type WaveKind = 'pulse25' | 'pulse50' | 'pulse12' | 'triangle' | 'noise';

interface ToneEvent {
  wave: WaveKind;
  startSec: number;
  durSec: number;
  freqStart: number;
  freqEnd?: number;
  gain: number;
  decay?: boolean;
}

function encodePcmWav(samples: Float32Array, sampleRate = SAMPLE_RATE): Uint8Array {
  const numSamples = samples.length;
  const dataBytes = numSamples * 2;
  const buffer = new ArrayBuffer(44 + dataBytes);
  const view = new DataView(buffer);

  const writeStr = (offset: number, s: string) => {
    for (let i = 0; i < s.length; i++) {
      view.setUint8(offset + i, s.charCodeAt(i));
    }
  };

  writeStr(0, 'RIFF');
  view.setUint32(4, 36 + dataBytes, true);
  writeStr(8, 'WAVE');
  writeStr(12, 'fmt ');
  view.setUint32(16, 16, true); // PCM chunk size
  view.setUint16(20, 1, true); // AudioFormat = 1 (PCM)
  view.setUint16(22, 1, true); // Mono
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true); // ByteRate
  view.setUint16(32, 2, true); // BlockAlign
  view.setUint16(34, 16, true); // BitsPerSample
  writeStr(36, 'data');
  view.setUint32(40, dataBytes, true);

  let offset = 44;
  for (let i = 0; i < numSamples; i++) {
    const clamped = Math.max(-0.98, Math.min(0.98, samples[i]));
    view.setInt16(offset, Math.round(clamped * 32767), true);
    offset += 2;
  }

  return new Uint8Array(buffer);
}

function oscSample(wave: WaveKind, phase: number, noiseSeed: number): number {
  const p = phase - Math.floor(phase);
  switch (wave) {
    case 'pulse12':
      return p < 0.125 ? 1 : -1;
    case 'pulse25':
      return p < 0.25 ? 1 : -1;
    case 'pulse50':
      return p < 0.5 ? 1 : -1;
    case 'triangle': {
      // Quantized 16-step NES APU triangle wave
      const raw = p < 0.5 ? p * 4 - 1 : 3 - p * 4;
      return Math.round(raw * 8) / 8;
    }
    case 'noise': {
      const x = Math.sin(noiseSeed * 12.9898 + 78.233) * 43758.5453;
      return (x - Math.floor(x)) * 2 - 1;
    }
  }
}

function renderToneEvents(events: ToneEvent[], totalSec: number): Uint8Array {
  const totalSamples = Math.max(64, Math.ceil(totalSec * SAMPLE_RATE));
  const mix = new Float32Array(totalSamples);

  for (const ev of events) {
    const iStart = Math.max(0, Math.floor(ev.startSec * SAMPLE_RATE));
    const iEnd = Math.min(totalSamples, Math.ceil((ev.startSec + ev.durSec) * SAMPLE_RATE));
    const span = Math.max(1, iEnd - iStart);
    let phase = 0;

    for (let i = iStart; i < iEnd; i++) {
      const tNorm = (i - iStart) / span;
      const freq =
        ev.freqEnd != null
          ? ev.freqStart * Math.pow(ev.freqEnd / Math.max(20, ev.freqStart), tNorm)
          : ev.freqStart;

      phase += freq / SAMPLE_RATE;

      // Crisp 3ms attack + smooth decay envelope (eliminates speaker pops!)
      const attack = Math.min(1, (i - iStart) / (0.003 * SAMPLE_RATE));
      const release =
        ev.decay === false
          ? Math.min(1, (iEnd - i) / (0.006 * SAMPLE_RATE))
          : Math.pow(1 - tNorm, 1.35);

      const noiseStep = Math.floor(phase * 8);
      mix[i] += oscSample(ev.wave, phase, noiseStep + iStart * 0.01) * ev.gain * attack * release;
    }
  }

  return encodePcmWav(mix);
}

// MIDI note helper (A4 = 69 = 440Hz)
function midiFreq(midi: number): number {
  return 440 * Math.pow(2, (midi - 69) / 12);
}

export function synthesizeSfxWav(id: SfxId): Uint8Array {
  switch (id) {
    case 'achievement':
      return renderToneEvents(
        [
          ...[76, 79, 84, 88].map((m, i) => ({ wave: 'pulse50' as WaveKind, startSec: i * 0.07, durSec: i === 3 ? 0.4 : 0.08, freqStart: midiFreq(m), gain: 0.2 })),
          ...[88, 91, 96].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.3 + i * 0.05, durSec: 0.12, freqStart: midiFreq(m), gain: 0.07 })),
          { wave: 'triangle', startSec: 0.21, durSec: 0.5, freqStart: midiFreq(52), gain: 0.22 },
        ],
        0.75
      );
    case 'arena_wave':
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.09, freqStart: midiFreq(67), gain: 0.28 },
          { wave: 'pulse50', startSec: 0.09, durSec: 0.09, freqStart: midiFreq(72), gain: 0.3 },
          { wave: 'pulse50', startSec: 0.18, durSec: 0.22, freqStart: midiFreq(76), gain: 0.32 },
          { wave: 'triangle', startSec: 0.18, durSec: 0.22, freqStart: midiFreq(52), gain: 0.26 },
        ],
        0.42
      );
    case 'boss_defeat':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.9, freqStart: 900, freqEnd: 80, gain: 0.32 },
          { wave: 'pulse50', startSec: 0, durSec: 0.6, freqStart: 300, freqEnd: 60, gain: 0.2 },
          ...[67, 71, 74, 79, 83, 86].map((m, i) => ({ wave: 'pulse25' as WaveKind, startSec: 0.7 + i * 0.09, durSec: i === 5 ? 0.5 : 0.1, freqStart: midiFreq(m), gain: 0.22 })),
          { wave: 'triangle', startSec: 0.7, durSec: 1.0, freqStart: midiFreq(43), gain: 0.25, decay: false },
        ],
        1.75
      );
    case 'boss_hit':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.09, freqStart: 360, gain: 0.36 },
          { wave: 'pulse12', startSec: 0, durSec: 0.1, freqStart: 320, freqEnd: 110, gain: 0.32 },
        ],
        0.11
      );
    case 'boss_roar':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.28, freqStart: 220, freqEnd: 95, gain: 0.38 },
          { wave: 'pulse12', startSec: 0, durSec: 0.28, freqStart: 130, freqEnd: 68, gain: 0.3 },
        ],
        0.3
      );
    case 'boss_shot':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.14, freqStart: 520, freqEnd: 140, gain: 0.18 },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 900, gain: 0.08 },
        ],
        0.15
      );
    case 'bounce':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: 140, freqEnd: 720, gain: 0.42 },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.16, freqStart: 300, freqEnd: 900, gain: 0.16 },
        ],
        0.24
      );
    case 'break_block':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.16, freqStart: 520, freqEnd: 130, gain: 0.42 },
          { wave: 'pulse25', startSec: 0, durSec: 0.1, freqStart: 240, freqEnd: 85, gain: 0.28 },
        ],
        0.17
      );
    case 'bump':
      return renderToneEvents(
        [{ wave: 'triangle', startSec: 0, durSec: 0.09, freqStart: 160, freqEnd: 65, gain: 0.48 }],
        0.1
      );
    case 'build':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 1800, freqEnd: 600, gain: 0.16 },
          { wave: 'triangle', startSec: 0, durSec: 0.09, freqStart: 180, freqEnd: 120, gain: 0.34 },
          { wave: 'pulse25', startSec: 0.03, durSec: 0.05, freqStart: midiFreq(72), gain: 0.12 },
        ],
        0.11
      );
    case 'buy':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 4000, gain: 0.16 },
          { wave: 'pulse25', startSec: 0.02, durSec: 0.06, freqStart: midiFreq(84), gain: 0.22 },
          { wave: 'pulse25', startSec: 0.08, durSec: 0.06, freqStart: midiFreq(88), gain: 0.22 },
          { wave: 'pulse25', startSec: 0.14, durSec: 0.25, freqStart: midiFreq(91), gain: 0.22 },
          { wave: 'triangle', startSec: 0.14, durSec: 0.25, freqStart: midiFreq(55), gain: 0.2 },
        ],
        0.42
      );
    case 'cape_spin':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 1100, freqEnd: 380, gain: 0.28 },
          { wave: 'pulse25', startSec: 0, durSec: 0.11, freqStart: 540, freqEnd: 260, gain: 0.24 },
        ],
        0.13
      );
    case 'chase_growl':
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.6, freqStart: 78, freqEnd: 52, gain: 0.22 },
          { wave: 'pulse25', startSec: 0, durSec: 0.6, freqStart: 82, freqEnd: 55, gain: 0.14 },
          { wave: 'noise', startSec: 0.05, durSec: 0.45, freqStart: 260, gain: 0.1 },
        ],
        0.66
      );
    case 'checkpoint': {
      const notes = [67, 72, 76, 79];
      return renderToneEvents(
        notes.map((m, idx) => ({
          wave: 'pulse25' as const,
          startSec: idx * 0.065,
          durSec: idx === 3 ? 0.24 : 0.08,
          freqStart: midiFreq(m),
          gain: 0.34,
        })),
        0.46
      );
    }
    case 'chest':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.18, freqStart: 110, freqEnd: 170, gain: 0.3 },
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 300, gain: 0.08 },
          ...[72, 76, 79, 84, 88].map((m, i) => ({ wave: 'pulse25' as WaveKind, startSec: 0.18 + i * 0.06, durSec: i === 4 ? 0.3 : 0.07, freqStart: midiFreq(m), gain: 0.2 })),
        ],
        0.75
      );
    case 'clock':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.03, freqStart: 1250, gain: 0.2 },
          { wave: 'pulse12', startSec: 0.11, durSec: 0.03, freqStart: 940, gain: 0.2 },
          { wave: 'pulse25', startSec: 0.2, durSec: 0.22, freqStart: midiFreq(91), gain: 0.16 },
        ],
        0.44
      );
    case 'coin':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.075, freqStart: 987.77, gain: 0.34, decay: false },
          { wave: 'pulse25', startSec: 0.075, durSec: 0.28, freqStart: 1318.51, gain: 0.34 },
        ],
        0.36
      );
    case 'combo':
      return renderToneEvents(
        [76, 79, 83, 88].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.035, durSec: 0.05, freqStart: midiFreq(m), gain: 0.2 })),
        0.2
      );
    case 'crumble':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.32, freqStart: 420, freqEnd: 110, gain: 0.26 },
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: 140, freqEnd: 55, gain: 0.22 },
        ],
        0.34
      );
    case 'die': {
      // Original: caída cromática que se desinfla
      const melody: Array<[number, number, number]> = [
        [76, 0.0, 0.12],
        [75, 0.13, 0.12],
        [74, 0.26, 0.12],
        [70, 0.42, 0.18],
        [69, 0.62, 0.14],
        [64, 0.8, 0.4],
      ];
      return renderToneEvents(
        melody.map(([m, s, d]) => ({
          wave: 'pulse25' as const,
          startSec: s,
          durSec: d,
          freqStart: midiFreq(m),
          gain: 0.35,
        })),
        1.15
      );
    }
    case 'drill':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.07, freqStart: 1400, freqEnd: 900, gain: 0.14 },
          { wave: 'pulse12', startSec: 0, durSec: 0.07, freqStart: 180, freqEnd: 150, gain: 0.12 },
        ],
        0.08
      );
    case 'fragment':
      return renderToneEvents(
        [
          ...[79, 83, 86, 91, 95].map((m, i) => ({ wave: 'pulse50' as WaveKind, startSec: i * 0.06, durSec: i === 4 ? 0.35 : 0.07, freqStart: midiFreq(m), gain: 0.2 })),
          { wave: 'pulse12', startSec: 0.24, durSec: 0.4, freqStart: midiFreq(103), gain: 0.06 },
          { wave: 'triangle', startSec: 0, durSec: 0.6, freqStart: midiFreq(55), gain: 0.2, decay: false },
        ],
        0.7
      );
    case 'gem':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.06, freqStart: midiFreq(88), gain: 0.2 },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.06, freqStart: midiFreq(93), gain: 0.2 },
          { wave: 'pulse25', startSec: 0.1, durSec: 0.22, freqStart: midiFreq(96), gain: 0.2 },
          { wave: 'triangle', startSec: 0.1, durSec: 0.22, freqStart: midiFreq(72), gain: 0.18 },
        ],
        0.34
      );
    case 'goal_locked':
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.12, freqStart: 220, gain: 0.2 },
          { wave: 'pulse50', startSec: 0.14, durSec: 0.18, freqStart: 175, gain: 0.2 },
        ],
        0.34
      );
    case 'gravity_flip':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.18, freqStart: 220, freqEnd: 880, gain: 0.25 },
          { wave: 'triangle', startSec: 0.06, durSec: 0.18, freqStart: 880, freqEnd: 220, gain: 0.28 },
          { wave: 'noise', startSec: 0.02, durSec: 0.15, freqStart: 1200, freqEnd: 300, gain: 0.12 },
        ],
        0.26
      );
    case 'grow':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.25, freqStart: 300, freqEnd: 2200, gain: 0.08 },
          ...[60, 64, 67, 72, 76].map((m, i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.045, durSec: 0.06, freqStart: midiFreq(m), gain: 0.18 })),
        ],
        0.32
      );
    case 'heart':
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.08, freqStart: midiFreq(76), gain: 0.2 },
          { wave: 'pulse50', startSec: 0.08, durSec: 0.18, freqStart: midiFreq(84), gain: 0.2 },
          { wave: 'triangle', startSec: 0, durSec: 0.26, freqStart: midiFreq(60), gain: 0.18 },
        ],
        0.3
      );
    case 'jump':
      return renderToneEvents(
        [{ wave: 'pulse25', startSec: 0, durSec: 0.17, freqStart: 220, freqEnd: 640, gain: 0.36 }],
        0.18
      );
    case 'kick':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.06, freqStart: 260, freqEnd: 680, gain: 0.36 },
          { wave: 'pulse50', startSec: 0.05, durSec: 0.07, freqStart: 540, freqEnd: 880, gain: 0.3 },
        ],
        0.13
      );
    case 'land':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.07, freqStart: 120, freqEnd: 60, gain: 0.3 },
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 500, gain: 0.08 },
        ],
        0.08
      );
    case 'magnet_launch':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.25, freqStart: 200, freqEnd: 1600, gain: 0.22 },
          { wave: 'pulse12', startSec: 0.03, durSec: 0.22, freqStart: 210, freqEnd: 1700, gain: 0.12 },
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 2000, gain: 0.08 },
        ],
        0.28
      );
    case 'menu_select':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.04, freqStart: midiFreq(81), gain: 0.2 },
          { wave: 'pulse25', startSec: 0.04, durSec: 0.08, freqStart: midiFreq(88), gain: 0.2 },
        ],
        0.13
      );
    case 'one_up': {
      const notes = [64, 67, 76, 72, 74, 79];
      return renderToneEvents(
        notes.map((m, idx) => ({
          wave: 'pulse50' as const,
          startSec: idx * 0.075,
          durSec: 0.095,
          freqStart: midiFreq(m),
          gain: 0.36,
        })),
        0.58
      );
    }
    case 'paint':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.08, freqStart: 900, freqEnd: 300, gain: 0.2 },
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 2400, gain: 0.06 },
        ],
        0.09
      );
    case 'portal':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.7, freqStart: 180, freqEnd: 1700, gain: 0.16 },
          { wave: 'triangle', startSec: 0, durSec: 0.7, freqStart: 90, freqEnd: 720, gain: 0.2 },
          { wave: 'pulse25', startSec: 0.5, durSec: 0.3, freqStart: midiFreq(93), freqEnd: midiFreq(81), gain: 0.12 },
        ],
        0.85
      );
    case 'power_down': {
      const notes = [74, 71, 67, 64, 60, 55];
      return renderToneEvents(
        notes.map((m, idx) => ({
          wave: 'pulse12' as const,
          startSec: idx * 0.055,
          durSec: 0.065,
          freqStart: midiFreq(m),
          gain: 0.32,
        })),
        0.38
      );
    }
    case 'powerup':
      return renderToneEvents(
        [
          ...[65, 69, 72, 77, 81, 84, 89].map((m, i) => ({ wave: 'pulse50' as WaveKind, startSec: i * 0.05, durSec: 0.08, freqStart: midiFreq(m), gain: 0.22 })),
          { wave: 'triangle', startSec: 0.35, durSec: 0.4, freqStart: midiFreq(53), gain: 0.22, decay: false },
        ],
        0.8
      );
    case 'powerup_collect': {
      const notes = [60, 64, 67, 72, 64, 67, 72, 76, 79, 84];
      return renderToneEvents(
        notes.map((m, idx) => ({
          wave: 'pulse25' as const,
          startSec: idx * 0.046,
          durSec: 0.06,
          freqStart: midiFreq(m),
          gain: 0.34,
        })),
        0.5
      );
    }
    case 'quest':
      return renderToneEvents(
        [
          ...[67, 72, 76, 79, 84, 79, 84, 88].map((m, i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.08, durSec: i === 7 ? 0.45 : 0.09, freqStart: midiFreq(m), gain: 0.2 })),
          { wave: 'triangle', startSec: 0, durSec: 1.0, freqStart: midiFreq(48), gain: 0.22, decay: false },
          { wave: 'pulse12', startSec: 0.56, durSec: 0.5, freqStart: midiFreq(96), gain: 0.06 },
        ],
        1.1
      );
    case 'ring':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.05, freqStart: midiFreq(88), gain: 0.2 },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.16, freqStart: midiFreq(95), gain: 0.2 },
          { wave: 'triangle', startSec: 0.05, durSec: 0.16, freqStart: midiFreq(76), gain: 0.14 },
        ],
        0.22
      );
    case 'secret':
      return renderToneEvents(
        [74, 73, 70, 64, 63, 71, 75, 80].map((m, i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.09, durSec: i === 7 ? 0.4 : 0.1, freqStart: midiFreq(m), gain: 0.2 })),
        1.1
      );
    case 'slam':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: 160, freqEnd: 40, gain: 0.45 },
          { wave: 'noise', startSec: 0, durSec: 0.18, freqStart: 700, freqEnd: 120, gain: 0.3 },
        ],
        0.22
      );
    case 'spin_jump':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.08, freqStart: 320, freqEnd: 780, gain: 0.34 },
          { wave: 'pulse50', startSec: 0.08, durSec: 0.1, freqStart: 420, freqEnd: 980, gain: 0.32 },
        ],
        0.19
      );
    case 'splash':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 2600, freqEnd: 300, gain: 0.2 },
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: 400, freqEnd: 120, gain: 0.12 },
        ],
        0.32
      );
    case 'splat':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.07, freqStart: 900, freqEnd: 300, gain: 0.16 },
          { wave: 'triangle', startSec: 0, durSec: 0.05, freqStart: 260, freqEnd: 120, gain: 0.14 },
        ],
        0.08
      );
    case 'spring':
      return renderToneEvents(
        [{ wave: 'pulse50', startSec: 0, durSec: 0.24, freqStart: 150, freqEnd: 880, gain: 0.36 }],
        0.25
      );
    case 'stage_clear': {
      const melody: Array<[number, number, number]> = [
        [60, 0.0, 0.11],
        [64, 0.11, 0.11],
        [67, 0.22, 0.11],
        [72, 0.33, 0.22],
        [67, 0.55, 0.11],
        [72, 0.66, 0.45],
      ];
      return renderToneEvents(
        melody.map(([m, s, d]) => ({
          wave: 'pulse25' as const,
          startSec: s,
          durSec: d,
          freqStart: midiFreq(m),
          gain: 0.36,
        })),
        1.15
      );
    }
    case 'stomp':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: 190, freqEnd: 480, gain: 0.44 },
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 700, gain: 0.22 },
        ],
        0.11
      );
    case 'swim':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: 300, freqEnd: 600, gain: 0.22 },
          { wave: 'pulse12', startSec: 0.06, durSec: 0.06, freqStart: 900, freqEnd: 1300, gain: 0.08 },
        ],
        0.14
      );
    case 'switch_toggle':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.035, freqStart: 988, gain: 0.3 },
          { wave: 'pulse12', startSec: 0.035, durSec: 0.075, freqStart: 1318, gain: 0.28 },
          { wave: 'noise', startSec: 0, durSec: 0.025, freqStart: 3500, gain: 0.18 },
        ],
        0.13
      );
    case 'talk':
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.03, freqStart: 620, gain: 0.14 },
          { wave: 'pulse50', startSec: 0.045, durSec: 0.03, freqStart: 740, gain: 0.12 },
          { wave: 'pulse50', startSec: 0.09, durSec: 0.035, freqStart: 560, gain: 0.12 },
        ],
        0.14
      );
    case 'treasure': {
      const notes = [74, 78, 81, 86, 90];
      return renderToneEvents(
        [
          ...notes.map((n, i) => ({
            wave: 'pulse25' as WaveKind,
            startSec: i * 0.07,
            durSec: i === notes.length - 1 ? 0.3 : 0.08,
            freqStart: midiFreq(n),
            gain: 0.2,
          })),
          { wave: 'triangle', startSec: 0, durSec: 0.6, freqStart: midiFreq(50), gain: 0.22, decay: false },
        ],
        0.65
      );
    }
    case 'vault_open':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.26, freqStart: 98, freqEnd: 196, gain: 0.3 },
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 800, gain: 0.12 },
          { wave: 'pulse50', startSec: 0.22, durSec: 0.32, freqStart: midiFreq(62), gain: 0.14 },
          { wave: 'pulse25', startSec: 0.22, durSec: 0.32, freqStart: midiFreq(66), gain: 0.14 },
          { wave: 'pulse25', startSec: 0.22, durSec: 0.32, freqStart: midiFreq(69), gain: 0.14 },
        ],
        0.56
      );
    case 'wall_jump':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 2200, gain: 0.16 },
          { wave: 'pulse25', startSec: 0.01, durSec: 0.13, freqStart: 340, freqEnd: 980, gain: 0.3 },
        ],
        0.15
      );
    case 'wrench_throw':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 1800, freqEnd: 600, gain: 0.14 },
          { wave: 'pulse12', startSec: 0, durSec: 0.1, freqStart: 520, freqEnd: 880, gain: 0.14 },
        ],
        0.14
      );
    // ---- Ronda 5: Cumbres del Trueno, pesca y enemigos nuevos ----
    case 'hook':
      // Gancho: silbido que sube + "clanc" metálico
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.09, freqStart: 1200, freqEnd: 4200, gain: 0.12 },
          { wave: 'pulse12', startSec: 0, durSec: 0.09, freqStart: 300, freqEnd: 1400, gain: 0.16 },
          { wave: 'pulse25', startSec: 0.09, durSec: 0.05, freqStart: midiFreq(93), gain: 0.2 },
          { wave: 'pulse12', startSec: 0.1, durSec: 0.12, freqStart: midiFreq(100), gain: 0.1 },
        ],
        0.24
      );
    case 'gust':
      // Ráfaga: soplido de ruido que barre hacia arriba
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.32, freqStart: 300, freqEnd: 3200, gain: 0.22 },
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: 180, freqEnd: 720, gain: 0.18 },
        ],
        0.34
      );
    case 'thunder_warn':
      // Aviso de rayo: zumbido eléctrico que crece
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.5, freqStart: 110, freqEnd: 220, gain: 0.1, decay: false },
          { wave: 'pulse12', startSec: 0, durSec: 0.5, freqStart: 113, freqEnd: 226, gain: 0.08, decay: false },
          { wave: 'noise', startSec: 0.2, durSec: 0.3, freqStart: 3000, gain: 0.05, decay: false },
        ],
        0.52
      );
    case 'thunder':
      // Trueno: chasquido brillante + retumbo grave
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 6000, gain: 0.4 },
          { wave: 'noise', startSec: 0.04, durSec: 0.9, freqStart: 700, freqEnd: 60, gain: 0.34 },
          { wave: 'triangle', startSec: 0.02, durSec: 0.7, freqStart: 90, freqEnd: 40, gain: 0.3 },
        ],
        0.95
      );
    case 'cast':
      // Lanzar el sedal: zumbido del carrete + "plop"
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.18, freqStart: 900, freqEnd: 500, gain: 0.08 },
          { wave: 'noise', startSec: 0, durSec: 0.18, freqStart: 2500, freqEnd: 1500, gain: 0.06 },
          { wave: 'triangle', startSec: 0.2, durSec: 0.08, freqStart: 700, freqEnd: 240, gain: 0.26 },
        ],
        0.3
      );
    case 'bite':
      // ¡Pica!: dos tirones agudos
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.06, freqStart: midiFreq(84), gain: 0.24 },
          { wave: 'pulse25', startSec: 0.09, durSec: 0.06, freqStart: midiFreq(88), gain: 0.24 },
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: 520, freqEnd: 300, gain: 0.2 },
        ],
        0.2
      );
    case 'catch':
      // Captura: chapoteo + fanfarria corta
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 1400, freqEnd: 400, gain: 0.16 },
          ...[72, 76, 79, 84].map((m, i) => ({ wave: 'pulse50' as WaveKind, startSec: 0.08 + i * 0.06, durSec: i === 3 ? 0.22 : 0.06, freqStart: midiFreq(m), gain: 0.18 })),
          { wave: 'triangle', startSec: 0.26, durSec: 0.26, freqStart: midiFreq(48), gain: 0.2 },
        ],
        0.55
      );
    case 'star':
      // Estrella fugaz: campanitas descendentes
      return renderToneEvents(
        [
          ...[100, 96, 91, 88].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.045, durSec: 0.12, freqStart: midiFreq(m), gain: 0.13 })),
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(84), gain: 0.1 },
        ],
        0.36
      );
    case 'seed_spit':
      // Planta Mordisco: "ptú"
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 2600, gain: 0.14 },
          { wave: 'pulse25', startSec: 0.01, durSec: 0.1, freqStart: 420, freqEnd: 180, gain: 0.22 },
        ],
        0.13
      );
    case 'time_stop':
      // Tiempo detenido: barrido que cae y campanada grave congelada
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.35, freqStart: 1400, freqEnd: 160, gain: 0.16 },
          { wave: 'triangle', startSec: 0.05, durSec: 0.6, freqStart: midiFreq(57), gain: 0.22 },
          { wave: 'pulse12', startSec: 0.3, durSec: 0.4, freqStart: midiFreq(81), gain: 0.08 },
        ],
        0.75
      );
    case 'time_resume':
      // El tiempo vuelve a correr: barrido que sube
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.28, freqStart: 200, freqEnd: 1300, gain: 0.14 },
          { wave: 'triangle', startSec: 0, durSec: 0.28, freqStart: 110, freqEnd: 440, gain: 0.16 },
        ],
        0.35
      );
    case 'tick':
      // Tic-tac de aviso
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.02, freqStart: 6000, gain: 0.2 },
          { wave: 'pulse12', startSec: 0, durSec: 0.03, freqStart: 2400, gain: 0.14 },
          { wave: 'noise', startSec: 0.18, durSec: 0.02, freqStart: 4200, gain: 0.18 },
          { wave: 'pulse12', startSec: 0.18, durSec: 0.03, freqStart: 1800, gain: 0.12 },
        ],
        0.24
      );
    case 'echo':
      // Eco: arpegio que retrocede con resonancia
      return renderToneEvents(
        [
          ...[88, 84, 79, 76].map((m, i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.05, durSec: 0.12, freqStart: midiFreq(m), gain: 0.14 })),
          ...[88, 84, 79, 76].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.12 + i * 0.05, durSec: 0.12, freqStart: midiFreq(m), gain: 0.06 })),
          { wave: 'triangle', startSec: 0, durSec: 0.4, freqStart: 660, freqEnd: 220, gain: 0.12 },
        ],
        0.5
      );
    case 'echo_open':
      // Tu eco sostiene la compuerta: dos notas en quinta
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.12, freqStart: midiFreq(79), gain: 0.16 },
          { wave: 'pulse25', startSec: 0.1, durSec: 0.2, freqStart: midiFreq(86), gain: 0.16 },
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(67), gain: 0.14 },
        ],
        0.35
      );
    case 'gate_open':
      // Compuerta: engranajes que giran y "clanc"
      return renderToneEvents(
        [
          ...[0, 1, 2, 3, 4].map((i) => ({ wave: 'noise' as WaveKind, startSec: i * 0.04, durSec: 0.02, freqStart: 3200, gain: 0.14 })),
          { wave: 'pulse25', startSec: 0, durSec: 0.2, freqStart: 220, freqEnd: 440, gain: 0.14 },
          { wave: 'triangle', startSec: 0.2, durSec: 0.1, freqStart: midiFreq(72), gain: 0.2 },
        ],
        0.32
      );
    case 'gate_close':
      return renderToneEvents(
        [
          ...[0, 1, 2].map((i) => ({ wave: 'noise' as WaveKind, startSec: i * 0.05, durSec: 0.02, freqStart: 2200, gain: 0.12 })),
          { wave: 'pulse25', startSec: 0, durSec: 0.18, freqStart: 440, freqEnd: 180, gain: 0.14 },
          { wave: 'triangle', startSec: 0.16, durSec: 0.08, freqStart: midiFreq(48), gain: 0.24 },
        ],
        0.26
      );
    case 'cuckoo':
      // ¡Cu-cú!
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(79), gain: 0.26 },
          { wave: 'pulse12', startSec: 0, durSec: 0.12, freqStart: midiFreq(79), gain: 0.06 },
          { wave: 'triangle', startSec: 0.16, durSec: 0.16, freqStart: midiFreq(75), gain: 0.26 },
          { wave: 'pulse12', startSec: 0.16, durSec: 0.16, freqStart: midiFreq(75), gain: 0.06 },
        ],
        0.36
      );
    case 'piano_0':
    case 'piano_1':
    case 'piano_2':
    case 'piano_3':
    case 'piano_4':
    case 'piano_5':
    case 'piano_6':
    case 'piano_7': {
      // Teclado gigante: escala de Re mayor (re, mi, fa#, sol, la, si, do#, re)
      const scale = [62, 64, 66, 67, 69, 71, 73, 74];
      const m = scale[Number(id.slice(6))];
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.32, freqStart: midiFreq(m), gain: 0.3, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.12, freqStart: midiFreq(m + 12), gain: 0.06, decay: true },
        ],
        0.34
      );
    }
    case 'note':
      // Nota lanzada (X): dos tonos que suben
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.06, freqStart: midiFreq(81), gain: 0.12 },
          { wave: 'pulse25', startSec: 0.06, durSec: 0.1, freqStart: midiFreq(86), gain: 0.1, decay: true },
        ],
        0.18
      );
    case 'drum':
      // Tambor: golpe grave con rebote
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: 150, freqEnd: 60, gain: 0.5, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 1800, gain: 0.18, decay: true },
          { wave: 'pulse50', startSec: 0.05, durSec: 0.16, freqStart: 300, freqEnd: 900, gain: 0.06 },
        ],
        0.26
      );
    case 'bell':
      // Campana: tono brillante con armónicos que se apagan lento
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.9, freqStart: midiFreq(84), gain: 0.28, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.6, freqStart: midiFreq(91), gain: 0.12, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.25, freqStart: midiFreq(96), gain: 0.05, decay: true },
        ],
        0.95
      );
    case 'chord':
      // Acorde perfecto (re mayor arpegiado)
      return renderToneEvents(
        [62, 66, 69, 74, 78].map((m, i) => ({
          wave: 'triangle' as const,
          startSec: i * 0.05,
          durSec: 0.7 - i * 0.05,
          freqStart: midiFreq(m + 12),
          gain: 0.18,
          decay: true,
        })),
        0.8
      );
    case 'cymbal':
      // ¡Plaaas!
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.5, freqStart: 9000, gain: 0.3, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.08, freqStart: 3000, gain: 0.25, decay: true },
        ],
        0.52
      );
    case 'metronome':
      // Toc del metrónomo + cambio de compás
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.03, freqStart: 1760, gain: 0.18 },
          { wave: 'triangle', startSec: 0.03, durSec: 0.14, freqStart: midiFreq(74), freqEnd: midiFreq(81), gain: 0.2 },
        ],
        0.18
      );
    case 'beat_flip':
      // Cambio de compás: un "chas" suave
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.05, freqStart: midiFreq(86), gain: 0.07 },
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 7000, gain: 0.06, decay: true },
        ],
        0.07
      );
    case 'ice_shot':
      // Esquirla de hielo: un tintineo cristalino que baja
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.05, freqStart: midiFreq(96), gain: 0.1 },
          { wave: 'triangle', startSec: 0.02, durSec: 0.16, freqStart: midiFreq(88), freqEnd: midiFreq(79), gain: 0.16, decay: true },
        ],
        0.2
      );
    case 'freeze':
      // El agua se congela: crujido brillante y un arpegio frío
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.18, freqStart: 9000, freqEnd: 4000, gain: 0.12, decay: true },
          ...[84, 88, 91, 96].map((m, i) => ({
            wave: 'pulse12' as const,
            startSec: 0.03 + i * 0.045,
            durSec: 0.09,
            freqStart: midiFreq(m),
            gain: 0.08,
            decay: true,
          })),
        ],
        0.26
      );
    case 'melt':
      // Hielo que se derrite: siseo de vapor
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.36, freqStart: 6000, freqEnd: 1500, gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(72), freqEnd: midiFreq(60), gain: 0.08, decay: true },
        ],
        0.38
      );
    case 'flame':
      // Llamarada: soplido grave con chisporroteo
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.28, freqStart: 1800, freqEnd: 600, gain: 0.22, decay: true },
          { wave: 'pulse50', startSec: 0, durSec: 0.12, freqStart: midiFreq(45), freqEnd: midiFreq(52), gain: 0.08, decay: true },
          { wave: 'noise', startSec: 0.08, durSec: 0.05, freqStart: 8000, gain: 0.06, decay: true },
        ],
        0.3
      );
    case 'power_star':
      // Estrella Prisma: escalera de arcoíris que sube veloz y un brillo final
      return renderToneEvents(
        [
          ...[69, 72, 76, 81, 84, 88, 93].map((m, i) => ({
            wave: (i % 2 ? 'pulse12' : 'pulse25') as WaveKind,
            startSec: i * 0.04,
            durSec: 0.07,
            freqStart: midiFreq(m),
            gain: 0.14,
          })),
          { wave: 'pulse50', startSec: 0.28, durSec: 0.35, freqStart: midiFreq(93), freqEnd: midiFreq(96), gain: 0.09, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.45, freqStart: midiFreq(45), freqEnd: midiFreq(57), gain: 0.2, decay: true },
          { wave: 'noise', startSec: 0.28, durSec: 0.12, freqStart: 9000, gain: 0.04, decay: true },
        ],
        0.65
      );
    case 'brazier':
      // Brasero encendido: fogata que prende y una nota cálida
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 2500, freqEnd: 900, gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0.05, durSec: 0.22, freqStart: midiFreq(67), gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0.12, durSec: 0.26, freqStart: midiFreq(74), gain: 0.14, decay: true },
        ],
        0.4
      );
    case 'snow_throw':
      // Bola de nieve lanzada
      return renderToneEvents(
        [{ wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 3000, freqEnd: 1200, gain: 0.12, decay: true }],
        0.14
      );
    case 'icicle':
      // Carámbano que se rompe contra el suelo
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.14, freqStart: 9500, gain: 0.16, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.05, freqStart: midiFreq(100), gain: 0.07, decay: true },
          { wave: 'pulse12', startSec: 0.05, durSec: 0.05, freqStart: midiFreq(95), gain: 0.05, decay: true },
        ],
        0.16
      );
    case 'zap':
      // Rayito del Nubarrón
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.16, freqStart: 5000, freqEnd: 1200, gain: 0.18 },
          { wave: 'pulse12', startSec: 0, durSec: 0.14, freqStart: 1600, freqEnd: 400, gain: 0.12 },
        ],
        0.18
      );
    case 'gargoyle':
      // Gárgola despierta: crujido de piedra + chillido
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.14, freqStart: 500, freqEnd: 200, gain: 0.22 },
          { wave: 'pulse25', startSec: 0.08, durSec: 0.2, freqStart: 700, freqEnd: 1300, gain: 0.14 },
        ],
        0.3
      );
    case 'hawk':
      // Halcón en picada: chillido que cae
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.28, freqStart: 2400, freqEnd: 1100, gain: 0.14 },
          { wave: 'noise', startSec: 0.05, durSec: 0.25, freqStart: 1800, freqEnd: 900, gain: 0.06 },
        ],
                0.3
      );
    case 'mirror':
      // Portal de espejo: campanitas de cristal que suben con un brillo
      return renderToneEvents(
        [
          ...[84, 88, 91, 96].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.035, durSec: 0.12, freqStart: midiFreq(m), gain: 0.1, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.26, freqStart: midiFreq(72), freqEnd: midiFreq(84), gain: 0.16, decay: true },
        ],
        0.3
      );
    case 'warp':
      // Cruce por el espejo: barrido que baja y vuelve a subir del otro lado
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: 1400, freqEnd: 260, gain: 0.22 },
          { wave: 'triangle', startSec: 0.12, durSec: 0.16, freqStart: 260, freqEnd: 1600, gain: 0.22, decay: true },
          { wave: 'pulse12', startSec: 0.1, durSec: 0.18, freqStart: midiFreq(91), freqEnd: midiFreq(96), gain: 0.07, decay: true },
          { wave: 'noise', startSec: 0.08, durSec: 0.08, freqStart: 6000, gain: 0.05, decay: true },
        ],
        0.32
      );
    case 'light':
      // Rayo de luz: un zumbido fino que se apaga
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.2, freqStart: 2600, freqEnd: 1500, gain: 0.11, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.12, freqStart: midiFreq(88), gain: 0.06, decay: true },
        ],
        0.22
      );
    case 'glass':
      // Cristal trizado: chasquido agudo y astillas que tintinean
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 9000, freqEnd: 3000, gain: 0.22, decay: true },
          ...[100, 95, 98, 93].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.04 + i * 0.045, durSec: 0.08, freqStart: midiFreq(m), gain: 0.08, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(64), freqEnd: midiFreq(52), gain: 0.18, decay: true },
        ],
        0.38
      );
    case 'bubble_blow':
      // Soplar una pompa: un soplido suave y un "blub" que sube
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 1800, freqEnd: 900, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.02, durSec: 0.16, freqStart: midiFreq(67), freqEnd: midiFreq(79), gain: 0.2, decay: true },
          { wave: 'pulse25', startSec: 0.06, durSec: 0.08, freqStart: midiFreq(84), gain: 0.05, decay: true },
        ],
        0.22
      );
    case 'bubble_pop':
      // Pompa que revienta: un "plop" corto y unas gotitas
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.06, freqStart: 1300, freqEnd: 420, gain: 0.24, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 7000, gain: 0.08, decay: true },
          ...[91, 96].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.05 + i * 0.04, durSec: 0.05, freqStart: midiFreq(m), gain: 0.05, decay: true })),
        ],
        0.16
      );
    case 'bubble_trap':
      // Enemigo atrapado: la pompa se cierra con un acorde que flota
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: midiFreq(72), freqEnd: midiFreq(79), gain: 0.18, decay: true },
          ...[76, 79, 84].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.05 + i * 0.05, durSec: 0.14, freqStart: midiFreq(m), gain: 0.07, decay: true })),
        ],
        0.32
      );
    case 'float':
      // Burbuja (Y): un trino que sube despacio
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.34, freqStart: midiFreq(64), freqEnd: midiFreq(76), gain: 0.16, decay: true },
          ...[79, 83, 86, 91].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.06, durSec: 0.07, freqStart: midiFreq(m), gain: 0.05, decay: true })),
        ],
        0.36
      );
    case 'grow':
      // Crecer: un barrido que sube y un golpe grave al final
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.32, freqStart: midiFreq(48), freqEnd: midiFreq(72), gain: 0.12, decay: false },
          { wave: 'triangle', startSec: 0.28, durSec: 0.2, freqStart: midiFreq(40), freqEnd: midiFreq(36), gain: 0.25, decay: true },
          ...[79, 84].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.3 + i * 0.05, durSec: 0.08, freqStart: midiFreq(m), gain: 0.05, decay: true })),
        ],
        0.52
      );
    case 'shrink':
      // Encogerse: un barrido que baja hasta un pitido chiquito
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.22, freqStart: midiFreq(84), freqEnd: midiFreq(64), gain: 0.1, decay: false },
          { wave: 'pulse12', startSec: 0.22, durSec: 0.06, freqStart: midiFreq(96), gain: 0.06, decay: true },
        ],
        0.3
      );
    case 'giant_warn':
      // Se acaba el gigante: tres pitidos que bajan
      return renderToneEvents(
        [76, 72, 67].map((m, i) => ({ wave: 'pulse50' as WaveKind, startSec: i * 0.12, durSec: 0.08, freqStart: midiFreq(m), gain: 0.08, decay: true })),
        0.4
      );
    case 'crunch':
      // Galleta hecha migas: crujido de ruido con migas que rebotan
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 2200, freqEnd: 700, gain: 0.14, decay: true },
          { wave: 'noise', startSec: 0.07, durSec: 0.08, freqStart: 3200, freqEnd: 1500, gain: 0.08, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: midiFreq(50), freqEnd: midiFreq(43), gain: 0.15, decay: true },
        ],
        0.2
      );
    case 'trample':
      // Zarzas aplastadas: un crujido de ramitas
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 4200, gain: 0.07, decay: true },
          { wave: 'noise', startSec: 0.06, durSec: 0.05, freqStart: 3600, gain: 0.06, decay: true },
          { wave: 'pulse12', startSec: 0.02, durSec: 0.05, freqStart: midiFreq(62), freqEnd: midiFreq(55), gain: 0.05, decay: true },
        ],
        0.14
      );
    case 'grav_flip':
      // La gravedad se da vuelta: un barrido que sube y otro que cae
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.14, freqStart: midiFreq(60), freqEnd: midiFreq(84), gain: 0.1, decay: false },
          { wave: 'pulse12', startSec: 0.12, durSec: 0.16, freqStart: midiFreq(88), freqEnd: midiFreq(67), gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(43), freqEnd: midiFreq(55), gain: 0.14, decay: true },
        ],
        0.32
      );
    case 'grav_pad':
      // Placa de gravedad: un resorte que vibra
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: midiFreq(48), freqEnd: midiFreq(72), gain: 0.24, decay: true },
          ...[79, 83, 86].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.06 + i * 0.05, durSec: 0.06, freqStart: midiFreq(m), gain: 0.05, decay: true })),
        ],
        0.3
      );
    case 'astro_throw':
      // Estrella fugaz: un silbido brillante que se aleja
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.16, freqStart: midiFreq(96), freqEnd: midiFreq(84), gain: 0.07, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 6000, freqEnd: 3000, gain: 0.04, decay: true },
          { wave: 'pulse25', startSec: 0.04, durSec: 0.06, freqStart: midiFreq(100), gain: 0.04, decay: true },
        ],
        0.2
      );
    case 'star_flip':
      // Enemigo volteado: un giro que da la vuelta y un destello
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.1, freqStart: midiFreq(72), freqEnd: midiFreq(84), gain: 0.09, decay: false },
          { wave: 'pulse25', startSec: 0.1, durSec: 0.12, freqStart: midiFreq(84), freqEnd: midiFreq(64), gain: 0.08, decay: true },
          ...[91, 96].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.05 + i * 0.06, durSec: 0.07, freqStart: midiFreq(m), gain: 0.04, decay: true })),
        ],
        0.28
      );
    case 'meteor_break':
      // Roca de meteorito rota: un estruendo con piedras que caen
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 1800, freqEnd: 300, gain: 0.2, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.26, freqStart: midiFreq(40), freqEnd: midiFreq(26), gain: 0.32, decay: true },
          { wave: 'noise', startSec: 0.16, durSec: 0.12, freqStart: 2400, freqEnd: 900, gain: 0.08, decay: true },
        ],
        0.42
      );
    case 'comet_fall':
      // El Cometa cae aturdido: un silbido que baja y un golpe
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.4, freqStart: midiFreq(88), freqEnd: midiFreq(52), gain: 0.08, decay: false },
          { wave: 'noise', startSec: 0.36, durSec: 0.2, freqStart: 1200, freqEnd: 400, gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0.36, durSec: 0.24, freqStart: midiFreq(36), freqEnd: midiFreq(28), gain: 0.3, decay: true },
        ],
        0.64
      );
    case 'comet_shards':
      // Lluvia de esquirlas: campanitas de cristal que se dispersan
      return renderToneEvents(
        [86, 91, 83, 94, 88, 98].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.035, durSec: 0.09, freqStart: midiFreq(m), freqEnd: midiFreq(m - 5), gain: 0.05, decay: true })),
        0.32
      );
    case 'bestiary':
      // 3.19: especie nueva en el Bestiario: hoja que pasa y un arpegio curioso
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.07, freqStart: 2400, gain: 0.06, decay: true },
          ...[72, 76, 79, 83].map((m, i) => ({ wave: 'pulse25' as WaveKind, startSec: 0.05 + i * 0.06, durSec: i === 3 ? 0.26 : 0.07, freqStart: midiFreq(m), gain: 0.2 })),
          { wave: 'triangle', startSec: 0.23, durSec: 0.3, freqStart: midiFreq(55), gain: 0.18, decay: true },
        ],
        0.6
      );
    case 'wardrobe':
      // Vestuario: un frufrú de tela y un acorde mayor que sube y brilla
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.09, freqStart: 3200, freqEnd: 1400, gain: 0.07, decay: true },
          ...[67, 71, 74, 79].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.06 + i * 0.05, durSec: i === 3 ? 0.3 : 0.06, freqStart: midiFreq(m), gain: 0.16 })),
          { wave: 'pulse25', startSec: 0.21, durSec: 0.3, freqStart: midiFreq(91), freqEnd: midiFreq(86), gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0.21, durSec: 0.3, freqStart: midiFreq(55), gain: 0.16, decay: true },
        ],
        0.6
      );
    case 'fw_spark':
      // R-17: chispa: un chisporroteo agudo que sube y unos destellos
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 5000, freqEnd: 9000, gain: 0.07, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.07, freqStart: midiFreq(84), freqEnd: midiFreq(96), gain: 0.05, decay: true },
          ...[0.05, 0.09, 0.13].map((t, i) => ({ wave: 'pulse12' as WaveKind, startSec: t, durSec: 0.025, freqStart: midiFreq(98 + i * 2), gain: 0.03, decay: true })),
        ],
        0.18
      );
    case 'fuse_hiss':
      // R-17: la mecha prende: un siseo que se aleja
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.45, freqStart: 8000, freqEnd: 3500, gain: 0.08, decay: true },
          ...[0.08, 0.17, 0.29].map((t) => ({ wave: 'noise' as WaveKind, startSec: t, durSec: 0.02, freqStart: 9000, gain: 0.05, decay: true })),
        ],
        0.5
      );
    case 'crate_boom':
      // R-17: caja de pólvora: estampido grave y astillas
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.4, freqStart: 2200, freqEnd: 200, gain: 0.22, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.25, freqStart: midiFreq(43), freqEnd: midiFreq(26), gain: 0.32, decay: true },
          ...[0.06, 0.12, 0.2].map((t) => ({ wave: 'noise' as WaveKind, startSec: t, durSec: 0.03, freqStart: 5000, gain: 0.06, decay: true })),
        ],
        0.45
      );
    case 'mortar_boom':
      // R-17: el mortero dispara: un ¡bum! hueco, un silbido que sube y un eco
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(36), freqEnd: midiFreq(24), gain: 0.36, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.22, freqStart: 1200, freqEnd: 300, gain: 0.2, decay: true },
          { wave: 'pulse25', startSec: 0.08, durSec: 0.4, freqStart: midiFreq(72), freqEnd: midiFreq(96), gain: 0.05, decay: true },
          { wave: 'noise', startSec: 0.35, durSec: 0.2, freqStart: 900, freqEnd: 200, gain: 0.06, decay: true },
        ],
        0.6
      );
    case 'rocket_launch':
      // R-17: cohete: soplido con un silbido que sube
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.35, freqStart: 1500, freqEnd: 6000, gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0.02, durSec: 0.35, freqStart: midiFreq(76), freqEnd: midiFreq(100), gain: 0.05 },
        ],
        0.4
      );
    case 'rocket_bloom':
      // R-17: la palmera se abre: estallido y una lluvia de destellos que cae
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 3000, freqEnd: 400, gain: 0.17, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.18, freqStart: midiFreq(48), freqEnd: midiFreq(36), gain: 0.22, decay: true },
          ...[96, 93, 89, 86, 84, 81].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.1 + i * 0.06, durSec: 0.07, freqStart: midiFreq(m), gain: 0.04, decay: true })),
        ],
        0.6
      );
    case 'phoenix_cry':
      // R-17: grito del Fénix: un chillido que sube y se quiebra
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.28, freqStart: midiFreq(79), freqEnd: midiFreq(91), gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0.2, durSec: 0.22, freqStart: midiFreq(90), freqEnd: midiFreq(82), gain: 0.07, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.4, freqStart: 4000, freqEnd: 2000, gain: 0.04, decay: true },
        ],
        0.45
      );
    case 'phoenix_fall':
      // R-17: el disparo derriba al Fénix: un silbido que cae y un golpe
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.4, freqStart: midiFreq(88), freqEnd: midiFreq(60), gain: 0.09, decay: true },
          { wave: 'triangle', startSec: 0.32, durSec: 0.25, freqStart: midiFreq(38), freqEnd: midiFreq(26), gain: 0.32, decay: true },
          { wave: 'noise', startSec: 0.32, durSec: 0.25, freqStart: 1800, freqEnd: 300, gain: 0.14, decay: true },
          ...[0.6, 0.66, 0.72].map((t, i) => ({ wave: 'pulse12' as WaveKind, startSec: t, durSec: 0.05, freqStart: midiFreq(84 - i * 3), gain: 0.04, decay: true })),
        ],
        0.85
      );
    case 'cart_board':
      // R-18: subes a la vagoneta: un clanc metálico y las ruedas que arrancan
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.06, freqStart: midiFreq(67), gain: 0.1, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 6000, gain: 0.06, decay: true },
          ...[0.08, 0.16, 0.22, 0.27].map((t) => ({ wave: 'noise' as WaveKind, startSec: t, durSec: 0.025, freqStart: 3000, gain: 0.05, decay: true })),
          { wave: 'triangle', startSec: 0.06, durSec: 0.25, freqStart: midiFreq(40), freqEnd: midiFreq(47), gain: 0.18, decay: true },
        ],
        0.35
      );
    case 'cart_exit':
      // R-18: te bajas de un salto: un resorte corto
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.12, freqStart: midiFreq(62), freqEnd: midiFreq(74), gain: 0.08, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 5000, gain: 0.04, decay: true },
        ],
        0.16
      );
    case 'cart_bump':
      // R-18: la vagoneta rebota en el tope: un golpe de hierro y su eco
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(45), freqEnd: midiFreq(38), gain: 0.3, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.18, freqStart: midiFreq(81), gain: 0.05, decay: true },
          { wave: 'pulse12', startSec: 0.09, durSec: 0.14, freqStart: midiFreq(86), gain: 0.03, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 4000, gain: 0.08, decay: true },
        ],
        0.3
      );
    case 'cart_crash':
      // R-18: descarrila: chirrido, golpe y tablas que ruedan
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.18, freqStart: midiFreq(95), freqEnd: midiFreq(88), gain: 0.05 },
          { wave: 'noise', startSec: 0.12, durSec: 0.3, freqStart: 2500, freqEnd: 300, gain: 0.18, decay: true },
          { wave: 'triangle', startSec: 0.12, durSec: 0.2, freqStart: midiFreq(40), freqEnd: midiFreq(28), gain: 0.28, decay: true },
          ...[0.3, 0.38, 0.44].map((t) => ({ wave: 'noise' as WaveKind, startSec: t, durSec: 0.03, freqStart: 1500, gain: 0.06, decay: true })),
        ],
        0.55
      );
    case 'cart_ram':
      // R-18: la vagoneta arrolla a un bicho: ¡pum! y un saltito agudo
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.08, freqStart: 3000, freqEnd: 800, gain: 0.14, decay: true },
          { wave: 'pulse25', startSec: 0.03, durSec: 0.12, freqStart: midiFreq(72), freqEnd: midiFreq(88), gain: 0.07, decay: true },
        ],
        0.18
      );
    case 'rail_lay':
      // R-18: tiendes rieles: tres martillazos sobre los clavos
      return renderToneEvents(
        [0, 0.07, 0.14].flatMap((t, i) => [
          { wave: 'pulse12' as WaveKind, startSec: t, durSec: 0.05, freqStart: midiFreq(86 + i * 2), gain: 0.06, decay: true },
          { wave: 'noise' as WaveKind, startSec: t, durSec: 0.025, freqStart: 6000, gain: 0.06, decay: true },
        ]),
        0.24
      );
    case 'switch_flip':
      // R-18: la palanca de la aguja: clac-clac
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 5000, gain: 0.1, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.04, freqStart: midiFreq(64), gain: 0.08, decay: true },
          { wave: 'noise', startSec: 0.08, durSec: 0.03, freqStart: 4000, gain: 0.08, decay: true },
          { wave: 'pulse25', startSec: 0.08, durSec: 0.05, freqStart: midiFreq(69), gain: 0.07, decay: true },
        ],
        0.16
      );
    case 'switch_launch':
      // R-18: la aguja en subida lanza la vagoneta: un ¡fiu! que sube
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.3, freqStart: midiFreq(60), freqEnd: midiFreq(84), gain: 0.09, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(43), freqEnd: midiFreq(55), gain: 0.22, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.15, freqStart: 2000, freqEnd: 6000, gain: 0.05, decay: true },
        ],
        0.35
      );
    case 'coal_smash':
      // R-18: el carbón revienta: crujido grave y piedritas
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 1800, freqEnd: 250, gain: 0.2, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(38), freqEnd: midiFreq(30), gain: 0.3, decay: true },
          ...[0.1, 0.16, 0.23, 0.31].map((t) => ({ wave: 'noise' as WaveKind, startSec: t, durSec: 0.02, freqStart: 7000, gain: 0.05, decay: true })),
        ],
        0.4
      );
    case 'express_whistle':
      // R-18: el silbato del Expreso: dos notas largas (re-si) con vibrato de vapor
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.35, freqStart: midiFreq(86), gain: 0.07 },
          { wave: 'pulse25', startSec: 0, durSec: 0.35, freqStart: midiFreq(81), gain: 0.05 },
          { wave: 'pulse50', startSec: 0.38, durSec: 0.5, freqStart: midiFreq(83), freqEnd: midiFreq(82), gain: 0.07 },
          { wave: 'pulse25', startSec: 0.38, durSec: 0.5, freqStart: midiFreq(78), gain: 0.05 },
          { wave: 'noise', startSec: 0, durSec: 0.9, freqStart: 7000, gain: 0.02 },
        ],
        0.95
      );
    case 'express_brake':
      // R-18: frena contra el tope: chirrido largo y un golpe
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.3, freqStart: midiFreq(97), freqEnd: midiFreq(91), gain: 0.05 },
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 6000, freqEnd: 3000, gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0.25, durSec: 0.2, freqStart: midiFreq(36), freqEnd: midiFreq(30), gain: 0.3, decay: true },
        ],
        0.5
      );
    case 'express_crash':
      // R-18: el Expreso vuelca: estruendo de hierro, vapor y tuercas
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.45, freqStart: midiFreq(36), freqEnd: midiFreq(22), gain: 0.38, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.5, freqStart: 2500, freqEnd: 150, gain: 0.24, decay: true },
          { wave: 'noise', startSec: 0.3, durSec: 0.6, freqStart: 7000, freqEnd: 4000, gain: 0.05, decay: true },
          ...[0.45, 0.55, 0.62].map((t, i) => ({ wave: 'pulse12' as WaveKind, startSec: t, durSec: 0.05, freqStart: midiFreq(88 - i * 4), gain: 0.04, decay: true })),
        ],
        0.95
      );
    case 'tide_rise':
      // R-19: soplas la caracola y la marea sube: un cuerno que asciende y el agua que crece
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.55, freqStart: midiFreq(55), freqEnd: midiFreq(62), gain: 0.08 },
          { wave: 'triangle', startSec: 0, durSec: 0.55, freqStart: midiFreq(43), freqEnd: midiFreq(50), gain: 0.2 },
          { wave: 'noise', startSec: 0.1, durSec: 0.6, freqStart: 600, freqEnd: 2600, gain: 0.07 },
        ],
        0.75
      );
    case 'tide_fall':
      // R-19: la caracola baja y el agua se retira por la arena
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.55, freqStart: midiFreq(62), freqEnd: midiFreq(55), gain: 0.08 },
          { wave: 'triangle', startSec: 0, durSec: 0.55, freqStart: midiFreq(50), freqEnd: midiFreq(43), gain: 0.2 },
          { wave: 'noise', startSec: 0.1, durSec: 0.6, freqStart: 2600, freqEnd: 400, gain: 0.07, decay: true },
        ],
        0.75
      );
    case 'clam_open':
      // R-19: la almeja gigante se abre: un crujido grave y unas burbujas
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(33), freqEnd: midiFreq(40), gain: 0.24, decay: true },
          ...[0.12, 0.2, 0.26, 0.33].map((t, i) => ({ wave: 'pulse12' as WaveKind, startSec: t, durSec: 0.04, freqStart: midiFreq(79 + i * 3), freqEnd: midiFreq(84 + i * 3), gain: 0.04, decay: true })),
        ],
        0.42
      );
    case 'clam_shut':
      // R-19: la almeja se cierra de golpe
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(42), freqEnd: midiFreq(30), gain: 0.32, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 2500, freqEnd: 800, gain: 0.12, decay: true },
        ],
        0.2
      );
    case 'saw_lunge':
      // R-19: el pez sierra embiste: un zumbido de sierra que corta el agua
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.22, freqStart: midiFreq(70), freqEnd: midiFreq(82), gain: 0.05, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.25, freqStart: 1500, freqEnd: 5000, gain: 0.08, decay: true },
        ],
        0.28
      );
    case 'king_stranded':
      // R-19: el Rey Campanacha queda varado: un golpe en la arena y un bocinazo triste
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(40), freqEnd: midiFreq(28), gain: 0.34, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.18, freqStart: 1200, freqEnd: 300, gain: 0.14, decay: true },
          { wave: 'pulse25', startSec: 0.2, durSec: 0.25, freqStart: midiFreq(64), freqEnd: midiFreq(62), gain: 0.07 },
          { wave: 'pulse25', startSec: 0.47, durSec: 0.4, freqStart: midiFreq(60), freqEnd: midiFreq(55), gain: 0.07, decay: true },
        ],
        0.9
      );
    case 'bell_toll':
      // R-19: la campana del Rey: un tañido hondo con sus armónicos
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 1.0, freqStart: midiFreq(45), gain: 0.3, decay: true },
          { wave: 'pulse50', startSec: 0, durSec: 0.9, freqStart: midiFreq(69), gain: 0.07, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.7, freqStart: midiFreq(76), gain: 0.04, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.5, freqStart: midiFreq(81) * 1.01, gain: 0.03, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 6000, gain: 0.06, decay: true },
        ],
        1.05
      );
    case 'globe_tilt':
      // R-21: the globe tips over: glass creaks, the snow rushes and a music-box run slides down
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.45, freqStart: 5000, freqEnd: 1500, gain: 0.06, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.25, freqStart: midiFreq(43), freqEnd: midiFreq(38), gain: 0.2, decay: true },
          ...[89, 86, 82, 79].map((n, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.05 + i * 0.06, durSec: 0.22, freqStart: midiFreq(n), gain: 0.04, decay: true })),
        ],
        0.6
      );
    case 'globe_level':
      // R-21: the globe settles level: a soft thud and a music-box chord
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.18, freqStart: midiFreq(41), freqEnd: midiFreq(36), gain: 0.24, decay: true },
          ...[77, 81, 84].map((n, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.04 + i * 0.03, durSec: 0.4, freqStart: midiFreq(n), gain: 0.04, decay: true })),
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 6000, gain: 0.025, decay: true },
        ],
        0.6
      );
    case 'gift_slide':
      // R-21: a present slides over the snow: a short scrape
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 2600, freqEnd: 1800, gain: 0.05, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.08, freqStart: midiFreq(70), freqEnd: midiFreq(67), gain: 0.025, decay: true },
        ],
        0.16
      );
    case 'gift_land':
      // R-21: a present lands: a cardboard thump and a tiny bell
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(50), freqEnd: midiFreq(40), gain: 0.26, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 1200, gain: 0.07, decay: true },
          { wave: 'pulse12', startSec: 0.03, durSec: 0.2, freqStart: midiFreq(93), gain: 0.03, decay: true },
        ],
        0.26
      );
    case 'gift_squash':
      // R-21: a sliding present flattens a critter: a squeaky boing and a pop of ribbons
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.16, freqStart: midiFreq(79), freqEnd: midiFreq(60), gain: 0.07 },
          { wave: 'triangle', startSec: 0, durSec: 0.14, freqStart: midiFreq(52), freqEnd: midiFreq(40), gain: 0.24, decay: true },
          ...[84, 88, 91].map((n, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.14 + i * 0.05, durSec: 0.12, freqStart: midiFreq(n), gain: 0.04, decay: true })),
        ],
        0.4
      );
    case 'golem_step':
      // R-21: a heavy gingerbread footstep that crunches the snow
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(33), freqEnd: midiFreq(28), gain: 0.3, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 1800, freqEnd: 600, gain: 0.06, decay: true },
        ],
        0.22
      );
    case 'golem_lift':
      // R-21: the Golem lifts a foot (or gets back up): a creak of baked dough that rises
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.4, freqStart: midiFreq(40), freqEnd: midiFreq(52), gain: 0.07 },
          { wave: 'noise', startSec: 0, durSec: 0.35, freqStart: 600, freqEnd: 1400, gain: 0.05 },
        ],
        0.45
      );
    case 'golem_stomp':
      // R-21: the stomp: a deep boom, the shockwave over the snow and the glass ringing
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.4, freqStart: midiFreq(31), freqEnd: midiFreq(22), gain: 0.42, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.45, freqStart: 1400, freqEnd: 200, gain: 0.16, decay: true },
          ...[96, 91].map((n, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.08 + i * 0.05, durSec: 0.4, freqStart: midiFreq(n), gain: 0.025, decay: true })),
        ],
        0.6
      );
    case 'ghost_on':
      // R-23: you slip out of your body: a hollow whoosh that wavers upwards
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.35, freqStart: 800, freqEnd: 3000, gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.4, freqStart: midiFreq(60), freqEnd: midiFreq(79), gain: 0.16, decay: true },
          { wave: 'pulse50', startSec: 0.1, durSec: 0.3, freqStart: midiFreq(72), freqEnd: midiFreq(84), gain: 0.03 },
        ],
        0.45
      );
    case 'ghost_off':
      // R-23: back into your body: the whoosh falls with a soft thump
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 2800, freqEnd: 700, gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.25, freqStart: midiFreq(76), freqEnd: midiFreq(55), gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0.22, durSec: 0.08, freqStart: midiFreq(43), gain: 0.2, decay: true },
        ],
        0.34
      );
    case 'ghost_warn':
      // R-23: the ghost form is fading: three wobbling chimes
      return renderToneEvents(
        [0, 1, 2].map((i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.12, durSec: 0.1, freqStart: midiFreq(81 - i * 2), freqEnd: midiFreq(80 - i * 2), gain: 0.05, decay: true })),
        0.38
      );
    case 'possess':
      // R-23: you slip inside a critter: a swirl down and a metallic clank
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.25, freqStart: midiFreq(84), freqEnd: midiFreq(60), gain: 0.06 },
          { wave: 'noise', startSec: 0, durSec: 0.25, freqStart: 4000, freqEnd: 1200, gain: 0.04, decay: true },
          { wave: 'triangle', startSec: 0.22, durSec: 0.12, freqStart: midiFreq(55), freqEnd: midiFreq(50), gain: 0.24, decay: true },
          { wave: 'pulse12', startSec: 0.22, durSec: 0.08, freqStart: midiFreq(91), gain: 0.04, decay: true },
        ],
        0.4
      );
    case 'unpossess':
      // R-23: you pop back out of the critter
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.18, freqStart: midiFreq(55), freqEnd: midiFreq(79), gain: 0.18, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 1500, freqEnd: 5000, gain: 0.04, decay: true },
        ],
        0.22
      );
    case 'plate_clunk':
      // R-23: a heavy iron plate sinks under the armor
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(40), freqEnd: midiFreq(31), gain: 0.38, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 1200, freqEnd: 300, gain: 0.08, decay: true },
          { wave: 'pulse12', startSec: 0.02, durSec: 0.1, freqStart: midiFreq(76), gain: 0.03, decay: true },
        ],
        0.25
      );
    case 'gate_raise':
      // R-23: an iron portcullis rattles up on its chains
      return renderToneEvents(
        [
          ...[0, 1, 2, 3, 4, 5].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.07, durSec: 0.05, freqStart: midiFreq(60 + i), gain: 0.05, decay: true })),
          { wave: 'noise', startSec: 0, durSec: 0.45, freqStart: 900, freqEnd: 1500, gain: 0.04 },
          { wave: 'triangle', startSec: 0.45, durSec: 0.12, freqStart: midiFreq(48), gain: 0.22, decay: true },
        ],
        0.6
      );
    case 'specter_poof':
      // R-23: a sheet specter vanishes in a puff
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 2500, freqEnd: 6000, gain: 0.08, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(72), freqEnd: midiFreq(96), gain: 0.12, decay: true },
        ],
        0.24
      );
    case 'duke_laugh':
      // R-23: the Phantom Duke laughs: "ho, ho, ho" with a long wobble
      return renderToneEvents(
        [0, 1, 2].map((i) => ({ wave: 'pulse50' as WaveKind, startSec: i * 0.16, durSec: 0.13, freqStart: midiFreq(57 - i), freqEnd: midiFreq(52 - i), gain: 0.07, decay: true })),
        0.55
      );
    case 'duke_swoop':
      // R-23: the Duke swoops down with a ghostly howl
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.5, freqStart: midiFreq(79), freqEnd: midiFreq(62), gain: 0.14 },
          { wave: 'noise', startSec: 0, durSec: 0.45, freqStart: 3000, freqEnd: 900, gain: 0.04, decay: true },
        ],
        0.55
      );
    case 'duke_spooked':
      // R-23: a ghost frightens the Duke: a shriek that slides way up
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.35, freqStart: midiFreq(72), freqEnd: midiFreq(96), gain: 0.07 },
          { wave: 'pulse12', startSec: 0.05, durSec: 0.3, freqStart: midiFreq(79), freqEnd: midiFreq(100), gain: 0.04 },
        ],
        0.42
      );
    case 'duke_thud':
      // R-23: the solid, frightened Duke hits the ballroom floor
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.28, freqStart: midiFreq(38), freqEnd: midiFreq(26), gain: 0.4, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 1400, freqEnd: 400, gain: 0.1, decay: true },
        ],
        0.32
      );
    case 'ghost_flame':
      // R-23: a wisp of cold green fire flickers out
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.22, freqStart: 1200, freqEnd: 2600, gain: 0.05, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.2, freqStart: midiFreq(67), freqEnd: midiFreq(74), gain: 0.04, decay: true },
        ],
        0.26
      );
    case 'time_rewind':
      // R-24: the hourglass turns back: a shimmer that runs backwards up
      return renderToneEvents(
        [
          ...[0, 1, 2, 3, 4].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.05, durSec: 0.08, freqStart: midiFreq(88 - i * 3), gain: 0.04, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.32, freqStart: midiFreq(79), freqEnd: midiFreq(64), gain: 0.14 },
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 5000, freqEnd: 1800, gain: 0.03, decay: true },
        ],
        0.38
      );
    case 'time_age':
      // R-24: the hourglass runs forward: falling sand and a deep chime
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.32, freqStart: 1800, freqEnd: 600, gain: 0.05 },
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(64), freqEnd: midiFreq(52), gain: 0.16, decay: true },
          { wave: 'pulse25', startSec: 0.18, durSec: 0.2, freqStart: midiFreq(57), gain: 0.04, decay: true },
        ],
        0.4
      );
    case 'ruin_crumble':
      // R-24: an ancient wall crumbles into rubble
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.45, freqStart: 900, freqEnd: 200, gain: 0.12, decay: true },
          ...[0, 1, 2, 3].map((i) => ({ wave: 'triangle' as WaveKind, startSec: i * 0.08, durSec: 0.08, freqStart: midiFreq(43 - i * 2), gain: 0.22, decay: true })),
        ],
        0.5
      );
    case 'ruin_rise':
      // R-24: the rubble rises back into a wall: stones fly up and lock
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 250, freqEnd: 1100, gain: 0.08 },
          ...[0, 1, 2].map((i) => ({ wave: 'triangle' as WaveKind, startSec: i * 0.07, durSec: 0.07, freqStart: midiFreq(36 + i * 4), gain: 0.2, decay: true })),
          { wave: 'triangle', startSec: 0.3, durSec: 0.12, freqStart: midiFreq(45), gain: 0.32, decay: true },
        ],
        0.44
      );
    case 'bridge_rot':
      // R-24: planks go soft and crack
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.08, freqStart: 3000, freqEnd: 900, gain: 0.12, decay: true },
          { wave: 'noise', startSec: 0.1, durSec: 0.1, freqStart: 2200, freqEnd: 500, gain: 0.1, decay: true },
          { wave: 'triangle', startSec: 0.05, durSec: 0.3, freqStart: midiFreq(50), freqEnd: midiFreq(38), gain: 0.16, decay: true },
        ],
        0.36
      );
    case 'bridge_mend':
      // R-24: the planks knit back together: a wooden knock-knock
      return renderToneEvents(
        [
          ...[0, 1, 2].map((i) => ({ wave: 'triangle' as WaveKind, startSec: i * 0.08, durSec: 0.06, freqStart: midiFreq(62 + i * 5), gain: 0.22, decay: true })),
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 2000, gain: 0.05, decay: true },
        ],
        0.3
      );
    case 'tree_grow':
      // R-24: a tree shoots up: a rising rustle and a bright arpeggio
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.4, freqStart: 1200, freqEnd: 4000, gain: 0.05 },
          ...[0, 1, 2, 3].map((i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.07, durSec: 0.1, freqStart: midiFreq(64 + [0, 4, 7, 12][i]), gain: 0.05, decay: true })),
        ],
        0.44
      );
    case 'tree_shrink':
      // R-24: a tree shrinks back: the same rustle, falling
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.35, freqStart: 4000, freqEnd: 1000, gain: 0.05 },
          ...[0, 1, 2, 3].map((i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.07, durSec: 0.1, freqStart: midiFreq(76 - [0, 3, 7, 12][i]), gain: 0.05, decay: true })),
        ],
        0.4
      );
    case 'critter_young':
      // R-24: a critter turns young: a squeaky little chirp
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.08, freqStart: midiFreq(84), freqEnd: midiFreq(91), gain: 0.06 },
          { wave: 'pulse25', startSec: 0.1, durSec: 0.1, freqStart: midiFreq(88), freqEnd: midiFreq(96), gain: 0.06, decay: true },
        ],
        0.24
      );
    case 'critter_old':
      // R-24: a critter grows old: a creaky groan
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.35, freqStart: midiFreq(52), freqEnd: midiFreq(45), gain: 0.06, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 600, freqEnd: 300, gain: 0.03, decay: true },
        ],
        0.4
      );
    case 'mummy_dust':
      // R-24: a critter crumbles into dust
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.5, freqStart: 3500, freqEnd: 400, gain: 0.08, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(55), freqEnd: midiFreq(43), gain: 0.1, decay: true },
        ],
        0.52
      );
    case 'fossil':
      // R-24: a scarab hardens into stone: a crackle and a solid clack
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.15, freqStart: 4000, freqEnd: 1500, gain: 0.06, decay: true },
          { wave: 'triangle', startSec: 0.12, durSec: 0.12, freqStart: midiFreq(60), gain: 0.26, decay: true },
          { wave: 'pulse12', startSec: 0.12, durSec: 0.06, freqStart: midiFreq(84), gain: 0.04, decay: true },
        ],
        0.28
      );
    case 'sphinx_step':
      // R-24: a heavy stone paw on the floor
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(36), freqEnd: midiFreq(30), gain: 0.3, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 700, gain: 0.04, decay: true },
        ],
        0.15
      );
    case 'sphinx_roar':
      // R-24: the Eon Sphinx roars before it pounces
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.55, freqStart: midiFreq(45), freqEnd: midiFreq(40), gain: 0.08 },
          { wave: 'noise', startSec: 0, durSec: 0.55, freqStart: 500, freqEnd: 250, gain: 0.1, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.5, freqStart: midiFreq(33), gain: 0.2, decay: true },
        ],
        0.6
      );
    case 'sphinx_pounce':
      // R-24: the Sphinx leaps: a rush of air
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.35, freqStart: 800, freqEnd: 2600, gain: 0.07 },
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(43), freqEnd: midiFreq(55), gain: 0.16, decay: true },
        ],
        0.38
      );
    case 'sphinx_land':
      // R-24: it lands: a thud that shakes the hall
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(36), freqEnd: midiFreq(24), gain: 0.42, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.22, freqStart: 1100, freqEnd: 300, gain: 0.1, decay: true },
        ],
        0.34
      );
    case 'sphinx_crash':
      // R-24: the rotten bridge gives way under it: crack, fall, crash
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 3000, freqEnd: 1200, gain: 0.12, decay: true },
          { wave: 'triangle', startSec: 0.08, durSec: 0.35, freqStart: midiFreq(60), freqEnd: midiFreq(36), gain: 0.16 },
          { wave: 'triangle', startSec: 0.42, durSec: 0.35, freqStart: midiFreq(31), freqEnd: midiFreq(22), gain: 0.45, decay: true },
          { wave: 'noise', startSec: 0.42, durSec: 0.4, freqStart: 900, freqEnd: 200, gain: 0.14, decay: true },
        ],
        0.85
      );
    case 'sphinx_sand':
      // R-24: in its fury, the Sphinx's landing throws up clumps of sand
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 2200, freqEnd: 700, gain: 0.08, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.15, freqStart: midiFreq(55), freqEnd: midiFreq(67), gain: 0.04, decay: true },
        ],
        0.32
      );
    case 'blink_close':
      // R-25: you close your eyes: a soft falling shimmer and a low hum
      return renderToneEvents(
        [
          ...[0, 1, 2, 3].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.045, durSec: 0.1, freqStart: midiFreq(84 - i * 4), gain: 0.035, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.34, freqStart: midiFreq(67), freqEnd: midiFreq(55), gain: 0.15 },
        ],
        0.4
      );
    case 'blink_open':
      // R-25: you open your eyes: the shimmer rises back, a little brighter
      return renderToneEvents(
        [
          ...[0, 1, 2, 3].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.045, durSec: 0.1, freqStart: midiFreq(72 + i * 4), gain: 0.035, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(60), freqEnd: midiFreq(72), gain: 0.14 },
        ],
        0.36
      );
    case 'door_plant':
      // R-25: the memory door pops up out of the ground with a little chime
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(55), freqEnd: midiFreq(67), gain: 0.22, decay: true },
          { wave: 'pulse25', startSec: 0.08, durSec: 0.1, freqStart: midiFreq(79), gain: 0.07, decay: true },
          { wave: 'pulse25', startSec: 0.16, durSec: 0.18, freqStart: midiFreq(84), gain: 0.07, decay: true },
        ],
        0.38
      );
    case 'door_fold':
      // R-25: the door folds flat like a paper card
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 3000, freqEnd: 1200, gain: 0.04, decay: true },
          { wave: 'triangle', startSec: 0.02, durSec: 0.16, freqStart: midiFreq(72), freqEnd: midiFreq(60), gain: 0.16, decay: true },
        ],
        0.22
      );
    case 'door_through':
      // R-25: through the memory door: a dreamy swirl that lands softly
      return renderToneEvents(
        [
          ...[0, 1, 2, 3, 4, 5].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.04, durSec: 0.09, freqStart: midiFreq([72, 76, 79, 83, 79, 76][i]), gain: 0.04, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.4, freqStart: midiFreq(64), freqEnd: midiFreq(71), gain: 0.13 },
          { wave: 'noise', startSec: 0, durSec: 0.25, freqStart: 6000, freqEnd: 2500, gain: 0.02, decay: true },
        ],
        0.46
      );
    case 'telly_static':
      // R-25: a floating TV spits a spark of soft static
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.22, freqStart: 7000, freqEnd: 3000, gain: 0.05, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.12, freqStart: midiFreq(91), freqEnd: midiFreq(86), gain: 0.025, decay: true },
        ],
        0.26
      );
    case 'ducky_squeak':
      // R-25: a rubber duck squeaks as it hops
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.08, freqStart: midiFreq(81), freqEnd: midiFreq(88), gain: 0.09, decay: true },
          { wave: 'pulse25', startSec: 0.09, durSec: 0.06, freqStart: midiFreq(86), freqEnd: midiFreq(83), gain: 0.06, decay: true },
        ],
        0.18
      );
    case 'doorling_creak':
      // R-25: a little door creaks open before it charges
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.28, freqStart: midiFreq(50), freqEnd: midiFreq(58), gain: 0.05 },
          { wave: 'noise', startSec: 0, durSec: 0.28, freqStart: 900, freqEnd: 1400, gain: 0.025 },
          { wave: 'triangle', startSec: 0.26, durSec: 0.06, freqStart: midiFreq(62), gain: 0.14, decay: true },
        ],
        0.34
      );
    case 'set_static':
      // R-25: the Dreaming Set hums and spits static sparks
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.4, freqStart: 6000, freqEnd: 2200, gain: 0.06, decay: true },
          { wave: 'pulse50', startSec: 0, durSec: 0.36, freqStart: midiFreq(43), gain: 0.05, decay: true },
          { wave: 'pulse12', startSec: 0.05, durSec: 0.2, freqStart: midiFreq(95), freqEnd: midiFreq(88), gain: 0.02, decay: true },
        ],
        0.44
      );
    case 'lights_off':
      // R-26: the switch clicks and the tubes die down with a falling hum
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 5000, gain: 0.08, decay: true },
          { wave: 'pulse50', startSec: 0.02, durSec: 0.36, freqStart: midiFreq(46), freqEnd: midiFreq(31), gain: 0.07, decay: true },
          { wave: 'pulse12', startSec: 0.02, durSec: 0.22, freqStart: midiFreq(82), freqEnd: midiFreq(70), gain: 0.02, decay: true },
        ],
        0.42
      );
    case 'lights_on':
      // R-26: the switch clicks, the tubes tink-tink and buzz back to life
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 5000, gain: 0.08, decay: true },
          { wave: 'pulse12', startSec: 0.04, durSec: 0.04, freqStart: midiFreq(88), gain: 0.05, decay: true },
          { wave: 'pulse12', startSec: 0.11, durSec: 0.04, freqStart: midiFreq(88), gain: 0.05, decay: true },
          { wave: 'pulse50', startSec: 0.14, durSec: 0.3, freqStart: midiFreq(34), freqEnd: midiFreq(46), gain: 0.06 },
        ],
        0.46
      );
    case 'seam_open':
      // R-26: a chalk door on a seam, and the wall swings open with a creak
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.14, freqStart: 2600, freqEnd: 1800, gain: 0.04 },
          { wave: 'pulse12', startSec: 0.12, durSec: 0.3, freqStart: midiFreq(52), freqEnd: midiFreq(59), gain: 0.05 },
          { wave: 'triangle', startSec: 0.36, durSec: 0.16, freqStart: midiFreq(67), freqEnd: midiFreq(74), gain: 0.15, decay: true },
        ],
        0.54
      );
    case 'chalk_draw':
      // R-26: a quick scratch of chalk on the wallpaper
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 4200, freqEnd: 3000, gain: 0.05, decay: true },
          { wave: 'noise', startSec: 0.07, durSec: 0.05, freqStart: 3800, freqEnd: 2800, gain: 0.04, decay: true },
        ],
        0.14
      );
    case 'loop_break':
      // R-26: the hallway notices your mark: a hum that bends and lets go
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.5, freqStart: midiFreq(43), freqEnd: midiFreq(50), gain: 0.06 },
          ...[0, 1, 2].map((i) => ({ wave: 'triangle' as WaveKind, startSec: 0.18 + i * 0.08, durSec: 0.14, freqStart: midiFreq([62, 66, 69][i]), gain: 0.12, decay: true })),
        ],
        0.6
      );
    case 'loop_hum':
      // R-26: a faint déjà-vu: the same little two-note hum, twice
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.12, freqStart: midiFreq(62), gain: 0.05, decay: true },
          { wave: 'pulse25', startSec: 0.13, durSec: 0.12, freqStart: midiFreq(65), gain: 0.05, decay: true },
          { wave: 'pulse25', startSec: 0.34, durSec: 0.12, freqStart: midiFreq(62), gain: 0.035, decay: true },
          { wave: 'pulse25', startSec: 0.47, durSec: 0.12, freqStart: midiFreq(65), gain: 0.035, decay: true },
        ],
        0.62
      );
    case 'cabinet_shuffle':
      // R-26: a filing cabinet scrapes one step across the carpet
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 700, freqEnd: 400, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: midiFreq(38), freqEnd: midiFreq(33), gain: 0.18, decay: true },
          { wave: 'pulse12', startSec: 0.08, durSec: 0.04, freqStart: midiFreq(76), gain: 0.02, decay: true },
        ],
        0.18
      );
    case 'tube_buzz':
      // R-26: a flicker tube crackles and drops a spark
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.18, freqStart: midiFreq(46), gain: 0.05, decay: true },
          { wave: 'noise', startSec: 0.02, durSec: 0.1, freqStart: 6000, freqEnd: 3000, gain: 0.04, decay: true },
        ],
        0.22
      );
    case 'caution_hop':
      // R-26: a wet-floor sign clacks and hops
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 2500, gain: 0.06, decay: true },
          { wave: 'pulse25', startSec: 0.01, durSec: 0.09, freqStart: midiFreq(67), freqEnd: midiFreq(74), gain: 0.07, decay: true },
        ],
        0.14
      );
    case 'flicker_fall':
      // R-26: Old Flicker's battery runs out: a dying whine before it drops
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.45, freqStart: midiFreq(84), freqEnd: midiFreq(60), gain: 0.04 },
          { wave: 'pulse50', startSec: 0, durSec: 0.45, freqStart: midiFreq(46), freqEnd: midiFreq(34), gain: 0.05, decay: true },
        ],
        0.5
      );
    case 'flicker_buzz':
      // R-26: Old Flicker buzzes loudly and drops its sparks
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.3, freqStart: midiFreq(41), gain: 0.07, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.3, freqStart: midiFreq(53), gain: 0.03, decay: true },
          { wave: 'noise', startSec: 0.04, durSec: 0.16, freqStart: 7000, freqEnd: 3500, gain: 0.04, decay: true },
        ],
        0.36
      );
    case 'copy':
      // R-27: a data block goes onto the clipboard: two quick rising blips
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.05, freqStart: midiFreq(76), gain: 0.07, decay: true },
          { wave: 'pulse12', startSec: 0.05, durSec: 0.07, freqStart: midiFreq(83), gain: 0.07, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.02, freqStart: 8000, gain: 0.02, decay: true },
        ],
        0.14
      );
    case 'paste':
      // R-27: a copy pops into place: a low thunk and a bright blip on top
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: midiFreq(50), freqEnd: midiFreq(43), gain: 0.2, decay: true },
          { wave: 'pulse25', startSec: 0.02, durSec: 0.07, freqStart: midiFreq(84), freqEnd: midiFreq(79), gain: 0.06, decay: true },
        ],
        0.12
      );
    case 'paste_dissolve':
      // R-27: the oldest copy crumbles into pixels: a falling crackle
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.26, freqStart: 6000, freqEnd: 900, gain: 0.05, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.22, freqStart: midiFreq(79), freqEnd: midiFreq(55), gain: 0.03, decay: true },
        ],
        0.3
      );
    case 'byte_bounce':
      // R-27: a bounce byte flings you up: a springy square sweep
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.22, freqStart: midiFreq(55), freqEnd: midiFreq(84), gain: 0.08, decay: true },
          { wave: 'pulse12', startSec: 0.06, durSec: 0.12, freqStart: midiFreq(91), gain: 0.025, decay: true },
        ],
        0.26
      );
    case 'heavy_thud':
      // R-27: a heavy byte lands: a deep, crunchy thud
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: midiFreq(36), freqEnd: midiFreq(26), gain: 0.28, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 900, freqEnd: 300, gain: 0.09, decay: true },
        ],
        0.26
      );
    case 'glitch_gate':
      // R-27: a corrupted gate is repaired: scrambled blips settle into a chord
      return renderToneEvents(
        [
          ...[0, 1, 2, 3, 4].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.035, durSec: 0.03, freqStart: midiFreq([81, 70, 88, 64, 77][i]), gain: 0.04, decay: true })),
          ...[0, 1, 2].map((i) => ({ wave: 'triangle' as WaveKind, startSec: 0.2 + i * 0.06, durSec: 0.22, freqStart: midiFreq([64, 68, 71][i]), gain: 0.13, decay: true })),
        ],
        0.52
      );
    case 'shard_copy':
      // R-27: you copy a shard of the Fragmented Sprite: a glassy two-note chime
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(79), gain: 0.14, decay: true },
          { wave: 'triangle', startSec: 0.07, durSec: 0.16, freqStart: midiFreq(86), gain: 0.12, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.04, freqStart: midiFreq(98), gain: 0.02, decay: true },
        ],
        0.26
      );
    case 'shard_restore':
      // R-27: a shard goes back into the checksum: a bright rising arpeggio
      return renderToneEvents(
        [
          ...[0, 1, 2, 3].map((i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.06, durSec: 0.12, freqStart: midiFreq([72, 76, 79, 84][i]), gain: 0.07, decay: true })),
          { wave: 'noise', startSec: 0.2, durSec: 0.1, freqStart: 7000, freqEnd: 4000, gain: 0.03, decay: true },
        ],
        0.44
      );
    case 'sprite_blink':
      // R-27: the Fragmented Sprite blinks away: a warbling zap
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.16, freqStart: midiFreq(88), freqEnd: midiFreq(60), gain: 0.05, decay: true },
          { wave: 'pulse12', startSec: 0.1, durSec: 0.14, freqStart: midiFreq(60), freqEnd: midiFreq(90), gain: 0.04, decay: true },
        ],
        0.28
      );
    case 'glitch_shot':
      // R-27: a glitch pixel spits out: a short burst of digital noise
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 9000, freqEnd: 5000, gain: 0.04, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.08, freqStart: midiFreq(74), freqEnd: midiFreq(67), gain: 0.04, decay: true },
        ],
        0.1
      );
    case 'slime_split':
      // R-27: a checker slime splits in two: a wet pop, then two little blips
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: midiFreq(48), freqEnd: midiFreq(60), gain: 0.18, decay: true },
          { wave: 'pulse25', startSec: 0.08, durSec: 0.05, freqStart: midiFreq(79), gain: 0.05, decay: true },
          { wave: 'pulse25', startSec: 0.13, durSec: 0.05, freqStart: midiFreq(83), gain: 0.05, decay: true },
        ],
        0.2
      );
    case 'esc_flip':
      // R-28: every escalator in the mall reverses: a soft two-tone mall chime
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(81), gain: 0.14, decay: true },
          { wave: 'triangle', startSec: 0.14, durSec: 0.42, freqStart: midiFreq(77), gain: 0.13, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 700, freqEnd: 300, gain: 0.03, decay: true },
        ],
        0.6
      );
    case 'cart_drop':
      // R-28: your shopping cart lands: a wire-basket clatter on four wheels
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 5200, freqEnd: 2600, gain: 0.06, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.05, freqStart: midiFreq(86), gain: 0.03, decay: true },
          { wave: 'triangle', startSec: 0.02, durSec: 0.08, freqStart: midiFreq(45), freqEnd: midiFreq(40), gain: 0.16, decay: true },
        ],
        0.14
      );
    case 'cart_roll':
      // R-28: a rolling cart: a soft, quick rumble of little wheels
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.16, freqStart: 500, freqEnd: 420, gain: 0.04, decay: true },
          ...[0, 1, 2].map((i) => ({ wave: 'triangle' as WaveKind, startSec: i * 0.05, durSec: 0.03, freqStart: midiFreq(40), gain: 0.06, decay: true })),
        ],
        0.18
      );
    case 'cart_rattle':
      // R-28: a runaway cart rattles: tinny wire clinks
      return renderToneEvents(
        [
          ...[0, 1, 2].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.045, durSec: 0.03, freqStart: midiFreq([88, 84, 91][i]), gain: 0.035, decay: true })),
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 6000, freqEnd: 3500, gain: 0.025, decay: true },
        ],
        0.16
      );
    case 'cart_plate':
      // R-28: the cart presses a plate: a heavy clunk and a relay click
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(38), freqEnd: midiFreq(31), gain: 0.24, decay: true },
          { wave: 'pulse25', startSec: 0.1, durSec: 0.03, freqStart: midiFreq(79), gain: 0.05, decay: true },
        ],
        0.2
      );
    case 'shutter_open':
      // R-28: a shop shutter rolls up: a long metallic rattle that rises
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.7, freqStart: 900, freqEnd: 2400, gain: 0.05, decay: false },
          ...[0, 1, 2, 3, 4, 5].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.11, durSec: 0.04, freqStart: midiFreq(55 + i * 2), gain: 0.03, decay: true })),
          { wave: 'triangle', startSec: 0.7, durSec: 0.16, freqStart: midiFreq(43), gain: 0.16, decay: true },
        ],
        0.9
      );
    case 'cart_knock':
      // R-28: a rolling cart bowls a critter over: a bonk and a scatter of clinks
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: midiFreq(55), freqEnd: midiFreq(40), gain: 0.2, decay: true },
          ...[0, 1, 2].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.05 + i * 0.04, durSec: 0.03, freqStart: midiFreq([93, 89, 96][i]), gain: 0.035, decay: true })),
        ],
        0.22
      );
    case 'gull_steal':
      // R-28: a food court gull snatches some orbs: a squawk
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.09, freqStart: midiFreq(84), freqEnd: midiFreq(90), gain: 0.06, decay: true },
          { wave: 'pulse25', startSec: 0.1, durSec: 0.12, freqStart: midiFreq(88), freqEnd: midiFreq(78), gain: 0.06, decay: true },
        ],
        0.24
      );
    case 'bust_roll':
      // R-28: the Marble Bust starts to roll: a low stone grind
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.36, freqStart: 260, freqEnd: 180, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.32, freqStart: midiFreq(31), freqEnd: midiFreq(29), gain: 0.18, decay: true },
        ],
        0.38
      );
    case 'bust_tumble':
      // R-28: the bust tips off the deck: a falling stone whoosh
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.34, freqStart: midiFreq(60), freqEnd: midiFreq(36), gain: 0.14, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 1800, freqEnd: 500, gain: 0.04, decay: true },
        ],
        0.36
      );
    case 'bust_splash':
      // R-28: the bust lands in the fountain: a big splash and a coin-bright chime
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.5, freqStart: 3200, freqEnd: 600, gain: 0.09, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(36), freqEnd: midiFreq(28), gain: 0.24, decay: true },
          { wave: 'triangle', startSec: 0.18, durSec: 0.3, freqStart: midiFreq(84), gain: 0.07, decay: true },
        ],
        0.56
      );
    case 'pump':
      // R-29: a stroke of the hand pump: a breathy push of air that rises
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.18, freqStart: 700, freqEnd: 1600, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.02, durSec: 0.14, freqStart: midiFreq(55), freqEnd: midiFreq(62), gain: 0.1, decay: true },
        ],
        0.22
      );
    case 'pump_taut':
      // R-29: pumped up tight: a squeaky stretch of vinyl and a high "plink"
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.14, freqStart: 1200, freqEnd: 2600, gain: 0.05, decay: true },
          { wave: 'pulse25', startSec: 0.04, durSec: 0.12, freqStart: midiFreq(79), freqEnd: midiFreq(86), gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0.12, durSec: 0.12, freqStart: midiFreq(91), gain: 0.06, decay: true },
        ],
        0.26
      );
    case 'pump_empty':
      // R-29: pumping at nothing: a little dry wheeze
      return renderToneEvents([{ wave: 'noise', startSec: 0, durSec: 0.09, freqStart: 500, freqEnd: 300, gain: 0.04, decay: true }], 0.1);
    case 'valve_hiss':
      // R-29: the valve opens: a long hiss of air that falls away
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.42, freqStart: 5200, freqEnd: 2200, gain: 0.06, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(60), freqEnd: midiFreq(48), gain: 0.07, decay: true },
        ],
        0.46
      );
    case 'inflate_wobble':
      // R-29: too much air: the inflatable shakes with a rubbery wobble
      return renderToneEvents(
        [0, 1, 2, 3, 4, 5].map((i) => ({ wave: 'triangle' as WaveKind, startSec: i * 0.06, durSec: 0.06, freqStart: midiFreq(i % 2 ? 50 : 55), gain: 0.12 - i * 0.012, decay: true })),
        0.4
      );
    case 'boing':
      // R-29: a bounce off a puffy dome: a short spring that rises
      return renderToneEvents(
        [{ wave: 'triangle', startSec: 0, durSec: 0.18, freqStart: midiFreq(52), freqEnd: midiFreq(71), gain: 0.16, decay: true }],
        0.2
      );
    case 'boing_big':
      // R-29: a bounce off a taut dome: a big stretchy spring and a twang
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.32, freqStart: midiFreq(45), freqEnd: midiFreq(79), gain: 0.18, decay: true },
          { wave: 'pulse12', startSec: 0.06, durSec: 0.2, freqStart: midiFreq(76), freqEnd: midiFreq(88), gain: 0.04, decay: true },
        ],
        0.34
      );
    case 'balloon_pop':
      // R-29: a balloon hound pops: a sharp crack and a rubbery flutter
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 7000, freqEnd: 3000, gain: 0.14, decay: true },
          { wave: 'pulse25', startSec: 0.03, durSec: 0.12, freqStart: midiFreq(72), freqEnd: midiFreq(60), gain: 0.04, decay: true },
        ],
        0.16
      );
    case 'balloon_squeak':
      // R-29: a balloon is twisted or rubbed: a squeak
      return renderToneEvents(
        [{ wave: 'pulse25', startSec: 0, durSec: 0.12, freqStart: midiFreq(84), freqEnd: midiFreq(91), gain: 0.05, decay: true }],
        0.14
      );
    case 'balloon_creak':
      // R-29: a balloon platform starts to rise or sink: a creak of rope
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.2, freqStart: midiFreq(48), freqEnd: midiFreq(46), gain: 0.04, decay: false },
          { wave: 'noise', startSec: 0, durSec: 0.16, freqStart: 400, freqEnd: 300, gain: 0.03, decay: true },
        ],
        0.22
      );
    case 'jack_pop':
      // R-29: a jack springs out of its crate: a boing and a toy horn
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.14, freqStart: midiFreq(48), freqEnd: midiFreq(72), gain: 0.15, decay: true },
          { wave: 'pulse25', startSec: 0.1, durSec: 0.16, freqStart: midiFreq(79), gain: 0.05, decay: true },
          { wave: 'pulse25', startSec: 0.1, durSec: 0.16, freqStart: midiFreq(83), gain: 0.04, decay: true },
        ],
        0.28
      );
    case 'streamer_lash':
      // R-29: a streamer snake lashes out its tongue: a paper whip-crack
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 2000, freqEnd: 6500, gain: 0.07, decay: true },
          { wave: 'noise', startSec: 0.1, durSec: 0.04, freqStart: 7000, gain: 0.05, decay: true },
        ],
        0.16
      );
    case 'ball_thump':
      // R-29: a bouncing ball hits the floor: a hollow rubber thump
      return renderToneEvents(
        [{ wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: midiFreq(50), freqEnd: midiFreq(43), gain: 0.16, decay: true }],
        0.12
      );
    case 'ball_pit':
      // R-29: you drop into the ball pit: a rustle of a hundred plastic balls
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.32, freqStart: 3600, freqEnd: 1800, gain: 0.06, decay: true },
          ...[0, 1, 2, 3].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.05, durSec: 0.03, freqStart: midiFreq([74, 79, 71, 76][i]), gain: 0.025, decay: true })),
        ],
        0.34
      );
    case 'seam_burst':
      // R-29: a seam of Grand Puff bursts: a pop and air rushing out
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 6000, freqEnd: 3000, gain: 0.15, decay: true },
          { wave: 'noise', startSec: 0.05, durSec: 0.7, freqStart: 3000, freqEnd: 900, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.05, durSec: 0.6, freqStart: midiFreq(62), freqEnd: midiFreq(38), gain: 0.12, decay: true },
        ],
        0.8
      );
    case 'puff_refill':
      // R-29: Grand Puff patches itself and puffs back up: a rising whoosh
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.5, freqStart: 600, freqEnd: 2400, gain: 0.05, decay: false },
          { wave: 'triangle', startSec: 0, durSec: 0.5, freqStart: midiFreq(40), freqEnd: midiFreq(55), gain: 0.12, decay: true },
        ],
        0.55
      );
    case 'flipper_clack':
      // R-30: a flipper swings: a solid electric clack of the solenoid
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 3000, freqEnd: 1200, gain: 0.12, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.06, freqStart: midiFreq(45), freqEnd: midiFreq(38), gain: 0.08, decay: true },
        ],
        0.08
      );
    case 'flipper_launch':
      // R-30: a flipper throws you: a whoosh that rises
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 900, freqEnd: 3200, gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.18, freqStart: midiFreq(55), freqEnd: midiFreq(79), gain: 0.12, decay: true },
        ],
        0.22
      );
    case 'perfect_flip':
      // R-30: a perfect flip: three quick rising bells
      return renderToneEvents(
        [76, 83, 88].map((n, i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.05, durSec: 0.12, freqStart: midiFreq(n), gain: 0.07, decay: true })),
        0.26
      );
    case 'bumper_pop':
      // R-30: a pop bumper fires: a thump and a bright chime
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: midiFreq(43), freqEnd: midiFreq(36), gain: 0.18, decay: true },
          { wave: 'pulse25', startSec: 0.01, durSec: 0.16, freqStart: midiFreq(84), gain: 0.06, decay: true },
          { wave: 'pulse12', startSec: 0.01, durSec: 0.16, freqStart: midiFreq(91), gain: 0.03, decay: true },
        ],
        0.2
      );
    case 'slingshot':
      // R-30: a slingshot kicks: a rubbery snap
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 4000, gain: 0.1, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: midiFreq(62), freqEnd: midiFreq(50), gain: 0.13, decay: true },
        ],
        0.12
      );
    case 'rollover':
      // R-30: a rollover lane lights up: a two-note ding
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.08, freqStart: midiFreq(79), gain: 0.06, decay: true },
          { wave: 'pulse25', startSec: 0.07, durSec: 0.14, freqStart: midiFreq(84), gain: 0.06, decay: true },
        ],
        0.22
      );
    case 'jackpot':
      // R-30: JACKPOT: the little rising fanfare of the music and a bell roll
      return renderToneEvents(
        [
          ...[71, 76, 79, 83].map((n, i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.09, durSec: i === 3 ? 0.4 : 0.1, freqStart: midiFreq(n), gain: 0.08, decay: i === 3 })),
          ...[0, 1, 2, 3, 4, 5].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.36 + i * 0.05, durSec: 0.05, freqStart: midiFreq(i % 2 ? 95 : 91), gain: 0.03, decay: true })),
        ],
        0.8
      );
    case 'target_drop':
      // R-30: a drop target goes down: a hard clack and a thunk below
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 2400, gain: 0.12, decay: true },
          { wave: 'triangle', startSec: 0.02, durSec: 0.1, freqStart: midiFreq(48), freqEnd: midiFreq(40), gain: 0.14, decay: true },
        ],
        0.14
      );
    case 'bank_down':
      // R-30: a whole bank of targets down: a quick climbing run of beeps
      return renderToneEvents(
        [64, 67, 71, 76, 79].map((n, i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.05, durSec: 0.07, freqStart: midiFreq(n), gain: 0.06, decay: true })),
        0.34
      );
    case 'plunger_pull':
      // R-30: the plunger is pulled back: a creak of the spring
      return renderToneEvents(
        [{ wave: 'pulse12', startSec: 0, durSec: 0.1, freqStart: midiFreq(52), freqEnd: midiFreq(47), gain: 0.05, decay: true }],
        0.12
      );
    case 'plunger':
      // R-30: the plunger lets go: a spring twang and a whoosh up
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(40), freqEnd: midiFreq(64), gain: 0.16, decay: true },
          { wave: 'noise', startSec: 0.02, durSec: 0.24, freqStart: 800, freqEnd: 3600, gain: 0.05, decay: true },
        ],
        0.28
      );
    case 'ball_launch':
      // R-30: a flipper shoots a steel ball: a metallic clank
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.06, freqStart: midiFreq(81), freqEnd: midiFreq(74), gain: 0.06, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 5000, gain: 0.06, decay: true },
        ],
        0.08
      );
    case 'ball_hit':
      // R-30: a steel ball bowls over a critter: a heavy knock
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: midiFreq(50), freqEnd: midiFreq(41), gain: 0.18, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 1600, gain: 0.08, decay: true },
        ],
        0.1
      );
    case 'ball_roll':
      // R-30: you nudge a steel ball: a low metal rumble
      return renderToneEvents(
        [{ wave: 'noise', startSec: 0, durSec: 0.16, freqStart: 260, freqEnd: 180, gain: 0.06, decay: true }],
        0.18
      );
    case 'sprite_steal':
      // R-30: a score sprite pinches your orbs: a falling arcade blip
      return renderToneEvents(
        [84, 79, 74].map((n, i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.04, durSec: 0.05, freqStart: midiFreq(n), gain: 0.06, decay: true })),
        0.16
      );
    case 'tilt_buzz':
      // R-30: a tilt gremlin jolts a flipper, or the Warden throws sparks: an angry buzz
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.18, freqStart: midiFreq(38), freqEnd: midiFreq(37), gain: 0.06, decay: false },
          { wave: 'noise', startSec: 0, durSec: 0.18, freqStart: 1200, gain: 0.03, decay: true },
        ],
        0.2
      );
    case 'shield_clang':
      // R-30: a hit on the Warden's shield or body: a hollow metal clang
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.24, freqStart: midiFreq(69), gain: 0.06, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.2, freqStart: midiFreq(75), gain: 0.04, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 6000, gain: 0.07, decay: true },
        ],
        0.26
      );
    case 'targets_relit':
      // R-30: the Warden's targets light up again: a soft rising sweep
      return renderToneEvents(
        [{ wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(60), freqEnd: midiFreq(72), gain: 0.09, decay: false }],
        0.32
      );
    case 'wind_turn':
      // R-31: the wind picks up: a rising whoosh with a whistle on top
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.5, freqStart: 500, freqEnd: 2600, gain: 0.08 },
          { wave: 'triangle', startSec: 0.05, durSec: 0.4, freqStart: midiFreq(79), freqEnd: midiFreq(86), gain: 0.06, decay: true },
        ],
        0.55
      );
    case 'wind_calm':
      // R-31: the wind dies down: a falling hush and a soft chime
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.5, freqStart: 2200, freqEnd: 300, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.12, durSec: 0.35, freqStart: midiFreq(81), gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.22, durSec: 0.35, freqStart: midiFreq(74), gain: 0.06, decay: true },
        ],
        0.6
      );
    case 'glider_open':
      // R-31: the pinwheel glider snaps open and starts to spin
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 3000, gain: 0.08, decay: true },
          ...[0, 1, 2, 3, 4].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.04 + i * 0.04, durSec: 0.04, freqStart: midiFreq(72 + i * 2), gain: 0.04, decay: true })),
        ],
        0.28
      );
    case 'glider_close':
      // R-31: the glider folds up: a quick falling flutter
      return renderToneEvents(
        [
          ...[0, 1, 2].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.04, durSec: 0.04, freqStart: midiFreq(78 - i * 4), gain: 0.04, decay: true })),
          { wave: 'noise', startSec: 0.1, durSec: 0.05, freqStart: 1800, gain: 0.06, decay: true },
        ],
        0.18
      );
    case 'sail_creak':
      // R-31: a windmill turns its sails: a wooden creak
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.25, freqStart: midiFreq(47), freqEnd: midiFreq(52), gain: 0.05 },
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 900, freqEnd: 1400, gain: 0.03, decay: true },
        ],
        0.28
      );
    case 'bridge_down':
      // R-31: a sail-bridge locks into place: a wooden thunk
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.14, freqStart: midiFreq(52), freqEnd: midiFreq(45), gain: 0.3, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 1600, gain: 0.06, decay: true },
          { wave: 'triangle', startSec: 0.1, durSec: 0.1, freqStart: midiFreq(64), gain: 0.12, decay: true },
        ],
        0.24
      );
    case 'ram_charge':
      // R-31: the ram bleats and thunders off
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.12, freqStart: midiFreq(62), freqEnd: midiFreq(60), gain: 0.06 },
          { wave: 'pulse25', startSec: 0.12, durSec: 0.12, freqStart: midiFreq(61), freqEnd: midiFreq(57), gain: 0.05, decay: true },
          ...[0, 1, 2].map((i) => ({ wave: 'triangle' as WaveKind, startSec: 0.18 + i * 0.07, durSec: 0.06, freqStart: midiFreq(38), gain: 0.22, decay: true })),
        ],
        0.42
      );
    case 'ram_dizzy':
      // R-31: a headwind stops the ram: a woozy wobble
      return renderToneEvents(
        [
          ...[0, 1, 2, 3].map((i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.08, durSec: 0.08, freqStart: midiFreq(i % 2 === 0 ? 76 : 71), gain: 0.05, decay: true })),
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 2000, freqEnd: 600, gain: 0.04, decay: true },
        ],
        0.36
      );
    case 'kestrel_dive':
      // R-31: a kestrel folds its wings and dives: a sharp cry
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.16, freqStart: midiFreq(93), freqEnd: midiFreq(86), gain: 0.05 },
          { wave: 'noise', startSec: 0.08, durSec: 0.25, freqStart: 1200, freqEnd: 3000, gain: 0.05 },
        ],
        0.34
      );
    case 'kite_whip':
      // R-31: the Tempest Kite cracks its tail and the wind howls
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 5000, gain: 0.14, decay: true },
          { wave: 'noise', startSec: 0.05, durSec: 0.5, freqStart: 400, freqEnd: 2400, gain: 0.09 },
          { wave: 'triangle', startSec: 0.05, durSec: 0.45, freqStart: midiFreq(67), freqEnd: midiFreq(79), gain: 0.07, decay: true },
        ],
        0.6
      );
    case 'kite_swoop':
      // R-31: the Kite swoops down: a falling rush of air
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.4, freqStart: 3200, freqEnd: 600, gain: 0.08 },
          { wave: 'pulse25', startSec: 0, durSec: 0.3, freqStart: midiFreq(74), freqEnd: midiFreq(62), gain: 0.04, decay: true },
        ],
        0.44
      );
    case 'kite_fall':
      // R-31: no wind: the Kite flutters, lost, toward the grass
      return renderToneEvents(
        [
          ...[0, 1, 2, 3, 4, 5].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.07, durSec: 0.06, freqStart: midiFreq(84 - i * 3), gain: 0.04, decay: true })),
          { wave: 'noise', startSec: 0, durSec: 0.45, freqStart: 1500, freqEnd: 500, gain: 0.04, decay: true },
        ],
        0.5
      );
    case 'kite_crash':
      // R-31: the Kite crumples onto the hill
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 1400, freqEnd: 300, gain: 0.12, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(40), freqEnd: midiFreq(28), gain: 0.36, decay: true },
          { wave: 'pulse25', startSec: 0.08, durSec: 0.15, freqStart: midiFreq(55), freqEnd: midiFreq(50), gain: 0.04, decay: true },
        ],
        0.4
      );
    case 'wonder':
      // 3.41: a wonder begins: a sparkling rising arpeggio with a soft shimmer
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(76), gain: 0.09, decay: true },
          { wave: 'triangle', startSec: 0.09, durSec: 0.12, freqStart: midiFreq(80), gain: 0.09, decay: true },
          { wave: 'triangle', startSec: 0.18, durSec: 0.12, freqStart: midiFreq(83), gain: 0.09, decay: true },
          { wave: 'pulse25', startSec: 0.27, durSec: 0.45, freqStart: midiFreq(88), gain: 0.06, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.6, freqStart: 6000, freqEnd: 9000, gain: 0.025, decay: true },
        ],
        0.75
      );
    case 'wonder_end':
      // 3.41: the wonder fades: two soft falling notes
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(81), gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.12, durSec: 0.24, freqStart: midiFreq(76), gain: 0.06, decay: true },
        ],
        0.4
      );
    case 'wish_star_fall':
      // 3.41: a star streaks down the sky: a long falling whistle
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.7, freqStart: midiFreq(96), freqEnd: midiFreq(79), gain: 0.06, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.7, freqStart: 7000, freqEnd: 3000, gain: 0.02, decay: true },
        ],
        0.75
      );
    case 'wish_star_land':
      // 3.41: the star lands: a bright twinkling chime
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.2, freqStart: midiFreq(91), gain: 0.06, decay: true },
          { wave: 'triangle', startSec: 0.06, durSec: 0.3, freqStart: midiFreq(86), gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.14, durSec: 0.3, freqStart: midiFreq(95), gain: 0.05, decay: true },
        ],
        0.5
      );
    case 'wisp_chime':
      // 3.41: the Guiding Wisp is close to what it found: a little bell
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.25, freqStart: midiFreq(93), gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0.08, durSec: 0.25, freqStart: midiFreq(88), gain: 0.04, decay: true },
        ],
        0.35
      );
    case 'lamp_click':
      // R-32: a stage lamp clicks on and its carbon arc hums to life
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 4000, gain: 0.09, decay: true },
          { wave: 'pulse25', startSec: 0.03, durSec: 0.22, freqStart: midiFreq(43), freqEnd: midiFreq(45), gain: 0.04, decay: true },
          { wave: 'triangle', startSec: 0.04, durSec: 0.2, freqStart: midiFreq(84), gain: 0.04, decay: true },
        ],
        0.28
      );
    case 'house_lights':
      // R-32: the house lights come up: a soft rising shimmer
      return renderToneEvents(
        [0, 1, 2, 3].map((i) => ({ wave: 'triangle' as WaveKind, startSec: i * 0.06, durSec: 0.3, freqStart: midiFreq(69 + [0, 4, 7, 12][i]), gain: 0.045, decay: true })),
        0.5
      );
    case 'shadow_stretch':
      // R-32: shadows slide across the boards: a low, breathy swish
      return renderToneEvents([{ wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 300, freqEnd: 700, gain: 0.025, decay: true }], 0.14);
    case 'puppet_drop':
      // R-32: a marionette drops on its string: a whizz and a wooden clack
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.18, freqStart: midiFreq(84), freqEnd: midiFreq(60), gain: 0.04 },
          { wave: 'noise', startSec: 0.18, durSec: 0.05, freqStart: 2500, gain: 0.08, decay: true },
        ],
        0.26
      );
    case 'puppet_windup':
      // R-32: the Grand Marionette is hoisted: strings creak upward
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.4, freqStart: midiFreq(50), freqEnd: midiFreq(62), gain: 0.04 },
          { wave: 'triangle', startSec: 0.1, durSec: 0.3, freqStart: midiFreq(86), freqEnd: midiFreq(90), gain: 0.03, decay: true },
        ],
        0.45
      );
    case 'puppet_stamp':
      // R-32: it stamps the boards: a heavy thud and a spray of sparks
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.25, freqStart: midiFreq(40), freqEnd: midiFreq(28), gain: 0.14, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 1200, freqEnd: 300, gain: 0.08, decay: true },
          { wave: 'pulse12', startSec: 0.05, durSec: 0.1, freqStart: midiFreq(96), gain: 0.03, decay: true },
        ],
        0.3
      );
    case 'puppet_rise':
      // R-32: pulled back up on its strings
      return renderToneEvents(
        [0, 1, 2].map((i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.07, durSec: 0.08, freqStart: midiFreq(60 + i * 5), gain: 0.04, decay: true })),
        0.3
      );
    case 'puppet_slump':
      // R-32: its strings go slack and it crumples: a falling sigh of strings
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.45, freqStart: midiFreq(79), freqEnd: midiFreq(55), gain: 0.06, decay: true },
          { wave: 'noise', startSec: 0.35, durSec: 0.12, freqStart: 900, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.4, durSec: 0.15, freqStart: midiFreq(36), gain: 0.1, decay: true },
        ],
        0.6
      );
    case 'gear_turn':
      // R-33: every gear clanks a quarter turn: a ratchet and a heavy clunk
      return renderToneEvents(
        [
          ...[0, 1, 2, 3].map((i) => ({ wave: 'noise' as WaveKind, startSec: i * 0.03, durSec: 0.02, freqStart: 3200 - i * 300, gain: 0.06, decay: true })),
          { wave: 'triangle', startSec: 0.12, durSec: 0.15, freqStart: midiFreq(43), freqEnd: midiFreq(38), gain: 0.12, decay: true },
          { wave: 'pulse25', startSec: 0.12, durSec: 0.08, freqStart: midiFreq(67), gain: 0.03, decay: true },
        ],
        0.3
      );
    case 'gear_jam':
      // R-33: an arm jams: a grinding screech that stops dead
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.18, freqStart: midiFreq(78), freqEnd: midiFreq(72), gain: 0.04 },
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 2400, freqEnd: 1600, gain: 0.05 },
          { wave: 'triangle', startSec: 0.18, durSec: 0.08, freqStart: midiFreq(40), gain: 0.1, decay: true },
        ],
        0.28
      );
    case 'colossus_step':
      // R-33: the Brass Colossus stomps: a deep thud with a hiss of steam
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(33), freqEnd: midiFreq(28), gain: 0.14, decay: true },
          { wave: 'noise', startSec: 0.05, durSec: 0.12, freqStart: 4000, gain: 0.02, decay: true },
        ],
        0.24
      );
    case 'colossus_vent':
      // R-33: it vents steam from its chimney: a whistle and a long hiss
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.4, freqStart: midiFreq(86), freqEnd: midiFreq(84), gain: 0.05 },
          { wave: 'noise', startSec: 0.05, durSec: 0.5, freqStart: 5000, freqEnd: 2500, gain: 0.05, decay: true },
        ],
        0.6
      );
    case 'colossus_bonk':
      // R-33: the great arm clangs onto its head: a big bell-like bonk
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.6, freqStart: midiFreq(55), gain: 0.14, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.5, freqStart: midiFreq(66), gain: 0.07, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 3000, gain: 0.08, decay: true },
          ...[0, 1, 2].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.25 + i * 0.08, durSec: 0.06, freqStart: midiFreq(84 + i * 3), gain: 0.03, decay: true })),
        ],
        0.65
      );
    case 'colossus_wake':
      // R-33: it shakes off the daze: a rising rattle of gears
      return renderToneEvents(
        [0, 1, 2, 3].map((i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.05, durSec: 0.06, freqStart: midiFreq(48 + i * 4), gain: 0.05, decay: true })),
        0.3
      );
    case 'boomerang_throw':
      // R-34: the boomerang leaves your hand: a whip of air
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.15, freqStart: 1200, freqEnd: 3500, gain: 0.06, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(72), freqEnd: midiFreq(79), gain: 0.04, decay: true },
        ],
        0.18
      );
    case 'boomerang_whirr':
      // R-34: it spins through the air: a soft wobbling whirr
      return renderToneEvents([{ wave: 'noise', startSec: 0, durSec: 0.08, freqStart: 900, freqEnd: 1300, gain: 0.02, decay: true }], 0.1);
    case 'boomerang_catch':
      // R-34: back in your hand: a wooden clack
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 2500, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: midiFreq(67), gain: 0.06, decay: true },
        ],
        0.12
      );
    case 'boomerang_tink':
      // R-34: it glances off something hard
      return renderToneEvents([{ wave: 'pulse12', startSec: 0, durSec: 0.06, freqStart: midiFreq(88), gain: 0.04, decay: true }], 0.08);
    case 'totem_lit':
      // R-34: a sun totem wakes: a warm rising chord on a kalimba
      return renderToneEvents(
        [65, 69, 72, 77].map((m, i) => ({ wave: 'triangle' as WaveKind, startSec: i * 0.06, durSec: 0.35, freqStart: midiFreq(m), gain: 0.06, decay: true })),
        0.6
      );
    case 'rope_cut':
      // R-34: the rope snaps
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 3500, gain: 0.08, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.12, freqStart: midiFreq(70), freqEnd: midiFreq(58), gain: 0.04, decay: true },
        ],
        0.16
      );
    case 'bridge_drop':
      // R-34: the drawbridge thumps down
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 600, freqEnd: 200, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.12, durSec: 0.2, freqStart: midiFreq(38), freqEnd: midiFreq(33), gain: 0.13, decay: true },
        ],
        0.36
      );
    case 'rope_regrow':
      // R-34: a new rope and log are hung over the plain
      return renderToneEvents(
        [0, 1].map((i) => ({ wave: 'triangle' as WaveKind, startSec: i * 0.08, durSec: 0.12, freqStart: midiFreq(62 + i * 5), gain: 0.04, decay: true })),
        0.22
      );
    case 'log_thud':
      // R-34: a log hits the ground
      return renderToneEvents([{ wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(40), freqEnd: midiFreq(31), gain: 0.13, decay: true }], 0.22);
    case 'warthog_snort':
      // R-34: a warthog snorts and charges
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 400, freqEnd: 250, gain: 0.08, decay: true },
          { wave: 'pulse50', startSec: 0.02, durSec: 0.1, freqStart: midiFreq(41), gain: 0.04, decay: true },
        ],
        0.15
      );
    case 'rhino_paw':
      // R-34: the Rhino paws the ground: dry scrapes
      return renderToneEvents(
        [0, 1, 2].map((i) => ({ wave: 'noise' as WaveKind, startSec: i * 0.12, durSec: 0.07, freqStart: 700, freqEnd: 400, gain: 0.06, decay: true })),
        0.4
      );
    case 'rhino_charge':
      // R-34: it charges: thunder rolls under a bellow
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.4, freqStart: midiFreq(36), freqEnd: midiFreq(41), gain: 0.07 },
          { wave: 'noise', startSec: 0, durSec: 0.5, freqStart: 300, freqEnd: 150, gain: 0.08, decay: true },
        ],
        0.55
      );
    case 'rhino_crash':
      // R-34: it slams into the edge of the plain
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.25, freqStart: midiFreq(34), freqEnd: midiFreq(26), gain: 0.15, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 900, freqEnd: 200, gain: 0.08, decay: true },
        ],
        0.3
      );
    case 'rhino_dazed':
      // R-34: the log knocks it dizzy: a hollow thunk and little bird tweets
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(45), freqEnd: midiFreq(38), gain: 0.14, decay: true },
          ...[0, 1, 2].map((i) => ({ wave: 'triangle' as WaveKind, startSec: 0.3 + i * 0.1, durSec: 0.06, freqStart: midiFreq(91 + (i % 2) * 3), gain: 0.03, decay: true })),
        ],
        0.65
      );
    case 'rhino_shake':
      // R-34: it shakes off the daze with a snort
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.15, freqStart: 500, freqEnd: 300, gain: 0.07, decay: true },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.15, freqStart: midiFreq(45), freqEnd: midiFreq(50), gain: 0.04, decay: true },
        ],
        0.22
      );
    case 'target_hit':
      // R-30: a steel ball dims one of the Warden's targets: a bright ding
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.16, freqStart: midiFreq(88), gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: midiFreq(52), gain: 0.12, decay: true },
        ],
        0.18
      );
    case 'confetti':
      // R-29: a burst of confetti: a party popper and a flutter of paper
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 5000, gain: 0.12, decay: true },
          ...[0, 1, 2, 3, 4].map((i) => ({ wave: 'noise' as WaveKind, startSec: 0.06 + i * 0.05, durSec: 0.04, freqStart: 7000 - i * 600, gain: 0.03, decay: true })),
        ],
        0.36
      );
    case 'bamboo_water':
      // R-22: the watering can: a gurgle of water and a little splash
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 1800, freqEnd: 3200, gain: 0.05, decay: true },
          ...[0, 1, 2, 3].map((i) => ({ wave: 'triangle' as WaveKind, startSec: i * 0.05, durSec: 0.05, freqStart: midiFreq(72 + (i % 2) * 5), freqEnd: midiFreq(79 + (i % 2) * 3), gain: 0.1, decay: true })),
        ],
        0.36
      );
    case 'bamboo_grow':
      // R-22: a segment of bamboo pops up: a hollow wooden knock that rises
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.09, freqStart: midiFreq(62), freqEnd: midiFreq(69), gain: 0.22, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.04, freqStart: midiFreq(81), gain: 0.03, decay: true },
        ],
        0.12
      );
    case 'bamboo_cut':
      // R-22: the sickle bites the stalk: a sharp swish and a hollow crack
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 7000, freqEnd: 3000, gain: 0.08, decay: true },
          { wave: 'triangle', startSec: 0.06, durSec: 0.1, freqStart: midiFreq(67), freqEnd: midiFreq(55), gain: 0.26, decay: true },
          { wave: 'pulse12', startSec: 0.06, durSec: 0.06, freqStart: midiFreq(86), gain: 0.04, decay: true },
        ],
        0.2
      );
    case 'bamboo_fall':
      // R-22: the stalk creaks, falls and lands with a long wooden clatter
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0.05, durSec: 0.35, freqStart: midiFreq(55), freqEnd: midiFreq(43), gain: 0.05 },
          { wave: 'triangle', startSec: 0.4, durSec: 0.22, freqStart: midiFreq(43), freqEnd: midiFreq(33), gain: 0.36, decay: true },
          { wave: 'noise', startSec: 0.4, durSec: 0.25, freqStart: 1600, freqEnd: 500, gain: 0.1, decay: true },
          ...[0, 1, 2].map((i) => ({ wave: 'triangle' as WaveKind, startSec: 0.55 + i * 0.06, durSec: 0.05, freqStart: midiFreq(60 - i * 3), gain: 0.12, decay: true })),
        ],
        0.8
      );
    case 'bamboo_swish':
      // R-22: the sickle swings through the air
      return renderToneEvents([{ wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 6000, freqEnd: 2500, gain: 0.07, decay: true }], 0.14);
    case 'monkey_fall':
      // R-22: a soaked monkey squeals and tumbles down
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.12, freqStart: midiFreq(84), freqEnd: midiFreq(91), gain: 0.06 },
          { wave: 'pulse25', startSec: 0.12, durSec: 0.3, freqStart: midiFreq(88), freqEnd: midiFreq(64), gain: 0.06 },
        ],
        0.45
      );
    case 'acorn_throw':
      // R-22: a monkey flicks an acorn
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 3000, gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: midiFreq(72), freqEnd: midiFreq(79), gain: 0.12, decay: true },
        ],
        0.14
      );
    case 'mantis_step':
      // R-22: the Mantis's jade legs click on the temple floor
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.04, freqStart: midiFreq(79), gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: midiFreq(45), freqEnd: midiFreq(40), gain: 0.18, decay: true },
        ],
        0.1
      );
    case 'mantis_raise':
      // R-22: the Mantis raises its scythes: a rising metallic shimmer
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.35, freqStart: midiFreq(64), freqEnd: midiFreq(76), gain: 0.06 },
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 4000, freqEnd: 7000, gain: 0.03 },
        ],
        0.4
      );
    case 'mantis_slash':
      // R-22: the double slash of its scythes
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.14, freqStart: 8000, freqEnd: 2000, gain: 0.12, decay: true },
          { wave: 'noise', startSec: 0.1, durSec: 0.14, freqStart: 8000, freqEnd: 2000, gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.2, freqStart: midiFreq(93), freqEnd: midiFreq(86), gain: 0.04, decay: true },
        ],
        0.3
      );
    case 'mantis_flip':
      // R-22: a growing bamboo throws the Mantis on its back: a boing and a clatter of jade
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(48), freqEnd: midiFreq(72), gain: 0.3, decay: true },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.25, freqStart: midiFreq(84), freqEnd: midiFreq(60), gain: 0.06 },
          ...[0, 1, 2].map((i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.3 + i * 0.06, durSec: 0.1, freqStart: midiFreq(91 - i * 4), gain: 0.04, decay: true })),
        ],
        0.55
      );
    case 'mantis_land':
      // R-22: the Mantis lands on its back with a heavy thud
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.25, freqStart: midiFreq(36), freqEnd: midiFreq(26), gain: 0.38, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 1500, freqEnd: 400, gain: 0.1, decay: true },
        ],
        0.3
      );
    case 'leaf_blade':
      // R-22: a spinning leaf blade whistles through the air
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.3, freqStart: midiFreq(88), freqEnd: midiFreq(95), gain: 0.04 },
          { wave: 'noise', startSec: 0, durSec: 0.25, freqStart: 5000, gain: 0.04, decay: true },
        ],
        0.32
      );
    case 'golem_fall':
      // R-21: a present knocks the Golem flat: a crunchy topple, a big thud and crumbs
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.3, freqStart: midiFreq(60), freqEnd: midiFreq(36), gain: 0.07 },
          { wave: 'triangle', startSec: 0.28, durSec: 0.3, freqStart: midiFreq(34), freqEnd: midiFreq(24), gain: 0.42, decay: true },
          { wave: 'noise', startSec: 0.28, durSec: 0.3, freqStart: 2200, freqEnd: 400, gain: 0.14, decay: true },
          ...[0, 1, 2].map((i) => ({ wave: 'noise' as WaveKind, startSec: 0.6 + i * 0.07, durSec: 0.04, freqStart: 4000, gain: 0.05, decay: true })),
        ],
        0.85
      );
    case 'season_spring':
      // R-20: llega la primavera: un trino de pajarito que sube y unas campanitas
      return renderToneEvents(
        [
          ...[0, 0.07, 0.14].map((t, i) => ({ wave: 'pulse12' as WaveKind, startSec: t, durSec: 0.06, freqStart: midiFreq(84 + i * 2), freqEnd: midiFreq(91 + i * 2), gain: 0.05, decay: true })),
          ...[72, 76, 79, 84].map((n, i) => ({ wave: 'pulse25' as WaveKind, startSec: 0.22 + i * 0.07, durSec: 0.3, freqStart: midiFreq(n), gain: 0.06, decay: true })),
        ],
        0.75
      );
    case 'season_summer':
      // R-20: llega el verano: un acorde cálido que se abre y el zumbido de las cigarras
      return renderToneEvents(
        [
          ...[60, 64, 67, 71].map((n, i) => ({ wave: 'pulse50' as WaveKind, startSec: i * 0.05, durSec: 0.6, freqStart: midiFreq(n), gain: 0.045, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.6, freqStart: midiFreq(48), gain: 0.2, decay: true },
          { wave: 'noise', startSec: 0.1, durSec: 0.5, freqStart: 6000, freqEnd: 7000, gain: 0.03 },
        ],
        0.75
      );
    case 'season_autumn':
      // R-20: llega el otoño: notas que caen como hojas y un susurro de viento
      return renderToneEvents(
        [
          ...[76, 74, 71, 67, 64].map((n, i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.08, durSec: 0.14, freqStart: midiFreq(n), freqEnd: midiFreq(n - 1), gain: 0.06, decay: true })),
          { wave: 'noise', startSec: 0, durSec: 0.6, freqStart: 1800, freqEnd: 500, gain: 0.05, decay: true },
        ],
        0.75
      );
    case 'season_winter':
      // R-20: llega el invierno: cristales de hielo que tintinean y un silencio frío
      return renderToneEvents(
        [
          ...[88, 83, 91, 86, 95].map((n, i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.06, durSec: 0.35, freqStart: midiFreq(n), gain: 0.035, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.7, freqStart: midiFreq(52), freqEnd: midiFreq(50), gain: 0.16, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.25, freqStart: 8000, gain: 0.03, decay: true },
        ],
        0.8
      );
    case 'leaf_bounce':
      // R-20: caes en un montón de hojas y sales disparado: un crujido seco y un resorte
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.14, freqStart: 3500, freqEnd: 1200, gain: 0.12, decay: true },
          { wave: 'pulse25', startSec: 0.02, durSec: 0.22, freqStart: midiFreq(55), freqEnd: midiFreq(79), gain: 0.07 },
          { wave: 'triangle', startSec: 0.02, durSec: 0.2, freqStart: midiFreq(43), freqEnd: midiFreq(62), gain: 0.18, decay: true },
        ],
        0.28
      );
    case 'stag_charge':
      // R-20: el Ciervo Anciano escarba y embiste: dos pisotones y un resoplido
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: midiFreq(36), freqEnd: midiFreq(30), gain: 0.32, decay: true },
          { wave: 'triangle', startSec: 0.14, durSec: 0.1, freqStart: midiFreq(36), freqEnd: midiFreq(30), gain: 0.32, decay: true },
          { wave: 'noise', startSec: 0.26, durSec: 0.3, freqStart: 900, freqEnd: 2400, gain: 0.12, decay: true },
        ],
        0.6
      );
    case 'stag_slip':
      // R-20: el Ciervo resbala en el hielo: un patinazo agudo y el golpe al caer de lado
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.35, freqStart: 7000, freqEnd: 2500, gain: 0.08 },
          { wave: 'pulse12', startSec: 0, durSec: 0.35, freqStart: midiFreq(84), freqEnd: midiFreq(72), gain: 0.04 },
          { wave: 'triangle', startSec: 0.35, durSec: 0.22, freqStart: midiFreq(40), freqEnd: midiFreq(26), gain: 0.36, decay: true },
          { wave: 'noise', startSec: 0.35, durSec: 0.15, freqStart: 1500, freqEnd: 300, gain: 0.14, decay: true },
        ],
        0.65
      );
    case 'stag_bellow':
      // R-20: el Ciervo brama y llama al verano: un bramido hondo que sube
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.9, freqStart: midiFreq(41), freqEnd: midiFreq(48), gain: 0.1 },
          { wave: 'triangle', startSec: 0, durSec: 0.9, freqStart: midiFreq(29), freqEnd: midiFreq(36), gain: 0.28 },
          { wave: 'noise', startSec: 0, durSec: 0.8, freqStart: 400, freqEnd: 900, gain: 0.05 },
          { wave: 'pulse25', startSec: 0.55, durSec: 0.4, freqStart: midiFreq(67), freqEnd: midiFreq(72), gain: 0.04, decay: true },
        ],
        1.0
      );
    case 'paper_snip':
      // Tijeretazo: dos chasquidos metálicos cortos y el roce del papel
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.035, freqStart: 7000, freqEnd: 4000, gain: 0.09, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.03, freqStart: midiFreq(96), gain: 0.04, decay: true },
          { wave: 'noise', startSec: 0.06, durSec: 0.05, freqStart: 6000, freqEnd: 2500, gain: 0.08, decay: true },
          { wave: 'pulse12', startSec: 0.06, durSec: 0.03, freqStart: midiFreq(91), gain: 0.035, decay: true },
        ],
        0.14
      );
    case 'paper_paste':
      // Pegar una hoja: un golpecito blando y un brillo que sube
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: midiFreq(55), freqEnd: midiFreq(48), gain: 0.22, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 1500, gain: 0.05, decay: true },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.08, freqStart: midiFreq(79), freqEnd: midiFreq(84), gain: 0.05, decay: true },
        ],
        0.16
      );
    case 'paper_creak':
      // El pliegue cruje: un roce grave que tiembla
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 900, freqEnd: 500, gain: 0.07, decay: true },
          { wave: 'pulse50', startSec: 0, durSec: 0.12, freqStart: midiFreq(45), freqEnd: midiFreq(43), gain: 0.04, decay: true },
        ],
        0.16
      );
    case 'paper_fold':
      // El pliegue se dobla: un "fuup" de papel que cae
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.22, freqStart: 3000, freqEnd: 600, gain: 0.1, decay: true },
          { wave: 'pulse25', startSec: 0, durSec: 0.24, freqStart: midiFreq(72), freqEnd: midiFreq(55), gain: 0.06, decay: true },
        ],
        0.3
      );
    case 'paper_dart':
      // Dardo de papel: un silbido corto que baja
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.14, freqStart: 5000, freqEnd: 2000, gain: 0.05, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.12, freqStart: midiFreq(88), freqEnd: midiFreq(76), gain: 0.04, decay: true },
        ],
        0.18
      );
    case 'monarch_swoop':
      // La Grulla Monarca se lanza: un aleteo y un barrido que baja
      return renderToneEvents(
        [
          ...[0, 0.07, 0.14].map((t) => ({ wave: 'noise' as WaveKind, startSec: t, durSec: 0.05, freqStart: 1800, freqEnd: 800, gain: 0.08, decay: true })),
          { wave: 'pulse25', startSec: 0.1, durSec: 0.36, freqStart: midiFreq(84), freqEnd: midiFreq(60), gain: 0.07, decay: false },
        ],
        0.5
      );
    case 'monarch_crash':
      // La Grulla choca contra el papel: un crujido de papel arrugado y un golpe
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 4000, freqEnd: 700, gain: 0.16, decay: true },
          ...[0.04, 0.1, 0.17, 0.25].map((t) => ({ wave: 'noise' as WaveKind, startSec: t, durSec: 0.03, freqStart: 6000, gain: 0.07, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: midiFreq(40), freqEnd: midiFreq(29), gain: 0.3, decay: true },
          { wave: 'pulse25', startSec: 0.12, durSec: 0.3, freqStart: midiFreq(76), freqEnd: midiFreq(64), gain: 0.05, decay: true },
        ],
        0.5
      );
    case 'sand_dig':
      // Palada: el filo que entra en la arena y el puñado que se levanta
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.09, freqStart: 2500, freqEnd: 900, gain: 0.12, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.06, freqStart: midiFreq(50), freqEnd: midiFreq(45), gain: 0.18, decay: true },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.07, freqStart: midiFreq(74), freqEnd: midiFreq(79), gain: 0.04, decay: true },
        ],
        0.16
      );
    case 'sand_pour':
      // Verter: un chorro de arena que cae y se asienta
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.22, freqStart: 5000, freqEnd: 1500, gain: 0.09, decay: true },
          ...[0.03, 0.08, 0.13].map((t) => ({ wave: 'noise' as WaveKind, startSec: t, durSec: 0.025, freqStart: 7000, gain: 0.04, decay: true })),
          { wave: 'triangle', startSec: 0.16, durSec: 0.07, freqStart: midiFreq(47), freqEnd: midiFreq(43), gain: 0.16, decay: true },
        ],
        0.26
      );
    case 'sand_whoosh':
      // Un soplo de arena (la pala al aire, el pez que salta)
      return renderToneEvents(
        [{ wave: 'noise', startSec: 0, durSec: 0.16, freqStart: 1200, freqEnd: 4200, gain: 0.07, decay: true }],
        0.18
      );
    case 'quicksand':
      // La arena se traga algo: un borboteo grave y espeso
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.25, freqStart: 700, freqEnd: 300, gain: 0.08, decay: true },
          ...[0, 0.08, 0.15].map((t, i) => ({ wave: 'triangle' as WaveKind, startSec: t, durSec: 0.07, freqStart: midiFreq(43 - i * 2), freqEnd: midiFreq(38 - i * 2), gain: 0.14, decay: true })),
        ],
        0.3
      );
    case 'beetle_roll':
      // El escarabajo se hace bola: un clic de caparazón y un rodar que sube
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.03, freqStart: midiFreq(84), gain: 0.05, decay: true },
          { wave: 'triangle', startSec: 0.03, durSec: 0.3, freqStart: midiFreq(36), freqEnd: midiFreq(48), gain: 0.18, decay: false },
          { wave: 'noise', startSec: 0.03, durSec: 0.3, freqStart: 600, freqEnd: 1200, gain: 0.04, decay: true },
        ],
        0.36
      );
    case 'vulture_cry':
      // Graznido del buitre: dos notas ásperas que caen
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.12, freqStart: midiFreq(81), freqEnd: midiFreq(74), gain: 0.06, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 2500, gain: 0.03, decay: true },
          { wave: 'pulse12', startSec: 0.14, durSec: 0.16, freqStart: midiFreq(77), freqEnd: midiFreq(68), gain: 0.06, decay: true },
        ],
        0.34
      );
    case 'scorpion_burst':
      // El Escorpión sale de la arena: un estallido grave y la arena que vuela
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.25, freqStart: midiFreq(31), freqEnd: midiFreq(43), gain: 0.32, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.35, freqStart: 3000, freqEnd: 800, gain: 0.14, decay: true },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.18, freqStart: midiFreq(62), freqEnd: midiFreq(74), gain: 0.05, decay: true },
        ],
        0.42
      );
    case 'scorpion_stuck':
      // ¡Atascado! Un golpe seco, la arena que lo tapa y unas campanitas
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(40), freqEnd: midiFreq(28), gain: 0.32, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.25, freqStart: 2000, freqEnd: 500, gain: 0.12, decay: true },
          ...[86, 89, 93].map((m, i) => ({ wave: 'pulse25' as WaveKind, startSec: 0.14 + i * 0.07, durSec: 0.1, freqStart: midiFreq(m), gain: 0.05, decay: true })),
        ],
        0.42
      );
    case 'lullaby':
      // Nota de la canción de cuna: tres campanitas de caja de música
      return renderToneEvents(
        [
          ...[77, 81, 84].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.07, durSec: 0.22, freqStart: midiFreq(m), gain: 0.06, decay: true })),
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: midiFreq(65), gain: 0.08, decay: true },
        ],
        0.4
      );
    case 'doze':
      // Se duerme: un suspiro que baja y un tintineo de estrellas
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.35, freqStart: midiFreq(72), freqEnd: midiFreq(60), gain: 0.14, decay: true },
          ...[96, 91, 88].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.12 + i * 0.08, durSec: 0.12, freqStart: midiFreq(m), gain: 0.035, decay: true })),
        ],
        0.45
      );
    case 'alarm':
      // Despertador: un repique metálico rápido
      return renderToneEvents(
        [...Array.from({ length: 8 }, (_, i) => ({ wave: 'pulse25' as WaveKind, startSec: i * 0.035, durSec: 0.03, freqStart: midiFreq(i % 2 ? 93 : 88), gain: 0.06, decay: false }))],
        0.32
      );
    case 'clock_ring':
      // El Despertador Andante suena: un repique más grave y largo
      return renderToneEvents(
        [...Array.from({ length: 12 }, (_, i) => ({ wave: 'pulse12' as WaveKind, startSec: i * 0.04, durSec: 0.035, freqStart: midiFreq(i % 2 ? 84 : 79), gain: 0.05, decay: false }))],
        0.5
      );
    case 'launch':
      // ¡Despegue! Un resorte que sube como un cohete de juguete
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.28, freqStart: midiFreq(55), freqEnd: midiFreq(91), gain: 0.08, decay: false },
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 1500, freqEnd: 6000, gain: 0.04, decay: true },
        ],
        0.32
      );
    case 'pillow':
      // Rebote en la almohada: un ¡puf! mullido y grave
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(43), freqEnd: midiFreq(55), gain: 0.22, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 900, freqEnd: 400, gain: 0.05, decay: true },
        ],
        0.2
      );
    case 'bloom':
      // Las espinas se vuelven flores: un arpegio que se abre hacia arriba
      return renderToneEvents(
        [...[72, 76, 79, 84, 88].map((m, i) => ({ wave: (i % 2 ? 'pulse12' : 'triangle') as WaveKind, startSec: i * 0.06, durSec: 0.2, freqStart: midiFreq(m), gain: 0.07, decay: true }))],
        0.5
      );
    case 'yawn':
      // El Insomne bosteza: una nota larga que se estira y baja
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.6, freqStart: midiFreq(55), freqEnd: midiFreq(43), gain: 0.22, decay: false },
          { wave: 'noise', startSec: 0.1, durSec: 0.5, freqStart: 700, freqEnd: 300, gain: 0.04, decay: true },
        ],
        0.68
      );
    case 'nightmare_orb':
      // Pesadilla lanzada: un zumbido oscuro que se tuerce
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.22, freqStart: midiFreq(50), freqEnd: midiFreq(46), gain: 0.07, decay: true },
          { wave: 'pulse12', startSec: 0.02, durSec: 0.18, freqStart: midiFreq(63), freqEnd: midiFreq(58), gain: 0.04, decay: true },
        ],
        0.26
      );
    case 'gong':
      // 3.16: gong de la revancha: golpe grave de bronce con parciales
      // inarmónicos que vibran y se apagan despacio
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 1.5, freqStart: midiFreq(41), freqEnd: midiFreq(40), gain: 0.3, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 1.2, freqStart: midiFreq(41) * 1.48, gain: 0.14, decay: true },
          { wave: 'triangle', startSec: 0.01, durSec: 0.9, freqStart: midiFreq(41) * 2.09, gain: 0.1, decay: true },
          { wave: 'pulse25', startSec: 0.02, durSec: 0.6, freqStart: midiFreq(41) * 2.76, gain: 0.04, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 900, gain: 0.1, decay: true },
        ],
        1.55
      );
    case 'beetle_flip':
      // El Escarabajo queda panza arriba: un "boing" metálico y un golpe
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(43), freqEnd: midiFreq(31), gain: 0.28, decay: true },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.3, freqStart: midiFreq(67), freqEnd: midiFreq(79), gain: 0.09, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.1, freqStart: 1200, gain: 0.08, decay: true },
        ],
        0.4
      );
    case 'farol_throw':
      // Farol lanzado: un soplido y un tintineo de vidrio
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.08, freqStart: 2400, freqEnd: 1200, gain: 0.05, decay: true },
          { wave: 'pulse12', startSec: 0.02, durSec: 0.1, freqStart: midiFreq(84), freqEnd: midiFreq(88), gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.04, durSec: 0.12, freqStart: midiFreq(76), gain: 0.1, decay: true },
        ],
        0.18
      );
    case 'farol_hang':
      // Farol que se cuelga de una pared: un clic de gancho
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.03, freqStart: 1800, gain: 0.09, decay: true },
          { wave: 'triangle', startSec: 0.03, durSec: 0.09, freqStart: midiFreq(81), freqEnd: midiFreq(79), gain: 0.1, decay: true },
        ],
        0.14
      );
    case 'farol_out':
      // Farol apagado: un soplido que baja
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.18, freqStart: 1600, freqEnd: 300, gain: 0.08, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(72), freqEnd: midiFreq(60), gain: 0.1, decay: true },
        ],
        0.22
      );
    case 'flash':
      // Destello: un barrido brillante que sube y un brillo
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.14, freqStart: midiFreq(72), freqEnd: midiFreq(96), gain: 0.1, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 6000, gain: 0.05, decay: true },
          ...[88, 91, 95].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.08 + i * 0.04, durSec: 0.08, freqStart: midiFreq(m), gain: 0.05, decay: true })),
        ],
        0.3
      );
    case 'lumen':
      // Bloques de luz que se encienden: una campanita suave
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: midiFreq(81), gain: 0.08, decay: true },
          { wave: 'pulse12', startSec: 0.03, durSec: 0.12, freqStart: midiFreq(88), gain: 0.04, decay: true },
        ],
        0.2
      );
    case 'owl_dazzle':
      // Búho encandilado: un chillido que sube y se quiebra
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.18, freqStart: midiFreq(79), freqEnd: midiFreq(91), gain: 0.12, decay: true },
          { wave: 'pulse25', startSec: 0.18, durSec: 0.16, freqStart: midiFreq(86), freqEnd: midiFreq(74), gain: 0.09, decay: true },
          ...[96, 93, 91].map((m, i) => ({ wave: 'pulse12' as WaveKind, startSec: 0.05 + i * 0.05, durSec: 0.06, freqStart: midiFreq(m), gain: 0.04, decay: true })),
        ],
        0.4
      );
    case 'owl_hoot':
      // Ulular del Búho Eclipse: dos notas graves
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: midiFreq(57), freqEnd: midiFreq(59), gain: 0.22, decay: true },
          { wave: 'triangle', startSec: 0.26, durSec: 0.3, freqStart: midiFreq(55), freqEnd: midiFreq(53), gain: 0.2, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 500, gain: 0.03, decay: true },
        ],
        0.6
      );
    case 'vent':
      // Burbujero: un gorgoteo grave
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: 220, freqEnd: 360, gain: 0.14, decay: true },
          { wave: 'triangle', startSec: 0.08, durSec: 0.08, freqStart: 260, freqEnd: 420, gain: 0.1, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 900, gain: 0.03, decay: true },
        ],
        0.18
      );
    // ---- R-35 Honeycomb Apiary ----
    case 'honey_splat':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: 360, freqEnd: 170, gain: 0.24, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.06, freqStart: 1200, freqEnd: 450, gain: 0.08, decay: true },
        ],
        0.15
      );
    case 'honey_coat':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: 240, freqEnd: 480, gain: 0.2, decay: true },
          { wave: 'pulse25', startSec: 0.04, durSec: 0.1, freqStart: midiFreq(74), freqEnd: midiFreq(79), gain: 0.09, decay: true },
        ],
        0.18
      );
    case 'honey_climb':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.06, freqStart: 320, freqEnd: 440, gain: 0.12, decay: true },
        ],
        0.08
      );
    case 'smoke_puff':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.28, freqStart: 1900, freqEnd: 380, gain: 0.18, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.18, freqStart: 260, freqEnd: 140, gain: 0.12, decay: true },
        ],
        0.3
      );
    case 'valve_fill':
      return renderToneEvents(
        [
          ...[67, 71, 74, 79].map((m, i) => ({
            wave: 'triangle' as WaveKind,
            startSec: i * 0.055,
            durSec: 0.12,
            freqStart: midiFreq(m),
            gain: 0.18,
            decay: true,
          })),
        ],
        0.34
      );
    case 'hornet_drop':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.24, freqStart: 620, freqEnd: 160, gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0.18, durSec: 0.16, freqStart: 130, freqEnd: 65, gain: 0.28, decay: true },
        ],
        0.36
      );
    case 'hornet_sting':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.12, freqStart: 880, freqEnd: 420, gain: 0.14, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.08, freqStart: 4200, gain: 0.09, decay: true },
        ],
        0.15
      );
    case 'hornet_buzz':
      // R-35: it winds up: an angry buzz that climbs
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0, durSec: 0.16, freqStart: 150, freqEnd: 210, gain: 0.13 },
          { wave: 'pulse25', startSec: 0.16, durSec: 0.22, freqStart: 210, freqEnd: 330, gain: 0.15, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.36, freqStart: 300, freqEnd: 620, gain: 0.05, decay: true },
        ],
        0.4
      );
    // ---- R-36 Coral Caldera ----
    case 'thermal_jet':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.24, freqStart: 650, freqEnd: 3600, gain: 0.2, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: 220, freqEnd: 740, gain: 0.18, decay: true },
        ],
        0.26
      );
    case 'geyser_on':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.34, freqStart: 400, freqEnd: 2800, gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.28, freqStart: 160, freqEnd: 520, gain: 0.2, decay: true },
        ],
        0.36
      );
    case 'geyser_off':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.24, freqStart: 2000, freqEnd: 300, gain: 0.12, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: 420, freqEnd: 140, gain: 0.16, decay: true },
        ],
        0.26
      );
    case 'coral_break':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 3400, freqEnd: 900, gain: 0.18, decay: true },
          { wave: 'pulse25', startSec: 0.02, durSec: 0.1, freqStart: midiFreq(74), freqEnd: midiFreq(62), gain: 0.12, decay: true },
        ],
        0.16
      );
    case 'turbine_spin':
      return renderToneEvents(
        [
          ...[62, 66, 69, 74, 78].map((m, i) => ({
            wave: 'pulse25' as WaveKind,
            startSec: i * 0.045,
            durSec: 0.1,
            freqStart: midiFreq(m),
            gain: 0.13,
            decay: true,
          })),
        ],
        0.34
      );
    case 'nautilus_flip':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: 190, freqEnd: 580, gain: 0.24, decay: true },
          { wave: 'pulse25', startSec: 0.1, durSec: 0.18, freqStart: midiFreq(74), freqEnd: midiFreq(67), gain: 0.12, decay: true },
        ],
        0.32
      );
    case 'nautilus_steam':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.22, freqStart: 3200, freqEnd: 1200, gain: 0.15, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.18, freqStart: 180, freqEnd: 110, gain: 0.18, decay: true },
        ],
        0.24
      );
    // ---- R-37 Prism Citadel ----
    case 'lens_shift':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.07, freqStart: midiFreq(84), gain: 0.1, decay: true },
          { wave: 'triangle', startSec: 0.04, durSec: 0.16, freqStart: midiFreq(88), freqEnd: midiFreq(91), gain: 0.16, decay: true },
        ],
        0.22
      );
    case 'prism_ray':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0, durSec: 0.14, freqStart: 1400, freqEnd: 720, gain: 0.12, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: midiFreq(84), freqEnd: midiFreq(96), gain: 0.12, decay: true },
        ],
        0.16
      );
    case 'prism_chime':
      return renderToneEvents(
        [
          ...[72, 75, 79, 84, 87].map((m, i) => ({
            wave: 'triangle' as WaveKind,
            startSec: i * 0.05,
            durSec: 0.2,
            freqStart: midiFreq(m),
            gain: 0.16,
            decay: true,
          })),
        ],
        0.46
      );
    case 'gargoyle_shatter':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.16, freqStart: 6400, freqEnd: 1800, gain: 0.22, decay: true },
          ...[96, 91, 87, 79].map((m, i) => ({
            wave: 'pulse12' as WaveKind,
            startSec: i * 0.04,
            durSec: 0.14,
            freqStart: midiFreq(m),
            gain: 0.12,
            decay: true,
          })),
        ],
        0.36
      );
    // ---- R-38 Alchemist's Cellar ----
    case 'flask_toss':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: 380, freqEnd: 740, gain: 0.16, decay: true },
          { wave: 'pulse12', startSec: 0.03, durSec: 0.06, freqStart: 1600, gain: 0.06, decay: true },
        ],
        0.15
      );
    case 'flask_splash':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.14, freqStart: 4800, freqEnd: 1200, gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0.02, durSec: 0.12, freqStart: 560, freqEnd: 240, gain: 0.16, decay: true },
        ],
        0.18
      );
    case 'acid_cure':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.18, freqStart: 5200, freqEnd: 2200, gain: 0.14, decay: true },
          ...[76, 79, 83, 88].map((m, i) => ({
            wave: 'pulse12' as WaveKind,
            startSec: 0.02 + i * 0.04,
            durSec: 0.1,
            freqStart: midiFreq(m),
            gain: 0.1,
            decay: true,
          })),
        ],
        0.28
      );
    case 'cauldron_lit':
      return renderToneEvents(
        [
          ...[64, 67, 71, 76].map((m, i) => ({
            wave: 'triangle' as WaveKind,
            startSec: i * 0.055,
            durSec: 0.18,
            freqStart: midiFreq(m),
            gain: 0.18,
            decay: true,
          })),
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 1600, gain: 0.08, decay: true },
        ],
        0.4
      );
    case 'fizz_boost':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 2400, freqEnd: 6200, gain: 0.14, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.18, freqStart: 280, freqEnd: 920, gain: 0.22, decay: true },
        ],
        0.22
      );
    case 'alembic_foam':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.3, freqStart: 3000, freqEnd: 900, gain: 0.18, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.24, freqStart: 260, freqEnd: 520, gain: 0.2, decay: true },
          { wave: 'pulse25', startSec: 0.12, durSec: 0.18, freqStart: midiFreq(76), freqEnd: midiFreq(64), gain: 0.1, decay: true },
        ],
        0.34
      );
    // ---- The strange things of R-25 and R-26 (3.54) ----
    case 'oddity':
      // A music box that plays its little phrase the wrong way round
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.4, freqStart: midiFreq(83), gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0.13, durSec: 0.4, freqStart: midiFreq(79), gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0.26, durSec: 0.4, freqStart: midiFreq(80), gain: 0.16, decay: true },
          { wave: 'triangle', startSec: 0.39, durSec: 0.7, freqStart: midiFreq(86), freqEnd: midiFreq(85), gain: 0.18, decay: true },
        ],
        1.12
      );
    case 'wrong_door':
      // A latch, a creak that goes up and a door closing somewhere else
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 3200, gain: 0.12, decay: true },
          { wave: 'pulse25', startSec: 0.04, durSec: 0.26, freqStart: 170, freqEnd: 420, gain: 0.07, decay: true },
          { wave: 'triangle', startSec: 0.34, durSec: 0.2, freqStart: 130, freqEnd: 60, gain: 0.3, decay: true },
          { wave: 'noise', startSec: 0.34, durSec: 0.08, freqStart: 900, gain: 0.12, decay: true },
        ],
        0.58
      );
    case 'deep_in':
      // Sinking: everything slides down
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.9, freqStart: midiFreq(72), freqEnd: midiFreq(36), gain: 0.26, decay: true },
          { wave: 'triangle', startSec: 0.1, durSec: 0.9, freqStart: midiFreq(79), freqEnd: midiFreq(42), gain: 0.14, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.7, freqStart: 1600, freqEnd: 200, gain: 0.06, decay: true },
        ],
        1.05
      );
    case 'deep_out':
      // The jolt: a gasp and a spring
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.12, freqStart: 700, freqEnd: 5000, gain: 0.14, decay: false },
          { wave: 'triangle', startSec: 0.08, durSec: 0.35, freqStart: midiFreq(43), freqEnd: midiFreq(84), gain: 0.28, decay: true },
          { wave: 'pulse12', startSec: 0.2, durSec: 0.25, freqStart: midiFreq(84), freqEnd: midiFreq(91), gain: 0.05, decay: true },
        ],
        0.5
      );
    case 'slip':
      // Through the wallpaper: a scratch that skips
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 5000, freqEnd: 2500, gain: 0.12, decay: false },
          { wave: 'noise', startSec: 0.07, durSec: 0.05, freqStart: 2500, freqEnd: 1200, gain: 0.12, decay: false },
          { wave: 'noise', startSec: 0.14, durSec: 0.08, freqStart: 1200, freqEnd: 300, gain: 0.14, decay: true },
          { wave: 'pulse50', startSec: 0.04, durSec: 0.18, freqStart: 90, freqEnd: 45, gain: 0.12, decay: true },
        ],
        0.26
      );
    case 'tenant':
      // Someone upstairs, clearing their throat very politely
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.5, freqStart: midiFreq(38), freqEnd: midiFreq(37), gain: 0.3, decay: true },
          { wave: 'triangle', startSec: 0.55, durSec: 0.8, freqStart: midiFreq(35), freqEnd: midiFreq(33), gain: 0.3, decay: true },
          { wave: 'pulse12', startSec: 0.55, durSec: 0.6, freqStart: midiFreq(81), freqEnd: midiFreq(80), gain: 0.02, decay: true },
        ],
        1.4
      );
    // ---- R-39 Yarnwick, R-40 Postmark Station and R-41 Fossil Hollow (3.53) ----
    case 'knit':
      return renderToneEvents(
        [
          { wave: 'pulse25', startSec: 0.0, durSec: 0.05, freqStart: midiFreq(79), gain: 0.09, decay: true },
          { wave: 'pulse25', startSec: 0.035, durSec: 0.05, freqStart: midiFreq(83), gain: 0.09, decay: true },
          { wave: 'pulse25', startSec: 0.07, durSec: 0.05, freqStart: midiFreq(86), gain: 0.09, decay: true },
          { wave: 'pulse25', startSec: 0.105, durSec: 0.05, freqStart: midiFreq(88), gain: 0.09, decay: true },
          { wave: 'pulse25', startSec: 0.14, durSec: 0.05, freqStart: midiFreq(91), gain: 0.09, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 5200, gain: 0.05, decay: true },
        ],
        0.24
      );
    case 'scarf':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.2, freqStart: 300, freqEnd: 900, gain: 0.2, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.16, freqStart: 1800, freqEnd: 4200, gain: 0.07, decay: true },
        ],
        0.24
      );
    case 'thread':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: 1100, freqEnd: 520, gain: 0.14, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 6000, gain: 0.06, decay: true },
        ],
        0.14
      );
    case 'unravel':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0.0, durSec: 0.06, freqStart: midiFreq(88), gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0.04, durSec: 0.06, freqStart: midiFreq(84), gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0.08, durSec: 0.06, freqStart: midiFreq(81), gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0.12, durSec: 0.06, freqStart: midiFreq(77), gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0.16, durSec: 0.06, freqStart: midiFreq(74), gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0.2, durSec: 0.06, freqStart: midiFreq(70), gain: 0.1, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.28, freqStart: 2600, freqEnd: 900, gain: 0.1, decay: true },
        ],
        0.36
      );
    case 'knob':
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0, durSec: 0.04, freqStart: 520, gain: 0.1, decay: true },
          { wave: 'triangle', startSec: 0.05, durSec: 0.2, freqStart: midiFreq(72), gain: 0.18, decay: true },
          { wave: 'triangle', startSec: 0.12, durSec: 0.2, freqStart: midiFreq(79), gain: 0.18, decay: true },
          { wave: 'triangle', startSec: 0.19, durSec: 0.2, freqStart: midiFreq(84), gain: 0.18, decay: true },
        ],
        0.42
      );
    case 'yarn_roll':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.3, freqStart: 150, freqEnd: 90, gain: 0.24, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.26, freqStart: 700, freqEnd: 400, gain: 0.1, decay: true },
        ],
        0.34
      );
    case 'stamp_throw':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.08, freqStart: 3600, freqEnd: 6400, gain: 0.1, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.09, freqStart: 620, freqEnd: 980, gain: 0.14, decay: true },
        ],
        0.13
      );
    case 'stamp_miss':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 1500, gain: 0.12, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: 240, freqEnd: 150, gain: 0.14, decay: true },
        ],
        0.12
      );
    case 'stamped':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: 170, freqEnd: 80, gain: 0.3, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.05, freqStart: 2400, gain: 0.18, decay: true },
          { wave: 'pulse25', startSec: 0.05, durSec: 0.1, freqStart: midiFreq(84), gain: 0.09, decay: true },
        ],
        0.2
      );
    case 'swap':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.13, freqStart: 420, freqEnd: 1240, gain: 0.2, decay: true },
          { wave: 'triangle', startSec: 0.08, durSec: 0.15, freqStart: 1240, freqEnd: 520, gain: 0.18, decay: true },
          { wave: 'pulse12', startSec: 0.02, durSec: 0.16, freqStart: midiFreq(76), freqEnd: midiFreq(88), gain: 0.07, decay: true },
        ],
        0.28
      );
    case 'scale':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.12, freqStart: 130, freqEnd: 90, gain: 0.26, decay: true },
          { wave: 'pulse25', startSec: 0.08, durSec: 0.16, freqStart: midiFreq(76), gain: 0.1, decay: true },
          { wave: 'pulse25', startSec: 0.15, durSec: 0.16, freqStart: midiFreq(81), gain: 0.1, decay: true },
          { wave: 'pulse25', startSec: 0.22, durSec: 0.16, freqStart: midiFreq(88), gain: 0.1, decay: true },
        ],
        0.42
      );
    case 'parcel_land':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.07, freqStart: 900, freqEnd: 400, gain: 0.2, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.1, freqStart: 150, freqEnd: 85, gain: 0.26, decay: true },
        ],
        0.14
      );
    case 'press_warn':
      return renderToneEvents(
        [
          { wave: 'pulse50', startSec: 0.0, durSec: 0.08, freqStart: midiFreq(64), gain: 0.13, decay: true },
          { wave: 'pulse50', startSec: 0.13, durSec: 0.08, freqStart: midiFreq(64), gain: 0.13, decay: true },
          { wave: 'pulse25', startSec: 0.0, durSec: 0.08, freqStart: midiFreq(70), gain: 0.09, decay: true },
          { wave: 'pulse25', startSec: 0.13, durSec: 0.08, freqStart: midiFreq(70), gain: 0.09, decay: true },
        ],
        0.28
      );
    case 'press_jam':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.18, freqStart: 1900, freqEnd: 500, gain: 0.26, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.26, freqStart: 190, freqEnd: 60, gain: 0.28, decay: true },
          { wave: 'pulse12', startSec: 0.1, durSec: 0.1, freqStart: midiFreq(79), gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0.18, durSec: 0.1, freqStart: midiFreq(74), gain: 0.1, decay: true },
          { wave: 'pulse12', startSec: 0.26, durSec: 0.1, freqStart: midiFreq(70), gain: 0.1, decay: true },
        ],
        0.42
      );
    case 'nub_leap':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: 240, freqEnd: 980, gain: 0.26, decay: true },
          { wave: 'pulse25', startSec: 0.02, durSec: 0.1, freqStart: midiFreq(79), freqEnd: midiFreq(86), gain: 0.08, decay: true },
        ],
        0.26
      );
    case 'nub_call':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.09, freqStart: 520, freqEnd: 760, gain: 0.22, decay: true },
          { wave: 'triangle', startSec: 0.11, durSec: 0.15, freqStart: 700, freqEnd: 1020, gain: 0.24, decay: true },
        ],
        0.3
      );
    case 'nub_hide':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.16, freqStart: 820, freqEnd: 360, gain: 0.22, decay: true },
          { wave: 'noise', startSec: 0.14, durSec: 0.05, freqStart: 2600, gain: 0.14, decay: true },
          { wave: 'triangle', startSec: 0.16, durSec: 0.08, freqStart: 200, gain: 0.2, decay: true },
        ],
        0.28
      );
    case 'nub_charge':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.22, freqStart: 800, freqEnd: 1800, gain: 0.18, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.22, freqStart: 120, freqEnd: 240, gain: 0.26, decay: true },
        ],
        0.28
      );
    case 'pebble':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0, durSec: 0.08, freqStart: 500, freqEnd: 820, gain: 0.15, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.03, freqStart: 3200, gain: 0.06, decay: true },
        ],
        0.11
      );
    case 'pebble_hit':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.04, freqStart: 2800, gain: 0.14, decay: true },
          { wave: 'pulse12', startSec: 0, durSec: 0.04, freqStart: 980, gain: 0.09, decay: true },
        ],
        0.08
      );
    case 'bone_chime':
      return renderToneEvents(
        [
          { wave: 'triangle', startSec: 0.0, durSec: 0.3, freqStart: midiFreq(81), gain: 0.15, decay: true },
          { wave: 'triangle', startSec: 0.06, durSec: 0.3, freqStart: midiFreq(86), gain: 0.15, decay: true },
          { wave: 'triangle', startSec: 0.12, durSec: 0.3, freqStart: midiFreq(90), gain: 0.15, decay: true },
          { wave: 'triangle', startSec: 0.18, durSec: 0.3, freqStart: midiFreq(93), gain: 0.15, decay: true },
          { wave: 'triangle', startSec: 0.24, durSec: 0.3, freqStart: midiFreq(98), gain: 0.15, decay: true },
          { wave: 'pulse12', startSec: 0.0, durSec: 0.05, freqStart: midiFreq(81), gain: 0.07, decay: true },
          { wave: 'pulse12', startSec: 0.06, durSec: 0.05, freqStart: midiFreq(86), gain: 0.07, decay: true },
          { wave: 'pulse12', startSec: 0.12, durSec: 0.05, freqStart: midiFreq(90), gain: 0.07, decay: true },
        ],
        0.6
      );
    case 'boulder_smash':
      return renderToneEvents(
        [
          { wave: 'noise', startSec: 0, durSec: 0.28, freqStart: 1500, freqEnd: 260, gain: 0.32, decay: true },
          { wave: 'triangle', startSec: 0, durSec: 0.24, freqStart: 130, freqEnd: 45, gain: 0.3, decay: true },
        ],
        0.34
      );
    case 'bone_fall':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0.0, durSec: 0.05, freqStart: midiFreq(84), gain: 0.13, decay: true },
          { wave: 'pulse12', startSec: 0.055, durSec: 0.05, freqStart: midiFreq(79), gain: 0.13, decay: true },
          { wave: 'pulse12', startSec: 0.11, durSec: 0.05, freqStart: midiFreq(86), gain: 0.13, decay: true },
          { wave: 'pulse12', startSec: 0.165, durSec: 0.05, freqStart: midiFreq(76), gain: 0.13, decay: true },
          { wave: 'pulse12', startSec: 0.22, durSec: 0.05, freqStart: midiFreq(81), gain: 0.13, decay: true },
          { wave: 'pulse12', startSec: 0.275, durSec: 0.05, freqStart: midiFreq(72), gain: 0.13, decay: true },
          { wave: 'pulse12', startSec: 0.33, durSec: 0.05, freqStart: midiFreq(69), gain: 0.13, decay: true },
          { wave: 'noise', startSec: 0.05, durSec: 0.3, freqStart: 1700, freqEnd: 600, gain: 0.12, decay: true },
        ],
        0.48
      );
    case 'bone_rattle':
      return renderToneEvents(
        [
          { wave: 'pulse12', startSec: 0.0, durSec: 0.03, freqStart: midiFreq(74), gain: 0.12, decay: true },
          { wave: 'pulse12', startSec: 0.04, durSec: 0.03, freqStart: midiFreq(79), gain: 0.12, decay: true },
          { wave: 'pulse12', startSec: 0.08, durSec: 0.03, freqStart: midiFreq(74), gain: 0.12, decay: true },
          { wave: 'pulse12', startSec: 0.12, durSec: 0.03, freqStart: midiFreq(79), gain: 0.12, decay: true },
          { wave: 'pulse12', startSec: 0.16, durSec: 0.03, freqStart: midiFreq(74), gain: 0.12, decay: true },
          { wave: 'pulse12', startSec: 0.2, durSec: 0.03, freqStart: midiFreq(79), gain: 0.12, decay: true },
          { wave: 'noise', startSec: 0, durSec: 0.2, freqStart: 2400, gain: 0.05, decay: true },
        ],
        0.28
      );
  }
}
