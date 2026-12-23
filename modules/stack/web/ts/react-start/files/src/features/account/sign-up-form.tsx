import { NewAccount } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { Form, useAppForm, whenSent } from '../../components/form.tsx';
import { signUp } from './account.ts';
import { CheckYourMail } from './check-your-mail.tsx';

export function SignUpForm() {
  const attempt = useMutation({ mutationFn: signUp });
  const form = useAppForm({
    defaultValues: { name: '', email: '', password: '' },
    validationLogic: whenSent,
    validators: { onDynamic: NewAccount },
    onSubmit: ({ value }) => attempt.mutateAsync(value).catch(() => undefined),
  });
  if (attempt.isSuccess) return <CheckYourMail address={attempt.variables.email} />;
  return (
    <Form form={form} label="Create an account" error={attempt.error}>
      <form.AppField name="name">
        {(field) => <field.TextField label="Name" autoComplete="name" />}
      </form.AppField>
      <form.AppField name="email">
        {(field) => <field.TextField label="E-mail" type="email" autoComplete="username" />}
      </form.AppField>
      <form.AppField name="password">
        {(field) => (
          <field.TextField
            label="Password"
            type="password"
            autoComplete="new-password"
            description={`${NewAccount.shape.password.minLength} characters or more`}
          />
        )}
      </form.AppField>
      <form.SubmitButton label="Create the account" />
    </Form>
  );
}
