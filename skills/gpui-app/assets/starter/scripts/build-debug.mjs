// What the checks of the window drive.
import { run, rust } from "./names.mjs";

run("cargo", ["build", ...process.argv.slice(2)], { cwd: rust });
