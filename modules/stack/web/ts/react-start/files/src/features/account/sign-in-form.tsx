import { SignIn } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { Form, useAppForm, whenSent } from '../../components/form.tsx';
import { signIn } from './account.ts';

export function SignInForm({ onSignedIn }: { onSignedIn: () => Promise<void> }) {
  const attempt = useMutation({ mutationFn: signIn, onSuccess: onSignedIn });
  const form = useAppForm({
    defaultValues: { email: '', password: '' },
    validationLogic: whenSent,
    validators: { onDynamic: SignIn },
    onSubmit: ({ value }) => attempt.mutateAsync(value).catch(() => undefined),
  });
  return (
    <Form form={form} label="Sign in" error={attempt.error}>
      <form.AppField name="email">
        {(field) => <field.TextField label="E-mail" type="email" autoComplete="username" />}
      </form.AppField>
      <form.AppField name="password">
        {(field) => <field.TextField label="Password" type="password" autoComplete="current-password" />}
      </form.AppField>
      <form.SubmitButton label="Sign in" />
    </Form>
  );
}
