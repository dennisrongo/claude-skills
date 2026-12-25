# `next.config.ts` template

```ts
import type { NextConfig } from 'next';

const nextConfig: NextConfig = {
  reactStrictMode: true,
  poweredByHeader: false,

  // The backend is in-app under src/app/api/**/route.ts. No rewrites are needed.
  // (Do not add a rewrite forwarding /api/* to an external host — this project is fullstack.)

  images: {
    remotePatterns: [
      // Add allowed external image hosts here. Leave empty by default.
    ],
  },

  experimental: {
    // Enable on a case-by-case basis only.
  },
};

export default nextConfig;
```

**Notes:**

- Don't rewrite `/api/*` to another host. NextAuth needs `/api/auth/*` in the app, and the session cookie depends on requests being same-origin.
- When the middleware rewrites page addresses, put redirects of those addresses in the middleware too, before the rewrite. `next start` applies `redirects()` first, but on Netlify the rewrite came first, so the rule never matched and old links answered 404 (seen on Next 16). A local run does not show it: check the redirect on a preview deploy. Build the target with `new URL(path + url.search, request.url)`: a cloned `nextUrl` puts the slash at the end of the old address back.
- `output: 'export'` disables the middleware and Route Handlers. `output: 'standalone'` is only for container deployments.
