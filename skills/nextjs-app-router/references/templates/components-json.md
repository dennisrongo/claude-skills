# `components.json` template (shadcn config)

```jsonc
{
  "$schema": "https://ui.shadcn.com/schema.json",
  "style": "default",
  "rsc": true,
  "tsx": true,
  "tailwind": {
    "config": "tailwind.config.ts",
    "css": "src/app/globals.css",
    "baseColor": "neutral",
    "cssVariables": true,
    "prefix": ""
  },
  "aliases": {
    "components": "@/components",
    "utils": "@/lib/utils",
    "ui": "@/components/ui",
    "lib": "@/lib",
    "hooks": "@/lib/hooks"
  }
}
```

Components the templates import (add others with `pnpm dlx shadcn@latest add <name>` when code needs them):

- `button`
- `input`
- `label`
- `form` (the RHF-aware wrapper)
- `dialog`
- `dropdown-menu`
- `select`
- `popover`
- `calendar` (only if forms need a date picker)
- `toast` + `toaster` + `use-toast`
- `card`
- `separator`
