import '../styles.css';
import '../lib/field-messages.ts';
import { QueryClientProvider, useQuery } from '@tanstack/react-query';
import { SplashScreen, Stack } from 'expo-router';
import { StatusBar } from 'expo-status-bar';
import { DarkTheme, DefaultTheme, ThemeProvider } from 'expo-router/react-navigation';
import { useEffect, useState } from 'react';
import { useColorScheme } from 'react-native';
import { Screen } from '../components/screen.tsx';
import { Waiting } from '../components/waiting.tsx';
import { accounts, projects, tasks } from '../composition.ts';
import { AccountsContext, memberQuery, SignOutButton } from '../features/account/index.ts';
import { ProjectsContext } from '../features/projects/index.ts';
import { TasksContext } from '../features/tasks/index.ts';
import { createQueryClient } from '../lib/query-client.ts';

void SplashScreen.preventAutoHideAsync();

const member = memberQuery(accounts);

export default function RootLayout() {
  const [queryClient] = useState(() =>
    // Asks who is signed in, and the answer leads to the sign-in.
    createQueryClient((client) => void client.invalidateQueries(member)),
  );
  return (
    <QueryClientProvider client={queryClient}>
      <AccountsContext value={accounts}>
        <ProjectsContext value={projects}>
          <TasksContext value={tasks}>
            <ThemeProvider value={useColorScheme() === 'dark' ? DarkTheme : DefaultTheme}>
              <StatusBar style="auto" />
              <Screens />
            </ThemeProvider>
          </TasksContext>
        </ProjectsContext>
      </AccountsContext>
    </QueryClientProvider>
  );
}

const titled = (title: string) => ({ title });
const HOME = { title: 'Your projects', headerRight: () => <SignOutButton /> };

/**
 * Which screens there are for whom. This is for the comfort of the user: what
 * they may see is decided by the service, with every request.
 */
function Screens() {
  const session = useQuery(member);
  if (session.error) {
    const failure = session.error as { name?: string; message?: string; code?: string; status?: number };
    const json = typeof (Response as { json?: unknown }).json;
    console.warn("diagnose session", failure.name, failure.message, failure.code, failure.status, "Response.json", json);
  }
  const isKnown = !session.isPending;
  useEffect(() => {
    if (isKnown) SplashScreen.hide();
  }, [isKnown]);
  if (session.data === undefined)
    return (
      <Screen>
        <Waiting query={session}>{() => null}</Waiting>
      </Screen>
    );
  const isMember = session.data !== null;
  return (
    <Stack>
      <Stack.Protected guard={isMember}>
        <Stack.Screen name="index" options={HOME} />
        <Stack.Screen name="projects/[id]" options={titled('Project')} />
      </Stack.Protected>
      <Stack.Protected guard={!isMember}>
        <Stack.Screen name="sign-in" options={titled('Sign in')} />
        <Stack.Screen name="sign-up" options={titled('Create an account')} />
        <Stack.Screen name="forgot-password" options={titled('Choose a new password')} />
      </Stack.Protected>
    </Stack>
  );
}
