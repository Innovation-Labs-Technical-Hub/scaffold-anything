const preset = require('jest-expo/jest-preset');

// What ships as something that Node.js cannot run as it is: packages for React
// Native, and those that are only modules.
const COMPILED = [
  ...['.bun', '(jest-)?react-native', '@react-native(-community)?', 'expo(nent)?', '@expo(nent)?/.*'],
  ...['nativewind', 'react-native-css-interop', 'standard-navigation'],
  ...['better-auth', '@better-auth/.*', '@better-fetch/.*', 'nanostores'],
];

/** @type {import('jest').Config} */
module.exports = {
  preset: 'jest-expo',
  testMatch: ['<rootDir>/src/**/*.test.ts?(x)', '<rootDir>/*.test.js'],
  transform: {
    '\\.mjs$': preset.transform['\\.[jt]sx?$'],
    // Styles are made by Metro. A test sees the names of the classes.
    '\\.css$': 'jest-expo/src/preset/assetFileTransformer.js',
  },
  transformIgnorePatterns: [`node_modules/(?!(${COMPILED.join('|')}))`],
  // The code of the contract is compiled, too, and has no such package next to it.
  moduleNameMapper: { '^@babel/runtime/(.*)$': '<rootDir>/node_modules/@babel/runtime/$1' },
};
