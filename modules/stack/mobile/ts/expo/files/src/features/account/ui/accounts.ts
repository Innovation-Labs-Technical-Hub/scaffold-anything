import { place, useGiven } from '../../../lib/given.ts';
import type { Accounts } from '../application/accounts.ts';

export const AccountsContext = place<Accounts>();
export const useAccounts = () => useGiven(AccountsContext);
