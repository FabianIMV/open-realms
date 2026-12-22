import React from 'react';
import { Alert, Pressable, ScrollView, StyleSheet, Text, View } from 'react-native';
import { ACHIEVEMENTS } from '../game/achievements';
import { BEASTS, speciesSeen } from '../game/bestiary';
import { MEDAL_ICON } from '../game/medals';
import { OUTFITS, unlockedOutfits } from '../game/outfits';
import { REALM_METAS, type SaveProgress } from '../game/types';
import { tr, trf } from '../i18n';
import { useLang } from '../i18n/useLang';

interface Props {
  visible: boolean;
  progress: SaveProgress;
  engineKind: 'native' | 'js';
  saves: boolean[];
  onStartRealm: (realmIndex: number) => void;
  onNewRealm: (realmIndex: number) => void;
  onOpenSettings: () => void;
  onOpenAchievements: () => void;
  onOpenBestiary: () => void;
  onOpenWardrobe: () => void;
  onOpenMusic: () => void;
  onToggleLanguage: () => void;
}

function formatTime(frames: number | null): string {
  if (frames == null) return '--:--';
  const secs = Math.floor(frames / 60);
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  return `${m}:${s < 10 ? '0' : ''}${s}`;
}

const FEATURES = ['Villages & NPCs', 'Shop', 'Chests', 'Secrets', 'Fishing', 'Hook', 'Storms', 'Stopping time', 'Rhythm', 'Volcanoes', 'Mirrors', 'Bubbles', 'Lanterns', 'Giant', 'Gravity', 'Scissors', 'Sand', 'Dreams', 'Fireworks', 'Mine carts', 'Bosses', 'Day/night'];

export const TitleScreen: React.FC<Props> = ({
  visible,
  progress,
  engineKind,
  saves,
  onStartRealm,
  onNewRealm,
  onOpenSettings,
  onOpenAchievements,
  onOpenBestiary,
  onOpenWardrobe,
  onOpenMusic,
  onToggleLanguage,
}) => {
  const lang = useLang();
  if (!visible) return null;
  return (
    <View style={styles.overlay}>
      <View style={styles.topRow}>
        <View style={styles.badge}>
          <Text style={styles.badgeText}>{tr(engineKind === 'native' ? '🦀 NATIVE RUST ENGINE' : '🦀 RUST ENGINE (JS) • EXPO GO')}</Text>
        </View>
        <View style={styles.topRight}>
          <Text style={styles.statText}>★ {progress.highScore.toLocaleString()}</Text>
          <Text style={styles.statText}>● {progress.totalOrbs}</Text>
          <Pressable style={styles.trophyBtn} onPress={onOpenMusic}>
            <Text style={styles.gearText}>{tr('🎵 MUSIC')}</Text>
          </Pressable>
          <Pressable style={[styles.trophyBtn, styles.wardrobeBtn]} onPress={onOpenWardrobe}>
            <Text style={styles.gearText}>
              👕 {unlockedOutfits(progress).length}/{OUTFITS.length}
            </Text>
          </Pressable>
          <Pressable style={[styles.trophyBtn, styles.bookBtn]} onPress={onOpenBestiary}>
            <Text style={styles.gearText}>
              📖 {speciesSeen(progress)}/{BEASTS.length}
            </Text>
          </Pressable>
          <Pressable style={styles.trophyBtn} onPress={onOpenAchievements}>
            <Text style={styles.gearText}>
              🏆 {progress.achievements.length}/{ACHIEVEMENTS.length}
            </Text>
          </Pressable>
          <Pressable style={styles.trophyBtn} onPress={onToggleLanguage} hitSlop={4}>
            <Text style={styles.gearText}>🌍 {lang === 'es' ? 'ES' : 'EN'}</Text>
          </Pressable>
          <Pressable style={styles.gearBtn} onPress={onOpenSettings}>
            <Text style={styles.gearText}>{tr('⚙ SETTINGS')}</Text>
          </Pressable>
        </View>
      </View>

      <View style={styles.heroBox}>
        <Text style={styles.kicker}>{tr('A RUMBO ADVENTURE')}</Text>
        <Text style={styles.titleShadow}>{tr('OPEN REALMS')}</Text>
        <Text style={styles.title}>{tr('OPEN REALMS')}</Text>
        <View style={styles.chips}>
          {FEATURES.map((f) => (
            <Text key={f} style={styles.chip}>
              {tr(f)}
            </Text>
          ))}
        </View>
      </View>

      <ScrollView horizontal showsHorizontalScrollIndicator={false} style={styles.cardsScroll} contentContainerStyle={styles.cardsRow}>
        {REALM_METAS.map((meta, idx) => {
          const rec = progress.realms[idx];
          return (
            <Pressable key={meta.id} style={({ pressed }) => [styles.card, { borderColor: meta.accent }, pressed && styles.cardPressed]} onPress={() => onStartRealm(idx)}>
              <View style={styles.cardHeader}>
                <Text style={[styles.cardCode, { backgroundColor: meta.accent }]}>{meta.code}</Text>
                <Text style={styles.cardClear}>
                  {(rec?.medal ?? 0) > 0 ? `${MEDAL_ICON[rec!.medal]} ` : ''}
                  {rec?.fury ? '🔥 ' : ''}
                  {tr(saves[idx] ? (rec?.cleared ? '👑 CONTINUE' : '▶ CONTINUE') : rec?.cleared ? '👑 BEATEN' : '▶ PLAY')}
                </Text>
              </View>
              <Text style={styles.cardTitle}>{tr(meta.name)}</Text>
              <Text style={styles.cardTagline} numberOfLines={2}>
                {tr(meta.tagline)}
              </Text>
              <View style={styles.cardFooter}>
                <Text style={styles.metaPill}>🗺 {rec?.bestExploredPct ?? 0}%</Text>
                <Text style={styles.metaPill}>🏅 {rec?.bestRelics ?? 0}/5</Text>
                <Text style={styles.metaPill}>✦ {rec?.bestSecrets ?? 0}</Text>
                <Text style={styles.metaPill}>⏱ {formatTime(rec?.bestTimeFrames ?? null)}</Text>
              </View>
              {saves[idx] && (
                <Pressable
                  hitSlop={6}
                  style={styles.newBtn}
                  onPress={() =>
                    Alert.alert(tr('New game'), trf("Start {0} from scratch? This realm's saved game will be deleted.", tr(meta.name)), [
                      { text: tr('Cancel'), style: 'cancel' },
                      { text: tr('Start over'), style: 'destructive', onPress: () => onNewRealm(idx) },
                    ])
                  }
                >
                  <Text style={styles.newBtnTxt}>{tr('↺ NEW GAME')}</Text>
                </Pressable>
              )}
            </Pressable>
          );
        })}
      </ScrollView>
    </View>
  );
};

