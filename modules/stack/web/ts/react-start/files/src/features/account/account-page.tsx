import { Card } from '@astryxdesign/core/Card';
import { Center } from '@astryxdesign/core/Center';
import { Heading } from '@astryxdesign/core/Heading';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { product } from '@repo/sample-service-contract';
import type { ReactNode } from 'react';

interface AccountPageProps {
  title: string;
  /** Links to the other pages about accounts. */
  footer?: ReactNode;
  children: ReactNode;
}

/** What the pages for people without a session have in common. */
export function AccountPage({ title, footer, children }: AccountPageProps) {
  return (
    <Center className="min-h-dvh" padding={4}>
      <main className="w-full max-w-sm">
        <Card padding={6}>
          <VStack gap={5}>
            <VStack gap={1}>
              <Text type="supporting">{product.name}</Text>
              <Heading level={1}>{title}</Heading>
            </VStack>
            {children}
            {footer}
          </VStack>
        </Card>
      </main>
    </Center>
  );
}
