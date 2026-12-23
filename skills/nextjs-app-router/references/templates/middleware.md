# `middleware.ts` template (NextAuth-driven)

This is the page-level auth gate. It must sit beside `app/`, so in this layout it is `src/middleware.ts`. Next.js ignores a copy at the project root when `app/` is under `src/`, and every page is then ungated. From Next 16 the file is `proxy.ts` with an export named `proxy`; `middleware.ts` still works there but is deprecated.

Route groups don't appear in URLs, so `(app)/dashboard` is `/dashboard`. Replace the `/app` and `/app/dashboard` paths below with the project's real ones.

## Variant A — Plain NextAuth `auth` (covers most projects)

```ts
// middleware.ts
import NextAuth from 'next-auth';
import authConfig from '@/auth.config';

export const { auth: middleware } = NextAuth(authConfig);

// Exclude NextAuth's own API routes and static assets.
export const config = {
  matcher: ['/((?!api/auth|_next/static|_next/image|favicon.ico|robots.txt|sitemap.xml).*)'],
};
```

The `authorized` callback in `auth.config.ts` decides, and `false` redirects to `pages.signIn`. Gate everything that isn't public rather than listing signed-in paths, so a new page is gated by default. This version of the callback does that:

```ts
// inside src/auth.config.ts
callbacks: {
  authorized({ auth, request: { nextUrl } }) {
    const isLoggedIn = !!auth?.user;
    const isOnPublic = nextUrl.pathname.startsWith('/auth');
    if (isOnPublic) {
      return isLoggedIn
        ? Response.redirect(new URL('/app/dashboard', nextUrl))
        : true;
    }
    return isLoggedIn; // false → redirected to pages.signIn
  },
}
```

## Variant B — Custom wrapper for role/path logic

When `(admin)` exists or `/` needs role-based routing:

```ts
// middleware.ts
import NextAuth from 'next-auth';
import { NextResponse } from 'next/server';
import authConfig from '@/auth.config';

const { auth } = NextAuth(authConfig);

export default auth((req) => {
  const { pathname } = req.nextUrl;
  const session = req.auth;

  // Root redirect
  if (pathname === '/') {
    const url = req.nextUrl.clone();
    url.pathname = session ? '/app/dashboard' : '/auth/login';
    return NextResponse.redirect(url);
  }

  // Admin gate
  if (pathname.startsWith('/admin')) {
    if (!session) {
      const url = req.nextUrl.clone();
      url.pathname = '/auth/login';
      url.searchParams.set('returnTo', pathname);
      return NextResponse.redirect(url);
    }
    if (session.user?.role !== 'admin') {
      return new NextResponse('Forbidden', { status: 403 });
    }
  }

  // App gate
  if (pathname.startsWith('/app') && !session) {
    const url = req.nextUrl.clone();
    url.pathname = '/auth/login';
    url.searchParams.set('returnTo', pathname);
    return NextResponse.redirect(url);
  }

  return NextResponse.next();
});

export const config = {
  matcher: ['/((?!api/auth|_next/static|_next/image|favicon.ico|robots.txt|sitemap.xml).*)'],
};
```

**Notes:**

- The matcher also covers `/api/**` apart from `/api/auth`. Return `true` for paths that start with `/api`, so handlers can answer 401 as JSON instead of being redirected to the login page.
- Keep `auth.config.ts` free of Prisma, `@/lib/db` and other Node-only imports. On the Edge runtime they fail the production build with "module not found in edge runtime".
- Set role claims in the `jwt` callback and declare them in `src/types/next-auth.d.ts`.
