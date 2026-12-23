# Session state (NextAuth, no auth slice)

## Where session state lives

| Need | Source |
|------|--------|
| "Is the user signed in?" (client) | `useSession()` from `next-auth/react` |
| User id, email, role (client) | `useSession().data.user` |
| Server-side session inside a Route Handler | `await auth()` (or `requireSession()`) |
| Sign-in trigger | `signIn('credentials', { email, password, redirect: false })` from `next-auth/react` |
| Sign-out trigger | `signOut({ callbackUrl: '/auth/login', redirect: true })` |
| Auth gate at the network boundary | `middleware.ts` |

## Sign-in (Credentials provider)

```tsx
// src/app/(public)/auth/login/_components/LoginForm.tsx
'use client';

import { signIn } from 'next-auth/react';
import { useRouter, useSearchParams } from 'next/navigation';

// inside onSubmit:
const res = await signIn('credentials', { email, password, redirect: false });
if (res?.error) {
  // surface "Invalid email or password." — don't leak which field was wrong
  return;
}
router.replace(searchParams.get('returnTo') ?? '/app/dashboard');
router.refresh();
```

## Sign-out

```tsx
'use client';
import { signOut } from 'next-auth/react';

<Button onClick={() => signOut({ callbackUrl: '/auth/login', redirect: true })}>
  Sign out
</Button>
```

To clear cached queries at once on a user's click, dispatch `signOutEvent` first. On a 401 the base query already does this (see [`api-base.md`](api-base.md)).

```tsx
import { useDispatch } from 'react-redux';
import { signOutEvent } from '@/redux/store';

const dispatch = useDispatch();
const onSignOut = () => {
  dispatch(signOutEvent);
  void signOut({ callbackUrl: '/auth/login', redirect: true });
};
```

## Module augmentation — `src/types/next-auth.d.ts`

```ts
import 'next-auth';
import 'next-auth/jwt';

declare module 'next-auth' {
  interface Session {
    user: {
      id: string;
      email: string;
      name?: string | null;
      image?: string | null;
      role?: string;
    };
  }

  interface User {
    id: string;
    role?: string;
  }
}

declare module 'next-auth/jwt' {
  interface JWT {
    id: string;
    role?: string;
  }
}
```
