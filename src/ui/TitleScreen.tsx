import React, { useState } from 'react';
import { StyleSheet, Text, View, useWindowDimensions } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { ACHIEVEMENTS } from '../game/achievements';
import { BEASTS, speciesSeen } from '../game/bestiary';
import { hasPlayed, journeyComplete, nextOnJourney, realmAction, realmsBeaten, recommendedRealm } from '../game/journey';
import { OUTFITS, unlockedOutfits } from '../game/outfits';
import { REALM_COUNT, REALM_METAS, type SaveProgress } from '../game/types';
import { WORLDS, worldRealms } from '../game/worlds';
import { tr } from '../i18n';
import { useLang } from '../i18n/useLang';
import { JourneyMap } from './JourneyMap';
import { JourneyWorld } from './JourneyWorld';
import { PixelButton, PixelText, TOUCH } from './pixelUi';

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
  onOpenEnding: () => void;
  onToggleLanguage: () => void;
}

const FOOT_H = 54;
const GAP = 6;

export const TitleScreen: React.FC<Props> = (props) => {
  // The world being looked at, kept while the settings are open
  const [world, setWorld] = useState<number | null>(null);
  const [picked, setPicked] = useState<number | null>(null);
  if (!props.visible) return null;
  return (
    <TitleContent
      {...props}
      world={world}
      picked={picked}
      onPick={setPicked}
      onOpenWorld={(w) => {
        setWorld(w);
        setPicked(null);
      }}
    />
  );
};

interface ContentProps extends Props {
  world: number | null;
  picked: number | null;
  onPick: (realmIndex: number) => void;
  onOpenWorld: (world: number | null) => void;
}

