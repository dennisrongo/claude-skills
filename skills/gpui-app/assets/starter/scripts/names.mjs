// What the app is called and where its parts are, for every other script. The names come from the app itself.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";

export const root = path.join(import.meta.dirname, "..");
export const rust = path.join(root, "src-tauri");
export const read = (file) => readFileSync(path.join(root, file), "utf8");
export const config = JSON.parse(read("src-tauri/tauri.conf.json"));
export const { productName: NAME, identifier: ID, version: VERSION } = config;
export const SLUG = /^name = "(.+)"/m.exec(read("src-tauri/Cargo.toml"))[1];
/** What the variables for checks start with. */
export const ENV = /DATA: &str = "(\w+)_DATA"/.exec(read("src-tauri/src/names.rs"))[1];
/** Installed apps ask here for new versions for as long as they exist. */
export const ADDRESS = JSON.parse(read("package.json")).updates;

export const target = path.resolve(process.env.CARGO_TARGET_DIR ?? path.join(rust, "target"));
export const binary = (name = SLUG) => (process.platform === "win32" ? `${name}.exe` : name);
export const run = (command, args, options) => execFileSync(command, args, { stdio: "inherit", ...options });
/** The command line of Tauri. Of Tauri itself nothing is in the app; it only makes the icons, installers and signatures. */
export const tauri = (args, options) => run(process.execPath, [path.join(root, "node_modules/@tauri-apps/cli/tauri.js"), ...args], { cwd: root, ...options });
