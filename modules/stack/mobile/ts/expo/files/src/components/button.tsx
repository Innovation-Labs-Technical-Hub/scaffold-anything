import { ActivityIndicator, Pressable, Text } from 'react-native';

const LOOKS = {
  main: 'bg-neutral-900 dark:bg-neutral-100',
  plain: 'border border-neutral-300 bg-white dark:border-neutral-700 dark:bg-neutral-900',
  /** For the bar at the top, which has little room. */
  bar: '',
};

interface ButtonProps {
  label: string;
  onPress: () => void;
  /** Shows that it works, and takes no second press meanwhile. */
  isBusy?: boolean;
  look?: keyof typeof LOOKS;
}

export function Button({ label, onPress, isBusy = false, look = 'main' }: ButtonProps) {
  const state = { disabled: isBusy, busy: isBusy };
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={state}
      disabled={isBusy}
      onPress={onPress}
      className={`min-h-12 flex-row items-center justify-center gap-2 rounded-xl px-4 active:opacity-70 ${LOOKS[look]}`}
    >
      {isBusy && <ActivityIndicator />}
      <Text
        className={`text-base font-medium ${
          look === 'main' ? 'text-white dark:text-neutral-950' : 'text-neutral-950 dark:text-neutral-50'
        }`}
      >
        {label}
      </Text>
    </Pressable>
  );
}
