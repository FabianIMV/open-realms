import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Animated, Pressable, StyleSheet, Text, View, useWindowDimensions } from 'react-native';
import { Canvas, Picture, createPicture } from '@shopify/react-native-skia';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { ACHIEVEMENTS } from '../game/achievements';
import { BEASTS } from '../game/bestiary';
import { formatTime, journeyTotals } from '../game/journey';
import { MEDAL_ICON } from '../game/medals';
import { getRenderAssets } from '../game/render/assets';
import { REALM_COUNT, type SaveProgress } from '../game/types';
import { WORLDS } from '../game/worlds';
import { tr, trf } from '../i18n';
import { RumboMarker } from './JourneyMap';
import { drawIsland, drawScenery, drawSky, drawSprite, drawTrail, snapScale, type Point } from './mapArt';
import { PixelButton, PixelText } from './pixelUi';

interface Props {
  visible: boolean;
  progress: SaveProgress;
  /** Closing it goes on to the next realm instead of the map */
  goesOn: boolean;
  onClose: () => void;
}

export const EndingScreen: React.FC<Props> = ({ visible, ...rest }) => (visible ? <Ending {...rest} /> : null);

/** The end of the journey: Rumbo on the last hill with every world in sight,
 *  a few words, the player's totals and the thanks */
const Ending: React.FC<Omit<Props, 'visible'>> = ({ progress, goesOn, onClose }) => {
  const { width, height } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const [page, setPage] = useState(0);
  const fade = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    fade.setValue(0);
    Animated.timing(fade, { toValue: 1, duration: 700, useNativeDriver: true }).start();
  }, [fade, page]);

  const lines = [
    tr('The last guardian bows its head, and for the first time every portal is open at once.'),
    trf('Rumbo looks back from the last hill: {0} worlds, {1} realms, and a road between them that nobody had walked before.', WORLDS.length, REALM_COUNT),
    tr('Now every village knows the way to the next one. That was the treasure all along.'),
  ];
  const last = page >= lines.length;
  const hill = height * 0.8;
  const k = snapScale(height / 190);

  const picture = useMemo(() => {
    const a = getRenderAssets();
    return createPicture((c) => {
      drawSky(c, a, width, height, ['#1e1b4b', '#fb923c'], 'bg_stars');
      // Every world of the journey floats along an arc over the hill
      const small = snapScale(height / 560);
      const spots: Point[] = WORLDS.map((_, i) => {
        const t = WORLDS.length > 1 ? i / (WORLDS.length - 1) : 0.5;
        return { x: width * (0.08 + 0.84 * t), y: height * (0.34 - 0.14 * Math.sin(t * Math.PI)) };
      });
      for (let i = 1; i < spots.length; i++) drawTrail(c, spots[i - 1], spots[i], -4, true);
      spots.forEach((p, i) => {
        const w = WORLDS[i];
        drawIsland(c, a, p.x, p.y, small, 6, w.realms[0].top, w.realms[0].soil);
        drawScenery(c, a, p.x, p.y, small, 96 * small, w.decor);
      });
      const s = 16 * k;
      for (let x = 0; x < width; x += s) {
        drawSprite(c, a, 't_grass_0', x, hill, k);
        for (let y = hill + s; y < height; y += s) drawSprite(c, a, 't_dirt_0', x, y, k);
      }
      drawScenery(c, a, width * 0.5, hill, k, width * 0.72, ['d_sign', 'd_lamp']);
    });
  }, [width, height, hill, k]);

  const t = journeyTotals(progress);
  const totals: Array<[string, string]> = [
    [tr('Realms beaten'), `👑 ${t.beaten}/${REALM_COUNT}`],
    [tr('Medals'), `${MEDAL_ICON[3]} ${t.gold}  ${MEDAL_ICON[2]} ${t.silver}  ${MEDAL_ICON[1]} ${t.bronze}`],
    [tr('Fury trophies'), `🔥 ${t.fury}/${REALM_COUNT}`],
    [tr('Orbs collected'), `● ${t.orbs.toLocaleString()}`],
    [tr('Best score'), `★ ${t.highScore.toLocaleString()}`],
    [tr('Best times, added up'), `⏱ ${formatTime(t.bestTime)}`],
    [tr('Species met'), `📖 ${t.species}/${BEASTS.length}`],
    [tr('Achievements'), `🏆 ${t.achievements}/${ACHIEVEMENTS.length}`],
  ];

  return (
    <View style={styles.screen}>
      <Canvas style={StyleSheet.absoluteFill}>
        <Picture picture={picture} />
      </Canvas>
      <RumboMarker x={width / 2} ground={hill} k={snapScale(height / 105)} />
      <Pressable style={StyleSheet.absoluteFill} onPress={() => !last && setPage(page + 1)} accessibilityLabel={tr('NEXT')} />
      <View
        pointerEvents="box-none"
        style={[styles.content, { paddingLeft: Math.max(insets.left, 16), paddingRight: Math.max(insets.right, 16), paddingTop: Math.max(insets.top, 10), paddingBottom: Math.max(insets.bottom, 10) }]}
      >
        <Animated.View pointerEvents="none" style={[last ? styles.totalsBox : [styles.words, { marginTop: height * 0.42 }], { opacity: fade }]}>
          {last ? (
            <>
              <PixelText size={14} style={styles.thanks} numberOfLines={1} adjustsFontSizeToFit>
                {tr('THANK YOU FOR PLAYING')}
              </PixelText>
              <View style={styles.grid}>
                {totals.map(([name, value]) => (
                  <View key={name} style={styles.cell}>
                    <Text allowFontScaling={false} style={styles.value} numberOfLines={1} adjustsFontSizeToFit>
                      {value}
                    </Text>
                    <Text allowFontScaling={false} style={styles.name} numberOfLines={1} adjustsFontSizeToFit>
                      {name}
                    </Text>
                  </View>
                ))}
              </View>
              <Text allowFontScaling={false} style={styles.after}>
                {tr('The realms stay open: go back whenever you like for the medals, furies and secrets still out there.')}
              </Text>
            </>
          ) : (
            <Text allowFontScaling={false} style={styles.line}>
              {lines[page]}
            </Text>
          )}
        </Animated.View>
        <View style={styles.buttons} pointerEvents="box-none">
          {last ? null : <PixelButton label={tr('SKIP')} size={9} color="#334155" edge="#1e293b" onPress={() => setPage(lines.length)} />}
          <PixelButton
            label={tr(!last ? 'NEXT' : goesOn ? '▶ CONTINUE' : '✓ TO THE MAP')}
            size={11}
            color="#16a34a"
            edge="#14532d"
            style={styles.next}
            onPress={() => (last ? onClose() : setPage(page + 1))}
          />
        </View>
      </View>
    </View>
  );
};

