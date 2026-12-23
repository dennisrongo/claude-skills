# CI workflow + Husky + lint-staged

## `.github/workflows/ci.yml`

```yaml
name: ci

on:
  push:
    branches: [main]
  pull_request:

concurrency:
  group: ci-${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true

jobs:
  build:
    runs-on: ubuntu-latest
    timeout-minutes: 15

    services:
      postgres:
        image: postgres:16
        env:
          POSTGRES_USER: postgres
          POSTGRES_PASSWORD: postgres
          POSTGRES_DB: {{project_db}}_test
        ports:
          - 5432:5432
        options: >-
          --health-cmd "pg_isready -U postgres"
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5

    env:
      DATABASE_URL: postgresql://postgres:postgres@localhost:5432/{{project_db}}_test
      AUTH_SECRET: ci-only-secret-replace-in-prod-1234567890abcdef
      AUTH_URL: http://localhost:3000

    steps:
      - uses: actions/checkout@v4

      - uses: pnpm/action-setup@v4
        with:
          version: 9

      - uses: actions/setup-node@v4
        with:
          node-version: 20
          cache: pnpm

      - run: pnpm install --frozen-lockfile

      # Apply committed migrations against the CI Postgres. Never `prisma db push` here.
      - run: pnpm exec prisma migrate deploy
      - run: pnpm exec prisma generate

      - run: pnpm lint --max-warnings=0
      - run: pnpm typecheck
      - run: pnpm test
      - run: pnpm build

  # Optional separate job for E2E — only run on push to main to save CI minutes.
  e2e:
    if: github.event_name == 'push'
    runs-on: ubuntu-latest
    timeout-minutes: 20
    needs: build

    services:
      postgres:
        image: postgres:16
        env:
          POSTGRES_USER: postgres
          POSTGRES_PASSWORD: postgres
          POSTGRES_DB: {{project_db}}_e2e
        ports:
          - 5432:5432
        options: >-
          --health-cmd "pg_isready -U postgres"
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5

    env:
      DATABASE_URL: postgresql://postgres:postgres@localhost:5432/{{project_db}}_e2e
      AUTH_SECRET: ci-only-secret-replace-in-prod-1234567890abcdef
      AUTH_URL: http://localhost:3000

    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
        with: { version: 9 }
      - uses: actions/setup-node@v4
        with: { node-version: 20, cache: pnpm }
      - run: pnpm install --frozen-lockfile
      - run: pnpm exec prisma migrate deploy
      - run: pnpm exec prisma generate
      - run: pnpm db:seed
      - run: pnpm exec playwright install --with-deps chromium
      - run: pnpm test:e2e
```

- The `AUTH_SECRET` above is a throwaway for CI, long enough for the `min(32)` check in `src/config/env.ts`.
- `prisma generate` runs after `migrate deploy`, which doesn't regenerate the client.
- The E2E job seeds a user for the Credentials login, and runs only on `push` to keep PRs fast.

## Husky + lint-staged

After `pnpm install`, run:

```bash
pnpm exec husky init
```

Then write `.husky/pre-commit`:

```sh
#!/usr/bin/env sh
. "$(dirname -- "$0")/_/husky.sh"

pnpm exec lint-staged
```

The `lint-staged` config lives in `package.json` (see [`package.md`](package.md)):

```jsonc
"lint-staged": {
  "*.{ts,tsx}": ["prettier --write", "eslint --fix"],
  "*.{json,md,css,yml,yaml,prisma}": ["prettier --write"]
}
```

`tsc --noEmit` stays out of lint-staged, because it checks the whole project and not single files.
