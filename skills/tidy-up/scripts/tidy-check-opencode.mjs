// OpenCode 2 plugin: the Tidy check of tidy-check.js after every finished turn. OpenCode has no Stop hook, so a turn
// that left something behind gets one follow-up message. One file in ~/.config/opencode/plugins/ loads it (SKILL.md,
// "When it runs"). Any error lets the turn end.
import { createRequire } from "node:module";

const { decide, step, CHANGING_TOOLS } = createRequire(import.meta.url)("./tidy-check.js");

const MARK = "[tidy-check]";
// The plugin is set up once per project folder, and every copy hears every session: a turn is asked about once.
const handled = (globalThis[Symbol.for("tidy-check.handled")] ??= new Set());

export function stepsOf(messages) {
  return messages.filter((m) => m.type === "assistant").map((m) => {
    const parts = Array.isArray(m.content) ? m.content : [];
    const tools = parts.filter((p) => p.type === "tool");
    return step(
      parts.filter((p) => p.type === "text").map((p) => p.text || "").join("\n"),
      tools.some((t) => CHANGING_TOOLS.test(t.name || "")),
      tools.map((t) => t.state?.input?.command).filter((c) => typeof c === "string"),
    );
  });
}

export async function check(ctx, event) {
  const sessionID = event.data?.sessionID;
  if (!sessionID || handled.has(event.id)) return;
  handled.add(event.id);
  const session = await ctx.session.get({ sessionID });
  if (session.parentID) return; // a sub-agent reports to the session that started it
  const messages = await ctx.session.context({ sessionID });
  const asked = messages.filter((m) => m.type === "user").pop();
  if (asked?.text?.startsWith(MARK)) return; // once per turn
  const reason = decide(stepsOf(messages), session.time?.created);
  if (reason) await ctx.session.prompt({ sessionID, text: `${MARK} ${reason}` });
}

export default {
  id: "tidy-check",
  setup(ctx) {
    const stop = new AbortController();
    (async () => {
      for await (const event of ctx.event.subscribe({ types: ["session.execution.succeeded"], signal: stop.signal }))
        check(ctx, event).catch(() => {});
    })().catch(() => {});
    return () => stop.abort();
  },
};
