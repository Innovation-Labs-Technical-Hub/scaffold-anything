import { Text, View } from 'react-native';

interface NoticeProps {
  title: string;
  description?: string;
  /** An error is read out as soon as it appears. */
  look?: 'error' | 'success';
}

export function Notice({ title, description, look = 'error' }: NoticeProps) {
  const isError = look === 'error';
  return (
    <View
      accessibilityRole={isError ? 'alert' : 'none'}
      accessibilityLiveRegion={isError ? 'assertive' : 'polite'}
      className={`gap-1 rounded-xl p-4 ${
        isError ? 'bg-red-100 dark:bg-red-950' : 'bg-green-100 dark:bg-green-950'
      }`}
    >
      <Text className="text-base font-medium text-neutral-950 dark:text-neutral-50">{title}</Text>
      {description && <Text className="text-sm text-neutral-800 dark:text-neutral-200">{description}</Text>}
    </View>
  );
}
