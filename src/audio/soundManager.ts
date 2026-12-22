// ============================================================================
// Audio: efectos chiptune pre-sintetizados y música por zona.
// La música se sintetiza la primera vez (en segundo plano, una pista a la vez
// y por trozos de pocos milisegundos para no congelar el juego) y queda en
// caché como WAV, así los siguientes arranques son instantáneos.
// ============================================================================

import { createAudioPlayer, setAudioModeAsync, type AudioPlayer } from 'expo-audio';
import { Directory, File, Paths } from 'expo-file-system';
import { ALL_BGM, ALL_SFX, type BgmTrackId, type SfxId } from '../game/types';
import { SongSynth, WavEncoder } from './chiptune';
import { getSong } from './songs';
import { synthesizeSfxWav } from './wavSynth';

const CACHE_DIR = 'reinos_audio_v6';

/**
 * Trozos de síntesis: en Hermes (sin JIT) una pista entera tarda varios
 * segundos, así que se hace un poco entre cuadro y cuadro. La pista que debe
 * sonar ya va más rápido; las demás, en segundo plano y más despacio.
 */
const SLICE_NOW_MS = 8;
const GAP_NOW_MS = 12;
const SLICE_LATER_MS = 4;
const GAP_LATER_MS = 40;
/**
 * Los reproductores de efectos (más de 200) se crean de a poco después de
 * abrir el juego, unos milisegundos por vez; si suena uno que aún no está
 * listo, se crea en ese momento. Antes se creaban todos juntos al arrancar y
 * la portada se quedaba pegada.
 */
const SFX_WARM_SLICE_MS = 5;
const SFX_WARM_GAP_MS = 30;
/** Efectos que conviene tener listos primero */
const SFX_FIRST: SfxId[] = ['menu_select', 'portal', 'jump', 'land', 'coin', 'stomp', 'talk', 'checkpoint'];

// Efectos frecuentes usan varios reproductores en ronda para no cortarse
const POOL_SIZES: Partial<Record<SfxId, number>> = {
  coin: 4,
  jump: 2,
  stomp: 2,
  kick: 2,
  drill: 3,
  paint: 3,
  splat: 2,
  ring: 2,
  talk: 2,
  land: 2,
  gem: 2,
  break_block: 2,
  bump: 2,
  spring: 2,
  bounce: 2,
  boss_shot: 2,
  switch_toggle: 2,
};

const SFX_VOLUME: Partial<Record<SfxId, number>> = {
  drill: 0.45,
  land: 0.5,
  talk: 0.55,
  splat: 0.5,
  paint: 0.55,
  coin: 0.6,
};

function bgmLevel(track: BgmTrackId): number {
  return track === 'boss' ? 0.5 : 0.42;
}

class RetroSoundManager {
  private initialized = false;
  private initPromise: Promise<void> | null = null;
  private dir: Directory | null = null;
  private sfxPools = new Map<SfxId, { players: AudioPlayer[]; cursor: number; gain: number }>();
  private sfxQueue: SfxId[] = [];
  /** Música ya sintetizada en caché (el reproductor se crea al tocarla) */
  private bgmFiles = new Map<BgmTrackId, File>();
  private bgmPlayers = new Map<BgmTrackId, AudioPlayer>();
  private pending: BgmTrackId[] = [];
  private synthBusy = false;
  private currentBgm: BgmTrackId | null = null;
  /** The song told to play. Never asked to the player: while it loads it says
   *  it isn't playing, and it was left running under the next song (3.52) */
  private startedBgm: BgmTrackId | null = null;
  /** Goes up with every change: a start still waiting for its seek gives up */
  private bgmTurn = 0;
  /** The player's volumes, 0 (off) to 1, on top of each track's and effect's level */
  private soundGain = 1;
  private musicGain = 1;
  private paused = false;
  private lastSfxAt = new Map<SfxId, number>();

