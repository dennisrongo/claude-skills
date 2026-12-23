# Base RTK Query API and tag-types

## `src/redux/api/tags.ts`

```ts
// Single source of truth for cache tags. Every domain adds to this union.
export const TAG_TYPES = [
  // Add domain tags here as features are added, e.g. 'Customers', 'Customer', 'Invoices', 'Invoice'.
] as const;

export type TagType = (typeof TAG_TYPES)[number];
```

## `src/redux/api/api.ts`

```ts
import {
  createApi,
  fetchBaseQuery,
  type BaseQueryFn,
  type FetchArgs,
  type FetchBaseQueryError,
} from '@reduxjs/toolkit/query/react';
import { signOut } from 'next-auth/react';
import { TAG_TYPES } from './tags';
import { signOutEvent } from '../store';

const rawBaseQuery = fetchBaseQuery({
  baseUrl: '/api',
  // Same-origin — the NextAuth session cookie rides along automatically.
  credentials: 'include',
});

export const baseQueryWithAuth: BaseQueryFn<
  string | FetchArgs,
  unknown,
  FetchBaseQueryError
> = async (args, api, extraOptions) => {
  const result = await rawBaseQuery(args, api, extraOptions);

  if (result.error?.status === 401) {
    // Wipe Redux state first, then let NextAuth clear the cookie and redirect.
    api.dispatch(signOutEvent);
    void signOut({ callbackUrl: '/auth/login', redirect: true });
  }

  return result;
};

export const api = createApi({
  reducerPath: 'api',
  baseQuery: baseQueryWithAuth,
  tagTypes: TAG_TYPES,
  endpoints: () => ({}),
});
```

`signOutEvent` resets Redux state through the root reducer before NextAuth clears the cookie. There is no `Authorization` header, because the session is an `httpOnly` cookie. Domains add their tags to `TAG_TYPES`, not here.
