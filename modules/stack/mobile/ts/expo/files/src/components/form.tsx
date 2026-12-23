// The one way forms are made here: TanStack Form for the values, the schemas of
// the contract for the rules.

import { createFormHook, createFormHookContexts, revalidateLogic, useSelector } from '@tanstack/react-form';
import type { ComponentType, ReactNode } from 'react';
import type { TextInputProps } from 'react-native';
import { TextInput, View } from 'react-native';
import { explain } from '../lib/explain.ts';
import { Button } from './button.tsx';
import { Notice } from './notice.tsx';
import { StyledText } from './styled-text.tsx';

const { fieldContext, formContext, useFieldContext, useFormContext } = createFormHookContexts();

/** What each kind of text needs from the keyboard and from a password manager. */
const KINDS = {
  text: {},
  email: {
    autoCapitalize: 'none',
    autoComplete: 'email',
    autoCorrect: false,
    inputMode: 'email',
    textContentType: 'username',
  },
  password: {
    autoCapitalize: 'none',
    autoComplete: 'current-password',
    autoCorrect: false,
    secureTextEntry: true,
    textContentType: 'password',
  },
  'new-password': {
    autoCapitalize: 'none',
    autoComplete: 'new-password',
    autoCorrect: false,
    secureTextEntry: true,
    textContentType: 'newPassword',
  },
} satisfies Record<string, TextInputProps>;

interface TextFieldProps {
  label: string;
  kind?: keyof typeof KINDS;
  description?: string;
}

function TextField({ label, kind = 'text', description }: TextFieldProps) {
  const field = useFieldContext<string>();
  const form = useFormContext();
  const value = useSelector(field.store, (state) => state.value);
  const errors = useSelector(field.store, (state) => state.meta.errors);
  const message = errors.map((error) => error?.message).find(Boolean);
  return (
    <View className="gap-1.5">
      <StyledText>{label}</StyledText>
      <TextInput
        {...KINDS[kind]}
        testID={field.name}
        accessibilityLabel={label}
        accessibilityHint={message ?? description}
        value={value}
        onChangeText={field.handleChange}
        onBlur={field.handleBlur}
        onSubmitEditing={() => void form.handleSubmit()}
        className={`min-h-12 rounded-xl border bg-white px-4 text-base text-neutral-950 dark:bg-neutral-900 dark:text-neutral-50 ${
          message ? 'border-red-600' : 'border-neutral-300 dark:border-neutral-700'
        }`}
      />
      {message ? (
        <StyledText look="error" accessibilityRole="alert">
          {message}
        </StyledText>
      ) : (
        description && <StyledText look="hint">{description}</StyledText>
      )}
    </View>
  );
}

function SubmitButton({ label }: { label: string }) {
  const form = useFormContext();
  return (
    <form.Subscribe selector={(state) => state.isSubmitting}>
      {(isSubmitting) => (
        <Button label={label} isBusy={isSubmitting} onPress={() => void form.handleSubmit()} />
      )}
    </form.Subscribe>
  );
}

export const { useAppForm } = createFormHook({
  fieldContext,
  formContext,
  fieldComponents: { TextField },
  formComponents: { SubmitButton },
});

/** Checks when the form is sent, and from then on while the user repairs it. */
export const whenSent = revalidateLogic();

interface FormProps {
  form: { AppForm: ComponentType<{ children?: ReactNode }> };
  /** Why the last attempt was refused. */
  error?: unknown;
  children: ReactNode;
}

/** What is around the fields. */
export const Form = ({ form, error, children }: FormProps) => (
  <View className="gap-4">
    {error ? <Notice title={explain(error)} /> : null}
    <form.AppForm>{children}</form.AppForm>
  </View>
);
