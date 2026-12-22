import React from 'react';
import { Pressable, StyleSheet, Text, View, type StyleProp, type TextProps, type TextStyle, type ViewStyle } from 'react-native';
import { isLoaded } from 'expo-font';

/** Smallest comfortable touch target */
export const TOUCH = 44;
const PIXEL_FONT = 'PressStart2P_400Regular';

/** Text in the game's pixel font (`GameView` loads it; the system font until then).
 *  Its letters are as wide as they are tall. */
export const PixelText: React.FC<TextProps & { size: number }> = ({ size, style, ...rest }) => (
  <Text
    allowFontScaling={false}
    {...rest}
    style={[{ fontSize: size, lineHeight: Math.ceil(size * 1.5), color: '#ffffff' }, isLoaded(PIXEL_FONT) ? { fontFamily: PIXEL_FONT } : styles.fallback, style]}
  />
);

interface ButtonProps {
  onPress: () => void;
  color: string;
  /** Darker tone of the lower edge */
  edge: string;
  label: string;
  size?: number;
  /** Second line, in the system font */
  sub?: string;
  textColor?: string;
  subColor?: string;
  style?: StyleProp<ViewStyle>;
  textStyle?: StyleProp<TextStyle>;
  accessibilityLabel?: string;
}

/** A chunky square button, at least 44 pt tall */
export const PixelButton: React.FC<ButtonProps> = ({ onPress, color, edge, label, size = 10, sub, textColor = '#ffffff', subColor, style, textStyle, accessibilityLabel }) => (
  <Pressable
    onPress={onPress}
    accessibilityRole="button"
    accessibilityLabel={accessibilityLabel ?? (sub ? `${label}, ${sub}` : label)}
    style={({ pressed }) => [styles.button, { backgroundColor: color, borderBottomColor: pressed ? color : edge }, pressed && styles.pressed, style]}
  >
    <PixelText size={size} numberOfLines={1} adjustsFontSizeToFit style={[{ color: textColor }, styles.center, textStyle]}>
      {label}
    </PixelText>
    {sub ? (
      <Text allowFontScaling={false} numberOfLines={1} adjustsFontSizeToFit style={[styles.sub, { color: subColor ?? textColor }]}>
        {sub}
      </Text>
    ) : null}
  </Pressable>
);

/** A thin square progress bar */
export const PixelBar: React.FC<{ value: number; color: string; style?: StyleProp<ViewStyle> }> = ({ value, color, style }) => (
  <View style={[styles.bar, style]}>
    <View style={{ width: `${Math.round(Math.max(0, Math.min(1, value)) * 100)}%`, height: '100%', backgroundColor: color }} />
  </View>
);

const styles = StyleSheet.create({
  fallback: { fontWeight: '900' },
  center: { textAlign: 'center' },
  button: {
    minHeight: TOUCH,
    minWidth: TOUCH,
    paddingHorizontal: 10,
    paddingTop: 3,
    justifyContent: 'center',
    alignItems: 'center',
    borderBottomWidth: 4,
  },
  pressed: { transform: [{ translateY: 2 }], opacity: 0.92 },
  sub: { fontSize: 11, fontWeight: '800', marginTop: 2, textAlign: 'center' },
  bar: { height: 6, backgroundColor: 'rgba(2, 6, 23, 0.75)', padding: 1 },
});
