interface Surroundings {
  isDevelopment: boolean;
  platform: string;
}

/**
 * Where the web app is, which passes `/api/` on to the service. In development
 * that is this computer; the emulator of Android has another name for it.
 */
export function apiOrigin(setting: string | undefined, { isDevelopment, platform }: Surroundings): string {
  if (!setting) {
    if (isDevelopment) return `http://${platform === 'android' ? '10.0.2.2' : 'localhost'}:3000`;
    throw new Error('Set EXPO_PUBLIC_API_ORIGIN when the app is built: README.md says how');
  }
  const { origin, protocol } = new URL(setting);
  if (protocol !== 'https:' && !(isDevelopment && protocol === 'http:'))
    throw new Error('EXPO_PUBLIC_API_ORIGIN must be https, because the session travels to it');
  return origin;
}
