#!/usr/bin/env node
// Makes a new GPUI app from ../assets/starter.
//   node new-app.mjs --to <folder> --name "My App" --identifier com.example.my-app --company "Example Ltd" \
//     --description "What it does, in one sentence." --website https://example.com \
//     [--slug my-app] [--scheme myapp] [--accent 3b82f6] [--updates https://example.com/updates/my-app]
// It only writes files into a folder that is new or empty. Nothing is installed and nothing is sent anywhere.
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, renameSync, writeFileSync } from "node:fs";
import path from "node:path";
import { parseArgs } from "node:util";
import { deflateSync } from "node:zlib";

const STARTER = path.join(import.meta.dirname, "../assets/starter");
const TEXT = /\.(rs|toml|json|mjs|md|txt|yml|rc|nsh|plist|ps1)$/;

/** The words that stand for `{{…}}` in the starter, or an error that says what is wrong with an answer. */
export function names(given, year = new Date().getFullYear()) {
  const wrong = [];
  const need = (key, ok, why) => {
    if (!ok) wrong.push(`--${key}: ${why}`);
  };
  const name = given.name?.trim() ?? "";
  const slug = given.slug ?? name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
  const scheme = given.scheme ?? slug.replaceAll("-", "");
  const website = given.website ?? "https://example.com";
  const accent = (given.accent ?? "3b82f6").replace(/^#/, "").toLowerCase();
  const words = {
    name, slug, scheme, website, accent,
    snake: slug.replaceAll("-", "_"), ENV: slug.replaceAll("-", "_").toUpperCase(),
    identifier: given.identifier ?? "", company: given.company?.trim() ?? "", description: given.description?.trim() ?? "",
    updates: (given.updates ?? `https://example.invalid/updates/${slug}`).replace(/\/$/, ""),
    year: String(year), pubkey: "",
  };
  // These go into Rust, JSON, XML, a Windows resource and an installer script, where such signs have a meaning.
  for (const key of ["name", "company", "description", "website", "updates"]) need(key, words[key] && !/["\\<>&$`{}\r\n]/.test(words[key]), `is needed, without any of " \\ < > & $ \` { }`);
  need("name", /^[\p{L}\p{N}][\p{L}\p{N} ._'-]*$/u.test(name) && !/[. ]$/.test(name), "is the name of files too, so it has only letters, digits, spaces and . _ ' -");
  need("slug", /^[a-z][a-z0-9-]*[a-z0-9]$/.test(slug), "has small letters, digits and hyphens, and starts with a letter");
  need("identifier", /^[a-z][a-z0-9-]*(\.[a-z0-9][a-z0-9-]*)+$/i.test(words.identifier) && !words.identifier.endsWith(".app"), 'is like com.example.my-app, and does not end in ".app"');
  need("scheme", /^[a-z][a-z0-9]+$/.test(scheme), "has small letters and digits");
  need("accent", /^[0-9a-f]{6}$/.test(accent), "is a colour like 3b82f6");
  need("website", /^https:\/\//.test(website), "starts with https://");
  need("updates", /^https:\/\//.test(words.updates), "starts with https://");
  if (wrong.length) throw new Error(wrong.join("\n"));
  return words;
}

export const fill = (text, words) => text.replace(/\{\{(\w+)\}\}/g, (all, word) => words[word] ?? all);

const CRC = Array.from({ length: 256 }, (_, n) => {
  for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1;
  return n >>> 0;
});
const crc = (bytes) => (bytes.reduce((c, b) => CRC[(c ^ b) & 255] ^ (c >>> 8), 0xffffffff) ^ 0xffffffff) >>> 0;

/** A square picture. `at(x, y)` answers with [red, green, blue, alpha]. */
export function png(size, at) {
  const rows = Buffer.alloc(size * (size * 4 + 1));
  for (let y = 0, i = 0; y < size; y++) {
    i++;
    for (let x = 0; x < size; x++) for (const part of at(x, y)) rows[i++] = part;
  }
  const chunk = (kind, data) => {
    const body = Buffer.concat([Buffer.from(kind), data]);
    const [length, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
    length.writeUInt32BE(data.length);
    sum.writeUInt32BE(crc(body));
    return Buffer.concat([length, body, sum]);
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(size, 0);
  head.writeUInt32BE(size, 4);
  head.set([8, 6], 8);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(rows)), chunk("IEND", Buffer.alloc(0))]);
}

/** How much of a pixel is inside a square with round corners, around the middle of the picture. */
const inside = (size, half, round) => (x, y) => {
  const far = (v) => Math.max(Math.abs(v + 0.5 - size / 2) - half + round, 0);
  return Math.min(Math.max(round - Math.hypot(far(x), far(y)) + 0.5, 0), 1);
};

/** An icon to begin with: a square with round corners in the app's colour, with a ring in it. */
function icons(folder, accent) {
  const colour = [0, 2, 4].map((at) => parseInt(accent.slice(at, at + 2), 16));
  const ring = (size, outer, inner) => {
    const [a, b] = [inside(size, outer, outer), inside(size, inner, inner)];
    return (x, y) => a(x, y) - b(x, y);
  };
  const [tile, mark] = [inside(1024, 412, 185), ring(1024, 215, 125)];
  writeFileSync(path.join(folder, "source.png"), png(1024, (x, y) => [...colour.map((c) => Math.round(c + (255 - c) * mark(x, y))), Math.round(255 * tile(x, y))]));
  const small = ring(44, 17, 10);
  writeFileSync(path.join(folder, "tray-template.png"), png(44, (x, y) => [0, 0, 0, Math.round(255 * small(x, y))]));
}

export function create(to, words) {
  const folder = path.resolve(to);
  if (existsSync(folder) && readdirSync(folder).some((f) => f !== ".git")) throw new Error(`${folder} is not empty`);
  mkdirSync(folder, { recursive: true });
  cpSync(STARTER, folder, { recursive: true });
  // npm leaves files with these names out of a package.
  for (const name of ["gitignore", "gitattributes"]) renameSync(path.join(folder, name), path.join(folder, `.${name}`));
  const files = readdirSync(folder, { recursive: true, withFileTypes: true }).filter((f) => f.isFile() && TEXT.test(f.name)).map((f) => path.join(f.parentPath, f.name));
  for (const file of files) {
    const text = readFileSync(file, "utf8");
    const filled = fill(text, words);
    if (filled !== text) writeFileSync(file, filled);
  }
  const drawn = path.join(folder, "src-tauri/icons");
  mkdirSync(drawn, { recursive: true });
  icons(drawn, words.accent);
  return folder;
}

// A skill folder is often a link to another one.
if (process.argv[1] && realpathSync(process.argv[1]) === realpathSync(import.meta.filename)) {
  try {
    const text = { type: "string" };
    const { values } = parseArgs({ options: { to: text, name: text, slug: text, identifier: text, company: text, description: text, website: text, scheme: text, accent: text, updates: text } });
    if (!values.to) throw new Error("--to: the folder of the new app is needed");
    const folder = create(values.to, names(values));
    console.log(`${values.name} is in ${folder}\nNext, in there: git init, npm install, npm run icons, cargo generate-lockfile --manifest-path src-tauri/Cargo.toml, npm run licenses, npm run dev`);
  } catch (e) {
    console.error(e.message);
    process.exit(1);
  }
}
