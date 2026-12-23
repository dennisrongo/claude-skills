# Prisma client (singleton)

## `src/lib/db.ts`

```ts
import { PrismaClient } from '@prisma/client';

const globalForPrisma = globalThis as unknown as { prisma?: PrismaClient };

export const db =
  globalForPrisma.prisma ??
  new PrismaClient({
    log: process.env.NODE_ENV === 'development' ? ['query', 'error', 'warn'] : ['error'],
  });

if (process.env.NODE_ENV !== 'production') {
  globalForPrisma.prisma = db;
}
```

Without the global, each hot reload opens a new connection pool until Postgres answers `FATAL: sorry, too many clients already`. Prisma manages the pool, so handlers don't call `$connect()` or `$disconnect()`.

## Where `db` may be imported

`src/app/api/**/route.ts`, `src/auth.ts` and server-only helpers in `src/lib/`. Not `src/auth.config.ts` or the middleware (Edge runtime), and not pages, layouts, `src/components/` or `src/redux/`. `prisma/seed.ts` creates its own client and disconnects at the end.
