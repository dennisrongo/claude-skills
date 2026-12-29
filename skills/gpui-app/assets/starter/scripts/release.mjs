// Builds this computer's installer and update file, and the list that installed apps ask for.
//   npm run release            on Windows, on a Mac with Apple silicon and on Linux, once each
//   npm run release -- list    after copying the files of the other computers into release/<version>/
// Nothing is uploaded. What is in release/ has to answer at "updates" in package.json, latest.json as the last file.
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import path from "node:path";
import { cppFiles, fileFor, localPaths, manifest, newestGlibc } from "./manifest.mjs";
import { ADDRESS, binary, config, ENV, ID, NAME, read, root, run, rust, SLUG, target, tauri, VERSION } from "./names.mjs";

const stop = (problems) => {
  console.error(`Not released:\n${problems.map((p) => `- ${p}`).join("\n")}`);
  process.exit(1);
};

const out = path.join(root, "release", VERSION);
const notes = `releases/${VERSION}.md`;
const [platform, bundles] = {
  "win32-x64": ["windows-x86_64", "nsis"],
  "darwin-arm64": ["darwin-aarch64", "app,dmg"],
  "linux-x64": ["linux-x86_64-deb", "deb"],
}[`${process.platform}-${process.arch}`] ?? stop(["this computer cannot build a version people can update to"]);
const mac = platform === "darwin-aarch64" && { identity: process.env.APPLE_SIGNING_IDENTITY, profile: process.env.APPLE_KEYCHAIN_PROFILE };
const key = process.env[`${ENV}_UPDATER_KEY`] ?? path.join(homedir(), ".tauri", `${SLUG}-updater.key`);
const signing = { ...process.env, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? "" };

function check() {
  const problems = [];
  const others = { "package.json": JSON.parse(read("package.json")).version, "Cargo.toml": /^version = "(.+)"/m.exec(read("src-tauri/Cargo.toml"))[1] };
  for (const [file, other] of Object.entries(others)) if (other !== VERSION) problems.push(`${file} says ${other}, tauri.conf.json says ${VERSION}`);
  if (/example\.(com|invalid)/.test(ADDRESS + ID)) problems.push(`"updates" in package.json or the identifier is still an example. After the first release neither can ever change`);
  if (!existsSync(path.join(root, notes))) problems.push(`${notes} is missing. People read it before they update`);
  const { pubkey } = config.plugins.updater;
  if (!existsSync(key)) problems.push(`the update key is missing: ${key}. Installed apps accept only updates signed with it. A new app gets one with: npx tauri signer generate -w "${key}"`);
  else if (readFileSync(`${key}.pub`, "utf8").trim() !== pubkey) problems.push(`the app trusts another key than ${key}. Put the text of ${key}.pub into tauri.conf.json, but never after the first release`);
  if (mac && !process.env.WITHOUT_APPLE && (!mac.identity || !mac.profile)) problems.push("APPLE_SIGNING_IDENTITY and APPLE_KEYCHAIN_PROFILE are not set, so Macs would refuse the app");
  if (problems.length) stop(problems);
  // The names, the terms and the notes are looked at there too.
  if (!process.argv.includes("--tested")) run("cargo", ["test"], { cwd: rust });
}

