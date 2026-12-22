import React, { useCallback, useEffect, useRef, useState } from 'react';
import { AppState, Pressable, Share, StyleSheet, Text, View, useWindowDimensions } from 'react-native';
import { Canvas, Picture, createPicture, useFont } from '@shopify/react-native-skia';
import { PressStart2P_400Regular, useFonts } from '@expo-google-fonts/press-start-2p';
import * as ScreenOrientation from 'expo-screen-orientation';
import { useKeepAwake } from 'expo-keep-awake';
import { useSharedValue } from 'react-native-reanimated';

import { soundManager } from './audio/soundManager';
import { ArcadeTouchControls } from './controls/ArcadeTouchControls';
import { CORNER_BUTTONS } from './controls/layout';
import { getEngine } from './engine/engine';
import { AchievementTracker } from './game/achievements';
import { beastSprite } from './game/bestiary';
import { endingDue, firstStepsDue } from './game/journey';
import { MEDAL_ICON, MEDAL_NAME } from './game/medals';
import { OUTFITS, outfitUnlocked, resolveOutfit, unlockedOutfits } from './game/outfits';
import { setPlayerOutfit } from './game/render/assets';
import { volumeOf } from './game/settings';
import {
  applyHomeData,
  createRealmSession,
  destroyRealmSession,
  homeProgress,
  saveRealmSession,
  stepRealmSession,
  teleportRealmSession,
  type RealmSession,
} from './game/realmBridge';
import { drawRealm, drawToast, type Toast } from './game/render/renderer';
import {
  LOGICAL_HEIGHT,
  REALM_COUNT,
  REALM_METAS,
  type BgmTrackId,
  type GameEvent,
  type GameSettings,
  type InputState,
  type SaveProgress,
} from './game/types';
import { haptics } from './haptics/haptics';
import {
  DEFAULT_PROGRESS,
  DEFAULT_SETTINGS,
  clearRealmSave,
  exportBackup,
  importBackup,
  listRealmSaves,
  loadProgress,
  loadRealmSave,
  loadSettings,
  recordRealmClear,
  saveProgress,
  saveRealmSave,
  saveSettings,
  updateHome,
} from './storage/saveStorage';
import { AchievementsModal } from './ui/AchievementsModal';
import { BestiaryModal } from './ui/BestiaryModal';
import { EndingScreen } from './ui/EndingScreen';
import { FirstStepsOverlay } from './ui/FirstStepsOverlay';
import { useFirstSteps } from './ui/useFirstSteps';
import { WardrobeModal } from './ui/WardrobeModal';
import { MusicRoomModal } from './ui/MusicRoomModal';
import { PauseModal } from './ui/PauseModal';
import { TitleScreen } from './ui/TitleScreen';
import { setLang, tr, trf } from './i18n';
import { phoneLanguage } from './i18n/phoneLanguage';
import { WorldMapModal } from './ui/WorldMapModal';

const FIXED_DT = 1 / 60;
const AUTOSAVE_STEPS = 1200; // cada 20 s de juego
const engine = getEngine();

function emptyInput(): InputState {
  return { left: false, right: false, up: false, down: false, jump: false, run: false, fire: false, spin: false, build: false, smash: false };
}

/** Piloto automático para la demo de la pantalla de título. */
function demoInput(frame: number): InputState {
  const phase = frame % 600;
  return {
    ...emptyInput(),
    right: phase < 420,
    left: phase >= 460 && phase < 560,
    jump: frame % 75 < 16,
    run: frame % 160 < 3,
  };
}

