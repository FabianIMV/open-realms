import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  Platform,
  StyleSheet,
  Text,
  View,
  useWindowDimensions,
  type GestureResponderEvent,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { haptics } from '../haptics/haptics';
import type { InputState } from '../game/types';
import { NO_BUTTONS, controlLayout, readTouches } from './layout';

interface Props {
  inputRef: React.MutableRefObject<InputState>;
  controlScale: number;
  /** The D-pad on the right and the action buttons on the left */
  leftHanded: boolean;
  visible: boolean;
  labels: { a: string; b: string; x: string; y: string; build: string };
  /** 3.51: the Block Magnet button (null: this realm doesn't have it) */
  smash: { label: string; on: boolean } | null;
}

export const ArcadeTouchControls: React.FC<Props> = ({
  inputRef,
  controlScale,
  leftHanded,
  visible,
  labels,
  smash: smashButton,
}) => {
  const { width, height } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const [pressed, setPressed] = useState<InputState>(NO_BUTTONS);
  const prevVisualRef = useRef<InputState>(NO_BUTTONS);
  const kbStateRef = useRef<InputState>({
    left: false,
    right: false,
    up: false,
    down: false,
    jump: false,
    run: false,
    fire: false,
    spin: false,
    build: false,
    smash: false,
  });

  const layout = controlLayout({ width, height, insets, scale: controlScale, leftHanded });
  const layoutRef = useRef(layout);
  layoutRef.current = layout;
  const hasSmashRef = useRef(false);
  hasSmashRef.current = smashButton !== null;

  const syncMergedInput = useCallback(
    (touchState: InputState) => {
      const kb = kbStateRef.current;
      const merged: InputState = {
        left: touchState.left || kb.left,
        right: touchState.right || kb.right,
        up: touchState.up || kb.up,
        down: touchState.down || kb.down,
        run: touchState.run || kb.run,
        jump: touchState.jump || kb.jump,
        fire: touchState.fire || kb.fire,
        spin: touchState.spin || kb.spin,
        build: touchState.build || kb.build,
        smash: touchState.smash || kb.smash,
      };
      inputRef.current = merged;

      const prev = prevVisualRef.current;
      if (
        prev.left !== touchState.left ||
        prev.right !== touchState.right ||
        prev.up !== touchState.up ||
        prev.down !== touchState.down ||
        prev.run !== touchState.run ||
        prev.jump !== touchState.jump ||
        prev.fire !== touchState.fire ||
        prev.spin !== touchState.spin ||
        prev.build !== touchState.build ||
        prev.smash !== touchState.smash
      ) {
        if (
          (!prev.left && touchState.left) ||
          (!prev.right && touchState.right) ||
          (!prev.up && touchState.up) ||
          (!prev.down && touchState.down)
        ) {
          haptics.triggerDpadArrow();
        } else if (
          (!prev.jump && touchState.jump) ||
          (!prev.run && touchState.run) ||
          (!prev.fire && touchState.fire) ||
          (!prev.spin && touchState.spin) ||
          (!prev.build && touchState.build) ||
          (!prev.smash && touchState.smash)
        ) {
          haptics.triggerActionButton();
        }
        prevVisualRef.current = touchState;
        setPressed(touchState);
      }
    },
    [inputRef]
  );

  useEffect(() => {
    if (Platform.OS !== 'web' || typeof window === 'undefined') return;

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.repeat) return;
      const kb = kbStateRef.current;
      if (e.code === 'ArrowLeft' || e.code === 'KeyA') kb.left = true;
      if (e.code === 'ArrowRight' || e.code === 'KeyD') kb.right = true;
      if (e.code === 'ArrowUp' || e.code === 'KeyW') kb.up = true;
      if (e.code === 'ArrowDown' || e.code === 'KeyS') kb.down = true;
      if (e.code === 'Space' || e.code === 'KeyK') kb.jump = true;
      if (e.code === 'ShiftLeft' || e.code === 'ShiftRight' || e.code === 'KeyZ' || e.code === 'KeyJ') kb.run = true;
      if (e.code === 'KeyX') kb.fire = true;
      if (e.code === 'KeyC' || e.code === 'KeyE') kb.spin = true;
      if (e.code === 'KeyV' || e.code === 'KeyQ') kb.build = true;
      if (e.code === 'KeyF') kb.smash = true;
      syncMergedInput(prevVisualRef.current);
    };

    const onKeyUp = (e: KeyboardEvent) => {
      const kb = kbStateRef.current;
      if (e.code === 'ArrowLeft' || e.code === 'KeyA') kb.left = false;
      if (e.code === 'ArrowRight' || e.code === 'KeyD') kb.right = false;
      if (e.code === 'ArrowUp' || e.code === 'KeyW') kb.up = false;
      if (e.code === 'ArrowDown' || e.code === 'KeyS') kb.down = false;
      if (e.code === 'Space' || e.code === 'KeyK') kb.jump = false;
      if (e.code === 'ShiftLeft' || e.code === 'ShiftRight' || e.code === 'KeyZ' || e.code === 'KeyJ') kb.run = false;
      if (e.code === 'KeyX') kb.fire = false;
      if (e.code === 'KeyC' || e.code === 'KeyE') kb.spin = false;
      if (e.code === 'KeyV' || e.code === 'KeyQ') kb.build = false;
      if (e.code === 'KeyF') kb.smash = false;
      syncMergedInput(prevVisualRef.current);
    };

    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
    };
  }, [syncMergedInput]);

  useEffect(() => {
    if (!visible) {
      inputRef.current = { ...NO_BUTTONS };
      prevVisualRef.current = NO_BUTTONS;
      setPressed(NO_BUTTONS);
    }
  }, [visible, inputRef]);

  const evaluateTouches = useCallback(
    (e: GestureResponderEvent) => {
      const touches = e.nativeEvent.touches.map((t) => ({ x: t.pageX, y: t.pageY }));
      syncMergedInput(readTouches(layoutRef.current, touches, prevVisualRef.current, hasSmashRef.current));
    },
    [syncMergedInput]
  );

  if (!visible) return null;

  const { dpad, jump, run, fire, spin, build, smash } = layout;
  const dpadSize = dpad.r * 2;
  const btnRadius = jump.r;
  const auxRadius = fire.r;
  const armThick = Math.round(50 * controlScale);
  const armLen = Math.round((dpadSize - armThick) / 2 - 5);

  return (
    <View
      style={StyleSheet.absoluteFill}
      onTouchStart={evaluateTouches}
      onTouchMove={evaluateTouches}
      onTouchEnd={evaluateTouches}
      onTouchCancel={evaluateTouches}
    >
      <View
        pointerEvents="none"
        style={[
          styles.dpadBasePlate,
          {
            width: dpadSize,
            height: dpadSize,
            borderRadius: dpadSize * 0.5,
            left: dpad.x - dpadSize * 0.5,
            top: dpad.y - dpadSize * 0.5,
          },
        ]}
      >
        <View
          style={[
            styles.dpadCrossUp,
            pressed.up && styles.dpadSegmentActive,
            { width: armThick, height: armLen, left: (dpadSize - armThick) / 2, top: 6 },
          ]}
        >
          <Text style={[styles.dpadArrowSmall, pressed.up && styles.dpadArrowActive]}>▲</Text>
        </View>

        <View
          style={[
            styles.dpadCrossHoriz,
            { width: dpadSize - 12, height: armThick, top: (dpadSize - armThick) / 2, left: 6 },
          ]}
        >
          <View style={[styles.dpadSegmentLeft, pressed.left && styles.dpadSegmentActive]}>
            <Text style={[styles.dpadArrow, pressed.left && styles.dpadArrowActive]}>◀</Text>
          </View>
          <View style={styles.dpadPivot}>
            <View style={styles.dpadPivotDimple} />
          </View>
          <View style={[styles.dpadSegmentRight, pressed.right && styles.dpadSegmentActive]}>
            <Text style={[styles.dpadArrow, pressed.right && styles.dpadArrowActive]}>▶</Text>
          </View>
        </View>

        <View
          style={[
            styles.dpadCrossDown,
            pressed.down && styles.dpadSegmentActive,
            { width: armThick, height: armLen, left: (dpadSize - armThick) / 2, bottom: 6 },
          ]}
        >
          <Text style={[styles.dpadArrowSmall, pressed.down && styles.dpadArrowActive]}>▼</Text>
        </View>
      </View>

      <View
        pointerEvents="none"
        style={[
          styles.buildBtn,
          pressed.build && styles.btnDepressed,
          {
            width: auxRadius * 2,
            height: auxRadius * 2,
            borderRadius: auxRadius * 0.45,
            left: build.x - auxRadius,
            top: build.y - auxRadius,
          },
        ]}
      >
        <Text style={styles.auxBtnText}>🧱</Text>
        <Text style={styles.btnSubLabel}>{labels.build}</Text>
      </View>

      <View
        pointerEvents="none"
        style={[
          styles.spinBtn,
          pressed.spin && styles.btnDepressed,
          {
            width: auxRadius * 2,
            height: auxRadius * 2,
            borderRadius: auxRadius,
            left: spin.x - auxRadius,
            top: spin.y - auxRadius,
          },
        ]}
      >
        <Text style={styles.auxBtnText}>Y</Text>
        <Text style={styles.btnSubLabel}>{labels.y}</Text>
      </View>

      <View
        pointerEvents="none"
        style={[
          styles.fireBtn,
          pressed.fire && styles.btnDepressed,
          {
            width: auxRadius * 2,
            height: auxRadius * 2,
            borderRadius: auxRadius,
            left: fire.x - auxRadius,
            top: fire.y - auxRadius,
          },
        ]}
      >
        <Text style={styles.auxBtnText}>X</Text>
        <Text style={styles.btnSubLabel}>{labels.x}</Text>
      </View>

      {smashButton && (
        <View
          pointerEvents="none"
          style={[
            styles.smashBtn,
            smashButton.on && styles.smashBtnOn,
            pressed.smash && styles.btnDepressed,
            {
              width: auxRadius * 2,
              height: auxRadius * 2,
              borderRadius: auxRadius,
              left: smash.x - auxRadius,
              top: smash.y - auxRadius,
            },
          ]}
        >
          <Text style={styles.auxBtnText}>🧲</Text>
          <Text style={styles.btnSubLabel}>{smashButton.label}</Text>
        </View>
      )}

      <View
        pointerEvents="none"
        style={[
          styles.runBtn,
          pressed.run && styles.runBtnActive,
          {
            width: btnRadius * 2,
            height: btnRadius * 2,
            borderRadius: btnRadius,
            left: run.x - btnRadius,
            top: run.y - btnRadius,
          },
        ]}
      >
        <Text style={styles.btnLetterDark}>B</Text>
        <Text style={styles.btnSubDark}>{labels.b}</Text>
      </View>

      <View
        pointerEvents="none"
        style={[
          styles.jumpBtn,
          pressed.jump && styles.jumpBtnActive,
          {
            width: btnRadius * 2 + 4,
            height: btnRadius * 2 + 4,
            borderRadius: btnRadius + 2,
            left: jump.x - btnRadius - 2,
            top: jump.y - btnRadius - 2,
          },
        ]}
      >
        <Text style={styles.btnLetterLight}>A</Text>
        <Text style={styles.btnSubLight}>{labels.a}</Text>
      </View>
    </View>
  );
};

