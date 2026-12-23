import { product } from '@repo/sample-service-contract';
import { useRouter } from 'expo-router';
import { Button } from '../components/button.tsx';
import { Screen } from '../components/screen.tsx';
import { StyledText } from '../components/styled-text.tsx';
import { SignInForm } from '../features/account/index.ts';

export default function SignInScreen() {
  const router = useRouter();
  return (
    <Screen>
      <StyledText look="heading">{product.name}</StyledText>
      <SignInForm />
      <Button label="Create an account" look="plain" onPress={() => router.push('/sign-up')} />
      <Button label="Forgot your password?" look="plain" onPress={() => router.push('/forgot-password')} />
    </Screen>
  );
}
