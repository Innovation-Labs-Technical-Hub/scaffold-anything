import { SignIn } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { Form, useAppForm, whenSent } from '../../../components/form.tsx';
import { useAccounts } from './accounts.ts';
import { CheckYourMail } from './check-your-mail.tsx';

export function ForgotPasswordForm({ onDone }: { onDone: () => void }) {
  const accounts = useAccounts();
  const attempt = useMutation({ mutationFn: (body: { email: string }) => accounts.askForNewPassword(body) });
  const form = useAppForm({
    defaultValues: { email: '' },
    validationLogic: whenSent,
    validators: { onDynamic: SignIn.pick({ email: true }) },
    onSubmit: ({ value }) => attempt.mutateAsync(value).catch(() => undefined),
  });
  if (attempt.isSuccess) return <CheckYourMail address={attempt.variables.email} onDone={onDone} />;
  return (
    <Form form={form} error={attempt.error}>
      <form.AppField name="email">{(field) => <field.TextField label="E-mail" kind="email" />}</form.AppField>
      <form.SubmitButton label="Send me a link" />
    </Form>
  );
}
