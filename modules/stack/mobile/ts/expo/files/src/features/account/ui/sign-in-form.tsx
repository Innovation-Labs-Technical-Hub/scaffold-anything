import { SignIn } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { Form, useAppForm, whenSent } from '../../../components/form.tsx';
import { signIn } from '../application/accounts.ts';
import { useAccounts } from './accounts.ts';

export function SignInForm() {
  const attempt = useMutation(signIn(useAccounts()));
  const form = useAppForm({
    defaultValues: { email: '', password: '' },
    validationLogic: whenSent,
    validators: { onDynamic: SignIn },
    onSubmit: ({ value }) => attempt.mutateAsync(value).catch(() => undefined),
  });
  return (
    <Form form={form} error={attempt.error}>
      <form.AppField name="email">{(field) => <field.TextField label="E-mail" kind="email" />}</form.AppField>
      <form.AppField name="password">
        {(field) => <field.TextField label="Password" kind="password" />}
      </form.AppField>
      <form.SubmitButton label="Sign in" />
    </Form>
  );
}
