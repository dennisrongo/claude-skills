# Prerequisites, with the check that proves each one

Run every check before pairing anything. A check you did not run is `not run`, never `ok`.

## What has to be true

| # | On | Needs | Because | Check (run on that machine) |
|---|---|---|---|---|
| 1 | every machine | T3 Code installed, server running | nothing to pair with | `curl -s -o /dev/null -w "%{http_code}" http://127.0.0.1:3773/` prints `200`, or `~/.t3/userdata/server-runtime.json` names a live `pid` |
| 2 | every machine that will be **viewed** (the host) | an origin the viewer can reach | the viewer's app connects to it | from the viewer: `curl -s -o /dev/null -w "%{http_code}" <origin>/` prints `200` |
| 3 | every machine that will **view** | the T3 Code desktop app running, and a person at its screen | the app asks "Add the backend at `<origin>`?" and only a person clicks Add | `ps` shows the desktop app; ask the user |
| 4 | the hub (the device you drive from) → each viewer | a way to run one command there | to open the pairing link in that app | `ssh -o BatchMode=yes -o ConnectTimeout=8 <alias> true; echo $?` prints `0`, or — with no SSH — an agent link to it (below) |
| 5 | the hub → each host | a way to mint there | `t3 pair` runs on the host | the same SSH check, or mint by hand on that machine |

Not required: T3 Connect, `t3 up` or the background service, a Labs flag, a shared T3 account, a plain-HTTP LAN port.

## Routes (item 2)

- **Tailscale Serve HTTPS** (recommended: the server can stay on loopback). On the host: `tailscale serve --bg --https=443 http://127.0.0.1:3773` (`--https=8443` when another service owns 443). Proof: `tailscale serve status` shows `https://<machine>.<tailnet>.ts.net` (or `:8443`) → `http://127.0.0.1:3773`. On macOS the CLI is `/Applications/Tailscale.app/Contents/MacOS/Tailscale`.
- **LAN or tailnet, plain HTTP.** The host's desktop app has Settings → Sharing & access → Network access on (the server binds every interface: `server-runtime.json` shows `"host":"0.0.0.0"`). The origin is then `http://<lan-or-tailnet-address>:3773`.
- **T3 Connect** works as a route too. None of this skill needs it.

`t3 status` reports only what the `t3 up` CLI manages (`LAN off`, `T3 Connect off`). It says nothing about the desktop app's own exposure or about Tailscale Serve. Read `tailscale serve status` and `server-runtime.json` instead.

## Agent links: when one is and is not a prerequisite

**Not required to see sessions.** An app connection and an agent link are independent: pair two apps without a single agent link and each lists the other's threads.

An agent link is required only when:

1. you want agents on one machine to start, message or delegate threads on the other. Create it with a code from `t3 pair` on the target: `t3 environment link <origin> --pairing-code <code> --access <mode>` on the hub. It expires after 30 days.
2. a viewer has **no SSH** and nobody will sit at it. The only remote way to open its pairing prompt is a delegated agent on that machine, and that needs an agent link from the hub to it. Without SSH that link cannot be created remotely either: it needs a code minted on that machine (a person there runs `t3 pair`, or approves the link card the agent tool shows). For a device without SSH the realistic prerequisite is therefore **"already linked, from when someone was at it"**.

Which agent links the hub already has: `t3 environment list --json`.