  async init(): Promise<void> {
    if (this.initialized) return;
    if (this.initPromise) return this.initPromise;
    this.initPromise = (async () => {
      try {
        await setAudioModeAsync({ playsInSilentMode: true, interruptionMode: 'mixWithOthers' });
        const dir = new Directory(Paths.cache, CACHE_DIR);
        if (!dir.exists) dir.create({ idempotent: true });
        this.dir = dir;

        // Efectos: se preparan de a poco, primero los más usados
        const first = SFX_FIRST.filter((id) => ALL_SFX.includes(id));
        this.sfxQueue = [...first, ...ALL_SFX.filter((id) => !first.includes(id))];
        setTimeout(() => this.warmSfx(), 250);

        // Música ya cacheada: lista al instante. La que falta se sintetiza en cola.
        for (const track of ALL_BGM) {
          const f = new File(dir, `bgm_${track}.wav`);
          if (f.exists) this.attachBgm(track, f);
          else this.pending.push(track);
        }
        this.initialized = true;
        if (this.currentBgm) this.prioritize(this.currentBgm);
        this.pumpSynth();
      } catch {
        // Simuladores sin audio: el juego sigue en silencio
      }
    })();
    return this.initPromise;
  }

  private attachBgm(track: BgmTrackId, f: File): void {
    this.bgmFiles.set(track, f);
  }

  /** Reproductor de una pista (se crea la primera vez que suena) */
  private bgmPlayer(track: BgmTrackId): AudioPlayer | null {
    const have = this.bgmPlayers.get(track);
    if (have) return have;
    const f = this.bgmFiles.get(track);
    if (!f) return null;
    const p = createAudioPlayer({ uri: f.uri }, { keepAudioSessionActive: true, updateInterval: 1000 });
    p.loop = true;
    p.volume = bgmLevel(track) * this.musicGain;
    this.bgmPlayers.set(track, p);
    return p;
  }

  /** Reproductores de un efecto: los crea (y sintetiza el WAV) si aún no están */
  private sfxPool(id: SfxId): { players: AudioPlayer[]; cursor: number; gain: number } | null {
    const have = this.sfxPools.get(id);
    if (have) return have;
    if (!this.dir) return null;
    const f = new File(this.dir, `sfx_${id}.wav`);
    if (!f.exists) {
      f.create({ overwrite: true });
      f.write(synthesizeSfxWav(id));
    }
    const n = POOL_SIZES[id] ?? 1;
    const players: AudioPlayer[] = [];
    for (let i = 0; i < n; i++) {
      const p = createAudioPlayer({ uri: f.uri }, { keepAudioSessionActive: true, updateInterval: 1000 });
      p.volume = (SFX_VOLUME[id] ?? 0.72) * this.soundGain;
      players.push(p);
    }
    const pool = { players, cursor: 0, gain: this.soundGain };
    this.sfxPools.set(id, pool);
    return pool;
  }

  /** Prepara unos pocos efectos y deja el resto para el siguiente turno */
  private warmSfx(): void {
    const t0 = Date.now();
    while (this.sfxQueue.length > 0 && Date.now() - t0 < SFX_WARM_SLICE_MS) {
      const id = this.sfxQueue.shift();
      if (!id) break;
      try {
        this.sfxPool(id);
      } catch {
        // Si falla un efecto seguimos con los demás
      }
    }
    if (this.sfxQueue.length > 0) setTimeout(() => this.warmSfx(), SFX_WARM_GAP_MS);
  }

  private prioritize(track: BgmTrackId): void {
    const i = this.pending.indexOf(track);
    if (i > 0) {
      this.pending.splice(i, 1);
      this.pending.unshift(track);
    }
  }

