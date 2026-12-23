import { Link } from '@astryxdesign/core/Link';
import { createFileRoute } from '@tanstack/react-router';
import { AccountPage, SignUpForm } from '../features/account/index.ts';

export const Route = createFileRoute('/sign-up')({ component: SignUpPage });

function SignUpPage() {
  return (
    <AccountPage title="Create an account" footer={<Link href="/sign-in">I have an account</Link>}>
      <SignUpForm />
    </AccountPage>
  );
}
