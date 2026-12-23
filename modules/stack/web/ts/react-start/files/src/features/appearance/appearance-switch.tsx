import { SegmentedControl, SegmentedControlItem } from '@astryxdesign/core/SegmentedControl';
import { modes } from './appearance.ts';
import { useAppearance } from './appearance-provider.tsx';

const LABELS = { system: 'Auto', light: 'Light', dark: 'Dark' };

export function AppearanceSwitch() {
  const { mode, choose } = useAppearance();
  return (
    <SegmentedControl
      label="Colors"
      size="sm"
      value={mode}
      onChange={(value) => {
        const chosen = modes.find((known) => known === value);
        if (chosen) choose(chosen);
      }}
    >
      {modes.map((value) => (
        <SegmentedControlItem key={value} value={value} label={LABELS[value]} />
      ))}
    </SegmentedControl>
  );
}
