import { SignIn } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { Form, useAppForm, whenSent } from '../../components/form.tsx';
import { askForNewPassword } from './account.ts';
import { CheckYourMail } from './check-your-mail.tsx';

export function ForgotPasswordForm() {
  const attempt = useMutation({ mutationFn: askForNewPassword });
  const form = useAppForm({
    defaultValues: { email: '' },
    validationLogic: whenSent,
    validators: { onDynamic: SignIn.pick({ email: true }) },
    onSubmit: ({ value }) => attempt.mutateAsync(value).catch(() => undefined),
  });
  if (attempt.isSuccess) return <CheckYourMail address={attempt.variables.email} />;
  return (
    <Form form={form} label="Ask for a new password" error={attempt.error}>
      <form.AppField name="email">
        {(field) => <field.TextField label="E-mail" type="email" autoComplete="username" />}
      </form.AppField>
      <form.SubmitButton label="Send me a link" />
    </Form>
  );
}
