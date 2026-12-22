import { Platform, Settings } from 'react-native';
import { langFromLocales, type Lang } from './index';

/**
 * Language of the phone for the very first start, without a native module.
 * On iOS the list of the phone's languages is in the user defaults, which
 * React Native already exposes. It goes first because an app that only
 * declares English in its bundle may get English from `Intl` whatever the
 * phone's language is. Anything that fails means English.
 */
export function phoneLanguage(): Lang {
  return langFromLocales([
    () => (Platform.OS === 'ios' ? Settings.get('AppleLanguages') : null),
    () => Intl.DateTimeFormat().resolvedOptions().locale,
  ]);
}