export const GameView: React.FC = () => {
  useKeepAwake();
  const { width, height } = useWindowDimensions();
  useFonts({ PressStart2P_400Regular });
  const pixelFont = useFont(PressStart2P_400Regular, 16);

  const [progress, setProgress] = useState<SaveProgress>(DEFAULT_PROGRESS);
  const [settings, setSettings] = useState<GameSettings>(DEFAULT_SETTINGS);
  const [inTitle, setInTitle] = useState(true);
  // The title screen waits for the saved progress: starting a realm saves it back
  const [ready, setReady] = useState(false);
  const [realmIndex, setRealmIndex] = useState(0);
  const [modalMode, setModalMode] = useState<'none' | 'pause' | 'settings'>('none');
  const [mapOpen, setMapOpen] = useState(false);
  const [saves, setSaves] = useState<boolean[]>(() => Array(REALM_COUNT).fill(false));
  const [achOpen, setAchOpen] = useState(false);
  const [musicOpen, setMusicOpen] = useState(false);
  const [bookOpen, setBookOpen] = useState(false);
  const [wardrobeOpen, setWardrobeOpen] = useState(false);
  const [endingOpen, setEndingOpen] = useState(false);
  /** Realm the player was going to when the ending came up */
  const [afterEnding, setAfterEnding] = useState<number | null>(null);
  const [musicTrack, setMusicTrack] = useState<BgmTrackId | null>(null);
  // 3.32: inside a house (3.33: of any realm), X and Y decorate
  const [atHome, setAtHome] = useState(false);
  const atHomeRef = useRef(false);
  // 3.51: the Block Magnet is on (its button lights up)
  const [smashOn, setSmashOn] = useState(false);
  const smashOnRef = useRef(false);
  const homeVersionRef = useRef(0);
  /** The progress the engine already has to unlock furniture */
  const homeProgRef = useRef('');

  const progressRef = useRef<SaveProgress>(DEFAULT_PROGRESS);
  const settingsRef = useRef<GameSettings>(DEFAULT_SETTINGS);
  const inTitleRef = useRef(true);
  const pausedRef = useRef(false);
  const mapOpenRef = useRef(false);
  const realmIndexRef = useRef(0);
  const musicRef = useRef<BgmTrackId | null>(null);
  const inputRef = useRef<InputState>(emptyInput());
  // Lo caro se crea una sola vez (useState con función). Antes, useRef(crear())
  // generaba un mundo entero de R-1 en CADA render (~0,2 s en el teléfono) y
  // lo dejaba sin liberar: por eso la portada se pegaba al abrir el juego.
  const [demoSession] = useState(() => createRealmSession(0, engine));
  const [blankPicture] = useState(() => createPicture(() => {}));
  const [tracker] = useState(() => new AchievementTracker());
  const sessionRef = useRef<RealmSession>(demoSession);
  const framePicture = useSharedValue(blankPicture);
  const savesRef = useRef<boolean[]>(Array(REALM_COUNT).fill(false));
  const trackerRef = useRef(tracker);
  const toastRef = useRef<Toast | null>(null);
  const toastQueue = useRef<Toast[]>([]);
  // Si algo falla en el ciclo del juego se muestra aquí, en vez de congelarse
  const [crash, setCrash] = useState<string | null>(null);
  const crashRef = useRef<string | null>(null);
  const reportCrash = useCallback((where: string, e: unknown) => {
    const msg = `${where}: ${e instanceof Error ? e.message : String(e)}`;
    if (crashRef.current === msg) return;
    crashRef.current = msg;
    console.warn('[Realms]', msg, e instanceof Error ? e.stack : '');
    setCrash(`${msg} • ${REALM_METAS[realmIndexRef.current]?.code ?? '?'}`);
  }, []);
  // Vestuario: trajes ya ganados (para avisar sólo de los nuevos)
  const outfitsKnownRef = useRef<Set<string> | null>(null);
  const noteOutfits = useCallback((prog: SaveProgress) => {
    const known = outfitsKnownRef.current;
    if (!known) return;
    for (const o of OUTFITS) {
      if (known.has(o.id) || !outfitUnlocked(o, prog)) continue;
      known.add(o.id);
      toastQueue.current.push({ tag: 'WARDROBE: ', title: o.name, desc: 'New outfit. Put it on in the Wardrobe on the title screen', t: 200, outfit: o.id });
      soundManager.playSfx('wardrobe');
    }
  }, []);
  const persistRef = useRef<() => void>(() => {});
  const quitRef = useRef<() => void>(() => {});

  /** 3.49: keeps what was already shown (the first steps and the ending) */
  const noteSeen = useCallback((patch: NonNullable<SaveProgress['seen']>) => {
    progressRef.current = { ...progressRef.current, seen: { ...progressRef.current.seen, ...patch } };
    setProgress(progressRef.current);
    void saveProgress(progressRef.current);
  }, []);
  const coach = useFirstSteps(useCallback((firstSteps: number | 'done') => noteSeen({ firstSteps }), [noteSeen]));
  const { begin: beginCoach, tick: tickCoach, noteMapOpened } = coach;

  const markSave = useCallback((idx: number, has: boolean) => {
    if (savesRef.current[idx] === has) return;
    savesRef.current = savesRef.current.map((v, i) => (i === idx ? has : v));
    setSaves(savesRef.current);
  }, []);

  /** Guarda la partida del reino actual y el progreso general. */
  const persistSession = useCallback(() => {
    if (inTitleRef.current) return;
    const data = saveRealmSession(sessionRef.current);
    void saveProgress(progressRef.current);
    if (!data) return;
    const idx = realmIndexRef.current;
    void saveRealmSave(idx, data);
    markSave(idx, true);
  }, [markSave]);
  persistRef.current = persistSession;

  const playMusic = useCallback((track: BgmTrackId | null) => {
    if (musicRef.current === track) return;
    musicRef.current = track;
    soundManager.playBgm(track);
  }, []);

  useEffect(() => {
    void ScreenOrientation.lockAsync(ScreenOrientation.OrientationLock.LANDSCAPE).catch(() => {});
    void soundManager.init().then(() => {
      if (inTitleRef.current) {
        musicRef.current = null;
        playMusic('title');
      }
    });
    return () => {
      destroyRealmSession(sessionRef.current);
      soundManager.setPaused(true);
    };
  }, [playMusic]);

  /** Puts the saved progress and settings into play (at start-up and after restoring a backup) */
  const applyStored = useCallback(async (p: SaveProgress, s: GameSettings) => {
    progressRef.current = p;
    settingsRef.current = s;
    soundManager.setVolumes(volumeOf(s, 'sound') / 100, volumeOf(s, 'music') / 100);
    haptics.setEnabled(s.hapticsEnabled);
    setLang(s.language);
    setProgress(p);
    setSettings(s);
    outfitsKnownRef.current = new Set(unlockedOutfits(p).map((o) => o.id));
    setPlayerOutfit(resolveOutfit(s.outfit, p));
    savesRef.current = await listRealmSaves();
    setSaves(savesRef.current);
  }, []);

  useEffect(() => {
    void (async () => {
      const [p, s] = await Promise.all([loadProgress(), loadSettings(phoneLanguage)]);
      try {
        await applyStored(p, s);
      } finally {
        setReady(true);
      }
    })();
  }, [applyStored]);

  const shareBackup = useCallback(async () => {
    await saveProgress(progressRef.current);
    await saveSettings(settingsRef.current);
    const code = await exportBackup();
    try {
      await Share.share({ message: code });
    } catch {
      // The share sheet was closed
    }
  }, []);

  const restoreBackup = useCallback(
    async (code: string): Promise<boolean> => {
      const data = await importBackup(code);
      if (!data) return false;
      await applyStored(data.progress, data.settings);
      return true;
    },
    [applyStored]
  );

  useEffect(() => {
    const sub = AppState.addEventListener('change', (next) => {
      if (next !== 'active') {
        soundManager.setPaused(true);
        persistRef.current();
        if (!inTitleRef.current) {
          pausedRef.current = true;
          setModalMode('pause');
        }
      } else {
        // Coming back, iOS plays again whatever was playing: only the song of
        // now may go on, and none in the pause menu
        soundManager.setPaused(modalMode !== 'none' || mapOpenRef.current || (pausedRef.current && !inTitleRef.current));
      }
    });
    return () => sub.remove();
  }, [modalMode]);

  const handleEvents = useCallback((events: GameEvent[]) => {
    for (const ev of events) {
      if (ev.type === 'sfx') {
        soundManager.playSfx(ev.id);
        // Santuario activado: buen momento para guardar
        if (ev.id === 'checkpoint' || ev.id === 'quest') persistRef.current();
      } else if (ev.type === 'haptic') haptics.trigger(ev.kind);
      else if (ev.type === 'kill') trackerRef.current.noteKill(ev.kind, ev.golden);
      else if (ev.type === 'realm_cleared') {
        const updated = recordRealmClear(
          progressRef.current,
          ev.realmIndex,
          ev.score,
          ev.newOrbs,
          ev.relics,
          ev.exploredPct,
          ev.timeFrames,
          ev.secrets
        );
        progressRef.current = updated;
        setProgress(updated);
        noteOutfits(updated);
        // 3.49: the run goes on when you come back. It is saved right away, in
        // case the app closes on the clear screen
        persistRef.current();
      }
    }
  }, [noteOutfits]);

  const launchRealm = useCallback(
    (idx: number, saveData: string | null = null) => {
      const safe = ((idx % REALM_METAS.length) + REALM_METAS.length) % REALM_METAS.length;
      // Se crea el reino nuevo antes de soltar el actual: si falla, el juego sigue
      let next;
      try {
        next = createRealmSession(safe, engine, saveData);
      } catch (e) {
        if (!saveData) {
          reportCrash(`Couldn't open ${REALM_METAS[safe].code}`, e);
          return;
        }
        // Partida guardada dañada: empieza el reino de cero
        try {
          next = createRealmSession(safe, engine, null);
        } catch (e2) {
          reportCrash(`Couldn't open ${REALM_METAS[safe].code}`, e2);
          return;
        }
      }
      // 3.32: the houses' furniture lives in the progress (starting a realm over keeps it)
      const pr = progressRef.current;
      const homeProg = homeProgress(pr.stats, pr.achievements.length);
      homeProgRef.current = homeProg.join();
      applyHomeData(next, pr.home, homeProg);
      homeVersionRef.current = next.world.home?.textVersion ?? 0;
      destroyRealmSession(sessionRef.current);
      sessionRef.current = next;
      trackerRef.current.begin(sessionRef.current.world);
      realmIndexRef.current = safe;
      const coached = safe === 0 && firstStepsDue(pr, savesRef.current);
      const step = pr.seen?.firstSteps;
      if (coached && step === undefined) noteSeen({ firstSteps: 0 });
      beginCoach(coached ? (typeof step === 'number' ? step : 0) : null);
      // The title screen recommends the realm played last
      progressRef.current = { ...progressRef.current, lastRealmIndex: safe };
      void saveProgress(progressRef.current);
      inputRef.current = emptyInput();
      setRealmIndex(safe);
      inTitleRef.current = false;
      pausedRef.current = false;
      mapOpenRef.current = false;
      setInTitle(false);
      setModalMode('none');
      setMapOpen(false);
      soundManager.setPaused(false);
      soundManager.playSfx('portal');
      playMusic(sessionRef.current.world.music);
    },
    [playMusic, reportCrash, noteSeen, beginCoach]
  );
  /** Continúa la partida guardada del reino (si existe) o empieza una nueva. */
  const startRealm = useCallback(
    async (idx: number, fresh = false) => {
      try {
        if (fresh) {
          await clearRealmSave(idx);
          markSave(idx, false);
        }
        const data = fresh ? null : await loadRealmSave(idx);
        launchRealm(idx, data);
      } catch (e) {
        reportCrash('Entering the realm', e);
      }
    },
    [launchRealm, markSave, reportCrash]
  );
  const startRealmRef = useRef(startRealm);
  startRealmRef.current = startRealm;

  useEffect(() => {
    let raf = 0;
    let last = performance.now();
    let acc = 0;
    let autosave = 0;
    let achCheck = 0;
    const tick = (now: number) => {
      // Primero se pide el próximo cuadro: un error nunca más congela el juego
      raf = requestAnimationFrame(tick);
      const elapsed = Math.min(0.05, Math.max(0, (now - last) / 1000));
      last = now;
      const scale = Math.max(0.1, height / LOGICAL_HEIGHT);
      const viewW = width / scale;
      const sess = sessionRef.current;

      if (!pausedRef.current && !mapOpenRef.current) {
        try {
          acc += elapsed;
          let steps = 0;
          while (acc >= FIXED_DT && steps < 3) {
            acc -= FIXED_DT;
            steps++;
            if (inTitleRef.current) {
              stepRealmSession(sess, demoInput(sess.world.frame), viewW, LOGICAL_HEIGHT);
            } else {
              const evs = stepRealmSession(sess, inputRef.current, viewW, LOGICAL_HEIGHT, settingsRef.current.assistMode);
              if (evs.length > 0) handleEvents(evs);
              tickCoach(inputRef.current, sess.world, toastRef.current !== null);
              if (sess.world.music !== musicRef.current && !sess.world.cleared) playMusic(sess.world.music);
              // 3.32: the houses' layout changed: keep it in the progress
              // (3.33: over the other realms' houses, which stay as they were)
              const home = sess.world.home;
              if (home && home.textVersion !== homeVersionRef.current && home.text) {
                homeVersionRef.current = home.textVersion;
                const kept = updateHome(progressRef.current.home, home.text);
                if (kept && kept !== progressRef.current.home) {
                  progressRef.current = { ...progressRef.current, home: kept };
                  void saveProgress(progressRef.current);
                }
              }
              if (++autosave >= AUTOSAVE_STEPS) {
                autosave = 0;
                persistRef.current();
              }
              if (++achCheck >= 30) {
                achCheck = 0;
                const { progress: np, unlocked, medal, discovered } = trackerRef.current.update(sess.world, progressRef.current, viewW, LOGICAL_HEIGHT);
                if (np !== progressRef.current) {
                  progressRef.current = np;
                  noteOutfits(np);
                  // 3.32: new progress may unlock furniture
                  // (only then: with the Block Magnet the stats change twice a second)
                  const prog = homeProgress(np.stats, np.achievements.length);
                  if (sess.world.home && prog.join() !== homeProgRef.current) {
                    homeProgRef.current = prog.join();
                    applyHomeData(sess, undefined, prog);
                  }
                }
                // 3.19: especie nueva en el Bestiario
                for (const b of discovered) {
                  toastQueue.current.push({ tag: 'BESTIARY: ', title: b.name, desc: 'New species. See its page on the title screen', t: 180, sprite: beastSprite(b.kind) });
                }
                if (discovered.length > 0 && unlocked.length === 0 && !medal) {
                  soundManager.playSfx('bestiary');
                  setProgress(np);
                }
                if (medal) {
                  toastQueue.current.push({
                    title: `${MEDAL_ICON[medal]} ${trf('{0} MEDAL!', tr(MEDAL_NAME[medal]))}`,
                    desc: medal < 3 ? trf("{0}: check PAUSE to see what's missing for the next one", tr(sess.world.name)) : trf('{0} 100% complete', tr(sess.world.name)),
                    t: 200,
                  });
                }
                if (unlocked.length > 0 || medal) {
                  for (const a of unlocked) toastQueue.current.push({ title: a.title, desc: a.desc, t: 180 });
                  soundManager.playSfx('achievement');
                  haptics.trigger('success');
                  setProgress(np);
                  void saveProgress(np);
                }
              }
              if (sess.world.requestNext) {
                sess.world.requestNext = false;
                // Every realm beaten for the first time: the ending comes in between
                // (it shows over the title screen) and then the next realm
                if (endingDue(progressRef.current)) {
                  const next = (realmIndexRef.current + 1) % REALM_METAS.length;
                  quitRef.current();
                  setAfterEnding(next);
                  break;
                }
                void startRealmRef.current((realmIndexRef.current + 1) % REALM_METAS.length);
                break;
              }
            }
          }
          if (acc > FIXED_DT * 3) acc = 0;
        } catch (e) {
          acc = 0;
          reportCrash('Game', e);
        }
      }

      const world = sessionRef.current.world;
      const inside = !inTitleRef.current && (world.home?.inside ?? -1) >= 0;
      if (inside !== atHomeRef.current) {
        atHomeRef.current = inside;
        setAtHome(inside);
      }
      if ((world.smash !== null) !== smashOnRef.current) {
        smashOnRef.current = world.smash !== null;
        setSmashOn(smashOnRef.current);
      }
      if (!toastRef.current && toastQueue.current.length > 0) toastRef.current = toastQueue.current.shift() ?? null;
      const toast = toastRef.current;
      if (toast && --toast.t <= 0) toastRef.current = null;
      framePicture.value = createPicture(
        (canvas) => {
          canvas.save();
          canvas.scale(scale, scale);
          try {
            drawRealm(canvas, world, viewW, LOGICAL_HEIGHT, pixelFont, {
              hud: !inTitleRef.current,
              showCompass: settingsRef.current.showCompass,
            });
            if (toast && !inTitleRef.current) drawToast(canvas, pixelFont, viewW, toast);
          } catch (e) {
            reportCrash('Drawing', e);
          }
          canvas.restore();
        },
        { width, height }
      );
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [width, height, framePicture, pixelFont, handleEvents, playMusic, reportCrash, tickCoach]);

  const openPause = useCallback(() => {
    haptics.trigger('light');
    persistRef.current();
    pausedRef.current = true;
    soundManager.setPaused(true);
    setModalMode('pause');
  }, []);

  const openMap = useCallback(() => {
    haptics.trigger('light');
    soundManager.playSfx('menu_select');
    pausedRef.current = true;
    mapOpenRef.current = true;
    setModalMode('none');
    setMapOpen(true);
    noteMapOpened();
  }, [noteMapOpened]);

  const closeMap = useCallback(() => {
    pausedRef.current = false;
    mapOpenRef.current = false;
    soundManager.setPaused(false);
    setMapOpen(false);
  }, []);

  const teleport = useCallback((idx: number) => {
    if (teleportRealmSession(sessionRef.current, idx)) {
      persistRef.current();
      soundManager.playSfx('portal');
      haptics.trigger('success');
      pausedRef.current = false;
      mapOpenRef.current = false;
      soundManager.setPaused(false);
      setMapOpen(false);
    }
  }, []);

  const resume = useCallback(() => {
    haptics.trigger('light');
    pausedRef.current = false;
    soundManager.setPaused(false);
    setModalMode('none');
  }, []);

  const quitToTitle = useCallback(() => {
    haptics.trigger('light');
    persistRef.current();
    setProgress(progressRef.current);
    destroyRealmSession(sessionRef.current);
    sessionRef.current = createRealmSession(realmIndexRef.current, engine);
    inTitleRef.current = true;
    pausedRef.current = false;
    mapOpenRef.current = false;
    setInTitle(true);
    setModalMode('none');
    setMapOpen(false);
    soundManager.setPaused(false);
    playMusic('title');
  }, [playMusic]);
  quitRef.current = quitToTitle;

  const updateSettings = useCallback((patch: Partial<GameSettings>) => {
    haptics.trigger('tick');
    const next: GameSettings = { ...settingsRef.current, ...patch };
    settingsRef.current = next;
    soundManager.setVolumes(volumeOf(next, 'sound') / 100, volumeOf(next, 'music') / 100);
    // So you hear how loud the effects are now
    if (patch.soundVolume != null) soundManager.playSfx('coin');
    haptics.setEnabled(next.hapticsEnabled);
    setLang(next.language);
    setSettings(next);
    void saveSettings(next);
  }, []);

  const meta = REALM_METAS[realmIndex];

  return (
    <View style={styles.container}>
      <Canvas style={styles.canvas}>
        <Picture picture={framePicture} />
      </Canvas>

      <ArcadeTouchControls
        inputRef={inputRef}
        controlScale={settings.controlScale}
        leftHanded={settings.leftHanded}
        visible={!inTitle && modalMode === 'none' && !mapOpen}
        labels={{
          a: tr('JUMP'),
          b: tr('DASH'),
          x: atHome ? tr('NEXT') : tr(meta.toolX),
          y: atHome ? tr('BACK') : tr(meta.toolY),
          build: tr('BLOCK'),
        }}
        smash={meta.id === 'roots' && !atHome ? { label: tr('SMASH'), on: smashOn } : null}
      />

      {!inTitle && modalMode === 'none' && !mapOpen && (
        <FirstStepsOverlay view={coach.view} labels={{ a: tr('JUMP'), b: tr('DASH'), x: tr(meta.toolX) }} padOnRight={settings.leftHanded} onSkip={coach.skip} />
      )}

      {/* Encima de los controles táctiles: si no, la capa de controles se
          quedaba con el toque y PAUSA / MAPA no respondían */}
      {!inTitle && modalMode === 'none' && !mapOpen && (
        <>
          <Pressable
            style={({ pressed }) => [styles.pauseBtn, pressed && styles.cornerBtnPressed]}
            onPress={openPause}
            hitSlop={{ top: 10, left: 10, right: 6, bottom: 4 }}
            accessibilityRole="button"
            accessibilityLabel="Pause"
          >
            <Text style={styles.pauseTxt}>II</Text>
            <Text style={styles.iconTxt}>{tr('PAUSE')}</Text>
          </Pressable>
          <Pressable
            style={({ pressed }) => [styles.mapBtn, pressed && styles.cornerBtnPressed]}
            onPress={openMap}
            hitSlop={{ top: 4, left: 10, right: 6, bottom: 10 }}
            accessibilityRole="button"
            accessibilityLabel="Map"
          >
            <Text style={styles.mapIcon}>🗺</Text>
            <Text style={styles.iconTxt}>{tr('MAP')}</Text>
          </Pressable>
        </>
      )}

      <TitleScreen
        visible={ready && inTitle && modalMode === 'none'}
        progress={progress}
        engineKind={engine.kind}
        saves={saves}
        onStartRealm={(idx) => void startRealm(idx)}
        onNewRealm={(idx) => void startRealm(idx, true)}
        onOpenAchievements={() => {
          soundManager.playSfx('menu_select');
          setAchOpen(true);
        }}
        onOpenBestiary={() => {
          soundManager.playSfx('menu_select');
          setBookOpen(true);
        }}
        onOpenWardrobe={() => {
          soundManager.playSfx('menu_select');
          setWardrobeOpen(true);
        }}
        onOpenMusic={() => {
          soundManager.playSfx('menu_select');
          setMusicTrack(musicRef.current);
          setMusicOpen(true);
        }}
        onOpenEnding={() => {
          soundManager.playSfx('menu_select');
          setEndingOpen(true);
        }}
        onToggleLanguage={() => {
          soundManager.playSfx('menu_select');
          updateSettings({ language: settingsRef.current.language === 'es' ? 'en' : 'es' });
        }}
        onOpenSettings={() => {
          pausedRef.current = true;
          setModalMode('settings');
        }}
      />

      <EndingScreen
        visible={endingOpen || (inTitle && modalMode === 'none' && endingDue(progress))}
        progress={progress}
        goesOn={afterEnding !== null}
        onClose={() => {
          soundManager.playSfx('menu_select');
          setEndingOpen(false);
          noteSeen({ ending: true });
          if (afterEnding !== null) void startRealm(afterEnding);
          setAfterEnding(null);
        }}
      />

      <AchievementsModal visible={achOpen} progress={progress} onClose={() => setAchOpen(false)} />
      <BestiaryModal visible={bookOpen} progress={progress} onClose={() => setBookOpen(false)} />
      <WardrobeModal
        visible={wardrobeOpen}
        progress={progress}
        current={resolveOutfit(settings.outfit, progress)}
        onSelect={(id) => {
          soundManager.playSfx('wardrobe');
          setPlayerOutfit(id);
          updateSettings({ outfit: id });
        }}
        onClose={() => setWardrobeOpen(false)}
      />

      <MusicRoomModal
        visible={musicOpen}
        playing={musicTrack}
        onPlay={(track) => {
          playMusic(track);
          setMusicTrack(track);
        }}
        onClose={() => {
          setMusicOpen(false);
          playMusic('title');
        }}
      />

      <WorldMapModal visible={mapOpen} world={sessionRef.current.world} onTeleport={teleport} onClose={closeMap} />

      <PauseModal
        visible={modalMode !== 'none'}
        mode={modalMode === 'settings' ? 'settings' : 'pause'}
        realmIndex={realmIndex}
        world={modalMode === 'pause' && !inTitleRef.current ? sessionRef.current.world : null}
        settings={settings}
        progress={progress}
        saves={saves}
        onResume={() => {
          if (inTitleRef.current) {
            pausedRef.current = false;
            setModalMode('none');
          } else resume();
        }}
        onRestart={() => void startRealm(realmIndex, true)}
        onRebuild={
          meta.id === 'roots'
            ? () => {
                sessionRef.current.rebuild = true;
                resume();
              }
            : null
        }
        onOpenMap={openMap}
        onSelectRealm={(idx) => {
          persistRef.current();
          void startRealm(idx);
        }}
        onUpdateSettings={updateSettings}
        onQuitToTitle={quitToTitle}
        onShareBackup={shareBackup}
        onRestoreBackup={restoreBackup}
      />

      {crash && (
        <Pressable style={styles.crashBox} onPress={() => setCrash(null)}>
          <Text style={styles.crashTitle}>{tr('⚠️ Something went wrong, but the game keeps going')}</Text>
          <Text style={styles.crashMsg} numberOfLines={3}>
            {crash}
          </Text>
          <Text style={styles.crashHint}>{tr('Take a screenshot so it can be fixed • tap to close')}</Text>
        </Pressable>
      )}
    </View>
  );
};

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: '#060913' },
  canvas: { ...StyleSheet.absoluteFill },
  crashBox: {
    position: 'absolute',
    top: 54,
    alignSelf: 'center',
    maxWidth: '70%',
    zIndex: 50,
    backgroundColor: 'rgba(127, 29, 29, 0.94)',
    borderColor: '#fca5a5',
    borderWidth: 1.5,
    borderRadius: 10,
    paddingHorizontal: 12,
    paddingVertical: 6,
  },
  crashTitle: { color: '#fee2e2', fontSize: 12, fontWeight: '900' },
  crashMsg: { color: '#ffffff', fontSize: 11, marginTop: 2 },
  crashHint: { color: '#fecaca', fontSize: 9, marginTop: 3 },
  pauseBtn: {
    position: 'absolute',
    ...CORNER_BUTTONS.pause,
    borderRadius: 10,
    backgroundColor: 'rgba(15, 23, 42, 0.88)',
    borderWidth: 1.5,
    borderColor: '#64748b',
    alignItems: 'center',
    justifyContent: 'center',
  },
  mapBtn: {
    position: 'absolute',
    ...CORNER_BUTTONS.map,
    borderRadius: 10,
    backgroundColor: 'rgba(12, 74, 110, 0.92)',
    borderWidth: 1.5,
    borderColor: '#38bdf8',
    alignItems: 'center',
    justifyContent: 'center',
  },
  cornerBtnPressed: { transform: [{ scale: 0.92 }], backgroundColor: '#2563eb' },
  pauseTxt: { color: '#f8fafc', fontSize: 15, fontWeight: '900', lineHeight: 17, letterSpacing: 1 },
  mapIcon: { fontSize: 15, lineHeight: 18 },
  iconTxt: { color: '#f8fafc', fontSize: 8, fontWeight: '900' },
});
