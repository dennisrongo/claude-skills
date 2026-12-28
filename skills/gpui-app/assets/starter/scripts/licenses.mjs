// Writes src-tauri/assets/licenses.json, which the About page lists: every Rust crate, font and icon that ends up in the app,
// on any system. Run it after changing dependencies: npm run licenses
import { execFile } from "node:child_process";
import { writeFileSync } from "node:fs";
import path from "node:path";
import { promisify } from "node:util";
import { rust } from "./names.mjs";

const run = promisify(execFile);
const page = (url, other) => {
  const clean = (url ?? "").replace(/^git\+/, "").replace(/^http:/, "https:").replace(/\.git$/, "").replace(/\/$/, "");
  return clean.startsWith("https://") ? clean : other;
};

async function components() {
  const entries = new Map();
  const add = (e) => entries.set(`${e.name}@${e.version}`, e);
  await Promise.all(["x86_64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-unknown-linux-gnu"].map(async (platform) => {
    const args = ["metadata", "--format-version", "1", "--locked", "--filter-platform", platform, "--manifest-path", path.join(rust, "Cargo.toml")];
    const { packages, resolve } = JSON.parse((await run("cargo", args, { maxBuffer: 256 * 1024 * 1024 })).stdout);
    const nodes = new Map(resolve.nodes.map((n) => [n.id, n]));
    const shipped = new Set();
    const walk = (id) => {
      if (shipped.has(id)) return;
      shipped.add(id);
      // Build and test dependencies have a kind; what ends up in the program has none.
      for (const dep of nodes.get(id).deps) if (dep.dep_kinds.some((k) => k.kind === null)) walk(dep.pkg);
    };
    walk(resolve.root);
    shipped.delete(resolve.root);
    for (const p of packages) {
      if (shipped.has(p.id)) add({ name: p.name, version: p.version, license: p.license ?? "See project page", url: page(p.repository ?? p.homepage, `https://crates.io/crates/${p.name}`) });
    }
  }));

  // Files of others that are in the app without being a crate: src-tauri/assets.
  add({ name: "geist", version: "1.0", license: "OFL-1.1", url: "https://github.com/vercel/geist-font" });
  add({ name: "lucide", version: "1.96.0", license: "ISC", url: "https://github.com/lucide-icons/lucide" });

  return [...entries.values()].sort((a, b) => a.name.localeCompare(b.name, "en") || a.version.localeCompare(b.version, "en"));
}

const list = await components();
writeFileSync(path.join(rust, "assets/licenses.json"), `[\n${list.map((e) => JSON.stringify(e)).join(",\n")}\n]\n`);
console.log(`${list.length} components`);