/** Tauri asks for its web view in every package. The app has none, so nobody has to install a browser for it. */
function withoutWebView(deb) {
  const work = mkdtempSync(path.join(tmpdir(), "deb-"));
  try {
    const inside = path.join(work, "package");
    run("dpkg-deb", ["-R", deb, inside]);
    const control = path.join(inside, "DEBIAN/control");
    const text = readFileSync(control, "utf8").replace(/^Depends:.*$/m, (line) => `Depends: ${line.slice(8).split(",").map((d) => d.trim()).filter((d) => !/^lib(webkit2gtk|gtk-3)/.test(d)).join(", ")}`);
    if (/webkit|gtk/.test(text)) throw new Error("the package still asks for a web view");
    writeFileSync(control, text);
    run("dpkg-deb", ["--root-owner-group", "--build", inside, deb], { stdio: ["ignore", "ignore", "inherit"] });
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

const sign = (file) => tauri(["signer", "sign", "--app-version", VERSION, "--private-key-path", key, file], { env: signing });

function build() {
  const temp = mkdtempSync(path.join(tmpdir(), "release-"));
  const extra = path.join(temp, "release.json");
  writeFileSync(extra, JSON.stringify({ bundle: { createUpdaterArtifacts: true } }));
  const made = path.join(target, "release/bundle");
  // Files of an earlier build would look like files of this one.
  for (const kind of ["nsis", "dmg", "macos", "deb"]) rmSync(path.join(made, kind), { recursive: true, force: true });
  try {
    // A new Windows lacks Microsoft's C++ files, and an app that needs them doesn't open there. So they go into the program.
    // On a Mac, C and Swift parts would otherwise be made for the macOS of this computer.
    const flags = {
      "windows-x86_64": { RUSTFLAGS: `${process.env.RUSTFLAGS ?? ""} -Ctarget-feature=+crt-static`.trim() },
      "darwin-aarch64": { MACOSX_DEPLOYMENT_TARGET: config.bundle.macOS.minimumSystemVersion },
    }[platform];
    // Without an address the app never looks for updates.
    run("cargo", ["build", "--release", "--locked"], { cwd: rust, env: { ...process.env, ...flags, [`${ENV}_UPDATES_ADDRESS`]: `${ADDRESS}/latest.json` } });
    const program = path.join(target, "release", binary());
    const bytes = readFileSync(program);
    const needs = cppFiles(bytes);
    if (needs.length) stop([`${program} needs ${needs.join(", ")}, which a new Windows doesn't have`]);
    if (platform === "linux-x86_64-deb") console.log(`This package opens on systems with glibc ${newestGlibc(bytes)} or newer (Ubuntu 22.04 has 2.35, Debian 12 2.36, Ubuntu 24.04 2.39). For older ones, build on an older system.`);
    const found = localPaths(bytes, [homedir(), root, target, process.env.CARGO_HOME]);
    if (found.length) stop([`${program} names folders of this computer: ${found.join(", ")}`]);
    tauri(["bundle", "--ci", "--bundles", bundles, "--config", extra], { env: { ...signing, CARGO_TARGET_DIR: target, TAURI_SIGNING_PRIVATE_KEY: key } });
    collect(made);
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

function collect(made) {
  mkdirSync(out, { recursive: true });
  const file = path.join(out, fileFor(platform, NAME, VERSION));
  const the = (folder, end) => path.join(made, folder, readdirSync(path.join(made, folder)).find((f) => f.endsWith(end)) ?? stop([`there is no ${end} in ${folder}`]));
  if (platform === "darwin-aarch64") {
    const image = the("dmg", ".dmg");
    if (!process.env.WITHOUT_APPLE) approve(the("macos", ".app"), image);
    copyFileSync(image, file.replace(/\.app\.tar\.gz$/, ".dmg"));
    copyFileSync(the("macos", ".app.tar.gz"), file);
  } else {
    const installer = platform === "windows-x86_64" ? the("nsis", "-setup.exe") : the("deb", ".deb");
    if (platform === "linux-x86_64-deb") withoutWebView(installer);
    copyFileSync(installer, file);
  }
  // Only now is the file what people get.
  sign(file);
}

/** Apple looks at the disk image and with it at the app inside. The update file was packed before that, so it is packed again. */
function approve(app, image) {
  run("xcrun", ["notarytool", "submit", image, "--keychain-profile", mac.profile, "--wait"]);
  for (const file of [app, image]) run("xcrun", ["stapler", "staple", file]);
  run("tar", ["czf", `${path.basename(app)}.tar.gz`, path.basename(app)], { cwd: path.dirname(app), env: { ...process.env, COPYFILE_DISABLE: "1" } });
}

function list() {
  const signatures = Object.fromEntries(readdirSync(out).filter((f) => f.endsWith(".sig") && existsSync(path.join(out, f.slice(0, -4)))).map((f) => [f.slice(0, -4), readFileSync(path.join(out, f), "utf8")]));
  const made = manifest({ name: NAME, version: VERSION, notes: read(notes), address: ADDRESS, signatures });
  writeFileSync(path.join(root, "release/latest.json"), JSON.stringify(made.list, null, 2));
  console.log(`\n${NAME} ${VERSION} is in ${path.join(root, "release")}`);
  if (made.missing.length) console.log(`Still missing: ${made.missing.join(" and ")}. Until they are in the list, those apps hear nothing of ${VERSION}.`);
}

if (!process.argv.includes("list")) {
  check();
  build();
}
list();
