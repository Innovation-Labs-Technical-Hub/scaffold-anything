import { apiOrigin } from './api-origin.ts';

const phone = { isDevelopment: false, platform: 'ios' };

test('in development the app finds this computer', () => {
  expect(apiOrigin(undefined, { isDevelopment: true, platform: 'ios' })).toBe('http://localhost:3000');
  expect(apiOrigin('', { isDevelopment: true, platform: 'android' })).toBe('http://10.0.2.2:3000');
  const other = apiOrigin('http://192.168.0.7:3000/', { isDevelopment: true, platform: 'ios' });
  expect(other).toBe('http://192.168.0.7:3000');
});

test('an app that was built for others sends its session over https only', () => {
  expect(apiOrigin('https://shop.example/', phone)).toBe('https://shop.example');
  expect(() => apiOrigin('http://shop.example', phone)).toThrow('must be https');
  expect(() => apiOrigin(undefined, phone)).toThrow('Set EXPO_PUBLIC_API_ORIGIN');
});
