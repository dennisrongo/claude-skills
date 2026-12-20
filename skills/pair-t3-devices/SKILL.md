---
name: pair-t3-devices
description: >-
  Makes every T3 Code desktop app show every one of your machines' sessions, driven from a single device, by
  pairing each app with each other machine (an app-level connection, the only kind that lists another machine's
  projects and threads in the sidebar) and proving each one from the host's own session list. States the
  prerequisites up front: agent links are not among them unless a machine has no SSH. Use this skill whenever
  the user says "pair my devices", "connect the Mac app to the PC", "I can't see the sessions / threads from
  other devices", "see all my machines' threads in every app", "do the same setup on the other machine", "mint
  the pairing links from here", or "/pair-t3-devices" — even if they don't name the skill. Not for agent links
  between machines ("link environments so agents can delegate across machines").
---

# Pair T3 Devices

T3 Code has two unrelated kinds of connection between machines, and only one of them makes sessions visible. This skill pairs every app with every machine from one device (the hub), hands each connection's one click to the user, and proves each one with evidence.

## When to use this skill

- "pair my devices" / "connect the Mac app to the PC" / "do the same setup on the other machine"
- "I can't see the sessions (threads) from other devices" / "see all my machines' threads in every app"
- "mint the pairing links from here" / `/pair-t3-devices`

Do **not** use it when the ask is "link the environments so agents can delegate across machines" — that is an agent link (`t3 environment link`), which never shows sessions.

## The distinction that decides everything

| | App connection (this skill) | Agent link |
|---|---|---|
| Created by | a pairing link minted on the host (`t3 pair`), opened in the viewer's app (`t3code://pair?pairingUrl=…`) → **Add the backend at `<origin>`?** | `t3 environment link <origin> --pairing-code <code> --access <mode>` |
| Gives | that app lists the host's projects and threads | agents on the hub can start, message and delegate threads on the host |
| Shows sessions in the sidebar | **yes** | **no** |
| Evidence on the host (`t3 auth session list`) | a `desktop` or `mobile` client from the viewer's address | a `T3 Code · <label> \| bot` session |
| Lifetime | stays signed in while used; pair again after 30 days unused | expires after 30 days |

- ❌ The user says "link" or "connect" the Mac to the PC, so you run `t3 environment link` — sessions still don't show, and the next message is "the problem is, I can't see the sessions".
- ✅ "See sessions in my app" → app connection (this skill). "Let agents work there" → agent link. Ask only when neither reading fits.

## Prerequisites (the first question: "does a device need to be linked already?")

**No — an agent link is not needed to see sessions.** Check these on every machine before pairing; a check not run is `not run`, never `ok`:

1. **Host (the machine being viewed):** T3 Code running (`curl -s -o /dev/null -w "%{http_code}" http://127.0.0.1:3773/` → `200`) and an origin the viewer can reach — Tailscale Serve HTTPS (`tailscale serve status` shows `https://<machine>.<tailnet>.ts.net` → `http://127.0.0.1:3773`) or a LAN port with Network access on. From the viewer: `curl -s -o /dev/null -w "%{http_code}" <origin>/` → `200`.
2. **Viewer (the app that should see the host):** the T3 Code **desktop app** running and a person at its screen — the app asks "Add the backend at `<origin>`?" and only that person clicks Add.
3. **Hub → each viewer:** a way to run one command there: `ssh -o BatchMode=yes -o ConnectTimeout=8 <alias> true; echo $?` → `0`. No SSH → that viewer must already have an agent link from the hub, and the user must OK a pairing link passing through an agent thread ([references/no-ssh-machine.md](references/no-ssh-machine.md)).
4. **Not required:** T3 Connect, `t3 up` or the background service, a Labs flag, a shared T3 account.

Every check, every route and both agent-link cases: [references/prerequisites.md](references/prerequisites.md).

- ❌ "Yes, link the environments first", followed by `t3 environment link` to every machine.
- ✅ "No for sessions. Yes only for a viewer without SSH, where an existing agent link is your only remote hand."

## Workflow

1. **Inventory.** `& <skill-dir>/scripts/t3-app-matrix.ps1 -Remote 'mac=mac-air', 'linux=linux-box' -LocalName pc` — one `name=ssh-alias` per machine you can SSH to. Every cell without `app:` is a missing pairing. A machine you cannot SSH to gets no column (its app still shows in the rows): read its `t3 auth session list` by agent or by hand, and `t3 environment list --json` on the hub says which machines an agent can reach.
2. **For each missing viewer → host**, by predicate:
   - viewer reachable over SSH → `& <skill-dir>/scripts/t3-pair.ps1 -MintOn <local|host-alias> -Origin <origin> -OpenOn <viewer-alias> -ViewerOs <macos|linux|windows>` (`-MintOn local` mints on the hub; `-OpenOn local` opens on the hub). The pairing link never appears in the transcript.
   - host has no SSH → mint there through a delegated agent, then open the link by hand: "As the host" in [references/no-ssh-machine.md](references/no-ssh-machine.md).
   - viewer has no SSH → "As the viewer" in the same file, after the user's OK.
   - no agent link to that machine → the manual step: on the host, Settings → Sharing & access → Create link; in the viewer's app, Settings → Environments, paste it.
