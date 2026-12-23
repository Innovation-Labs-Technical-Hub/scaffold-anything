import { NewAccount } from '@repo/sample-service-contract';
import { useMutation } from '@tanstack/react-query';
import { Form, useAppForm, whenSent } from '../../components/form.tsx';
import { setNewPassword } from './account.ts';

export function NewPasswordForm({ token, onChanged }: { token: string; onChanged: () => Promise<void> }) {
  const attempt = useMutation({ mutationFn: setNewPassword, onSuccess: onChanged });
  const form = useAppForm({
    defaultValues: { password: '' },
    validationLogic: whenSent,
    validators: { onDynamic: NewAccount.pick({ password: true }) },
    onSubmit: ({ value }) =>
      attempt.mutateAsync({ token, newPassword: value.password }).catch(() => undefined),
  });
  return (
    <Form form={form} label="Choose a new password" error={attempt.error}>
      <form.AppField name="password">
        {(field) => (
          <field.TextField
            label="New password"
            type="password"
            autoComplete="new-password"
            description={`${NewAccount.shape.password.minLength} characters or more`}
          />
        )}
      </form.AppField>
      <form.SubmitButton label="Save the password" />
    </Form>
  );
}