  /** Sintetiza la siguiente pista pendiente, por trozos, sin congelar el juego. */
  private pumpSynth(): void {
    if (this.synthBusy || this.pending.length === 0 || !this.dir) return;
    const track = this.pending.shift();
    if (!track) return;
    this.synthBusy = true;
    let synth: SongSynth | null = null;
    let wav: WavEncoder | null = null;
    const finish = () => {
      this.synthBusy = false;
      setTimeout(() => this.pumpSynth(), 350);
    };
    const slice = () => {
      const now = this.currentBgm === track;
      if (!now && this.currentBgm && this.pending[0] === this.currentBgm) {
        // La pista que debe sonar ya pasa adelante; ésta vuelve a la cola
        this.pending.push(track);
        this.synthBusy = false;
        this.pumpSynth();
        return;
      }
      const ms = now ? SLICE_NOW_MS : SLICE_LATER_MS;
      try {
        if (!synth) synth = new SongSynth(getSong(track));
        if (!wav) {
          if (!synth.work(ms)) return later();
          wav = new WavEncoder(synth.out);
          return later();
        }
        if (!wav.work(ms)) return later();
        if (this.dir) {
          const f = new File(this.dir, `bgm_${track}.wav`);
          f.create({ overwrite: true });
          f.write(wav.bytes);
          this.attachBgm(track, f);
          if (this.currentBgm === track) this.startBgm(track);
        }
      } catch {
        // Si falla una pista seguimos con las demás
      }
      finish();
    };
    const later = () => {
      setTimeout(slice, this.currentBgm === track ? GAP_NOW_MS : GAP_LATER_MS);
    };
    setTimeout(slice, 60);
  }

  /** Volumes from 0 (off) to 1. The track that is playing changes at once and
   *  goes on from where it was; the effects take theirs the next time they play. */
  setVolumes(sound: number, music: number): void {
    this.soundGain = sound;
    const changed = music !== this.musicGain;
    this.musicGain = music;
    if (music <= 0) {
      this.stopAll();
      return;
    }
    try {
      if (changed) for (const [track, p] of this.bgmPlayers) p.volume = bgmLevel(track) * music;
      if (this.currentBgm && this.startedBgm !== this.currentBgm) this.startBgm(this.currentBgm);
    } catch {
      // Ignorar carreras transitorias
    }
  }

  playSfx(id: SfxId): void {
    if (this.soundGain <= 0 || !this.initialized) return;
    // Evita amontonar el mismo efecto en el mismo instante
    const now = Date.now();
    if (now - (this.lastSfxAt.get(id) ?? 0) < 35) return;
    this.lastSfxAt.set(id, now);
    try {
      const pool = this.sfxPool(id);
      if (!pool || pool.players.length === 0) return;
      if (pool.gain !== this.soundGain) {
        pool.gain = this.soundGain;
        for (const p of pool.players) p.volume = (SFX_VOLUME[id] ?? 0.72) * this.soundGain;
      }
      const player = pool.players[pool.cursor];
      pool.cursor = (pool.cursor + 1) % pool.players.length;
      void player.seekTo(0).then(() => player.play());
    } catch {
      // Ignorar carreras transitorias
    }
  }

  playBgm(track: BgmTrackId | null): void {
    if (track === this.currentBgm && (track === null || track === this.startedBgm)) return;
    this.currentBgm = track;
    this.stopAll();
    if (!track) return;
    if (!this.bgmFiles.has(track)) {
      this.prioritize(track);
      this.pumpSynth();
      return;
    }
    this.startBgm(track);
  }

  /** From the beginning, and only it */
  private startBgm(track: BgmTrackId): void {
    this.stopAll();
    if (this.paused || this.musicGain <= 0) return;
    try {
      const p = this.bgmPlayer(track);
      if (!p) return;
      this.startedBgm = track;
      const turn = this.bgmTurn;
      const play = () => {
        if (turn !== this.bgmTurn) return;
        p.loop = true;
        p.play();
      };
      void p.seekTo(0).then(play, play);
    } catch {
      this.startedBgm = null;
    }
  }

  setPaused(paused: boolean): void {
    this.paused = paused;
    const resumed = this.currentBgm;
    if (!paused && resumed && this.startedBgm === resumed) return; // Already going
    // Every song stops, not just the current one: iOS may have woken up another
    this.stopAll();
    if (paused || !resumed || this.musicGain <= 0) return;
    try {
      const p = this.bgmPlayer(resumed);
      if (!p) return;
      // It goes on from where it was
      this.startedBgm = resumed;
      p.loop = true;
      p.play();
    } catch {
      this.startedBgm = null;
    }
  }

  /** Stops every song, also the ones still loading */
  private stopAll(): void {
    this.bgmTurn++;
    this.startedBgm = null;
    for (const p of this.bgmPlayers.values()) {
      try {
        p.pause();
      } catch {
        // Ignorar
      }
    }
  }
}

export const soundManager = new RetroSoundManager();
