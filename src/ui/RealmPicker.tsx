import React, { useState } from 'react';
import { Pressable, StyleSheet, Text, View } from 'react-native';
import { REALM_METAS, type SaveProgress } from '../game/types';
import { WORLDS, worldOf, worldProgress, worldRealms } from '../game/worlds';
import { tr } from '../i18n';
import { realmMarks } from './JourneyWorld';
import { TOUCH } from './pixelUi';

interface Props {
  /** Room it has: decides how many realms go in a row */
  width: number;
  /** Realm being played */
  realmIndex: number;
  progress: SaveProgress;
  saves: boolean[];
  onSelect: (realmIndex: number) => void;
}

/** Realm picker of the pause menu: one world at a time, starting at yours */
export const RealmPicker: React.FC<Props> = ({ width, realmIndex, progress, saves, onSelect }) => {
  const [world, setWorld] = useState(() => worldOf(realmIndex));
  const def = WORLDS[world];
  const realms = worldRealms(def);
  const t = worldProgress(def, progress);
  const turn = (by: number) => setWorld((world + by + WORLDS.length) % WORLDS.length);
  const perRow = width >= 480 ? realms.length : 3;
  const chipW = `${((100 - 2 * (perRow - 1)) / perRow).toFixed(1)}%` as const;
  const arrow = (by: number, glyph: string, label: string) => (
    <Pressable onPress={() => turn(by)} style={({ pressed }) => [styles.arrow, pressed && styles.pressed]} accessibilityRole="button" accessibilityLabel={tr(label)}>
      <Text style={styles.arrowTxt}>{glyph}</Text>
    </Pressable>
  );
  return (
    <View style={styles.box}>
      <View style={[styles.head, { borderColor: def.color }]}>
        {arrow(-1, '◀', 'Previous world')}
        <View style={styles.title}>
          <Text style={[styles.name, { color: def.color }]} numberOfLines={1} adjustsFontSizeToFit>
            {tr(def.name)}
          </Text>
          <Text style={styles.count}>
            R-{realms[0] + 1}–{realms[realms.length - 1] + 1}   {t.beaten === t.total ? '👑 ' : ''}
            {t.beaten}/{t.total}
          </Text>
        </View>
        {arrow(1, '▶', 'Next world')}
      </View>
      <View style={styles.grid}>
        {realms.map((idx) => {
          const m = REALM_METAS[idx];
          return (
            <Pressable
              key={m.id}
              onPress={() => onSelect(idx)}
              accessibilityRole="button"
              style={({ pressed }) => [styles.chip, { width: chipW }, idx === realmIndex && { borderColor: m.accent, backgroundColor: '#1e293b' }, pressed && styles.pressed]}
            >
              <Text style={[styles.code, { color: m.accent }]} numberOfLines={1}>
                {m.code} {realmMarks(progress, saves, idx)}
              </Text>
              <Text style={styles.chipTxt} numberOfLines={2} adjustsFontSizeToFit minimumFontScale={0.75}>
                {tr(m.name)}
              </Text>
            </Pressable>
          );
        })}
      </View>
    </View>
  );
};

const styles = StyleSheet.create({
  box: { gap: 6, marginBottom: 4 },
  head: { flexDirection: 'row', alignItems: 'center', backgroundColor: '#090f1d', borderWidth: 1.5, borderRadius: 8 },
  arrow: { width: 52, height: TOUCH, alignItems: 'center', justifyContent: 'center' },
  arrowTxt: { color: '#f8fafc', fontSize: 16, fontWeight: '900' },
  pressed: { opacity: 0.6 },
  title: { flex: 1, minWidth: 0, alignItems: 'center' },
  name: { fontSize: 12, fontWeight: '900' },
  count: { color: '#cbd5e1', fontSize: 10, fontWeight: '800' },
  grid: { flexDirection: 'row', flexWrap: 'wrap', gap: 6 },
  chip: {
    minHeight: 50,
    backgroundColor: '#090f1d',
    borderWidth: 1.5,
    borderColor: '#334155',
    borderRadius: 8,
    paddingVertical: 5,
    paddingHorizontal: 4,
    alignItems: 'center',
    justifyContent: 'center',
  },
  code: { fontSize: 10, fontWeight: '900', marginBottom: 1 },
  chipTxt: { color: '#e2e8f0', fontSize: 9.5, fontWeight: '800', textAlign: 'center' },
});
