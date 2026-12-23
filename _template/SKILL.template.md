---
name: my-skill-name
description: >-
  What this skill produces and its scope, in one sentence, without the steps. Use this skill whenever the user says
  "[phrase]", "[phrase]", "[phrase]" - even if they don't name the skill. Not for [near neighbor] ([other-skill]).
metadata:
  clawhub:
    private: true
---

# My Skill Name

One or two sentences: the goal, and anything that sets the scope.

## Workflow

1. The first step, with the exact command where it matters.
2. The next step, with the check that shows it worked.
3. Any action that needs the user's yes, and what counts as one.

## Output

```
The template the result has to fill in, one slot per required element.
```

<!-- Delete before shipping. The rules are in skills/write-a-skill/SKILL.md:
- Keep only what a capable model could not know or would get wrong.
- Triggers go in the description (three or more), not in a "When to use" section.
- State each rule once, with its reason. Say what evidence a claim needs.
- Where they apply: zero findings is a valid result; an unobserved check is `not run`.
- No names, hosts, tickets, credentials or other private details.
-->