const styles = StyleSheet.create({
  screen: { ...StyleSheet.absoluteFill, backgroundColor: '#1e1b4b' },
  content: { flex: 1, justifyContent: 'space-between' },
  words: { alignSelf: 'center', maxWidth: 560, backgroundColor: 'rgba(11, 16, 38, 0.86)', borderWidth: 2, borderBottomWidth: 4, borderColor: '#fde047', paddingHorizontal: 18, paddingVertical: 12 },
  line: { color: '#fef9c3', fontSize: 16, lineHeight: 23, fontWeight: '800', textAlign: 'center' },
  totalsBox: { alignSelf: 'center', width: '100%', maxWidth: 640, backgroundColor: 'rgba(11, 16, 38, 0.92)', borderWidth: 2, borderBottomWidth: 4, borderColor: '#fde047', padding: 12, gap: 8 },
  thanks: { color: '#fde047', textAlign: 'center' },
  grid: { flexDirection: 'row', flexWrap: 'wrap', gap: 6, justifyContent: 'center' },
  cell: { width: '23.5%', minWidth: 120, backgroundColor: 'rgba(30, 41, 59, 0.9)', paddingVertical: 7, paddingHorizontal: 6, alignItems: 'center' },
  value: { color: '#f8fafc', fontSize: 13, fontWeight: '900' },
  name: { color: '#94a3b8', fontSize: 10, fontWeight: '700', marginTop: 1 },
  after: { color: '#cbd5e1', fontSize: 11.5, lineHeight: 16, fontWeight: '700', textAlign: 'center' },
  buttons: { flexDirection: 'row', justifyContent: 'flex-end', gap: 8 },
  next: { minWidth: 130 },
});
