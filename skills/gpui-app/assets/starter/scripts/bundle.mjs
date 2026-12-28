// macOS ends a program outside of a bundle at its start, because only a bundle may show notifications.
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import { ID, NAME, rust } from "./names.mjs";

/** Puts a program that was just built in a bundle of its own in `folder`, and answers with the program in there. On other systems it stays where it is. */
export function bundled(program, folder = path.dirname(program)) {
  if (process.platform !== "darwin" || !existsSync(program)) return program;
  const inside = path.join(folder, `${NAME}.app/Contents`);
  const own = path.join(inside, "MacOS", path.basename(program));
  mkdirSync(path.dirname(own), { recursive: true });
  const more = Object.entries({ CFBundleExecutable: path.basename(program), CFBundleName: NAME, CFBundlePackageType: "APPL" }).map(([key, value]) => `    <key>${key}</key>\n    <string>${value}</string>\n`).join("");
  // Not the identifier of the installed one, or the system would mix them up.
  const plist = readFileSync(path.join(rust, "Info.plist"), "utf8").replace(`<string>${ID}</string>`, `<string>${ID}.trial</string>`);
  writeFileSync(path.join(inside, "Info.plist"), plist.replace(/<\/dict>\s*<\/plist>/, `${more}</dict>\n</plist>`));
  // A new file, because the system remembers the signature of the old one.
  rmSync(own, { force: true });
  cpSync(program, own);
  return own;
}
