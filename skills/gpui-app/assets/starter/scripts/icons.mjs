// Makes every icon from src-tauri/icons/source.png (1024 by 1024). The one for the menu bar of a Mac is a file of its own:
// tray-template.png, black on nothing, which macOS colours itself.
import { readdirSync, rmSync } from "node:fs";
import path from "node:path";
import { rust, tauri } from "./names.mjs";

const icons = path.join(rust, "icons");
tauri(["icon", path.join(icons, "source.png"), "--output", icons]);
// For phones and the store of Microsoft, where the app is not.
for (const other of readdirSync(icons).filter((f) => /^(android|ios|Square.+|StoreLogo.+|64x64.+)$/.test(f))) rmSync(path.join(icons, other), { recursive: true, force: true });
