# Folder layout

The tree for a new project. Files marked optional appear only when the user chose them.

```
{{project-name}}/
├── .env.example                      # committed; documents required env vars (no secrets)
├── .eslintrc.json                    # or eslint.config.mjs — strict TS + a11y + hooks
├── .gitignore
├── .husky/
│   └── pre-commit                    # runs lint-staged
├── .prettierrc
├── README.md
├── components.json                   # shadcn config; rsc: true, tsx: true
├── docker-compose.yml                # OPTIONAL — only when user picked "local Docker" DB host
├── next.config.ts
├── next-env.d.ts                     # generated; do not edit
├── package.json                      # scripts: dev, build, start, lint, typecheck, test, test:e2e, db:*
├── playwright.config.ts
├── postcss.config.js
├── tailwind.config.ts                # Tailwind v3 only
├── tsconfig.json                     # strict + @/* alias
├── vitest.config.ts
│
├── .github/
│   └── workflows/
│       └── ci.yml                    # install → lint → typecheck → test → build (with Postgres service)
│
├── prisma/
│   ├── schema.prisma                 # NextAuth tables (User/Account/Session/VerificationToken) + domain models
│   ├── migrations/                   # generated; CHECKED IN — these are the source of truth
│   │   └── <timestamp>_init/
│   │       └── migration.sql
│   └── seed.ts                       # OPTIONAL — seeds test user(s) for Credentials provider
│
├── public/                           # static assets only (favicons, robots.txt, og images)
│   └── favicon.ico
│
├── src/
│   ├── middleware.ts                 # NextAuth route gate; beside app/ or Next.js ignores it (proxy.ts from Next 16)
│   ├── auth.ts                       # NextAuth (Auth.js v5) full config — adapter + providers + callbacks
│   ├── auth.config.ts                # Edge-safe config (no DB / no adapter imports) — for middleware
│   │
│   ├── app/
│   │   ├── layout.tsx                # SERVER. <html><body><Providers>
│   │   ├── error.tsx                 # global error boundary ('use client')
│   │   ├── not-found.tsx
│   │   ├── globals.css
│   │   │
│   │   ├── api/
│   │   │   ├── auth/
│   │   │   │   └── [...nextauth]/
│   │   │   │       └── route.ts      # export { GET, POST } from NextAuth handlers
│   │   │   ├── <domain>/
│   │   │   │   ├── route.ts          # GET (list) + POST (create) — both call requireSession()
│   │   │   │   └── [id]/
│   │   │   │       └── route.ts      # GET + PATCH + DELETE
│   │   │   └── health/
│   │   │       └── route.ts          # OPTIONAL — unauthenticated readiness probe
│   │   │
│   │   ├── (public)/                 # unauthenticated routes
│   │   │   ├── layout.tsx            # SERVER. minimal chrome (centered card).
│   │   │   └── auth/
│   │   │       ├── login/
│   │   │       │   ├── page.tsx                  # 'use client'
│   │   │       │   └── _components/LoginForm.tsx # 'use client'; calls signIn('credentials', {...})
│   │   │       ├── signup/                       # OPTIONAL — only when Credentials + signup enabled
│   │   │       │   ├── page.tsx                  # 'use client'
│   │   │       │   └── _components/SignupForm.tsx
│   │   │       └── error/
│   │   │           └── page.tsx                  # NextAuth /auth/error landing
│   │   │
│   │   ├── (app)/                    # authenticated routes
│   │   │   ├── layout.tsx            # SERVER. renders <AppShell> client child. No DB/fetch here.
│   │   │   ├── loading.tsx
│   │   │   ├── error.tsx
│   │   │   ├── _components/
│   │   │   │   ├── AppShell.tsx      # 'use client'; Sidebar + Header
│   │   │   │   ├── Sidebar.tsx       # 'use client'
│   │   │   │   └── UserMenu.tsx      # 'use client'; uses useSession() + signOut()
│   │   │   ├── dashboard/
│   │   │   │   ├── page.tsx          # 'use client'; uses RTK Query hooks
│   │   │   │   ├── loading.tsx
│   │   │   │   └── _components/
│   │   │   └── <feature>/
│   │   │       ├── page.tsx          # 'use client'
│   │   │       ├── new/page.tsx      # 'use client'; renders <FeatureForm mode="create" />
│   │   │       ├── [id]/page.tsx     # 'use client'; renders <FeatureForm mode="edit" />
│   │   │       ├── loading.tsx
│   │   │       ├── schema.ts         # Zod — SHARED with the matching Route Handler
│   │   │       ├── _components/
│   │   │       └── _hooks/
│   │   │
│   │   └── (admin)/                  # OPTIONAL: role-gated. middleware enforces role claim.
│   │       └── layout.tsx
│   │
│   ├── components/
│   │   ├── ui/                       # shadcn primitives. OWNED by the project.
│   │   │   ├── button.tsx
│   │   │   ├── input.tsx
│   │   │   ├── label.tsx
│   │   │   ├── form.tsx
│   │   │   ├── dialog.tsx
│   │   │   ├── toast.tsx
│   │   │   ├── toaster.tsx
│   │   │   └── use-toast.ts
│   │   ├── forms/                    # composed form fields built on ui/form.tsx
│   │   │   ├── FormInputField.tsx
│   │   │   ├── FormPasswordField.tsx
│   │   │   ├── FormSelectField.tsx
│   │   │   ├── FormDatePickerField.tsx
│   │   │   └── FormTextareaField.tsx
│   │   ├── Notifications.tsx
│   │   ├── UnsavedChangesWarning.tsx
│   │   └── AlertMessage.tsx
│   │
│   ├── redux/
│   │   ├── store.ts                  # typed; combined reducer; signOut wipes cache via NextAuth event.
│   │   ├── providers.tsx             # 'use client'; <SessionProvider><Provider><Toaster><ProgressBar>
│   │   ├── hooks.ts                  # typed useAppDispatch, useAppSelector
│   │   └── api/
│   │       ├── api.ts                # base createApi; baseUrl: '/api'; credentials: 'include'
│   │       ├── tags.ts               # tag-type union
│   │       └── <domain>Api.ts        # one file per domain — injectEndpoints
│   │
│   ├── lib/
│   │   ├── db.ts                     # PrismaClient SINGLETON (HMR-safe)
│   │   ├── api-auth.ts               # requireSession() + ownership helpers for Route Handlers
│   │   ├── utils.ts                  # cn() — clsx + tailwind-merge
│   │   ├── zod-utils.ts              # getDefaultValuesFromSchema, unwrapZodEffects, getMaxLengthsFromSchema
│   │   ├── formatters/
│   │   │   ├── date.ts               # date-fns wrappers ONLY. No moment.
│   │   │   └── currency.ts
│   │   └── hooks/
│   │       └── useDebouncedValue.ts
│   │
│   ├── config/
│   │   └── env.ts                    # Zod-parsed runtime env. Fail fast at startup.
│   │                                 # Required: AUTH_SECRET, DATABASE_URL. Plus OAuth keys if chosen.
│   │
│   └── types/
│       ├── next-auth.d.ts            # module augmentation — adds id, role to Session.user
│       └── api.ts                    # shared API envelope types (if any)
│
└── tests/
    ├── unit/
    │   ├── auth-helpers.test.ts      # tests requireSession() with mocked auth()
    │   ├── <feature>.schema.test.ts
    │   └── zod-utils.test.ts
    ├── e2e/
    │   └── auth.spec.ts              # log in (Credentials), land on dashboard, sign out
    └── setup.ts                      # @testing-library/jest-dom, vi globals
```

## Rules

- **Only `route.ts` files touch data.** Layouts and pages under `src/app/` don't call Prisma or fetch.
- **Imports go one way.** `app/` imports from `components/`, `redux/`, `lib/` and `config/`. Route Handlers import `@/lib/db`, `@/lib/api-auth` and feature schemas, never `redux/`. `redux/` reaches handlers over HTTP and never imports them. `components/ui/` imports no feature code.
- **`_components/` and `_hooks/` are private** to their route folder and its descendants.
- **Schemas and types live with their feature.** `src/types/` is for types that cross features.
- **`prisma/migrations/` is committed.** Don't edit a migration once it has run on a database you can't throw away; add another.
- **`tests/`** is organized by what is tested, not as a mirror of `src/`.
