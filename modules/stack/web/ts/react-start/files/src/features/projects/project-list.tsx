import { Badge } from '@astryxdesign/core/Badge';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import { List, ListItem } from '@astryxdesign/core/List';
import { Text } from '@astryxdesign/core/Text';
import type { ProjectList as Projects } from '@repo/sample-service-contract';

export function ProjectList({ projects: { items, more } }: { projects: Projects }) {
  if (items.length === 0)
    return <EmptyState title="No projects yet" description="Give the first one a name above." />;
  return (
    <>
      <List hasDividers>
        {items.map(({ id, name, archivedAt }) => (
          <ListItem
            key={id}
            label={name}
            href={`/projects/${id}`}
            endContent={archivedAt && <Badge label="Archived" />}
          />
        ))}
      </List>
      {more && <Text type="supporting">These are the newest ones. Older ones are not shown.</Text>}
    </>
  );
}
