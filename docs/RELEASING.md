# Releasing

[Back to the README](../README.md)

Releases are published to npm automatically by [`.github/workflows/publish.yml`](../.github/workflows/publish.yml) **when a GitHub Release is published**. The package ships with [npm provenance](https://docs.npmjs.com/generating-provenance-statements) — npm verifies it was built by this repo's Actions workflow.

## Cutting a release — step by step

Run these from a clean working tree on `main`, in this order.

1. **Commit and push your work first.** The release is cut from the tip of `main`; nothing uncommitted gets shipped.
   ```bash
   git status            # must be clean
   git push origin main
   ```
2. **Pick the bump.** Follow semver (pre-1.0: still treat new features as `minor`):
   - `patch` — bug fix in an existing skill, doc tweak, CLI fix.
   - `minor` — new skill, materially new behavior in an existing skill, new CLI flag.
   - `major` — removal or rename of a skill / CLI command, breaking change to install layout.
3. **Bump the version + create the tag.**
   ```bash
   npm version <patch|minor|major>
   # creates a "vX.Y.Z" commit and a matching git tag
   ```
4. **Push the bump commit and the tag together.**
   ```bash
   git push --follow-tags
   ```
5. **Create the GitHub Release** — this is the step that **triggers the npm publish workflow**.
   ```bash
   gh release create "v$(node -p "require('./package.json').version")" --generate-notes
   ```
6. **Watch the workflow run.**
   ```bash
   gh run watch           # interactive, exits when done
   # or
   gh run list --workflow=publish.yml --limit 1
   ```
7. **Verify the publish.** Once the run is green:
   ```bash
   npm view @dennisrongo/skills version    # should match the new tag
   npx @dennisrongo/skills@latest list     # smoke test
   ```

If the workflow fails, fix forward — don't reuse a published version number. npm rejects republishing the same version, so the next attempt needs a fresh bump.

## What the workflow does

`.github/workflows/publish.yml` runs on `release: published` and:

1. Checks out the tag.
2. Asserts `package.json` version matches the release tag (fails fast on mismatch).
3. Runs `npm test`.
4. Runs `npm publish --provenance --access public`.

Both invocation forms work after publish:

```bash
npx @dennisrongo/skills install                 # via npm (recommended)
npx github:dennisrongo/claude-skills install    # latest commit on main
```

## One-time setup (already done for this repo)

Keep this for reference if the package ever moves or gets forked:

1. Create an automation-scoped `NPM_TOKEN` at https://www.npmjs.com/settings/<user>/tokens (use a "Granular Access Token" or "Automation" token).
2. Add it to the repo as a secret: **Settings → Secrets and variables → Actions → New repository secret**, name `NPM_TOKEN`.
3. If you ever rename the package, confirm the new name is free: `npm view <name>`. The current scoped name `@dennisrongo/skills` lives under your npm user/org — `npm publish --access public` will create it on first publish.
