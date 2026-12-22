import React, { useMemo } from 'react';
import { Alert, Pressable, StyleSheet, Text, View } from 'react-native';
import { Canvas, Picture, createPicture } from '@shopify/react-native-skia';
import { GUARDIANS } from '../game/bestiary';
import { formatTime, realmAction } from '../game/journey';
import { MEDAL_ICON } from '../game/medals';
import { getRenderAssets } from '../game/render/assets';
import { REALM_METAS, type SaveProgress } from '../game/types';
import { WORLDS, worldRealms } from '../game/worlds';
import { tr, trf } from '../i18n';
import { RumboMarker } from './JourneyMap';
import { drawIsland, drawSky, drawSprite, drawTrail, snapScale, wavyRow } from './mapArt';
import { PixelButton, PixelText, TOUCH } from './pixelUi';

/** Medal, crown, fury and saved game of a realm, as short marks */
export function realmMarks(progress: SaveProgress, saves: boolean[], idx: number): string {
  const r = progress.realms[idx];
  return [r?.cleared ? '👑' : '', (r?.medal ?? 0) > 0 ? MEDAL_ICON[r.medal] : '', r?.fury ? '🔥' : '', saves[idx] ? '💾' : ''].join('');
}

interface Props {
  width: number;
  height: number;
  world: number;
  selected: number;
  recommended: number;
  progress: SaveProgress;
  saves: boolean[];
  onSelect: (realmIndex: number) => void;
  onStart: (realmIndex: number) => void;
  onNewGame: (realmIndex: number) => void;
}

const LABEL_H = 18;

