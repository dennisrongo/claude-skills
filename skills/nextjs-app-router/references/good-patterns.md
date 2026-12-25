# Conventions

The code is in [`templates/`](templates/). This file gives the rules behind it and the reasons.

## Data flow

- **Pages are client components.** The root and group layouts are server components that render `<Providers>` or a client shell and load no data. Since client pages can't export `metadata`, titles live in a layout.
- **Route Handlers are the backend.** Each one authenticates, validates with the feature's Zod schema, and makes its Prisma calls. The form imports the same schema, so the two can't drift.
- **Ownership comes from the session.** Writes set `userId: session.user.id`, and reads filter on it, so another user's record is a 404.
- **One RTK Query base** in `redux/api/api.ts`, with `injectEndpoints` per domain. Separate `createApi` instances have separate caches and can't invalidate each other. `baseUrl` is `/api`, so requests are same-origin and carry the session cookie.
- **A 401 in the base query** clears Redux state and calls NextAuth's `signOut({ callbackUrl: '/auth/login' })`, which also clears the cookie.

## Auth

- **`src/auth.config.ts` and `src/auth.ts` stay separate.** The middleware may run on the Edge runtime, which can't load Prisma or other Node-only code. `auth.config.ts` holds edge-safe providers, pages and callbacks. `auth.ts` adds the adapter and the Credentials `authorize`.
- **Credentials needs `session.strategy: 'jwt'`.** NextAuth doesn't support database sessions with it. The adapter stays, because users still live in the database.
- **The middleware is the page gate.** Layouts assume the user is signed in and don't call `auth()` again. Route Handlers do their own check and answer 401 as JSON.
- **`src/types/next-auth.d.ts`** adds `id` and `role` to the session type. Without it TypeScript doesn't know the fields the callbacks set.
- **`SessionProvider` wraps the Redux `Provider`**, so Redux-connected components can use `useSession()`. There is no auth slice.

## State

Use component state for one component, search params for anything shareable (filters, tabs, pages), React Hook Form for form values, `useSession()` for the user, and RTK Query for server data. Redux slices are for what is left: client state shared across routes. Components use the typed `useAppDispatch` and `useAppSelector`.

## UI

- shadcn components in `components/ui/` are the project's own code. Form fields built on them live in `components/forms/`, and `cn()` is the only class merger.
- Forms use `zodResolver(schema)` with `getDefaultValuesFromSchema(unwrapZodEffects(schema))`, and `UnsavedChangesWarning` tied to `formState.isDirty`.
- `error.tsx` and `loading.tsx` exist at the root, in each group and for each feature that loads data.
- Feature `_components/` and `_hooks/` are private to the route. Move a component to `src/components/` when a second feature needs it.
- One library per job: `date-fns` for dates, `next-nprogress-bar` for the top bar, and one toast library behind `Notifications.tsx`.

## Project

- `src/config/env.ts` parses the environment with Zod at startup, so a missing variable fails there and not inside a handler.
- `src/lib/db.ts` keeps one `PrismaClient` on `globalThis` in development, because every hot reload would otherwise open a new connection pool.
- Migrations are committed. CI runs `prisma migrate deploy`.
- TypeScript is strict with `noUncheckedIndexedAccess` and `forceConsistentCasingInFileNames`. ESLint adds the TypeScript, `react-hooks` and `jsx-a11y` recommended sets, with `no-explicit-any` and `exhaustive-deps` as errors.
- The pre-commit hook runs Prettier and `eslint --fix` on staged files. CI runs install, migrate, lint, typecheck, test and build against a Postgres service.

## MCP server in a route handler (AI apps that use the site)

- `createMcpHandler(factory, options).fetch(request)` of `@modelcontextprotocol/server` runs in `app/api/mcp/route.ts` (proven on Netlify). It serves clients from before and after the 2026-07-28 protocol. No sessions, no OAuth: a fixed key in `Authorization: Bearer` works in Claude Code, Codex (`http_headers` in `config.toml`) and, per Anthropic's docs, custom connectors in the Claude app.
- **Wait for the whole answer** (`await response.arrayBuffer()`) before you return, and call `revalidatePath` after that. Older clients get a stream, and the tool would otherwise finish after the route has returned.
- Set `maxSubscriptions: 0` and `capabilities.tools.listChanged: false`, so no connection stays open on serverless.
- **Catch errors inside each tool.** The package sends the text of a thrown error to the AI, storage details included.
- Store only a hash of a key, tie it to the admin password, and register a tool only when the key allows it. Refuse an `Origin` that is not the site or `https://claude.ai`.
- Give each record a version that a change must name. An AI works from a text it read minutes ago. Keep a person's text before an AI writes over it.
- Check it with the real client (`@modelcontextprotocol/client`, modes `auto` and `legacy`). `codex app-server` with `mcpServerStatus/list` shows the tools without using a model.
