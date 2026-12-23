import { useRouter } from 'expo-router';
import { Screen } from '../components/screen.tsx';
import { ForgotPasswordForm } from '../features/account/index.ts';

export default function ForgotPasswordScreen() {
  const router = useRouter();
  return (
    <Screen>
      <ForgotPasswordForm onDone={() => router.back()} />
    </Screen>
  );
}
