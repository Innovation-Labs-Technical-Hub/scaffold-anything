// The one way forms are made here: TanStack Form for the values, the schemas
// of the contract for the rules, Astryx for the looks.

import { Banner } from '@astryxdesign/core/Banner';
import { Button } from '@astryxdesign/core/Button';
import { VStack } from '@astryxdesign/core/VStack';
import { TextInput } from '@astryxdesign/core/TextInput';
import { createFormHook, createFormHookContexts, revalidateLogic, useSelector } from '@tanstack/react-form';
import { useHydrated } from '@tanstack/react-router';
import type { ComponentProps, ComponentType, ReactNode } from 'react';
import { explain } from '../lib/explain.ts';

const { fieldContext, formContext, useFieldContext, useFormContext } = createFormHookContexts();

type TextFieldProps = Pick<
  ComponentProps<typeof TextInput>,
  'label' | 'type' | 'description' | 'autoComplete' | 'isLabelHidden' | 'placeholder'
>;

function TextField(props: TextFieldProps) {
  const field = useFieldContext<string>();
  const value = useSelector(field.store, (state) => state.value);
  const errors = useSelector(field.store, (state) => state.meta.errors);
  const message = errors.map((error) => error?.message).find(Boolean);
  return (
    <TextInput
      {...props}
      htmlName={field.name}
      value={value}
      onChange={(text) => field.handleChange(text)}
      onBlur={field.handleBlur}
      isRequired
      {...(message && { status: { type: 'error', message } })}
    />
  );
}

function SubmitButton({ label }: { label: string }) {
  const form = useFormContext();
  return (
    <form.Subscribe selector={(state) => state.isSubmitting}>
      {(isSubmitting) => <Button type="submit" variant="primary" label={label} isLoading={isSubmitting} />}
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
  form: { handleSubmit: () => Promise<unknown>; AppForm: ComponentType<{ children?: ReactNode }> };
  /** Names the form for those who do not see it. */
  label: string;
  /** Why the last attempt was refused. */
  error?: unknown;
  children: ReactNode;
}

/**
 * The element around the fields. After a mistake it leads to the first one.
 *
 * Until the scripts of the page have started, the fields wait: what is typed
 * before that would be lost, and a browser that sends the form by itself would
 * put a password into the address. `post` prevents that in any case.
 */
export function Form({ form, label, error, children }: FormProps) {
  const isReady = useHydrated();
  return (
    <form
      aria-label={label}
      method="post"
      noValidate
      onSubmit={async (event) => {
        event.preventDefault();
        const element = event.currentTarget;
        await form.handleSubmit();
        element.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
      }}
    >
      <fieldset disabled={!isReady} className="contents">
        <VStack gap={4}>
          {error ? <Banner status="error" title={explain(error)} /> : null}
          <form.AppForm>{children}</form.AppForm>
        </VStack>
      </fieldset>
    </form>
  );
}
