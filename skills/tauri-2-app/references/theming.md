# Theming a Tauri 2 app (Tailwind v4, light + dark, multiple windows)

Use this when the app needs a polished look that follows the OS light/dark mode, or when one window (an overlay, HUD or prompter) must keep a fixed theme.

## Tailwind v4 setup

- Install `tailwindcss` and `@tailwindcss/vite`, and add `tailwindcss()` to the Vite plugins. v4 needs no `tailwind.config.js`, `postcss.config.js` or `autoprefixer`. Those are v3 leftovers.
- `src/styles.css` starts with `@import "tailwindcss";`.

## Tokens: CSS variables, mapped once

Put every colour in an app-prefixed CSS variable: light values on `:root`, dark values on `.dark`. Then map the variables to Tailwind once with `@theme inline`, so `bg-surface` and `text-fg2` switch with the class and need no `dark:` variants:

```css
@import "tailwindcss";
@custom-variant dark (&:where(.dark, .dark *));

:root { --app-canvas: #f6f6f4; --app-surface: #fff; --app-fg: #1c1c1e; --app-fg2: #5f5f66;
        --app-line: rgba(0,0,0,.08); --app-accent: #d63c43; --app-on-accent: #fff; color-scheme: light; }
.dark { --app-canvas: #1f1f22; --app-surface: #28282c; --app-fg: #f2f2f4; --app-fg2: #a8a8b0;
        --app-line: rgba(255,255,255,.08); --app-accent: #ff6369; --app-on-accent: #2a080b; color-scheme: dark; }

@theme inline {
  --color-canvas: var(--app-canvas);   --color-surface: var(--app-surface);
  --color-fg: var(--app-fg);           --color-fg2: var(--app-fg2);
  --color-line: var(--app-line);       --color-accent: var(--app-accent);
  --color-on-accent: var(--app-on-accent);
  --radius-btn: 6px;  --radius-card: 10px;  --radius-modal: 14px;
  --text-body: 13px;  --text-body--line-height: 18px;
  --text-card: 15px;  --text-card--line-height: 20px;  --text-card--font-weight: 600;
}
```

- Use `inline`. Without it, utilities point at `--color-*`, which is resolved where it's declared (`:root`). A `.dark` scope anywhere below the root then never reaches them.
- Name the scale after its role (`text-body`, `text-helper`, `rounded-card`), not its size, so screens can't drift to one-off `text-sm`/`rounded-lg` values.
- In dark mode, the accent usually needs a lighter tint and a dark `on-accent` text colour for contrast. Don't reuse the light pair.
- After converting, grep for leftovers outside any deliberately fixed-theme window: `grep -rnE "white/|black/|emerald|amber|red-[0-9]|text-(sm|xs|lg)\b|rounded-(lg|xl)\b" src --include=*.tsx`

## Element resets go in `@layer base`, or they beat every utility

Tailwind v4 emits its utilities inside `@layer utilities`, and **an unlayered rule beats any layered rule**, whatever its specificity. A harmless-looking reset like this:

```css
button, input, select, textarea { font: inherit; color: inherit; }   /* unlayered: WRONG */
```

silently overrides `text-on-accent`, `text-fg2`, `text-err`, `text-helper` and `font-mono` on every button and input. Nothing errors, so you only notice in a screenshot that the primary button text is the wrong colour. Wrap `html`/`body`/element resets in `@layer base { … }`, and component classes (`.field`, `.kbd`) in `@layer components { … }`. Leave a rule unlayered only when it must win, such as the `:focus-visible` ring.

When you move resets into a layer, re-check every screen: classes the reset used to mask (here, a forgotten `font-mono` on the editor textarea) suddenly take effect.

The flip side: the unlayered `:focus-visible { box-shadow: … }` ring also beats `focus-visible:shadow-none` on elements that must not show it (a full-height editor textarea, a scroll container that takes focus), and you get a coloured frame around the whole editor. Use Tailwind's important modifier there: `focus-visible:shadow-none!`.

Verify with the computed style, not by eye: `getComputedStyle(button).color` must match the token.

## Bundled fonts

A desktop app shouldn't depend on system fonts or a font CDN. Segoe UI and SF look different, and a CDN breaks offline. Bundle the fonts as npm packages so Vite copies the `woff2` files into `dist`:

