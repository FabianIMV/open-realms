import React from 'react';
import { Pressable, StyleSheet, Text, View, useWindowDimensions } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { FIRST_STEPS, type CoachKey } from '../game/firstSteps';
import { LOGICAL_HEIGHT } from '../game/types';
import { tr } from '../i18n';
import { PixelText, TOUCH } from './pixelUi';
import type { CoachView } from './useFirstSteps';

interface Props {
  view: CoachView | null;
  /** The labels under A, B and X, as the touch controls draw them */
  labels: { a: string; b: string; x: string };
  /** The D-pad is on the right (left-handed controls). SKIP goes on the other
   *  side: with huge controls the reach of the D-pad comes up to this strip */
  padOnRight: boolean;
  onSkip: () => void;
}

/** Colors of each button in `ArcadeTouchControls` */
const KEY_LOOK: Record<CoachKey, { glyph: string; bg: string; edge: string; ink: string; round?: boolean }> = {
  left: { glyph: '◀', bg: '#334155', edge: '#94a3b8', ink: '#ffffff' },
  right: { glyph: '▶', bg: '#334155', edge: '#94a3b8', ink: '#ffffff' },
  up: { glyph: '▲', bg: '#334155', edge: '#94a3b8', ink: '#ffffff' },
  down: { glyph: '▼', bg: '#334155', edge: '#94a3b8', ink: '#ffffff' },
  a: { glyph: 'A', bg: '#e11d2e', edge: '#fda4af', ink: '#ffffff', round: true },
  b: { glyph: 'B', bg: '#facc15', edge: '#fef08a', ink: '#422006', round: true },
  x: { glyph: 'X', bg: '#2563eb', edge: '#fde047', ink: '#ffffff', round: true },
  map: { glyph: '🗺', bg: '#0c4a6e', edge: '#38bdf8', ink: '#ffffff' },
};

/** The coaching of the first game: a strip under the counters, in the middle, so
 *  it is clear of the controls whichever side they are on. Only SKIP takes touches: every
 *  other one goes through to the controls. */
export const FirstStepsOverlay: React.FC<Props> = ({ view, labels, padOnRight, onSkip }) => {
  const { width, height } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  if (!view) return null;
  const { step, praise } = view;
  // The PAUSE and MAP buttons are in a corner, 60 pt wide
  const side = Math.max(insets.left, insets.right, 0) + 72;
  const names: Partial<Record<CoachKey, string>> = { a: labels.a, b: labels.b, x: labels.x, map: tr('MAP') };
  return (
    <View pointerEvents="box-none" style={[styles.wrap, { top: (54 * height) / LOGICAL_HEIGHT, left: side, right: side }]}>
      <View pointerEvents="box-none" style={[styles.strip, { maxWidth: Math.min(470, width - side * 2) }, padOnRight && styles.mirrored, praise && styles.stripDone]}>
        <View pointerEvents="none" style={styles.keys}>
          {step.keys.map((k) => {
            const look = KEY_LOOK[k];
            return (
              <View key={k} style={[styles.key, look.round && styles.round, { backgroundColor: look.bg, borderColor: look.edge }]}>
                <Text allowFontScaling={false} style={[styles.glyph, { color: look.ink }]}>
                  {look.glyph}
                </Text>
                {names[k] ? (
                  <Text allowFontScaling={false} numberOfLines={1} style={[styles.keyName, { color: look.ink }]}>
                    {names[k]}
                  </Text>
                ) : null}
              </View>
            );
          })}
        </View>
        <View pointerEvents="none" style={styles.body}>
          <PixelText size={7} style={styles.head}>
            {`${tr('FIRST STEPS')} ${FIRST_STEPS.indexOf(step) + 1}/${FIRST_STEPS.length}`}
          </PixelText>
          <Text allowFontScaling={false} style={[styles.text, praise && styles.textDone]} numberOfLines={2}>
            {praise ? tr(step.id === 'map' ? '✓ That is all you need. Enjoy the journey!' : '✓ Well done!') : tr(step.text)}
          </Text>
        </View>
        <Pressable onPress={onSkip} style={({ pressed }) => [styles.skip, pressed && styles.skipOn]} accessibilityRole="button" accessibilityLabel={tr('Skip the first steps')}>
          <PixelText size={7}>{tr('SKIP')}</PixelText>
        </Pressable>
      </View>
    </View>
  );
};

const styles = StyleSheet.create({
  wrap: { position: 'absolute', alignItems: 'center' },
  strip: {
    flexDirection: 'row',
    alignItems: 'center',
    minHeight: 52,
    backgroundColor: 'rgba(11, 16, 38, 0.88)',
    borderWidth: 2,
    borderBottomWidth: 4,
    borderColor: '#38bdf8',
  },
  mirrored: { flexDirection: 'row-reverse' },
  stripDone: { borderColor: '#4ade80' },
  keys: { flexDirection: 'row', gap: 4, marginHorizontal: 7 },
  key: { minWidth: 36, height: 38, borderWidth: 2, borderRadius: 6, alignItems: 'center', justifyContent: 'center', paddingHorizontal: 3 },
  round: { borderRadius: 19, minWidth: 38 },
  glyph: { fontSize: 14, fontWeight: '900', lineHeight: 17 },
  keyName: { fontSize: 7, fontWeight: '800' },
  body: { flexShrink: 1, paddingHorizontal: 4, gap: 1 },
  head: { color: '#7dd3fc' },
  text: { color: '#f8fafc', fontSize: 13, lineHeight: 16, fontWeight: '800' },
  textDone: { color: '#86efac' },
  skip: { width: Math.max(TOUCH, 56), alignSelf: 'stretch', minHeight: TOUCH, alignItems: 'center', justifyContent: 'center', backgroundColor: 'rgba(51, 65, 85, 0.9)' },
  skipOn: { backgroundColor: '#475569' },
});