/** One world up close: an island per realm, and the card of the chosen one */
export const JourneyWorld: React.FC<Props> = ({ width, height, world, selected, recommended, progress, saves, onSelect, onStart, onNewGame }) => {
  const def = WORLDS[world];
  const realms = worldRealms(def);
  const cardH = Math.min(140, Math.max(118, height * 0.42));
  const mapH = height - cardH - 6;
  const cellW = width / realms.length;
  const k = snapScale(Math.min((mapH - LABEL_H - 40) / 68, cellW / 72, 2));
  const low = mapH - LABEL_H - 26 * k - 4;
  const high = Math.max(50 * k, low - 24);
  const points = useMemo(() => wavyRow(realms.length, width, low, high), [realms.length, width, low, high]);
  const beaten = realms.map((i) => (progress.realms[i]?.cleared ? 1 : 0)).join('');

  const picture = useMemo(() => {
    const a = getRenderAssets();
    return createPicture((c) => {
      drawSky(c, a, width, mapH, def.sky, def.back);
      for (let i = 1; i < points.length; i++) drawTrail(c, { x: points[i - 1].x, y: points[i - 1].y + 8 * k }, { x: points[i].x, y: points[i].y + 8 * k }, 6, beaten[i - 1] === '1');
      points.forEach((p, i) => {
        drawIsland(c, a, p.x, p.y, k, 4, def.realms[i].top, def.realms[i].soil);
        const sprite = GUARDIANS.find((g) => g.realm === realms[i])?.sprite;
        const f = sprite ? a.frames.get(sprite) : undefined;
        if (sprite && f) drawSprite(c, a, sprite, p.x - (f.w * k) / 2, p.y - f.h * k, k, beaten[i] !== '1');
      });
    });
    // `realms` comes from `def`
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [def, points, k, width, mapH, beaten]);

  const idx = selected;
  const meta = REALM_METAS[idx];
  const rec = progress.realms[idx];
  const name = tr(meta.name);
  const state = [
    rec?.cleared ? tr('👑 BEATEN') : '',
    (rec?.medal ?? 0) > 0 ? MEDAL_ICON[rec.medal] : '',
    rec?.fury ? '🔥' : '',
    saves[idx] ? `💾 ${tr('GAME SAVED')}` : '',
  ].filter(Boolean);
  const here = realms.indexOf(recommended);

  return (
    <View style={{ width, height }}>
      <View style={[styles.map, { width, height: mapH, borderColor: def.color }]}>
        <Canvas style={StyleSheet.absoluteFill}>
          <Picture picture={picture} />
        </Canvas>
        {realms.map((r, i) => {
          const p = points[i];
          const on = r === idx;
          const bottom = Math.min(mapH - 4, p.y + 26 * k + LABEL_H);
          const top = Math.max(0, p.y - 48 * k);
          return (
            <Pressable
              key={r}
              onPress={() => (on ? onStart(r) : onSelect(r))}
              accessibilityRole="button"
              accessibilityState={{ selected: on }}
              accessibilityLabel={`${REALM_METAS[r].code} ${tr(REALM_METAS[r].name)}`}
              style={({ pressed }) => [styles.spot, { left: p.x - cellW / 2 + 2, width: cellW - 4, top, height: bottom - top }, on && styles.spotOn, pressed && styles.pressed]}
            >
              <View style={[styles.tag, { backgroundColor: on ? '#fde047' : 'rgba(11, 16, 38, 0.92)' }]}>
                <PixelText size={8} style={{ color: on ? '#1c1917' : '#ffffff' }}>
                  {REALM_METAS[r].code}
                </PixelText>
                <Text allowFontScaling={false} style={styles.marks}>
                  {realmMarks(progress, saves, r)}
                </Text>
              </View>
            </Pressable>
          );
        })}
        {here >= 0 ? <RumboMarker x={Math.max(16, points[here].x - 30 * k)} ground={points[here].y} k={snapScale(k * 1.2)} /> : null}
      </View>

      <View style={[styles.card, { height: cardH, borderColor: meta.accent }]}>
        <View style={styles.info}>
          <View style={styles.headline}>
            <Text allowFontScaling={false} style={[styles.code, { backgroundColor: meta.accent }]}>
              {meta.code}
            </Text>
            <PixelText size={11} numberOfLines={1} adjustsFontSizeToFit style={styles.name}>
              {name}
            </PixelText>
          </View>
          <Text style={styles.tagline} numberOfLines={3} maxFontSizeMultiplier={1.1}>
            {tr(meta.tagline)}
          </Text>
          <Text allowFontScaling={false} style={styles.stats} numberOfLines={1} adjustsFontSizeToFit>
            {`🗺 ${rec?.bestExploredPct ?? 0}%   🏅 ${rec?.bestRelics ?? 0}/5   ✦ ${rec?.bestSecrets ?? 0}   ⏱ ${formatTime(rec?.bestTimeFrames ?? null)}`}
          </Text>
          <Text allowFontScaling={false} style={styles.state} numberOfLines={1}>
            {state.join('  ')}
          </Text>
        </View>
        <View style={styles.actions}>
          <PixelButton label={tr(saves[idx] ? realmAction(progress, saves, idx) : '▶ PLAY')} size={12} color="#16a34a" edge="#14532d" style={styles.play} onPress={() => onStart(idx)} />
          {saves[idx] ? (
            <PixelButton
              label={tr('↺ NEW GAME')}
              size={8}
              color="#334155"
              edge="#1e293b"
              textColor="#e2e8f0"
              onPress={() =>
                Alert.alert(tr('New game'), trf("Start {0} from scratch? This realm's saved game will be deleted.", name), [
                  { text: tr('Cancel'), style: 'cancel' },
                  { text: tr('Start over'), style: 'destructive', onPress: () => onNewGame(idx) },
                ])
              }
            />
          ) : null}
        </View>
      </View>
    </View>
  );
};

const styles = StyleSheet.create({
  map: { overflow: 'hidden', borderWidth: 2, marginBottom: 6 },
  spot: { position: 'absolute', justifyContent: 'flex-end', alignItems: 'center', minHeight: TOUCH },
  spotOn: { backgroundColor: 'rgba(253, 224, 71, 0.16)', borderWidth: 2, borderColor: '#fde047' },
  pressed: { opacity: 0.75 },
  tag: { flexDirection: 'row', alignItems: 'center', height: LABEL_H, paddingHorizontal: 5, gap: 3 },
  marks: { fontSize: 10, color: '#ffffff' },
  card: { flexDirection: 'row', gap: 10, padding: 8, backgroundColor: 'rgba(11, 16, 38, 0.95)', borderWidth: 2, borderBottomWidth: 4 },
  info: { flex: 1, justifyContent: 'space-between' },
  headline: { flexDirection: 'row', alignItems: 'center', gap: 8 },
  code: { color: '#ffffff', fontSize: 11, fontWeight: '900', paddingHorizontal: 6, paddingVertical: 2 },
  name: { flex: 1 },
  tagline: { color: '#cbd5e1', fontSize: 11.5, lineHeight: 15 },
  stats: { color: '#f1f5f9', fontSize: 11.5, fontWeight: '800' },
  state: { color: '#fde047', fontSize: 11, fontWeight: '800', minHeight: 14 },
  actions: { width: 168, justifyContent: 'center', gap: 6 },
  play: { minHeight: 54 },
});
