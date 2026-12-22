import React, { useEffect, useMemo, useRef } from 'react';
import { Animated, Easing, Pressable, StyleSheet, Text, View } from 'react-native';
import { Canvas, Picture, Skia, createPicture } from '@shopify/react-native-skia';
import { MEDAL_ICON } from '../game/medals';
import { currentOutfit, getRenderAssets, outfitImage } from '../game/render/assets';
import type { SaveProgress } from '../game/types';
import { WORLDS, worldOf, worldProgress, worldRealms } from '../game/worlds';
import { tr } from '../i18n';
import { drawIsland, drawScenery, drawTrail, snapScale, windingRows } from './mapArt';
import { PixelBar, PixelText, TOUCH } from './pixelUi';

/** Rumbo standing on the island to go to, bobbing a little */
export const RumboMarker: React.FC<{ x: number; ground: number; k: number }> = ({ x, ground, k }) => {
  const bob = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    const half = (toValue: number) => Animated.timing(bob, { toValue, duration: 420, easing: Easing.inOut(Easing.quad), useNativeDriver: true });
    const loop = Animated.loop(Animated.sequence([half(1), half(0)]));
    loop.start();
    return () => loop.stop();
  }, [bob]);
  const outfit = currentOutfit();
  const { w, h, picture } = useMemo(() => {
    const a = getRenderAssets();
    const img = outfitImage(outfit);
    const dw = img.w * k;
    const dh = img.h * k;
    return {
      w: dw,
      h: dh,
      picture: createPicture((c) =>
        c.drawImageRectOptions(img.image, Skia.XYWHRect(0, 0, img.w, img.h), Skia.XYWHRect(0, 0, dw, dh), a.sampling.filter, a.sampling.mipmap, a.spritePaint)
      ),
    };
  }, [outfit, k]);
  return (
    <Animated.View
      pointerEvents="none"
      style={{ position: 'absolute', left: x - w / 2, top: ground - h, transform: [{ translateY: bob.interpolate({ inputRange: [0, 1], outputRange: [0, -5] }) }] }}
    >
      <Canvas style={{ width: w, height: h }}>
        <Picture picture={picture} />
      </Canvas>
    </Animated.View>
  );
};

interface Props {
  width: number;
  height: number;
  progress: SaveProgress;
  /** Realm the title screen recommends: Rumbo waits on its world */
  recommended: number;
  onOpenWorld: (worldIndex: number) => void;
}

const PLAQUE_H = 38;
const ISLAND_TILES = 6;

/** The map of the whole journey: one floating island per world */
export const JourneyMap: React.FC<Props> = ({ width, height, progress, recommended, onOpenWorld }) => {
  const rowH = height / 2;
  const cellW = width / Math.ceil(WORLDS.length / 2);
  // The scenery is up to 68 pixels tall and stands over the plaque with the name
  const k = snapScale(Math.min((rowH - PLAQUE_H - 18) / 66, cellW / 112));
  const ground = rowH - PLAQUE_H - 14;
  const points = useMemo(() => windingRows(WORLDS.length, width, height, ground), [width, height, ground]);
  const here = worldOf(recommended);
  const totals = WORLDS.map((w) => worldProgress(w, progress));
  const done = totals.map((t) => t.beaten === t.total).join();

  const picture = useMemo(() => {
    const a = getRenderAssets();
    const complete = done.split(',');
    return createPicture((c) => {
      for (let i = 1; i < points.length; i++) drawTrail(c, { x: points[i - 1].x, y: points[i - 1].y + 4 }, { x: points[i].x, y: points[i].y + 4 }, points[i].y - points[i - 1].y > 20 ? 0 : -7, complete[i - 1] === 'true');
      points.forEach((p, i) => {
        const w = WORLDS[i];
        drawIsland(c, a, p.x, p.y, k, ISLAND_TILES, w.realms[0].top, w.realms[0].soil);
        drawScenery(c, a, p.x, p.y, k, ISLAND_TILES * 16 * k, w.decor);
      });
    });
  }, [points, k, done]);

  return (
    <View style={{ width, height }}>
      <Canvas style={StyleSheet.absoluteFill}>
        <Picture picture={picture} />
      </Canvas>
      {WORLDS.map((w, i) => {
        const p = points[i];
        const t = totals[i];
        const realms = worldRealms(w);
        const medals = [t.gold && `${MEDAL_ICON[3]}${t.gold}`, t.silver && `${MEDAL_ICON[2]}${t.silver}`, t.bronze && `${MEDAL_ICON[1]}${t.bronze}`].filter(Boolean).join(' ');
        const top = Math.max(0, p.y - 60 * k);
        return (
          <Pressable
            key={w.id}
            onPress={() => onOpenWorld(i)}
            accessibilityRole="button"
            accessibilityLabel={`${tr(w.name)}, ${t.beaten}/${t.total}`}
            style={({ pressed }) => [styles.island, { left: p.x - cellW / 2 + 3, width: cellW - 6, top, height: p.y + 12 + PLAQUE_H - top }, pressed && styles.pressed]}
          >
            <View style={[styles.plaque, { borderColor: w.color }, i === here && styles.plaqueHere]}>
              <PixelText size={8} numberOfLines={1} adjustsFontSizeToFit>
                {tr(w.name)}
              </PixelText>
              <View style={styles.row}>
                <Text allowFontScaling={false} style={styles.range}>
                  R-{realms[0] + 1}–{realms[realms.length - 1] + 1}
                </Text>
                <Text allowFontScaling={false} style={[styles.count, t.beaten === t.total && styles.complete]}>
                  {t.beaten}/{t.total}
                </Text>
                {medals && cellW < 190 ? <View style={styles.bar} /> : <PixelBar value={t.beaten / t.total} color={w.color} style={styles.bar} />}
                <Text allowFontScaling={false} style={styles.count}>
                  {medals}
                </Text>
              </View>
            </View>
          </Pressable>
        );
      })}
      <RumboMarker x={points[here].x - ISLAND_TILES * 6.5 * k} ground={points[here].y} k={snapScale(k * 1.67)} />
    </View>
  );
};

const styles = StyleSheet.create({
  island: { position: 'absolute', minHeight: TOUCH, justifyContent: 'flex-end' },
  pressed: { opacity: 0.75, transform: [{ translateY: 2 }] },
  plaque: {
    height: PLAQUE_H,
    justifyContent: 'center',
    paddingHorizontal: 6,
    backgroundColor: 'rgba(11, 16, 38, 0.94)',
    borderWidth: 2,
    borderBottomWidth: 4,
  },
  plaqueHere: { backgroundColor: 'rgba(66, 32, 6, 0.96)' },
  row: { flexDirection: 'row', alignItems: 'center', gap: 5, marginTop: 3 },
  count: { color: '#e2e8f0', fontSize: 10, fontWeight: '800' },
  range: { color: '#94a3b8', fontSize: 10, fontWeight: '700' },
  complete: { color: '#fde047' },
  bar: { flex: 1 },
});
