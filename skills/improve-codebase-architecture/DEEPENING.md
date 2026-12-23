# Deepening

How to deepen a cluster of shallow modules, given its dependencies. Uses the vocabulary in [LANGUAGE.md](LANGUAGE.md).

## Dependency categories

The category of a candidate's dependencies decides how the deepened module is tested across its seam.

### 1. In-process

Pure computation and in-memory state, no I/O. Always deepenable: merge the modules and test through the new interface. No adapter.

### 2. Local-substitutable

Dependencies with a local stand-in, such as PGLite for Postgres or an in-memory filesystem. Deepenable if the stand-in exists; the test suite runs with it. The seam is internal, with no port at the module's external interface.

### 3. Remote but owned (ports and adapters)

Your own services across a network. Define a **port** (interface) at the seam and inject the transport as an **adapter**: HTTP, gRPC or queue in production, in-memory in tests. The logic then sits in one deep module even though it is deployed across a network.

### 4. True external (mock)

Third-party services you don't control, such as Stripe or Twilio. The deepened module takes the dependency as an injected port, and tests provide a mock adapter.

## Seams

A port needs at least two justified adapters, typically production and test. Don't expose an internal seam through the interface just because tests use it.

## Tests: replace, don't layer

Write new tests at the deepened module's interface, asserting on outcomes a caller can observe, and delete the old unit tests on the shallow modules once those exist. A test that has to change when only the implementation changes is testing past the interface.
