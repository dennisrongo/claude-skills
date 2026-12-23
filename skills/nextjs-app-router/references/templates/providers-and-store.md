# Providers, store, typed hooks

## `src/redux/providers.tsx` (CLIENT)

```tsx
'use client';

import { SessionProvider } from 'next-auth/react';
import { Provider } from 'react-redux';
import { AppProgressBar as ProgressBar } from 'next-nprogress-bar';
import { Toaster } from '@/components/ui/toaster';
import { store } from './store';

export function Providers({ children }: { children: React.ReactNode }) {
  return (
    <SessionProvider>
      <Provider store={store}>
        {children}
        <Toaster />
        <ProgressBar
          height="3px"
          color="hsl(var(--primary))"
          shallowRouting
          disableSameURL
          options={{ showSpinner: false }}
        />
      </Provider>
    </SessionProvider>
  );
}
```

## `src/redux/store.ts`

```ts
import { combineReducers, configureStore, type Action } from '@reduxjs/toolkit';
import { api } from './api/api';

const combinedReducer = combineReducers({
  [api.reducerPath]: api.reducer,
  // Add additional slices here ONLY for genuinely shared async/global state.
  // Auth/session is NOT a slice — it lives in NextAuth's SessionProvider.
});

type CombinedState = ReturnType<typeof combinedReducer>;

const SIGN_OUT = '__signout__' as const;

export const signOutEvent = { type: SIGN_OUT } as const;

const rootReducer = (state: CombinedState | undefined, action: Action): CombinedState => {
  // Wipe the entire store when the app dispatches signOutEvent (called from the
  // baseQuery 401 handler before invoking next-auth's signOut).
  if (action.type === SIGN_OUT) {
    return combinedReducer(undefined, action);
  }
  return combinedReducer(state, action);
};

export const store = configureStore({
  reducer: rootReducer,
  middleware: (getDefaultMiddleware) =>
    getDefaultMiddleware({
      // Keep serializableCheck ON. If a specific value is genuinely non-serializable,
      // add { ignoredPaths: ['...'] } here with a comment explaining why.
    }).concat(api.middleware),
});

export type RootState = ReturnType<typeof store.getState>;
export type AppDispatch = typeof store.dispatch;
```

## `src/redux/hooks.ts`

```ts
import { useDispatch, useSelector, type TypedUseSelectorHook } from 'react-redux';
import type { AppDispatch, RootState } from './store';

export const useAppDispatch: () => AppDispatch = useDispatch;
export const useAppSelector: TypedUseSelectorHook<RootState> = useSelector;
```

If a slice ever needs session data, read `useSession()` in the component and pass it in the action payload.
