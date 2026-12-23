---
name: nextjs-app-router
description: >-
    Scaffold a new Next.js (App Router) fullstack app with TypeScript, NextAuth (Auth.js v5),
    Prisma + PostgreSQL, Route Handlers, Redux Toolkit + RTK Query, Tailwind + shadcn/ui, React
    Hook Form + Zod. Pages are 'use client' SPA-style — RTK Query talks to in-app /api/** Route
    Handlers; no fetch() in server components, no Server Actions. Three modes: full project
    scaffold, add a feature slice, add an RTK Query API slice. Use this skill whenever the user
    says "create a new Next.js project", "scaffold a Next.js app", "new Next app with auth",
    "Next.js + NextAuth", "Next.js + Prisma project", "RTK Query Next.js app", "shadcn project",
    "my Next.js conventions", or "/nextjs-app-router" — even if they don't name the skill. Not
    for migrating or restructuring an existing app.
---

# Next.js App Router Fullstack Scaffolder

Generate a Next.js app that is API-driven by deliberate choice. Pages are client components, all data flows UI → RTK Query → `/api/**` Route Handlers → Prisma, and NextAuth is the only auth system. One data path means one place for auth checks, caching, error handling and mocks. If the user asks for server-side data fetching or Server Actions, explain that trade-off before complying; don't switch silently.

| Mode | For | Output |
|------|-----|--------|
| `scaffold-project` | A new project or an empty directory | The full tree in [`references/folder-layout.md`](references/folder-layout.md), built and tested |
| `add-feature` | "wire up a screen end-to-end" | Page, form, Zod schema, RTK Query endpoints, Route Handlers and Prisma model |
| `add-api-slice` | "add RTK Query endpoints for X" | `src/redux/api/<domain>Api.ts` and the Route Handlers it calls |

If it is unclear whether the user wants a new project or an addition to an existing one, ask once.

The rules behind the generated code are in [`references/good-patterns.md`](references/good-patterns.md), and what to keep out of it is in [`references/anti-patterns.md`](references/anti-patterns.md). File templates are in [`references/templates/`](references/templates/).

## Step 1 — Resolve versions

Look up every version at scaffold time with `npm view <pkg> version` or a documentation tool, and quote them to the user before writing `package.json`, so they can object. Never write a version from memory, and don't write `latest`. For NextAuth, read `npm view next-auth dist-tags`, because `latest` may still be v4; this skill needs v5. Use pnpm when it is installed, otherwise npm, and match `packageManager`. The package list is in [`templates/package.md`](references/templates/package.md).

The resolved major decides the API shape. Where the templates and the installed version disagree, the installed version wins. Read its types under `node_modules/<pkg>/` or its docs before writing code you aren't sure of. Known drift:

- **NextAuth.** v4 shapes are wrong here: `authOptions`, `getServerSession`, `NEXTAUTH_*` variables, an options object in the `[...nextauth]` route. v5 is `const { handlers, auth, signIn, signOut } = NextAuth(config)` in `src/auth.ts`, with `AUTH_*` variables.
- **Next.js.** From 15, `params` and `searchParams` are Promises in route segments and Route Handlers. Client pages use `useParams()`. From 16, `middleware.ts` is deprecated in favor of `proxy.ts` with an export named `proxy`, which runs on Node.
- **Tailwind.** v3 uses `tailwind.config.ts` and `postcss.config.js`. v4 uses `@import "tailwindcss"` and `@tailwindcss/postcss`. Emit one style, never a mix.
- **Zod.** v4 moved APIs (`z.email()`, error customization) and its internals, which `zod-utils.ts` reads.
- **Prisma.** From 7, the `prisma-client` generator needs an `output` path, the connection URL moves to `prisma.config.ts`, and `PrismaClient` needs a driver adapter. Import the client from where it was generated.
- **shadcn.** The CLI is `npx shadcn@latest`; `shadcn-ui` is the old package. `toast` and `tailwindcss-animate` are superseded by `sonner` and `tw-animate-css`.

## Step 2 — Gather inputs

Ask in one batch, skipping what the user already gave, and wait for the answer before writing files.

For `scaffold-project`:

- **Project name**, kebab-case.
- **Database host.** The database is always PostgreSQL through Prisma; confirm that and where it runs: local Docker (emits `docker-compose.yml` with `postgres:16`), Neon, Supabase, Railway, or their own `DATABASE_URL`.
- **NextAuth providers**: Credentials (default; bcrypt hash in `User.password`), GitHub, Google. They decide which `.env.example` keys appear.
- **Route groups**: `(public)` and `(app)`, plus `(admin)` if they need role-gated routes.
- **First feature**, optional.
- **Extras**: CI is on. Storybook, i18n, Sentry, MSW and a Dockerfile are added only on request.

For `add-feature`: the name, route group, fields (name, Zod type, required or not), and which of list, create, edit and delete it needs. For `add-api-slice`: the domain, each endpoint's verb, path, request and response types, and the invalidation tags.

## Step 3 — Generate

Write files from the templates and replace `{{ProjectName}}`, `{{Feature}}`, `{{feature}}`, `{{Domain}}` and the other placeholders. Don't bootstrap with `create-next-app`, because its layout differs. If a generator does run (`shadcn`, `prisma init`), the framework wins on locations it mandates and this layout wins on the rest; list each deviation in the report. Add only the shadcn components the generated code imports.

Files and folders are kebab-case, and React component files are PascalCase. Comments in generated code are rare: an upstream bug with its link, or an invariant the names don't show.

Route groups don't appear in URLs, so `src/app/(app)/dashboard/page.tsx` is served at `/dashboard`. The templates write `/app/...` in redirects, links, gates and tests. Replace those with the project's real paths, and gate every page that isn't public, or the signed-in pages end up ungated.

### `scaffold-project`

1. Root config: `package.json`, TypeScript, Next, Tailwind, ESLint and Prettier config, `components.json`, `.gitignore`, `.env.example`, `README.md`, and `docker-compose.yml` for local Docker.
2. `prisma/schema.prisma`, and `prisma/seed.ts` when Credentials needs a test user.
3. `src/auth.config.ts`, `src/auth.ts`, `src/types/next-auth.d.ts`, `src/middleware.ts` and the `[...nextauth]` route.
4. `src/lib/` (`db`, `api-auth`, `utils`, `zod-utils`) and `src/config/env.ts`.
5. `src/redux/`: store, providers, hooks, `api/api.ts` and `api/tags.ts`.
6. `src/components/ui/`, `src/components/forms/`, `UnsavedChangesWarning.tsx`, `Notifications.tsx`.
7. `src/app/`: root layout, `error.tsx`, `not-found.tsx`, `globals.css`, and the route groups with their layouts, login page and shell. No `page.tsx` that only redirects; the middleware handles `/`.
8. Tests: one each for a reducer, a schema, a component and a Route Handler, and a Playwright spec that logs in and reaches the dashboard. Then the Vitest and Playwright config, Husky with lint-staged, and `.github/workflows/ci.yml`.
9. Install, then set up the database as below.
10. A requested first feature, using the mode below.

### Database setup

1. Confirm the user's `DATABASE_URL` is reachable before running a database command. For local Docker, run `docker compose up -d postgres` first.
2. Run `prisma generate` before any typecheck or build, because the client's types don't exist until then. Missing Prisma types in a typecheck mean this step was skipped.
3. Run `prisma migrate dev --name init`. Schema changes are always migrations. `prisma db push` skips the migration history, so it is not used in CI or on a shared database.
4. `prisma migrate reset` drops the database. Run it only after the user explicitly confirms.
5. Generate `AUTH_SECRET` with `openssl rand -base64 32` into `.env.local`. `.env.example` lists the key with no value.

### `add-feature`

1. `src/app/(group)/<feature>s/schema.ts`: the Zod schema that the form and the Route Handler both import.
2. The Prisma model and `prisma migrate dev --name add-<feature>`.
3. Route Handlers `src/app/api/<feature>s/route.ts` and `[id]/route.ts`, each starting with `requireSession()` and filtering on `userId: session.user.id`.
4. RTK Query endpoints in `src/redux/api/<feature>sApi.ts`, with new tags in `tags.ts`.
5. Client pages (list, `new`, `[id]`), `loading.tsx`, `error.tsx`, and private `_components/` for the table and form.
6. A schema test with valid and invalid payloads.

See [`templates/feature-slice.md`](references/templates/feature-slice.md).

### `add-api-slice`

1. `src/redux/api/<domain>Api.ts` calls `api.injectEndpoints(...)` on the base `api`, with typed request and response, `providesTags` on queries and `invalidatesTags` on mutations. Export the generated hooks.
2. Add the tags to `src/redux/api/tags.ts`.
3. Write a Route Handler for every endpoint, plus the Prisma model and migration if needed.

## Step 4 — Verify and report

Run install, `prisma generate`, the migration, typecheck, lint, test and build. For the two additive modes, run typecheck, test and build.

A scaffold that hasn't built is not delivered. Paste the lines that prove it (Next's `✓ Compiled successfully`, Vitest's `Tests  N passed`). If something is red, say exactly what. A step that couldn't run, such as a migration with no reachable database, is `not run`.

When a command fails, change one thing and retry. If the same step fails twice, stop and show the user the error verbatim, because more files on a broken base make it harder to diagnose.

Then check the generated tree by grep, not recall. Every command must return nothing; fix a hit and re-run it.

```bash
grep -rn "'use server'" src/                                     # Server Actions
grep -rn "export default async function" src/app --include='page.tsx'   # async pages
grep -rn "from '@/lib/db'" src/app --include='*.tsx'             # DB access outside route.ts
grep -rn "fetch(" src/app src/components --include='*.tsx'       # inline fetch in components
grep -rn "serializableCheck: false\|@ts-ignore\|as any" src/redux src/app/api
grep -rn "moment" src/ package.json                              # date-fns only
grep -rn "NEXTAUTH_\|getServerSession\|authOptions\|next-auth/next" src/ .env.example   # NextAuth v4 leaking in
grep -rn "styled-components\|@emotion" src/ package.json          # CSS-in-JS in a Tailwind project
grep -rn "localStorage\|sessionStorage" src/                      # any token/session hit is a bug
grep -rn "dangerouslySetInnerHTML" src/                           # zero on a fresh scaffold
```

And confirm:

- [ ] `grep -rn "createApi(" src/` and `grep -rn "new PrismaClient(" src/` each show one hit.
- [ ] Every `route.ts` except `[...nextauth]` and deliberate public endpoints calls `requireSession()` or `auth()`.
- [ ] No Route Handler reads an owner's user ID from the request.
- [ ] The middleware file sits in `src/`, beside `app/`, its matcher excludes `/api/auth`, and a signed-out request to a signed-in page redirects to login.
- [ ] `src/auth.config.ts` imports nothing from `@/lib/db`, the Prisma adapter or `bcryptjs`.
- [ ] `.env` is ignored, and `.env.example` holds no real value.
- [ ] No two paths differ only by case.

Report the project path, versions, route groups, environment variables to set, proof lines, deviations, seeded test credentials if any, and the next command (`pnpm dev`).