const styles = StyleSheet.create({
  dpadBasePlate: {
    position: 'absolute',
    backgroundColor: 'rgba(9, 13, 22, 0.34)',
    borderWidth: 1.5,
    borderColor: 'rgba(148, 163, 184, 0.28)',
  },
  dpadCrossHoriz: {
    position: 'absolute',
    flexDirection: 'row',
    backgroundColor: 'rgba(30, 41, 59, 0.78)',
    borderRadius: 9,
    borderWidth: 2,
    borderColor: 'rgba(148, 163, 184, 0.65)',
    overflow: 'hidden',
  },
  dpadSegmentLeft: { flex: 1, alignItems: 'center', justifyContent: 'center' },
  dpadSegmentRight: { flex: 1, alignItems: 'center', justifyContent: 'center' },
  dpadPivot: { width: 30, alignItems: 'center', justifyContent: 'center', backgroundColor: 'rgba(15, 23, 42, 0.65)' },
  dpadPivotDimple: { width: 10, height: 10, borderRadius: 5, backgroundColor: '#0f172a', borderWidth: 1, borderColor: '#475569' },
  dpadCrossUp: {
    position: 'absolute',
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: 'rgba(30, 41, 59, 0.78)',
    borderTopLeftRadius: 9,
    borderTopRightRadius: 9,
    borderWidth: 2,
    borderBottomWidth: 0,
    borderColor: 'rgba(148, 163, 184, 0.65)',
  },
  dpadCrossDown: {
    position: 'absolute',
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: 'rgba(30, 41, 59, 0.78)',
    borderBottomLeftRadius: 9,
    borderBottomRightRadius: 9,
    borderWidth: 2,
    borderTopWidth: 0,
    borderColor: 'rgba(148, 163, 184, 0.65)',
  },
  dpadSegmentActive: { backgroundColor: '#2563eb' },
  dpadArrow: { color: '#e2e8f0', fontSize: 20, fontWeight: '900' },
  dpadArrowSmall: { color: '#e2e8f0', fontSize: 18, fontWeight: '900' },
  dpadArrowActive: { color: '#ffffff' },
  spinBtn: {
    position: 'absolute',
    alignItems: 'center',
    justifyContent: 'center',
    borderWidth: 2.5,
    backgroundColor: 'rgba(6, 182, 212, 0.86)',
    borderColor: '#a5f3fc',
  },
  buildBtn: {
    position: 'absolute',
    alignItems: 'center',
    justifyContent: 'center',
    borderWidth: 2.5,
    backgroundColor: 'rgba(180, 83, 9, 0.88)',
    borderColor: '#fdba74',
  },
  fireBtn: {
    position: 'absolute',
    alignItems: 'center',
    justifyContent: 'center',
    borderWidth: 2.5,
    backgroundColor: 'rgba(37, 99, 235, 0.86)',
    borderColor: '#fde047',
  },
  smashBtn: {
    position: 'absolute',
    alignItems: 'center',
    justifyContent: 'center',
    borderWidth: 2.5,
    backgroundColor: 'rgba(126, 34, 206, 0.86)',
    borderColor: '#e9d5ff',
  },
  smashBtnOn: { backgroundColor: '#f59e0b', borderColor: '#fef3c7' },
  auxBtnText: { color: '#ffffff', fontSize: 12, fontWeight: '900', lineHeight: 14 },
  btnDepressed: { transform: [{ scale: 0.91 }], backgroundColor: '#38bdf8' },
  runBtn: {
    position: 'absolute',
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: 'rgba(250, 204, 21, 0.84)',
    borderWidth: 2.5,
    borderColor: '#fef08a',
  },
  runBtnActive: { transform: [{ scale: 0.91 }], backgroundColor: '#fde047' },
  jumpBtn: {
    position: 'absolute',
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: 'rgba(225, 29, 46, 0.86)',
    borderWidth: 2.5,
    borderColor: '#fda4af',
  },
  jumpBtnActive: { transform: [{ scale: 0.91 }], backgroundColor: '#fb7185' },
  btnLetterDark: { color: '#422006', fontSize: 16, fontWeight: '900', lineHeight: 18 },
  btnSubDark: { color: '#713f12', fontSize: 6.5, fontWeight: '800' },
  btnLetterLight: { color: '#ffffff', fontSize: 16, fontWeight: '900', lineHeight: 18 },
  btnSubLight: { color: '#ffe4e6', fontSize: 6.5, fontWeight: '800' },
  btnSubLabel: { color: '#f8fafc', fontSize: 6.5, fontWeight: '800' },
});
