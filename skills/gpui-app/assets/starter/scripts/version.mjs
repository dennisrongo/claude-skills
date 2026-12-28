// The next version, in every file that names it.
//   npm run version -- 1.2.0
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { NAME, root, SLUG, VERSION } from "./names.mjs";

const next = process.argv[2];
if (!/^\d+\.\d+\.\d+$/.test(next ?? "")) {
  console.error(`Which version? For example: npm run version -- 1.2.0 (now it is ${VERSION})`);
  process.exit(1);
}
const change = (file, pattern) => {
  const at = path.join(root, file);
  const text = readFileSync(at, "utf8");
  if (!pattern.test(text)) throw new Error(`${file} has no version`);
  writeFileSync(at, text.replace(pattern, (all, before) => `${before}${next}"`));
};
change("package.json", /("version": ")[^"]+"/);
change("src-tauri/tauri.conf.json", /("version": ")[^"]+"/);
change("src-tauri/Cargo.toml", /^(version = ")[^"]+"/m);
change("src-tauri/Cargo.lock", new RegExp(`(name = "${SLUG}"\\r?\\nversion = ")[^"]+"`));
if (existsSync(path.join(root, "package-lock.json"))) change("package-lock.json", /("version": ")[^"]+"/);
const notes = path.join(root, `releases/${next}.md`);
if (!existsSync(notes)) writeFileSync(notes, `# ${NAME} ${next}\n\nOne sentence about this version.\n\n## New\n- **What it is**: what someone can do with it.\n`);
console.log(`${VERSION} → ${next}. What people read about it is in releases/${next}.md`);
