import assert from "node:assert/strict";
import { test } from "node:test";
import { cppFiles, fileFor, localPaths, manifest, newestGlibc } from "./manifest.mjs";

const signature = (version) => Buffer.from(`untrusted comment: a\nb\ntrusted comment: timestamp:1\tfile:x\tversion:${version}\nc`).toString("base64");
const made = (signatures) => manifest({ name: "My App", version: "1.2.0", notes: "New", address: "https://example.invalid/app", signatures });

test("the list has what is there and says what is not", () => {
  const { list, missing } = made({ [fileFor("windows-x86_64", "My App", "1.2.0")]: signature("1.2.0") });
  assert.deepEqual(missing, ["macOS", "Linux"]);
  assert.equal(list.platforms["windows-x86_64"].url, "https://example.invalid/app/1.2.0/MyApp_1.2.0_x64-setup.exe");
});

test("a file that was signed for another version stops the release", () => {
  assert.throws(() => made({ [fileFor("linux-x86_64-deb", "My App", "1.2.0")]: signature("1.1.0") }), /made for 1\.1\.0/);
});

test("folders of the build computer are found in a program", () => {
  const program = Buffer.from("\0\x01C:\\Users\\someone\\app\\src\\main.rs\0 notifications/roots \0");
  assert.deepEqual(localPaths(program, ["C:\\Users\\someone"]), ["c:/users/someone/app/src/main.rs"]);
  assert.deepEqual(localPaths(program, ["/root", "/home/other", undefined]), []);
  const asRoot = Buffer.from("/accessible/root/org/a11y\0/root/.cargo/registry/a.rs\0");
  assert.deepEqual(localPaths(asRoot, ["/root"]), ["/root/.cargo/registry/a.rs"]);
  assert.deepEqual(localPaths(asRoot.subarray(0, 25), ["/root"]), []);
});

test("a Windows program that needs Microsoft's C++ files is found", () => {
  assert.deepEqual(cppFiles(Buffer.from("KERNEL32.dll\0VCRUNTIME140.dll\0VCRUNTIME140_1.dll\0VCRUNTIME140.dll\0")), ["VCRUNTIME140.dll", "VCRUNTIME140_1.dll"]);
  assert.deepEqual(cppFiles(Buffer.from("KERNEL32.dll\0ucrtbase.dll\0")), []);
});

test("the oldest Linux for a program is read from it", () => {
  assert.equal(newestGlibc(Buffer.from("GLIBC_2.9\0GLIBC_2.39\0GLIBC_2.4\0")), "2.39");
  assert.equal(newestGlibc(Buffer.from("GLIBC_PRIVATE\0")), undefined);
});
