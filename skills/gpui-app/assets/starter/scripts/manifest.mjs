// The list that installed apps ask for (latest.json), made from the update files that are there. A file counts only if its
// signature was made for this very version, because the apps refuse anything else.
const KINDS = [
  { system: "Windows", platform: "windows-x86_64", file: (name, version) => `${name}_${version}_x64-setup.exe` },
  { system: "macOS", platform: "darwin-aarch64", file: (name, version) => `${name}_${version}_aarch64.app.tar.gz` },
  { system: "Linux", platform: "linux-x86_64-deb", file: (name, version) => `${name}_${version}_amd64.deb` },
];
/** Without spaces, so an address with it needs no signs in their place. */
export const fileFor = (platform, name, version) => KINDS.find((k) => k.platform === platform).file(name.replaceAll(" ", ""), version);

const signedFor = (signature) => /\tversion:(\S+)/.exec(Buffer.from(signature, "base64").toString())?.[1];

/** `signatures`: the text of every .sig file by the name of the file it belongs to. */
export function manifest({ name, version, notes, address, signatures, now = new Date() }) {
  const platforms = {};
  const missing = [];
  for (const { system, platform } of KINDS) {
    const file = fileFor(platform, name, version);
    const signature = signatures[file]?.trim();
    if (!signature) {
      missing.push(system);
      continue;
    }
    const signed = signedFor(signature);
    if (signed !== version) throw new Error(`The signature of ${file} was made for ${signed ?? "no version"}, not ${version}. Build it again.`);
    platforms[platform] = { url: `${address}/${version}/${file}`, signature };
  }
  return { missing, list: { version, notes, pub_date: now.toISOString(), platforms } };
}

/** Texts in a program that name a folder of the computer it was built on. */
export function localPaths(bytes, folders) {
  const text = bytes.toString("latin1").replaceAll("\\", "/").toLowerCase();
  // With what comes after it, or "/root" is found in "notifications/roots". A name that short also turns up between two
  // words of the program, so of such a folder only the hidden folders count (.cargo, .rustup).
  const plain = (it) => it.replaceAll("\\", "/").replace(/\/$/, "").toLowerCase();
  const wanted = new Set(folders.filter(Boolean).map(plain).map((it) => (/^\/[^/]*$/.test(it) ? `${it}/.` : `${it}/`)));
  return [...wanted].flatMap((folder) => {
    const at = text.indexOf(folder);
    return at < 0 ? [] : [text.slice(at, at + 160).split(/[^\x20-\x7e]/)[0]];
  });
}

/** Microsoft's C++ files that a Windows program needs from the computer it runs on. */
export const cppFiles = (bytes) => [...new Set(bytes.toString("latin1").match(/(VCRUNTIME|MSVCP)140\w*\.dll/gi) ?? [])];

/** The newest version of Linux's C library that a program asks for, as "2.39". A system with an older one doesn't start it. */
export function newestGlibc(bytes) {
  const minors = [...bytes.toString("latin1").matchAll(/GLIBC_2\.(\d+)/g)].map((it) => Number(it[1]));
  return minors.length ? `2.${Math.max(...minors)}` : undefined;
}
