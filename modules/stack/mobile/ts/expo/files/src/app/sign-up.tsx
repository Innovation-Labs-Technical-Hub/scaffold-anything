import { useRouter } from 'expo-router';
import { Screen } from '../components/screen.tsx';
import { SignUpForm } from '../features/account/index.ts';

export default function SignUpScreen() {
  const router = useRouter();
  return (
    <Screen>
      <SignUpForm onDone={() => router.back()} />
    </Screen>
  );
}