const TitleContent: React.FC<ContentProps> = ({
  progress,
  engineKind,
  saves,
  world,
  picked,
  onPick,
  onOpenWorld,
  onStartRealm,
  onNewRealm,
  onOpenSettings,
  onOpenAchievements,
  onOpenBestiary,
  onOpenWardrobe,
  onOpenMusic,
  onOpenEnding,
  onToggleLanguage,
}) => {
  const lang = useLang();
  const { width, height } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const padH = Math.max(insets.left, insets.right, 12);
  const padT = Math.max(insets.top, 6);
  const padB = Math.max(insets.bottom - 8, 6);
  const innerW = width - padH * 2;
  const bodyH = height - padT - padB - TOUCH - GAP;

  const recommended = recommendedRealm(progress, saves);
  const recMeta = REALM_METAS[recommended];
  const next = nextOnJourney(progress, saves);
  const complete = journeyComplete(progress);
  const start = (idx: number, fresh = false) => {
    onOpenWorld(null);
    if (fresh) onNewRealm(idx);
    else onStartRealm(idx);
  };

  let selected = -1;
  if (world !== null) {
    const realms = worldRealms(WORLDS[world]);
    const open = realms.find((i) => !progress.realms[i]?.cleared);
    selected = picked ?? (realms.includes(recommended) ? recommended : (open ?? realms[0]));
  }

  const menu = (label: string, name: string, onPress: () => void, color: string, edge: string) => (
    <PixelButton key={name} label={label} accessibilityLabel={tr(name)} size={8} color={color} edge={edge} onPress={onPress} style={styles.menuBtn} textStyle={styles.menuTxt} />
  );

  return (
    <View style={[styles.overlay, { paddingHorizontal: padH, paddingTop: padT, paddingBottom: padB }]}>
      <View style={styles.top}>
        {world === null ? (
          <View style={styles.logo}>
            <View>
              <PixelText size={innerW > 760 ? 20 : 15} numberOfLines={1} style={[styles.logoShadow]}>
                {tr('OPEN REALMS')}
              </PixelText>
              <PixelText size={innerW > 760 ? 20 : 15} numberOfLines={1} style={styles.logoText}>
                {tr('OPEN REALMS')}
              </PixelText>
            </View>
            <Text allowFontScaling={false} style={styles.scores} numberOfLines={1}>
              {`★ ${progress.highScore.toLocaleString()}   ● ${progress.totalOrbs.toLocaleString()}   🦀 ${engineKind}`}
            </Text>
          </View>
        ) : (
          <>
            <PixelButton label={tr('◀ MAP')} size={9} color="#334155" edge="#1e293b" onPress={() => onOpenWorld(null)} />
            <View style={styles.logo}>
              <PixelText size={12} numberOfLines={1} adjustsFontSizeToFit style={{ color: WORLDS[world].color }}>
                {tr(WORLDS[world].name)}
              </PixelText>
              <Text allowFontScaling={false} style={styles.line} numberOfLines={2}>
                {tr(WORLDS[world].line)}
              </Text>
            </View>
          </>
        )}
        {world === null ? (
          <View style={styles.menu}>
            {menu('🎵', 'Music', onOpenMusic, '#713f12', '#422006')}
            {menu(`👕${unlockedOutfits(progress).length}`, 'Wardrobe', onOpenWardrobe, '#831843', '#500724')}
            {menu(`📖${speciesSeen(progress)}`, 'Bestiary', onOpenBestiary, '#14532d', '#052e16')}
            {menu(`🏆${progress.achievements.length}`, 'Achievements', onOpenAchievements, '#713f12', '#422006')}
            {menu(lang === 'es' ? '🌍ES' : '🌍EN', 'Language', onToggleLanguage, '#1e3a8a', '#172554')}
            {menu('⚙', 'SETTINGS', onOpenSettings, '#334155', '#1e293b')}
          </View>
        ) : null}
      </View>

      {world === null ? (
        <>
          <JourneyMap width={innerW} height={bodyH - FOOT_H - GAP} progress={progress} recommended={recommended} onOpenWorld={onOpenWorld} />
          <View style={styles.foot}>
            <View style={styles.totals}>
              <PixelText size={10} style={styles.totalTxt}>
                {`👑 ${realmsBeaten(progress)}/${REALM_COUNT}`}
              </PixelText>
              <Text allowFontScaling={false} style={styles.line} numberOfLines={1}>
                {tr('Realms beaten')}
              </Text>
            </View>
            <PixelButton
              label={tr(!hasPlayed(progress, saves) ? '▶ START THE JOURNEY' : saves[recommended] ? realmAction(progress, saves, recommended) : '▶ PLAY')}
              sub={`${recMeta.code} ${tr(recMeta.name)}`}
              size={13}
              color="#16a34a"
              edge="#14532d"
              subColor="#dcfce7"
              style={styles.big}
              onPress={() => start(recommended)}
            />
            <View style={styles.side}>
              {complete ? (
                <PixelButton label={tr('★ THE ENDING')} size={9} color="#a16207" edge="#713f12" textColor="#fef9c3" style={styles.sideBtn} onPress={onOpenEnding} />
              ) : next >= 0 ? (
                <PixelButton
                  label={`${tr('NEXT')} ${REALM_METAS[next].code}`}
                  sub={tr(REALM_METAS[next].name)}
                  size={9}
                  color="#1d4ed8"
                  edge="#1e3a8a"
                  style={styles.sideBtn}
                  onPress={() => start(next)}
                />
              ) : null}
            </View>
          </View>
        </>
      ) : (
        <JourneyWorld
          width={innerW}
          height={bodyH}
          world={world}
          selected={selected}
          recommended={recommended}
          progress={progress}
          saves={saves}
          onSelect={onPick}
          onStart={(idx) => start(idx)}
          onNewGame={(idx) => start(idx, true)}
        />
      )}
    </View>
  );
};

const styles = StyleSheet.create({
  overlay: { ...StyleSheet.absoluteFill, backgroundColor: 'rgba(6, 9, 26, 0.8)' },
  top: { height: TOUCH, flexDirection: 'row', alignItems: 'center', gap: 10, marginBottom: GAP },
  logo: { flex: 1, minWidth: 0, justifyContent: 'center' },
  logoText: { color: '#ffffff' },
  logoShadow: { position: 'absolute', left: 2, top: 2, color: '#c2410c' },
  scores: { color: '#fef08a', fontSize: 11, fontWeight: '900', marginTop: 1 },
  line: { color: '#cbd5e1', fontSize: 10.5, fontWeight: '700' },
  menu: { flexDirection: 'row', gap: 5 },
  menuBtn: { paddingHorizontal: 6 },
  menuTxt: { fontSize: 12, lineHeight: 18, fontWeight: '900', fontFamily: undefined },
  foot: { height: FOOT_H, marginTop: GAP, flexDirection: 'row', alignItems: 'stretch', gap: 8 },
  totals: { flex: 1, justifyContent: 'center' },
  totalTxt: { color: '#fde047' },
  big: { width: '46%', maxWidth: 420, minWidth: 280 },
  side: { flex: 1, alignItems: 'flex-end' },
  sideBtn: { minHeight: FOOT_H, maxWidth: '100%' },
});
