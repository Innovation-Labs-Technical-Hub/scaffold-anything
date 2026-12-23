import { useMutation } from '@tanstack/react-query';
import { Button } from '../../../components/button.tsx';
import { signOut } from '../application/accounts.ts';
import { useAccounts } from './accounts.ts';

export function SignOutButton() {
  const { mutate, isPending } = useMutation(signOut(useAccounts()));
  return <Button label="Sign out" look="bar" isBusy={isPending} onPress={() => mutate()} />;
}
