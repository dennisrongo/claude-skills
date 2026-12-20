# A machine without SSH: as the viewer, or as the host

Use this when `ssh -o BatchMode=yes -o ConnectTimeout=8 <alias> true` fails for that machine, whether it is the **viewer** that must open a pairing link or the **host** that must mint one. Every other way is faster and keeps the pairing link out of agent threads.

## Prerequisite (the answer to "does it need to be linked already?")

Yes — for this machine only. The hub needs an **agent link** to it already: `t3 environment list --json` on the hub lists its `environmentId`. Without SSH there is no remote way to create one (see [prerequisites.md](prerequisites.md)). A delegated agent on that machine (`delegate_task` or a thread send with its `environmentId`) is the only remote shell you have. No agent link → the user does the step by hand on that machine.

## Agree on the rule first

A pairing link is a password. Minted and opened by a script it never appears in a transcript. Through a delegated agent it must appear in that agent's task text or its reply. Ask before you do it, in one sentence:

> The link for `<viewer>` → `<host>` will pass through the agent thread on `<machine>`. It is single-use and expires in 15 minutes. OK?

A no, or no answer → the user does that step by hand.

## As the viewer: open a link there

1. **Mint on the host** as usual (`t3-pair.ps1` cannot be used for the mint alone: run `t3 pair --label "<viewer> app" --ttl 15m` on the host, over SSH or by hand). The code is the text after `token=`.
2. **Build the app link** the way `t3-pair.ps1` does: `t3code://pair?pairingUrl=` followed by the percent-encoded `<origin>/pair#token=<code>` (`[uri]::EscapeDataString(...)` in PowerShell, `encodeURIComponent(...)` elsewhere).
3. **Send the viewer's agent this**, with: *do not click, answer or dismiss the prompt — the user will*:

   ```sh
   env -u ELECTRON_RUN_AS_NODE xdg-open 't3code://pair?pairingUrl=<encoded>'; echo "OPEN_EXIT=$?"
   sleep 8; grep -c 'DesktopWebLinks.receive' ~/.t3/userdata/logs/desktop.trace.ndjson
   ```

   Every shell a T3 Code server spawns inherits `ELECTRON_RUN_AS_NODE=1`. Without `env -u` the desktop binary starts as plain Node and fails with `Cannot find module '…/t3code:/pair?…'`, while `xdg-open` still exits 0.
4. **Delivered** only when the `DesktopWebLinks.receive` count went up. The app queues app links, so two in a row is fine.
5. Ask the user to click Add on that machine, then verify from the host: `t3 auth session list` shows a `desktop` client from the viewer's address.

## As the host: mint there

A delegated agent on the **host** runs `~/.t3/bin/t3 pair --label "<viewer> app" --ttl 15m` and replies with only the `Pairing URL:` and `Expires:` lines, so the code passes through that thread (the rule you agreed on above). Then open the link on the viewer with the command `t3-pair.ps1` would have used — it mints and opens in one go and cannot take a ready-made code. On a macOS viewer over SSH:

```sh
ssh <viewer-alias> "open 't3code://pair?pairingUrl=<encoded>'"
```

Verify as everywhere else: the viewer's `DesktopWebLinks.receive` count, then `t3 auth session list` on the host, by agent or by hand.

## No app to prompt

If the viewer has no GUI session at all (a headless server: no `DISPLAY`, no desktop app) there is no app to prompt. Use a web browser or the phone app with the host's pairing URL instead.
