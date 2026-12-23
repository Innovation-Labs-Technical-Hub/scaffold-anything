import type { TextProps } from 'react-native';
import { Text } from 'react-native';

const LOOKS = {
  heading: 'text-2xl font-semibold text-neutral-950 dark:text-neutral-50',
  body: 'text-base text-neutral-950 dark:text-neutral-50',
  /** Explains something else. */
  hint: 'text-sm text-neutral-600 dark:text-neutral-400',
  error: 'text-sm text-red-700 dark:text-red-400',
};

interface StyledTextProps extends TextProps {
  look?: keyof typeof LOOKS;
}

export const StyledText = ({ look = 'body', className = '', ...props }: StyledTextProps) => (
  <Text
    {...(look === 'heading' && { accessibilityRole: 'header' })}
    className={`${LOOKS[look]} ${className}`}
    {...props}
  />
);
