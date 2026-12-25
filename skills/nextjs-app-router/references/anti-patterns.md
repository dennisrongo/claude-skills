# What to keep out of generated code

Some of these are fine in other Next.js projects. They are out here because the app is API-driven and has one auth system. If the user asks for one, explain the trade-off before complying.

| Pattern | Why it is out | Instead |
|---------|---------------|---------|
| `fetch()` or `await db.*` in a server component, or an `async` page | A second data path that skips the RTK Query cache and invalidation | A client page and an RTK Query hook |
| `'use server'` | A second mutation path with its own error, loading and auth handling | An RTK Query mutation and a Route Handler |
| `fetch` inside a component | Bypasses the cache, 401 handling and tags | An RTK Query endpoint |
| `redirect()` in a page or layout as the auth gate | Splits auth across files | The middleware |
| A client guard as the only check | Runs after the page has loaded | The middleware; a client guard only handles expiry mid-session |
| A custom JWT cookie, `js-cookie` or a second auth library | Two sessions that disagree at sign-out | NextAuth, with extra claims in the `jwt` callback |
| Decoding the session token in the browser | The cookie is `httpOnly`, and decoding isn't verifying | `useSession()`, or `auth()` in a handler |
| `window.location.href` on a 401 | Several failing requests race, and the cookie stays | `signOut({ callbackUrl })` in the base query |
| A Redux auth slice | Goes stale when NextAuth refreshes the session | `useSession()` |
| `serializableCheck: false` | Hides every later non-serializable value | `ignoredPaths` or `ignoredActions` for the one exception, with a comment |
| `@ts-ignore` or `as any` in the store, providers, API layer or handlers | Hides breakage in files everything depends on | Fix the type |
| Commented-out reducers, endpoints or imports | Half-finished refactors | Wire them up or delete them |
| Tokens in `localStorage` or a readable cookie | Any injected script can read them | The NextAuth cookie |
| `dangerouslySetInnerHTML` | Script injection | Render JSX. If raw HTML is required, sanitize it and name where in a comment |
| `styled-components` or Emotion | A second styling system | Tailwind, `class-variance-authority` and `cn()` |
| `moment` | Mutable, large and in maintenance mode | `date-fns` |
| Importing Prisma, its adapter or `bcryptjs` in `auth.config.ts` | The Edge build fails with "module not found in edge runtime" | Keep them in `auth.ts` |
| A request interceptor in a file Next.js doesn't load | Looks like a guard and never runs | The file name and location in [`templates/middleware.md`](templates/middleware.md) |
| A page that checks an environment variable or calls `notFound()` before it reads `headers()` or `cookies()` | Next builds it once as a static page, so the answer from the build (often a 404) is served forever. The build output marks it `○` | `export const dynamic = "force-dynamic"` in the layout of the protected area, and check that the build lists its pages as `ƒ` |
| An outside API with a small daily limit fetched in pages that `revalidatePath` refreshes | Each publish makes the fetches stale, so the limit is gone within a day and the pages lose the data | The cheapest endpoint (YouTube: `playlistItems` of the uploads list, not `search`, which allows 100 a day), or a stored copy |
| `$queryRaw` with string concatenation | SQL injection | The tagged template form |
| Long-running work in a Route Handler | Tied to one request | A queue the user chooses |
| Many custom Tailwind tokens | Design-system debt | Extend only for brand colors, fonts and shared semantic tokens |
| PM2 or `ecosystem.config.js` | Unused on managed or container hosting | Only when the user asks for VM hosting |
