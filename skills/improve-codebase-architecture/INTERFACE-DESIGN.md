# Interface Design

Use this when the user wants alternative interfaces for a chosen candidate. It follows "Design It Twice" (Ousterhout): the first idea is rarely the best one. Uses the vocabulary in [LANGUAGE.md](LANGUAGE.md).

## 1. Frame the problem

Tell the user what any new interface has to satisfy, which dependencies it relies on and their category from [DEEPENING.md](DEEPENING.md), and include a rough code sketch that makes the constraints concrete, labelled as an illustration rather than a proposal. Then start the designs without waiting; the user can read while they run.

## 2. Design in parallel

Spawn at least three sub-agents in one message, each with a different constraint so the interfaces differ in kind:

- Smallest interface: 1–3 entry points, the most leverage per entry point.
- Most flexible: many use cases and extension.
- Best for the most common caller: the default case is trivial.
- Ports and adapters, when dependencies cross a seam.

Each brief carries the file paths, coupling details, dependency category, what sits behind the seam, and the vocabulary from LANGUAGE.md and the project's `CONTEXT.md`. Each returns:

1. The interface: types, methods and params, plus invariants, ordering and error modes
2. A usage example from a caller's side
3. What the implementation hides behind the seam
4. Dependency strategy and adapters
5. Where leverage is high and where it is thin

## 3. Compare and recommend

Present the designs one at a time, then contrast them on depth, locality and seam placement. Recommend one and say why, or a hybrid if parts of different designs combine well. The user wants a decision to react to, not a menu.
