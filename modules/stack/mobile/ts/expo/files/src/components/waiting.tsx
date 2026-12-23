import type { ReactNode } from 'react';
import { ActivityIndicator, View } from 'react-native';
import { explain } from '../lib/explain.ts';
import { Button } from './button.tsx';
import { Notice } from './notice.tsx';

interface Asked<T> {
  data: T | undefined;
  error: unknown;
  refetch: () => Promise<unknown>;
}

/** Shows what was asked for, or that it is on its way, or why it did not come. */
export function Waiting<T>({ query, children }: { query: Asked<T>; children: (data: T) => ReactNode }) {
  if (query.data !== undefined) return children(query.data);
  if (!query.error)
    return (
      <View className="grow items-center justify-center p-5">
        <ActivityIndicator accessibilityLabel="Loading" />
      </View>
    );
  return (
    <View className="gap-3">
      <Notice title={explain(query.error)} />
      <Button label="Try again" look="plain" onPress={() => void query.refetch()} />
    </View>
  );
}
