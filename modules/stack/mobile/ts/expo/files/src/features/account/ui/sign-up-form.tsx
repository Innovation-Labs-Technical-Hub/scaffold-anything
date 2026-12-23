import { NewAccount } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { Form, useAppForm, whenSent } from '../../../components/form.tsx';
import { useAccounts } from './accounts.ts';
import { CheckYourMail } from './check-your-mail.tsx';

export function SignUpForm({ onDone }: { onDone: () => void }) {
  const accounts = useAccounts();
  const attempt = useMutation({ mutationFn: (body: NewAccount) => accounts.signUp(body) });
  const form = useAppForm({
    defaultValues: { name: '', email: '', password: '' },
    validationLogic: whenSent,
    validators: { onDynamic: NewAccount },
    onSubmit: ({ value }) => attempt.mutateAsync(value).catch(() => undefined),
  });
  if (attempt.isSuccess) return <CheckYourMail address={attempt.variables.email} onDone={onDone} />;
  return (
    <Form form={form} error={attempt.error}>
      <form.AppField name="name">{(field) => <field.TextField label="Name" />}</form.AppField>
      <form.AppField name="email">{(field) => <field.TextField label="E-mail" kind="email" />}</form.AppField>
      <form.AppField name="password">
        {(field) => (
          <field.TextField
            label="Password"
            kind="new-password"
            description={`${NewAccount.shape.password.minLength} characters or more`}
          />
        )}
      </form.AppField>
      <form.SubmitButton label="Create the account" />
    </Form>
  );
}
