# Language

Shared vocabulary for every suggestion this skill makes. Use these terms exactly.

## Terms

**Module** — anything with an interface and an implementation, at any scale: a function, class, package, or tier-spanning slice.
_Avoid_: unit, component, service.

**Interface** — everything a caller must know to use the module correctly: the type signature, but also invariants, ordering constraints, error modes, required configuration and performance characteristics. Wider than the TypeScript `interface` keyword or a class's public methods.
_Avoid_: API, signature (they cover only the type-level surface).

**Implementation** — the code inside a module. Use "adapter" instead when the seam is the topic: a small adapter can have a large implementation (a Postgres repo), and a large adapter a small one (an in-memory fake).

**Depth** — leverage at the interface: how much behaviour a caller or test can exercise per unit of interface it has to learn. A module is **deep** when a lot of behaviour sits behind a small interface, and **shallow** when the interface is nearly as complex as the implementation. This is not a ratio of implementation lines to interface lines, which would reward padding.

**Seam** _(from Michael Feathers)_ — a place where behaviour can be altered without editing in that place; the location of a module's interface. Where to put the seam is a separate decision from what goes behind it.
_Avoid_: boundary (overloaded with DDD's bounded context).

**Adapter** — a concrete thing that satisfies an interface at a seam. It describes the role, not what is inside.

**Leverage** — what callers get from depth: more capability per unit of interface, paid back across every call site and test.

**Locality** — what maintainers get from depth: change, bugs, knowledge and verification concentrated in one place.

## Principles

- **Depth is a property of the interface, not the implementation.** A deep module can be built from small, swappable parts. It can have **internal seams**, private to its implementation and used by its own tests, as well as the **external seam** at its interface.
- **The deletion test.** Imagine deleting the module. If the complexity vanishes, it was a pass-through. If the complexity reappears across its callers, it was earning its place.
- **The interface is the test surface.** Callers and tests cross the same seam. Wanting to test past the interface suggests the module is the wrong shape.
- **One adapter is a hypothetical seam; two adapters make a real one.** Introduce a seam only where something varies across it.
