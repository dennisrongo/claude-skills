// Builds the app and opens it beside an installed one, with data of its own that stays for the next time.
//   npm run dev                  until Ctrl+C
//   npm run dev -- --settings    arguments go to the app
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import path from "node:path";
import { bundled } from "./bundle.mjs";
import { binary, ENV, run, rust, target } from "./names.mjs";

const folder = path.join(target, "dev");
const data = path.join(folder, "data");
run("cargo", ["build"], { cwd: rust });
mkdirSync(data, { recursive: true });
let program = path.join(folder, binary());
try {
  // From its own place, so that it can stay open during the next build.
  copyFileSync(path.join(target, "debug", binary()), program);
  program = bundled(program);
} catch (e) {
  console.error(`The last copy is still open (${e.code}). Quit it in its tray menu first.`);
  process.exit(1);
}
console.log(`Its data is in ${data}`);
process.exitCode = spawnSync(program, process.argv.slice(2), { stdio: "inherit", env: { ...process.env, [`${ENV}_DATA`]: data, [`${ENV}_COPY`]: "dev" } }).status ?? 1;