const styles = StyleSheet.create({
  overlay: {
    ...StyleSheet.absoluteFill,
    backgroundColor: 'rgba(6, 9, 19, 0.55)',
    justifyContent: 'space-between',
    paddingHorizontal: 22,
    paddingVertical: 12,
  },
  topRow: { flexDirection: 'row', justifyContent: 'space-between', alignItems: 'center' },
  badge: {
    backgroundColor: 'rgba(15, 23, 42, 0.9)',
    borderWidth: 1,
    borderColor: '#fb923c',
    paddingHorizontal: 10,
    paddingVertical: 4,
    borderRadius: 999,
  },
  badgeText: { color: '#fdba74', fontSize: 10, fontWeight: '900', letterSpacing: 0.6 },
  topRight: { flexDirection: 'row', alignItems: 'center', gap: 10 },
  statText: { color: '#fef08a', fontSize: 12, fontWeight: '900' },
  gearBtn: {
    backgroundColor: 'rgba(30, 41, 59, 0.92)',
    borderWidth: 1,
    borderColor: '#64748b',
    paddingHorizontal: 10,
    paddingVertical: 5,
    borderRadius: 8,
  },
  gearText: { color: '#f8fafc', fontSize: 11, fontWeight: '800' },
  bookBtn: { backgroundColor: 'rgba(20, 83, 45, 0.92)', borderColor: '#4ade80' },
  wardrobeBtn: { backgroundColor: 'rgba(131, 24, 67, 0.92)', borderColor: '#f472b6' },
  trophyBtn: {
    backgroundColor: 'rgba(113, 63, 18, 0.92)',
    borderWidth: 1,
    borderColor: '#facc15',
    paddingHorizontal: 10,
    paddingVertical: 5,
    borderRadius: 8,
  },
  newBtn: {
    marginTop: 5,
    alignSelf: 'flex-start',
    paddingHorizontal: 8,
    paddingVertical: 3,
    borderRadius: 6,
    backgroundColor: 'rgba(51, 65, 85, 0.9)',
  },
  newBtnTxt: { color: '#cbd5e1', fontSize: 9, fontWeight: '900' },
  heroBox: { alignItems: 'center' },
  kicker: { color: '#fde047', fontSize: 12, fontWeight: '900', letterSpacing: 4 },
  titleShadow: {
    position: 'absolute',
    top: 19,
    color: '#7c2d12',
    fontSize: 40,
    fontWeight: '900',
    letterSpacing: 3,
    transform: [{ translateX: 3 }, { translateY: 3 }],
  },
  title: { color: '#ffffff', fontSize: 40, fontWeight: '900', letterSpacing: 3 },
  chips: { flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'center', gap: 5, marginTop: 4 },
  chip: {
    color: '#e0f2fe',
    fontSize: 9,
    fontWeight: '800',
    backgroundColor: 'rgba(14, 116, 144, 0.55)',
    paddingHorizontal: 7,
    paddingVertical: 2,
    borderRadius: 999,
    overflow: 'hidden',
  },
  // Las tarjetas miden lo que su contenido: el ScrollView no se estira hasta
  // abajo (antes repartía los datos de cada reino con mucho espacio vacío)
  cardsScroll: { flexGrow: 0, flexShrink: 0 },
  cardsRow: { flexGrow: 1, flexDirection: 'row', gap: 6, justifyContent: 'center', alignItems: 'stretch' },
  card: {
    width: 150,
    backgroundColor: 'rgba(15, 23, 42, 0.93)',
    borderRadius: 12,
    borderWidth: 2,
    paddingHorizontal: 8,
    paddingVertical: 6,
  },
  cardPressed: { transform: [{ scale: 0.97 }], opacity: 0.9 },
  cardHeader: { flexDirection: 'row', justifyContent: 'space-between', alignItems: 'center', marginBottom: 4 },
  cardCode: {
    color: '#ffffff',
    fontSize: 11,
    fontWeight: '900',
    paddingHorizontal: 7,
    paddingVertical: 2,
    borderRadius: 6,
    overflow: 'hidden',
  },
  cardClear: { color: '#fde047', fontSize: 10, fontWeight: '900' },
  cardTitle: { color: '#f8fafc', fontSize: 12, fontWeight: '900', marginBottom: 2 },
  cardTagline: { color: '#94a3b8', fontSize: 10, lineHeight: 13, marginBottom: 4 },
  cardFooter: { flexDirection: 'row', flexWrap: 'wrap', justifyContent: 'space-between', alignItems: 'center', rowGap: 2 },
  metaPill: { color: '#e2e8f0', fontSize: 9.5, fontWeight: '800' },
});
