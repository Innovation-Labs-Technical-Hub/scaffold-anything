## Workspaces

Users work in workspaces, and a workspace is a tenant: its rows are kept apart
from those of every other one, by the code and by PostgreSQL. Everybody starts
with a workspace of their own. Inviting others, changing the workspace and
removing members work through the API, below `/api/auth/organization/`; there
are no pages for them yet. No invitation is mailed until you write
`sendInvitationEmail` in `services/sample-service/src/identity/access.ts`.

In the sample modules a project belongs to one user within the workspace. To
share projects with everybody in it, remove `ownerId` from their queries, not
from `defineTable`: the tenant is added there. The rules are in
[`.principles/tenants.md`](.principles/tenants.md).
