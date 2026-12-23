import type { ExpoClientStorage } from '@better-auth/expo/client';
import * as SecureStore from 'expo-secure-store';

// Readable only while the phone is unlocked, and never part of a backup.
const ONLY_HERE = { keychainAccessible: SecureStore.WHEN_UNLOCKED_THIS_DEVICE_ONLY };

/** The Keychain of iOS, or a file encrypted with the Keystore of Android. */
export const sessionStore: ExpoClientStorage = {
  getItem: (key) => SecureStore.getItem(key),
  getItemAsync: (key) => SecureStore.getItemAsync(key),
  setItem: (key, value) => SecureStore.setItem(key, value, ONLY_HERE),
  setItemAsync: (key, value) => SecureStore.setItemAsync(key, value, ONLY_HERE),
};
