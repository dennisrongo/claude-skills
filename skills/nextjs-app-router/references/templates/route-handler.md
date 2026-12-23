# Route Handler template

Every handler except `/api/auth/[...nextauth]` and deliberate public endpoints starts with `requireSession()`.

## `src/app/api/{{feature}}s/route.ts` — list + create

```ts
import { NextResponse } from 'next/server';
import { db } from '@/lib/db';
import { requireSession, withApiErrors } from '@/lib/api-auth';
import { {{feature}}Schema } from '@/app/(app)/{{feature}}s/schema';

export const GET = withApiErrors(async () => {
  const session = await requireSession();

  const rows = await db.{{feature}}.findMany({
    where: { userId: session.user.id },
    orderBy: { createdAt: 'desc' },
  });

  return NextResponse.json(rows);
});

export const POST = withApiErrors(async (req: Request) => {
  const session = await requireSession();

  const body = await req.json().catch(() => null);
  const parsed = {{feature}}Schema.safeParse(body);
  if (!parsed.success) {
    return NextResponse.json({ error: parsed.error.flatten() }, { status: 400 });
  }

  const created = await db.{{feature}}.create({
    data: {
      ...parsed.data,
      userId: session.user.id,
    },
  });

  return NextResponse.json(created, { status: 201 });
});
```

## `src/app/api/{{feature}}s/[id]/route.ts` — get + update + delete

```ts
import { NextResponse } from 'next/server';
import { db } from '@/lib/db';
import { requireSession, withApiErrors, assertOwnership } from '@/lib/api-auth';
import { {{feature}}Schema } from '@/app/(app)/{{feature}}s/schema';

interface RouteContext {
  params: Promise<{ id: string }>;
}

export const GET = withApiErrors(async (_req: Request, ctx: RouteContext) => {
  const session = await requireSession();
  const { id } = await ctx.params;

  const row = await db.{{feature}}.findFirst({
    where: { id, userId: session.user.id },
  });
  if (!row) return NextResponse.json({ error: 'Not found' }, { status: 404 });

  return NextResponse.json(row);
});

export const PATCH = withApiErrors(async (req: Request, ctx: RouteContext) => {
  const session = await requireSession();
  const { id } = await ctx.params;

  const body = await req.json().catch(() => null);
  const parsed = {{feature}}Schema.partial().safeParse(body);
  if (!parsed.success) {
    return NextResponse.json({ error: parsed.error.flatten() }, { status: 400 });
  }

  // Ownership check via findFirst + userId predicate.
  const existing = await db.{{feature}}.findFirst({
    where: { id, userId: session.user.id },
    select: { id: true },
  });
  if (!existing) return NextResponse.json({ error: 'Not found' }, { status: 404 });

  const updated = await db.{{feature}}.update({
    where: { id },
    data: parsed.data,
  });

  return NextResponse.json(updated);
});

export const DELETE = withApiErrors(async (_req: Request, ctx: RouteContext) => {
  const session = await requireSession();
  const { id } = await ctx.params;

  const existing = await db.{{feature}}.findFirst({
    where: { id, userId: session.user.id },
    select: { id: true },
  });
  if (!existing) return NextResponse.json({ error: 'Not found' }, { status: 404 });

  await db.{{feature}}.delete({ where: { id } });

  return new NextResponse(null, { status: 204 });
});
```

## Public handlers (e.g. health check)

A public handler omits the session check and says so in a comment:

```ts
// src/app/api/health/route.ts
import { NextResponse } from 'next/server';
export const GET = () => NextResponse.json({ ok: true });
```

## Rules

- `userId` comes from `session.user.id`, never from the request.
- `$queryRaw` uses the tagged template form.
- `withApiErrors` logs unexpected errors and returns a generic 500. A handler with its own try/catch does the same, so error details don't leak.
- Slow work goes to a queue. The skill doesn't ship one; ask the user which to use.

## Handler test

```ts
// tests/unit/{{feature}}.handler.test.ts
import { describe, it, expect, vi, beforeEach } from 'vitest';

vi.mock('@/auth', () => ({ auth: vi.fn() }));
vi.mock('@/lib/db', () => ({
  db: { {{feature}}: { findMany: vi.fn(), create: vi.fn() } },
}));

import { GET, POST } from '@/app/api/{{feature}}s/route';
import { auth } from '@/auth';
import { db } from '@/lib/db';

describe('GET /api/{{feature}}s', () => {
  beforeEach(() => vi.clearAllMocks());

  it('401s when unauthenticated', async () => {
    (auth as ReturnType<typeof vi.fn>).mockResolvedValueOnce(null);
    const res = await GET();
    expect(res.status).toBe(401);
  });

  it('returns the current user's rows', async () => {
    (auth as ReturnType<typeof vi.fn>).mockResolvedValueOnce({ user: { id: 'u1' } });
    (db.{{feature}}.findMany as ReturnType<typeof vi.fn>).mockResolvedValueOnce([{ id: 'r1', userId: 'u1' }]);
    const res = await GET();
    expect(res.status).toBe(200);
    expect(await res.json()).toEqual([{ id: 'r1', userId: 'u1' }]);
  });
});
```
