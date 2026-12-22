import React, { useState } from 'react';
import { ActivityIndicator, Alert, Pressable, ScrollView, StyleSheet, Text, TextInput, View, useWindowDimensions } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { MEDAL_ICON, MEDAL_NAME, medalChecks, realmMedal } from '../game/medals';
import { VOLUME_STEPS, changeVolume, volumeOf, type VolumeKind } from '../game/settings';
import { REALM_METAS, type GameSettings, type RealmView } from '../game/types';
import { LANG_LABEL, LANGS, tr } from '../i18n';
import { useLang } from '../i18n/useLang';

const CONTROL_SCALES: Array<[number, string]> = [
  [1.0, 'NORMAL'],
  [1.15, 'LARGE'],
  [1.3, 'HUGE'],
];

function closestScale(v: number): number {
  let best = 0;
  CONTROL_SCALES.forEach(([s], i) => {
    if (Math.abs(s - v) < Math.abs(CONTROL_SCALES[best][0] - v)) best = i;
  });
  return best;
}

function nextControlScale(v: number): number {
  return CONTROL_SCALES[(closestScale(v) + 1) % CONTROL_SCALES.length][0];
}

function controlScaleLabel(v: number): string {
  return tr(CONTROL_SCALES[closestScale(v)][1]);
}

interface Props {
  visible: boolean;
  mode: 'pause' | 'settings';
  realmIndex: number;
  world: RealmView | null;
  settings: GameSettings;
  onResume: () => void;
  onRestart: () => void;
  onOpenMap: () => void;
  onSelectRealm: (idx: number) => void;
  onUpdateSettings: (patch: Partial<GameSettings>) => void;
  onQuitToTitle: () => void;
  /** Settings from the title screen: share a save backup code */
  onShareBackup?: () => Promise<void>;
  /** Settings from the title screen: restore a save backup code (false if the code is not valid) */
  onRestoreBackup?: (code: string) => Promise<boolean>;
}

