import { Theme } from '@astryxdesign/core/theme';
import { neutralTheme } from '@astryxdesign/theme-neutral/built';
import type { Preview } from '@storybook/react-vite';
import '../src/lib/field-messages.ts';
import '../src/styles/app.css';

export default {
  globalTypes: {
    mode: {
      description: 'Colors',
      toolbar: { icon: 'circlehollow', items: ['light', 'dark'], dynamicTitle: true },
    },
  },
  initialGlobals: { mode: 'light' },
  decorators: [
    (Story, { globals }) => (
      <Theme theme={neutralTheme} mode={globals.mode === 'dark' ? 'dark' : 'light'}>
        <Story />
      </Theme>
    ),
  ],
  parameters: { a11y: { test: 'error' } },
} satisfies Preview;