- Use the `@fontsource-variable/*` packages, which are OFL-licensed: `inter`, `jetbrains-mono` and `source-serif-4` make a premium-looking set for UI, code and serif. Import the variable CSS once from a `fonts.ts` in `main.tsx`. For Inter and Source Serif 4, import `opsz.css` plus `opsz-italic.css`: the optical-size axis gives large text the tighter display cut and 13px UI text the roomier text cut, automatically. The family names carry a ` Variable` suffix (`"Inter Variable"`).
- Keep the stacks in one exported constant (`FONT_STACKS`), and mirror it in the `@theme` `--font-sans` / `--font-serif` / `--font-mono` tokens, with system fonts as the fallback.
- The full set of subsets is about 1.8 MB. Each window loads only the unicode ranges its text uses.
- **Re-measure when fonts load.** Anything that measures rendered text (scroll positions, word offsets, virtualized rows) may measure the fallback font first. Add a counter bumped by `document.fonts.ready` and `document.fonts` `loadingdone` to the layout key.
- Credit the fonts and the SIL Open Font License on the About page.
- Show a font picker's options in their own typeface. Give the segmented control's option type an optional `style` field.
- Check in the running app with `document.fonts.check('13px "Inter Variable"')`. A face that isn't used anywhere on the page yet reports `false` until something renders with it.

## Theme before first paint, per window

All windows load the same `index.html`, so pick the theme in an inline `<head>` script **before** React mounts. That avoids a white flash, and the script can read the Tauri window label:

```html
<script>
  (function () {
    var label = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.metadata.currentWindow.label;
    var root = document.documentElement;
    if (label === "overlay") root.classList.add("overlay-window", "dark");          // fixed theme
    else if (matchMedia("(prefers-color-scheme: dark)").matches) root.classList.add("dark");
  })();
</script>
```

Then keep following the OS in the window that should (`main.tsx`):

```ts
const q = matchMedia("(prefers-color-scheme: dark)");
const apply = () => document.documentElement.classList.toggle("dark", q.matches);
apply(); q.addEventListener("change", apply);
```

The transparent overlay must not get the canvas background: `html:not(.overlay-window) { background: var(--app-canvas); }`.

## Small layout traps

- **Don't put buttons inside a `<label>`.** A segmented control wrapped in a generic `<Field label>` component that renders `<label>` turns a click on the caption into a click on the first segment. Use a `<div>` with a caption span for button groups.
- **Settings pages that switch sections** shift sideways when one section scrolls and the next doesn't. Put `scrollbar-gutter: stable` (`[scrollbar-gutter:stable]`) on the scroll container.
- A dark app icon vanishes on a dark sidebar. Give it `dark:ring-1 dark:ring-line2`.

## See-through overlay windows

For a transparent window (`"transparent": true`, plus `macOSPrivateApi` on macOS) whose background alpha the user controls:

- Let the alpha go to 0. A floor like 10% looks arbitrary, and "only the words" is what people asking for transparency usually want.
- Keep text readable over any screen by driving a CSS variable from the alpha. For example `--legibility = clamp((0.85 - alpha) / 0.6, 0, 1)`, set inline on the root, then scale a stacked dark `text-shadow` (1-2px outlines plus a soft 14px glow) by it. Raise dim secondary text and give chips a dark backing with the same variable. On a solid background everything looks exactly as before.
- Give the hover toolbar its own near-solid background, because it sits on whatever is behind the window.
- Put the control where the user is looking: a slider on the overlay's hover bar and keys (`[` / `]`), not only in Settings. Add an MCP or IPC setter if agents drive the app.

**Test legibility without capturing the real desktop**, which is often hidden from capture anyway when content protection is on. Over CDP, prepend a `position:fixed; inset:0; z-index:-1` element to the overlay's `<body>` that mimics a busy screen (light code editor, then dark), screenshot the overlay webview at 0% and around 25%, then remove it. Light backgrounds are the worst case for white prompter text.

## Verifying both themes

Drive the real app over CDP (see [`updater-and-e2e.md`](updater-and-e2e.md)). Toggle `document.documentElement.classList` between `dark` and light, screenshot each screen in both, and pick the window by its Tauri label (`window.__TAURI_INTERNALS__.metadata.currentWindow.label`) so overlay windows can be captured too. Skip screens that show secrets, such as access tokens.