export const PauseModal: React.FC<Props> = ({
  visible,
  mode,
  realmIndex,
  world,
  settings,
  onResume,
  onRestart,
  onOpenMap,
  onSelectRealm,
  onUpdateSettings,
  onQuitToTitle,
  onShareBackup,
  onRestoreBackup,
}) => {
  const { width, height } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const lang = useLang();
  const [restoreOpen, setRestoreOpen] = useState(false);
  const [restoreCode, setRestoreCode] = useState('');
  const [busy, setBusy] = useState(false);
  if (!visible) return null;
  const onOff = (on: boolean) => tr(on ? 'ON' : 'OFF');

  // En horizontal (teléfono acostado) el menú se reparte en dos columnas para
  // que todo quepa; si aun así no cabe, se puede desplazar.
  const wide = mode === 'pause' && width >= 600 && width > height;
  const padH = Math.max(insets.left, insets.right, 12);
  const padV = Math.max(insets.top, insets.bottom, 8);
  const cardMaxH = height - padV * 2;
  // Tamaños de letra según el ancho real, para que nada se corte a media palabra
  const cardW = Math.min(width - padH * 2, wide ? 860 : 520);
  // En dos columnas, la derecha (reinos y preferencias) es un poco más ancha
  const inner = cardW - 28 - (wide ? 14 : 0);
  const leftW = wide ? inner * 0.45 : inner;
  const rightW = wide ? inner * 0.55 : inner;
  const btnInner = (leftW - 8) / 2 - 18;
  const btnFont = Math.max(9.5, Math.min(12, btnInner / 13));
  const mapLabel = tr(btnInner < 128 ? '🗺 MAP' : '🗺 MAP & SHRINES');
  const chipsPerRow = wide || rightW < 420 ? 4 : REALM_METAS.length;
  const realmFont = Math.max(7, Math.min(9.5, ((rightW - 6 * (chipsPerRow - 1)) / chipsPerRow - 11) / 8.6));

  const actions = (
    <View style={styles.btnGrid}>
      <Pressable style={[styles.btn, styles.btnPrimary]} onPress={onResume}>
        <Text style={[styles.btnTxt, { fontSize: btnFont }]} numberOfLines={1} adjustsFontSizeToFit>
          {tr('▶ CONTINUE')}
        </Text>
      </Pressable>
      <Pressable style={[styles.btn, styles.btnMap]} onPress={onOpenMap}>
        <Text style={[styles.btnTxt, { fontSize: btnFont }]} numberOfLines={1} adjustsFontSizeToFit>
          {mapLabel}
        </Text>
      </Pressable>
      <Pressable
        style={styles.btn}
        onPress={() =>
          Alert.alert(tr('Restart realm'), tr('You start this realm from scratch and its saved game is deleted.'), [
            { text: tr('Cancel'), style: 'cancel' },
            { text: tr('Restart'), style: 'destructive', onPress: onRestart },
          ])
        }
      >
        <Text style={[styles.btnTxt, { fontSize: btnFont }]} numberOfLines={1} adjustsFontSizeToFit>
          {tr('↺ RESTART REALM')}
        </Text>
      </Pressable>
      <Pressable style={styles.btn} onPress={onQuitToTitle}>
        <Text style={[styles.btnTxt, { fontSize: btnFont }]} numberOfLines={1} adjustsFontSizeToFit>
          {tr('🏠 SAVE & QUIT')}
        </Text>
      </Pressable>
    </View>
  );

  const medals = world ? (
    <View style={styles.medalBox}>
      <Text style={styles.medalTitle}>
        {MEDAL_ICON[realmMedal(world)]} {tr('REALM MEDAL:')} {tr(MEDAL_NAME[realmMedal(world)])}
      </Text>
      <View style={styles.medalRow}>
        {medalChecks(world).map((c) => (
          <Text key={c.label} style={[styles.medalItem, c.done && styles.medalDone]}>
            {c.done ? '✓' : '○'} {MEDAL_ICON[c.tier]} {tr(c.label)}
          </Text>
        ))}
      </View>
    </View>
  ) : null;

  const help = (
    <Text style={styles.help}>
      {tr('A jump/swim/glide • B dash (Super Drill sideways) • B + ▲ Super Drill upward • X tool • Y secondary (hold: back to the shrine) • ▲ talk and buy • ▼ in the air: seismic slam (breaks cracks and your own crates) • 🧱 build: under your feet in the air or water, in front of you on the ground (bridges and steps)')}
    </Text>
  );

  const realms = (
    <>
      <Text style={styles.sectionLabel}>{tr('SWITCH REALMS INSTANTLY')}</Text>
      <View style={styles.realmGrid}>
        {REALM_METAS.map((m, idx) => (
          <Pressable
            key={m.id}
            onPress={() => onSelectRealm(idx)}
            style={[
              styles.realmChip,
              { flexBasis: chipsPerRow === 4 ? '22%' : `${(86 / chipsPerRow).toFixed(1)}%` },
              idx === realmIndex && { borderColor: m.accent, backgroundColor: '#1e293b' },
            ]}
          >
            <Text style={[styles.realmCode, { color: m.accent }]}>{m.code}</Text>
            <Text style={[styles.realmChipTxt, { fontSize: realmFont }]} numberOfLines={2} adjustsFontSizeToFit minimumFontScale={0.75}>
              {tr(m.name)}
            </Text>
          </Pressable>
        ))}
      </View>
    </>
  );

  // − and + with room for a thumb: one under the other where the column is narrow
  const prefsW = wide ? rightW : inner;
  const volumeRow = (kind: VolumeKind, icon: string, label: string) => {
    const v = volumeOf(settings, kind);
    const step = (dir: 1 | -1, sign: string, off: boolean) => (
      <Pressable
        style={[styles.volumeBtn, off && styles.btnOff]}
        disabled={off}
        onPress={() => onUpdateSettings(changeVolume(settings, kind, dir))}
        hitSlop={4}
        accessibilityRole="button"
        accessibilityLabel={`${label} ${sign}`}
      >
        <Text style={styles.volumeSign}>{sign}</Text>
      </Pressable>
    );
    return (
      <View style={[styles.volume, prefsW < 420 && styles.toggleWide, v > 0 && styles.toggleOn]}>
        {step(-1, '−', v === 0)}
        <View style={styles.volumeMid}>
          <Text style={styles.toggleTxt} numberOfLines={1} adjustsFontSizeToFit>
            {icon} {label}: {v === 0 ? onOff(false) : `${v}%`}
          </Text>
          <View style={styles.volumeBar}>
            {VOLUME_STEPS.slice(1).map((s) => (
              <View key={s} style={[styles.volumeTick, v >= s && styles.volumeTickOn]} />
            ))}
          </View>
        </View>
        {step(1, '+', v === VOLUME_STEPS[VOLUME_STEPS.length - 1])}
      </View>
    );
  };

  const prefs = (
    <>
      <Text style={styles.sectionLabel}>{tr('SETTINGS')}</Text>
      <View style={styles.settingsGrid}>
        <Pressable
          style={[styles.toggle, styles.toggleWide, styles.toggleOn]}
          onPress={() => onUpdateSettings({ language: LANGS[(LANGS.indexOf(lang) + 1) % LANGS.length] })}
        >
          <Text style={styles.toggleTxt} numberOfLines={1} adjustsFontSizeToFit>
            🌍 {tr('Language')}: {LANG_LABEL[lang]}
          </Text>
        </Pressable>
        {volumeRow('music', '🎵', tr('Music'))}
        {volumeRow('sound', '🔊', tr('SFX'))}
        <Pressable
          style={[styles.toggle, settings.hapticsEnabled && styles.toggleOn]}
          onPress={() => onUpdateSettings({ hapticsEnabled: !settings.hapticsEnabled })}
        >
          <Text style={styles.toggleTxt} numberOfLines={1} adjustsFontSizeToFit>
            📳 {tr('Vibration')}: {onOff(settings.hapticsEnabled)}
          </Text>
        </Pressable>
        <Pressable
          style={[styles.toggle, settings.showCompass && styles.toggleOn]}
          onPress={() => onUpdateSettings({ showCompass: !settings.showCompass })}
        >
          <Text style={styles.toggleTxt} numberOfLines={1} adjustsFontSizeToFit>
            🧭 {tr('Compass')}: {onOff(settings.showCompass)}
          </Text>
        </Pressable>
        <Pressable
          style={[styles.toggle, settings.controlScale > 1.01 && styles.toggleOn]}
          onPress={() => onUpdateSettings({ controlScale: nextControlScale(settings.controlScale) })}
        >
          <Text style={styles.toggleTxt} numberOfLines={1} adjustsFontSizeToFit>
            🎮 {tr('Controls')}: {controlScaleLabel(settings.controlScale)}
          </Text>
        </Pressable>
        <Pressable
          style={[styles.toggle, settings.leftHanded && styles.toggleOn]}
          onPress={() => onUpdateSettings({ leftHanded: !settings.leftHanded })}
        >
          <Text style={styles.toggleTxt} numberOfLines={1} adjustsFontSizeToFit>
            ↔️ {tr('Left-handed')}: {onOff(settings.leftHanded)}
          </Text>
        </Pressable>
        <Pressable
          style={[styles.toggle, styles.toggleWide, settings.assistMode && styles.toggleOn]}
          onPress={() => onUpdateSettings({ assistMode: !settings.assistMode })}
        >
          <Text style={styles.toggleTxt} numberOfLines={1} adjustsFontSizeToFit>
            🤝 {tr('Assist mode')}: {onOff(settings.assistMode)}
          </Text>
          <Text style={styles.toggleHelp}>
            {tr('Explore at your own pace: only every second hit costs a heart, you get a longer break after each hit and you keep all your orbs if you fall. Medals and achievements count just the same.')}
          </Text>
        </Pressable>
      </View>
    </>
  );

  const runRestore = () => {
    if (!onRestoreBackup || busy) return;
    Alert.alert(
      tr('Restore saved games'),
      tr('The realms in this code replace the games you have on this phone. Medals, records, achievements and the Bestiary are joined, so nothing is lost.'),
      [
        { text: tr('Cancel'), style: 'cancel' },
        {
          text: tr('Restore'),
          onPress: () => {
            setBusy(true);
            void onRestoreBackup(restoreCode).then((ok) => {
              setBusy(false);
              if (ok) {
                setRestoreCode('');
                setRestoreOpen(false);
                Alert.alert(tr('Saved games restored!'), tr('Your realms, medals and achievements are back.'));
              } else {
                Alert.alert(tr('That code does not work'), tr('Paste the whole code, from OPENREALMS-SAVE to the end.'));
              }
            });
          },
        },
      ]
    );
  };

  const backup =
    mode === 'settings' && onShareBackup && onRestoreBackup ? (
      <>
        <Text style={styles.sectionLabel}>{tr('SAVE BACKUP')}</Text>
        <Text style={styles.backupHelp}>
          {tr('Send this code to yourself (Notes, email or a chat). On a new phone, or after reinstalling, paste it here to get all your realms back.')}
        </Text>
        <View style={styles.settingsGrid}>
          <Pressable
            style={styles.toggle}
            onPress={() => {
              if (busy) return;
              setBusy(true);
              void onShareBackup().finally(() => setBusy(false));
            }}
          >
            <Text style={styles.toggleTxt} numberOfLines={1} adjustsFontSizeToFit>
              {tr('📤 SHARE SAVE CODE')}
            </Text>
          </Pressable>
          <Pressable style={[styles.toggle, restoreOpen && styles.toggleOn]} onPress={() => setRestoreOpen(!restoreOpen)}>
            <Text style={styles.toggleTxt} numberOfLines={1} adjustsFontSizeToFit>
              {tr('📥 RESTORE FROM CODE')}
            </Text>
          </Pressable>
        </View>
        {restoreOpen ? (
          <View style={styles.restoreBox}>
            <TextInput
              style={styles.restoreInput}
              value={restoreCode}
              onChangeText={setRestoreCode}
              placeholder={tr('Paste your save code here')}
              placeholderTextColor="#64748b"
              multiline
              autoCorrect={false}
              autoCapitalize="none"
              spellCheck={false}
            />
            <Pressable
              style={[styles.btn, styles.btnPrimary, styles.restoreBtn, !restoreCode.trim() && styles.btnOff]}
              disabled={!restoreCode.trim()}
              onPress={runRestore}
            >
              <Text style={styles.btnTxt} numberOfLines={1} adjustsFontSizeToFit>
                {tr('✓ RESTORE')}
              </Text>
            </Pressable>
          </View>
        ) : null}
        {busy ? <ActivityIndicator style={styles.busy} color="#38bdf8" /> : null}
      </>
    ) : null;

  return (
    <View style={[styles.backdrop, { paddingHorizontal: padH, paddingVertical: padV }]}>
      <View style={[styles.card, wide ? styles.cardWide : null, { maxHeight: cardMaxH }]}>
        <ScrollView
          style={styles.scroll}
          contentContainerStyle={styles.scrollContent}
          showsVerticalScrollIndicator
          bounces={false}
          keyboardShouldPersistTaps="handled"
          automaticallyAdjustKeyboardInsets
        >
          <Text style={styles.title}>{tr(mode === 'pause' ? 'PAUSE' : 'SETTINGS')}</Text>

          {mode === 'pause' && wide ? (
            <View style={styles.columns}>
              <View style={[styles.column, { flex: 0.9 }]}>
                {actions}
                {medals}
                {help}
              </View>
              <View style={[styles.column, { flex: 1.1 }]}>
                {realms}
                {prefs}
              </View>
            </View>
          ) : (
            <>
              {mode === 'pause' ? (
                <>
                  {actions}
                  {medals}
                  {help}
                  {realms}
                </>
              ) : null}
              {prefs}
              {backup}
            </>
          )}

          {mode === 'settings' ? (
            <Pressable style={[styles.btn, styles.btnPrimary, styles.btnSolo]} onPress={onResume}>
              <Text style={styles.btnTxt}>{tr('✓ DONE')}</Text>
            </Pressable>
          ) : null}
        </ScrollView>
      </View>
    </View>
  );
};