3. **Hand over.** Per viewer, tell the user the exact prompt (`Add the backend at <origin>?`), to click **Add**, and the expiry time from the `minted:` line.
4. **Verify, two facts each.** Delivered: the viewer's `~/.t3/userdata/logs/desktop.trace.ndjson` gained a `DesktopWebLinks.receive` line. Connected: the host's `t3 auth session list` shows a `desktop` or `mobile` client from the viewer's address.
5. **Re-run the matrix and report** in these slots: `Matrix` (before → after), `Delivered` (per viewer), `Connected` (per host), `Not run`, `Hand-offs` (what the user still has to click, with its expiry), plus one line on lifetime: pairings last while used and are redone after 30 days unused.

- ❌ `xdg-open` exited 0, so "the link was delivered" — on Linux it exits 0 while the app failed to start.
- ✅ "delivered: `DesktopWebLinks.receive` count 0 → 1 on the viewer", then "connected: `t3 auth session list` on the host shows `mac-app | desktop | macOS | Electron | <address>`".
- ❌ Running `t3 pair` and pasting its URL into the chat for the user to click.
- ✅ `t3-pair.ps1` mints and opens in one pipeline; the transcript shows only the `minted:`, `opened:`, `next:` and `verify:` lines.
- ❌ Clicking Add yourself with a GUI driver to save the user a trip.
- ✅ Naming the prompt, the button and the expiry, then waiting for the user.

## What the scripts guarantee

`t3-pair.ps1`: exit 0 opened, 2 bad arguments or minting failed, 3 the link could not be opened. Prints `minted:`, `opened:`, `next:` and `verify:` lines and never the link. `-DryRun` touches nothing. Refuses a placeholder origin, a remote Windows viewer, and a label with quotes. `t3-app-matrix.ps1`: exit 0 printed, 1 a machine could not be reached, 2 bad arguments; read-only. Neither writes files.

## Examples

### Example 1: "do the same thing on the Mac side"

**User:** "the PC has connection to the Mac and Linux via Tailscale. We need to do the same thing on the Mac side."

**Claude:** runs the matrix (the PC app is paired with both, the Mac app with neither); runs `t3-pair.ps1` for each missing pair with the host's Tailscale origin; replies "On the Mac, click Add on `Add the backend at https://<pc>.<tailnet>.ts.net:8443?` before 4:37 PM; same on Linux"; verifies with the session lists and re-runs the matrix. Never runs `t3 environment link`.

### Example 2: "I can't see the sessions from other devices"

**Claude:** the matrix first. A cell without `app:` → pair it (step 2). Every cell filled → it is the sidebar filter (Projects → All environments), not a pairing. Only a `bot` session → that is an agent link; say so in one line and pair the app.

## Anti-patterns

- ❌ Creating agent links because the user said "linked".
- ❌ Reading a `T3 Code · <machine> | bot` session as "the app is connected".
- ❌ Trusting `t3 status` (`LAN off`, `T3 Connect off`) about exposure.
- ❌ Printing a pairing link or code in the transcript, a log or a commit.
- ❌ `t3 pair --tailscale` on a host whose Tailscale Serve port 443 serves something else — it republishes on 443. Build the URL from the code and the existing origin instead.
- ❌ Minting long before the user can click: a link is single-use and short-lived.
- ✅ Matrix → mint-and-open in one pipeline → the user clicks → the session list proves it → matrix again.

## Notes

- Verified on Windows (the hub) and macOS (a viewer over SSH). A Linux viewer over SSH and a Windows viewer are `not run`. T3 Code changes often; the reference is https://t3.codes/docs/remote-access.
- The desktop app queues app links, so several pairing prompts on one app wait their turn.
- A host that sits behind Tailscale Serve still records each client's tailnet address (observed on loopback-bound servers), so the matrix can label its viewers. An app the matrix cannot name appears as a row under its raw address: name it with `-Names 'address=label'`.
- Symptom → cause → fix: [references/troubleshooting.md](references/troubleshooting.md). A failure it cannot explain goes to the `diagnose` skill if installed (inline fallback: reproduce once, quote the error, change one thing, retry once, then stop and report).
- Close with `tidy-up` if installed (inline fallback: delete the throwaway files you created and name what you kept).
