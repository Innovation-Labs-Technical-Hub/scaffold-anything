import { Link } from '@astryxdesign/core/Link';
import { createFileRoute } from '@tanstack/react-router';
import { AccountPage, ForgotPasswordForm } from '../features/account/index.ts';

export const Route = createFileRoute('/forgot-password')({ component: ForgotPasswordPage });

function ForgotPasswordPage() {
  return (
    <AccountPage title="Forgot your password?" footer={<Link href="/sign-in">Back to the sign-in</Link>}>
      <ForgotPasswordForm />
    </AccountPage>
  );
}