const styles = StyleSheet.create({
  backdrop: {
    ...StyleSheet.absoluteFill,
    backgroundColor: 'rgba(2, 6, 23, 0.8)',
    alignItems: 'center',
    justifyContent: 'center',
  },
  card: {
    width: '100%',
    maxWidth: 520,
    backgroundColor: '#0f172a',
    borderRadius: 16,
    borderWidth: 2,
    borderColor: '#475569',
    overflow: 'hidden',
  },
  cardWide: { maxWidth: 860 },
  scroll: { flexGrow: 0 },
  scrollContent: { padding: 14 },
  columns: { flexDirection: 'row', gap: 14 },
  column: { flex: 1, minWidth: 0 },
  title: { color: '#f8fafc', fontSize: 18, fontWeight: '900', textAlign: 'center', marginBottom: 10 },
  btnGrid: { flexDirection: 'row', flexWrap: 'wrap', gap: 8, marginBottom: 8 },
  btn: {
    flexGrow: 1,
    flexBasis: '46%',
    backgroundColor: '#1e293b',
    borderWidth: 1,
    borderColor: '#475569',
    paddingVertical: 11,
    paddingHorizontal: 8,
    borderRadius: 10,
    alignItems: 'center',
  },
  btnPrimary: { backgroundColor: '#16a34a', borderColor: '#4ade80' },
  btnSolo: { flexGrow: 0, flexBasis: 'auto', marginTop: 12 },
  btnMap: { backgroundColor: '#0284c7', borderColor: '#38bdf8' },
  btnTxt: { color: '#ffffff', fontSize: 12, fontWeight: '900' },
  medalBox: {
    marginTop: 4,
    padding: 8,
    borderRadius: 10,
    backgroundColor: 'rgba(30, 41, 59, 0.85)',
    borderWidth: 1,
    borderColor: '#fbbf24',
  },
  medalTitle: { color: '#fde68a', fontSize: 11, fontWeight: '900', letterSpacing: 0.5 },
  medalRow: { flexDirection: 'row', flexWrap: 'wrap', columnGap: 10, rowGap: 3, marginTop: 4 },
  medalItem: { color: '#94a3b8', fontSize: 10, fontWeight: '700' },
  medalDone: { color: '#86efac' },
  help: { color: '#94a3b8', fontSize: 9.5, lineHeight: 13, marginTop: 8, textAlign: 'center' },
  sectionLabel: { color: '#94a3b8', fontSize: 10, fontWeight: '900', marginTop: 8, marginBottom: 6, letterSpacing: 1 },
  realmGrid: { flexDirection: 'row', flexWrap: 'wrap', gap: 6, marginBottom: 4 },
  realmChip: {
    flexGrow: 1,
    flexBasis: '22%',
    minHeight: 48,
    backgroundColor: '#090f1d',
    borderWidth: 1.5,
    borderColor: '#334155',
    borderRadius: 8,
    paddingVertical: 6,
    paddingHorizontal: 4,
    alignItems: 'center',
    justifyContent: 'center',
  },
  realmCode: { fontSize: 10, fontWeight: '900', marginBottom: 1 },
  realmChipTxt: { color: '#e2e8f0', fontSize: 9.5, fontWeight: '800', textAlign: 'center' },
  settingsGrid: { flexDirection: 'row', flexWrap: 'wrap', gap: 8 },
  toggle: {
    flexGrow: 1,
    flexBasis: '46%',
    backgroundColor: '#1e293b',
    borderWidth: 1,
    borderColor: '#334155',
    paddingVertical: 9,
    paddingHorizontal: 6,
    borderRadius: 8,
    alignItems: 'center',
  },
  toggleWide: { flexBasis: '100%' },
  toggleOn: { borderColor: '#38bdf8', backgroundColor: '#0c4a6e' },
  toggleHelp: { color: '#cbd5e1', fontSize: 10, lineHeight: 13, marginTop: 4, textAlign: 'center' },
  volume: {
    flexGrow: 1,
    flexBasis: '46%',
    flexDirection: 'row',
    alignItems: 'stretch',
    backgroundColor: '#1e293b',
    borderWidth: 1,
    borderColor: '#334155',
    borderRadius: 8,
    overflow: 'hidden',
  },
  volumeBtn: { width: 46, minHeight: 38, alignItems: 'center', justifyContent: 'center', backgroundColor: 'rgba(56, 189, 248, 0.22)' },
  volumeSign: { color: '#ffffff', fontSize: 18, fontWeight: '900', lineHeight: 22 },
  volumeMid: { flex: 1, minWidth: 0, alignItems: 'center', justifyContent: 'center', paddingHorizontal: 6 },
  volumeBar: { flexDirection: 'row', gap: 3, marginTop: 4 },
  volumeTick: { width: 16, height: 4, borderRadius: 2, backgroundColor: '#475569' },
  volumeTickOn: { backgroundColor: '#38bdf8' },
  toggleTxt: { color: '#f8fafc', fontSize: 11, fontWeight: '800' },
  backupHelp: { color: '#94a3b8', fontSize: 9.5, lineHeight: 13, marginBottom: 6 },
  restoreBox: { marginTop: 8, flexDirection: 'row', gap: 8, alignItems: 'stretch' },
  restoreBtn: { flexGrow: 0, flexBasis: 'auto', justifyContent: 'center', paddingHorizontal: 12 },
  restoreInput: {
    flex: 1,
    minHeight: 64,
    maxHeight: 110,
    backgroundColor: '#020617',
    borderWidth: 1,
    borderColor: '#334155',
    borderRadius: 8,
    color: '#e2e8f0',
    fontSize: 10,
    padding: 8,
    textAlignVertical: 'top',
  },
  btnOff: { opacity: 0.45 },
  busy: { marginTop: 8 },
});
