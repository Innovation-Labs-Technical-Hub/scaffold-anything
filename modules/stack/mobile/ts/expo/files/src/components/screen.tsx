import type { ReactNode } from 'react';
import { KeyboardAvoidingView, Platform, ScrollView } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

/** What every screen has in common: it scrolls, and the keyboard hides no field. */
export function Screen({ children }: { children: ReactNode }) {
  const { bottom, left, right } = useSafeAreaInsets();
  const sides = { paddingLeft: left, paddingRight: right };
  const end = { paddingBottom: bottom + 20 };
  return (
    <KeyboardAvoidingView
      behavior={Platform.OS === 'ios' ? 'padding' : 'height'}
      className="flex-1 bg-neutral-50 dark:bg-neutral-950"
      style={sides}
    >
      <ScrollView
        keyboardShouldPersistTaps="handled"
        contentContainerClassName="mx-auto w-full max-w-2xl grow gap-6 p-5"
        contentContainerStyle={end}
      >
        {children}
      </ScrollView>
    </KeyboardAvoidingView>
  );
}
