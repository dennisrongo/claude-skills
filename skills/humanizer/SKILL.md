---
name: humanizer
description: >-
  Rewrite text so it does not read like an LLM wrote it. Strips AI-writing patterns (significance inflation, "delve"/"tapestry" vocabulary, rule-of-three lists, em-dash sales rhythm, sycophancy, hedge filler, tidy cadence) without inventing facts or putting a narrator into engineering prose. Use this skill whenever the user says "humanize", "de-AI", "de-slop", "un-ChatGPT", "review this for AI tells", or asks to make a draft sound less like ChatGPT — even if they never say "humanizer". Do not use it to derive a voice profile from videos or transcripts, and do not apply it to your own output (PR descriptions, reviews, commit messages) unless the user asked for a humanize pass.
---

# Humanizer

Strip AI-writing tells so the text sounds like a person wrote it, keeping every fact and matching the genre.

This is opt-in: it applies to text the user asked to have humanized, not to your own reviews, commits or summaries. If the user says "match my voice" and gave no writing sample in this turn, ask for one.

## Modes

| Mode | When | Deliver |
|---|---|---|
| **Review-only** | "review for AI tells", "is this slop" | List hits (`pattern N: "quote"`) and stop. Rewrite only when asked. Zero findings is valid. |
| **Embedded** | "just fix it", a short paragraph, or another skill asked for prose | The final text only. |
| **File** | The user points at a file | Rewrite in place, prose only: leave code, frontmatter, data and link targets. Then summarize what changed. |
| **Longform pasted** | The user pastes a long essay or post | Draft, audit bullets, final rewrite. |

For a repo-wide sweep ("de-slop the docs"), grep the tell words in [references/word-tiers.md](references/word-tiers.md) to find candidates, then use File mode on one file at a time.

## Genre gate

Decide the genre before changing anything, because it sets how much voice is allowed.

- **Engineering / reference** (PR descriptions, docs, commit messages, release notes, resumes, operational memos, legal): strip the slop and stay plain. No first person, opinions or humor; neutral is the human voice here.
- **Essay / opinion** (blogs, personal writing, spoken-voice essays): once the slop is gone, let the author's voice through. Take a stance on facts already in the text, allow mixed feelings, vary the rhythm, and use "I" if the author would.
- **A writing sample in this turn** outranks both, and outranks the em-dash rule. Match its sentence length, word level, paragraph openings, punctuation and recurring phrases. Don't upgrade "stuff" to "elements".

For example, from "The experiment produced 3 million lines of code. Some developers were impressed while others were skeptical.":

- Engineering: The experiment produced 3 million lines of code. Some developers were impressed; others were skeptical.
- Essay: I don't know how to feel about 3 million lines of code. Some developers were impressed; others were skeptical.
- Not allowed in either: "…generated while the humans presumably slept." That adds a scene the source doesn't have.

## Rules

- **No new facts.** Every fact, name, number, date, quote and citation in the rewrite is in the source or the user's message. If a sentence needs a specific that isn't there, write the plain version or leave a `[placeholder]`. An opinion is voice, not a fact, and belongs only in essay register. Check the finished rewrite against the source for this one.
- **Clusters, not isolated words.** A tell counts when it appears with others, or when it is a high-confidence wrapper such as a chatbot leftover, a cutoff disclaimer or an emoji-header list. A single em dash, or `framework` in a design doc, is not a finding.
- **No planted human markers.** Don't add contractions, stray prices, named people, And/But openers, "honestly", complaints or questions to seem human. That is another formula.
- **Rhythm only where it is metronomic.** Vary uniformly mid-length sentences, but don't force lengths into a short text. End on the last concrete point.

## Catalog

Read both before rewriting or reviewing:

- [references/patterns.md](references/patterns.md) — patterns 1–36, what not to flag, what to preserve
- [references/word-tiers.md](references/word-tiers.md) — vocabulary tiers and clichés, scoped by register

Attribution and third-party notices are in [LICENSE](LICENSE).
