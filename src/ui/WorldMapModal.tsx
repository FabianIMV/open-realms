import React, { useMemo } from 'react';
import { Pressable, ScrollView, StyleSheet, Text, View } from 'react-native';
import {
  AlphaType,
  Canvas,
  ColorType,
  FilterMode,
  MipmapMode,
  PaintStyle,
  Picture,
  Skia,
  createPicture,
} from '@shopify/react-native-skia';
import { fragmentsCollected } from '../game/realmBridge';
import { minimapPixels } from '../game/render/minimap';
import { REALM_TILE, type RealmView } from '../game/types';
import { tr, trf } from '../i18n';

interface Props {
  visible: boolean;
  world: RealmView;
  onTeleport: (shrineIndex: number) => void;
  onClose: () => void;
}

const MAP_W = 360;

export const WorldMapModal: React.FC<Props> = ({ visible, world, onTeleport, onClose }) => {
  const mapH = Math.round((world.mapRows / world.cols) * MAP_W);
  const W = world.cols * REALM_TILE;
  const H = world.mapRows * REALM_TILE;

  const picture = useMemo(() => {
    if (!visible) return null;
    const px = minimapPixels(world);
    const img = Skia.Image.MakeImage(
      { width: world.cols, height: world.mapRows, colorType: ColorType.RGBA_8888, alphaType: AlphaType.Unpremul },
      Skia.Data.fromBytes(px),
      world.cols * 4
    );
    return createPicture((c) => {
      const paint = Skia.Paint();
      if (img) {
        c.drawImageRectOptions(img, Skia.XYWHRect(0, 0, world.cols, world.mapRows), Skia.XYWHRect(0, 0, MAP_W, mapH), FilterMode.Nearest, MipmapMode.None, paint);
      }
      const dot = (x: number, y: number, r: number, hex: string, ring?: string) => {
        paint.setColor(Skia.Color(hex));
        c.drawCircle((x / W) * MAP_W, (y / H) * mapH, r, paint);
        if (ring) {
          const st = Skia.Paint();
          st.setStyle(PaintStyle.Stroke);
          st.setStrokeWidth(1.2);
          st.setColor(Skia.Color(ring));
          c.drawCircle((x / W) * MAP_W, (y / H) * mapH, r + 1, st);
        }
      };
      for (const f of world.fragments) if (!f.taken) dot(f.x, f.y, 3.5, '#f472b6', '#ffffff');
      for (const b of world.beacons) if (!b.lit) dot(b.x, b.y - 30, 3.5, b.color === 1 ? '#3b82f6' : b.color === 2 ? '#f97316' : '#22c55e', '#ffffff');
      for (const r of world.rods) if (!r.charged && !r.arena) dot(r.x, r.y - 30, 3.5, '#facc15', '#ffffff');
      for (const f of world.fishingSpots) dot(f.x, f.y - 10, 2.5, '#38bdf8', '#e0f2fe');
      if (world.upgrades.treasureMap) {
        for (const ch of world.chests) if (!ch.opened) dot(ch.x, ch.y - 10, 2.5, '#f59e0b');
        for (const pk of world.pickups) if (pk.kind === 'relic' && !pk.taken) dot(pk.x, pk.y, 2.5, '#fde047');
      }
      for (const pk of world.pickups) if (pk.kind === 'super_star' && !pk.taken) dot(pk.x, pk.y, 3, '#c084fc', '#fde68a');
      for (const b of world.brawls) dot(b.x, b.y - 20, 3.5, b.won ? '#fbbf24' : '#ef4444', '#ffffff');
      for (const t of world.trials) dot(t.x, t.y - 20, 2.5, t.done ? '#fde047' : '#a3e635');
      for (const n of world.npcs) dot(n.x, n.y - 20, 2, n.kind === 'merchant' ? '#fb923c' : n.kind === 'miner' ? '#fbbf24' : '#e2e8f0');
      // Con el Detector de Vetas se ve dónde espera el Turbotaladro
      if (world.upgrades.veinSense) {
        for (const pk of world.pickups) if (pk.kind === 'up_turbo_drill' && !pk.taken) dot(pk.x, pk.y, 3.5, '#22d3ee', '#ffffff');
      }
      if (world.quest && world.questState === 1) {
        for (const pk of world.pickups) if (pk.kind === 'quest_item' && !pk.taken) dot(pk.x, pk.y, 4, '#fb923c', '#ffffff');
      }
      if (world.portal.open) dot(world.portal.x, world.portal.y - 60, 4, '#38bdf8', '#ffffff');
      // 3.32: inside a house, you show at its door
      const home = world.home && world.home.inside >= 0 ? world.home.doors[world.home.inside] : null;
      if (home) dot(home[0], home[1] - 14, 4, '#4ade80', '#ffffff');
      else dot(world.player.x + 10, world.player.y + 14, 4, '#4ade80', '#ffffff');
    });
    // world se muta en sitio; el modal se recalcula al abrirse
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [visible, world, world.exploredVersion, mapH]);

  if (!visible || !picture) return null;
  const got = fragmentsCollected(world);
  const explored = Math.round((world.explored.reduce((a, v) => a + (v > 0 ? 1 : 0), 0) / world.explored.length) * 100);

  return (
    <View style={styles.backdrop}>
      <View style={styles.card}>
        <View style={styles.header}>
          <View style={{ flex: 1 }}>
            <Text style={styles.title}>{trf('MAP • {0}', tr(world.name))}</Text>
            <Text style={styles.sub}>
              {trf(
                '★ {0}/{1} • Relics {2}/{3} • Secrets {4}/{5} • Chests {6}/{7} • Explored {8}%',
                got,
                world.fragmentsNeeded,
                world.relics,
                world.relicsTotal,
                world.secretsFound,
                world.secrets.length,
                world.chestsOpened,
                world.chests.length,
                explored
              )}
            </Text>
          </View>
          <Pressable style={styles.closeBtn} onPress={onClose}>
            <Text style={styles.closeTxt}>✕</Text>
          </Pressable>
        </View>
        <View style={styles.body}>
          <View style={[styles.mapBox, { width: MAP_W, height: mapH }]}>
            <Canvas style={{ width: MAP_W, height: mapH }}>
              <Picture picture={picture} />
            </Canvas>
            {world.shrines.map((s) => (
              <Pressable
                key={s.id}
                disabled={!s.active}
                onPress={() => onTeleport(s.id)}
                hitSlop={8}
                style={[
                  styles.shrineDot,
                  s.active ? styles.shrineActive : styles.shrineLocked,
                  { left: (s.x / W) * MAP_W - 8, top: (s.y / H) * mapH - 14 },
                ]}
              >
                <Text style={styles.shrineNum}>{s.id + 1}</Text>
              </Pressable>
            ))}
          </View>
          <ScrollView style={styles.shrineList} showsVerticalScrollIndicator={false}>
            <Text style={styles.listHeader}>{tr('FAST TRAVEL')}</Text>
            {world.shrines.map((s) => (
              <Pressable
                key={s.id}
                disabled={!s.active}
                onPress={() => onTeleport(s.id)}
                style={[styles.shrineRow, s.active ? styles.shrineRowActive : styles.shrineRowDisabled]}
              >
                <Text style={styles.shrineRowTitle} numberOfLines={1}>
                  {s.active ? '✦ ' : '🔒 '}
                  {s.id + 1}. {tr(s.name)}
                </Text>
                <Text style={styles.shrineRowAction}>{s.active ? tr('GO ▶') : '—'}</Text>
              </Pressable>
            ))}
            <Text style={styles.legend}>{tr('● pink: fragment • ● color: beacon • ● green: you • ● lime: challenge • ● lilac: Prism Star • ● red: Combat Challenge')}</Text>
            {world.quest && world.questState === 1 && <Text style={styles.legend}>{trf('● orange: {0} (quest)', tr(world.quest.item).toLowerCase())}</Text>}
            {world.upgrades.treasureMap && <Text style={styles.legend}>{tr('● amber: chest • ● gold: relic')}</Text>}
          </ScrollView>
        </View>
      </View>
    </View>
  );
};

const styles = StyleSheet.create({
  backdrop: {
    ...StyleSheet.absoluteFill,
    backgroundColor: 'rgba(2, 6, 23, 0.86)',
    alignItems: 'center',
    justifyContent: 'center',
    padding: 12,
  },
  card: {
    width: '96%',
    maxWidth: 760,
    backgroundColor: '#0f172a',
    borderRadius: 16,
    borderWidth: 2,
    borderColor: '#38bdf8',
    padding: 12,
  },
  header: { flexDirection: 'row', alignItems: 'center', marginBottom: 8, gap: 8 },
  title: { color: '#f8fafc', fontSize: 15, fontWeight: '900' },
  sub: { color: '#94a3b8', fontSize: 10, marginTop: 2 },
  closeBtn: {
    width: 32,
    height: 32,
    borderRadius: 16,
    backgroundColor: '#1e293b',
    alignItems: 'center',
    justifyContent: 'center',
  },
  closeTxt: { color: '#f8fafc', fontSize: 15, fontWeight: '900' },
  body: { flexDirection: 'row', gap: 12, alignItems: 'flex-start' },
  mapBox: {
    backgroundColor: '#020617',
    borderRadius: 8,
    borderWidth: 1.5,
    borderColor: '#334155',
    overflow: 'hidden',
  },
  shrineDot: {
    position: 'absolute',
    width: 16,
    height: 16,
    borderRadius: 8,
    alignItems: 'center',
    justifyContent: 'center',
  },
  shrineActive: { backgroundColor: '#eab308', borderWidth: 1.5, borderColor: '#fef9c3' },
  shrineLocked: { backgroundColor: '#334155', borderWidth: 1, borderColor: '#64748b' },
  shrineNum: { color: '#020617', fontSize: 9, fontWeight: '900' },
  shrineList: { flex: 1, maxHeight: 220 },
  listHeader: { color: '#38bdf8', fontSize: 10, fontWeight: '900', marginBottom: 6, letterSpacing: 1 },
  shrineRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    paddingHorizontal: 8,
    paddingVertical: 6,
    borderRadius: 8,
    marginBottom: 4,
  },
  shrineRowActive: { backgroundColor: '#1e293b', borderWidth: 1, borderColor: '#eab308' },
  shrineRowDisabled: { backgroundColor: '#090f1d', opacity: 0.55 },
  shrineRowTitle: { color: '#f8fafc', fontSize: 10, fontWeight: '800', flex: 1 },
  shrineRowAction: { color: '#fde047', fontSize: 10, fontWeight: '900', marginLeft: 6 },
  legend: { color: '#64748b', fontSize: 9, marginTop: 6 },
});
