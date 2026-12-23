---
name: security-review
description: >-
  Attacker's-eye security review of a diff, branch, or module — covers a fixed vulnerability catalog (missing authz on new endpoints, injection, secrets in code/logs, trusting client-sent identity, SSRF, path traversal, insecure deserialization, mass assignment, broken crypto, unsafe redirects, dependency CVEs) where every finding names a concrete attack path (attacker does X → gains Y) or is demoted to hardening advice. Never claims "secure", only "nothing found in the classes checked". Use this skill whenever the user says "security review", "is this secure", "check for vulnerabilities", "audit the auth", "threat model this", "pentest mindset", "check for injection", or "/security-review" — even if they don't name the skill. Distinct from code-review (security is one lens there); this is the dedicated deep pass.
---

# Security Review

A defensive audit of code the user owns or is authorized to audit. The result is a report in which every finding carries an attack path and every class of vulnerability carries a verdict, including the ones that were not checked.

## Limits

- Report first and never edit unprompted; offer a fix per finding afterwards.
- This is a static review. Trace findings through the code, never by sending an attack to a running system.
- A one-sentence attack path is the standard of proof. Don't write exploit payloads or tooling.

## Workflow

1. **Fix the scope.** It is a diff, a branch, a module or a list of endpoints. If the request names none of these, ask; don't assume the working-tree diff. Then list the trust boundaries inside it: HTTP input, uploads, queue messages, webhooks, configuration, stored values rendered back out. The review concentrates there.
2. **Learn the local safe pattern.** Find how this repo does authentication, validation and escaping, then look for places in scope that deviate from it. That comparison finds more than any generic checklist.
3. **Go through the catalog** and give every class exactly one verdict: findings, nothing found (naming the check), `not checked` (reason), or `N/A` (reason).
4. **Trace each finding** from input to sink through the call chain, including middleware and base classes where a guard may live. One you matched by pattern but could not trace is labeled `unconfirmed`.
5. **Report**, then ask per finding whether to draft the fix.

## Catalog

- **authn/authz.** For every new or changed route, cite the authentication check, then check object-level access separately: may this caller touch *this* record, or are they only logged in? That gap is the most common real miss.
- **Client-sent identity.** User, account or tenant ids read from the body, query or headers and used in queries. They must come from the session or token.
- **Injection.** SQL, shell, filesystem paths joined from input without normalization and a prefix check, and output that bypasses the framework's escaping.
- **Secrets.** Literal values in code, config or logs. A reference such as `process.env.STRIPE_KEY` is the correct pattern, not a finding. A secret that was ever committed needs rotation, because git history keeps it after the line is deleted.
- **SSRF/redirects.** Outbound URLs built from input; redirect targets without an allowlist.
- **deserialization/mass-assignment.** External input deserialized into types with side effects; request bodies bound straight to entities, so a caller can set `role` or `price`.
- **crypto.** Hand-rolled schemes, fast hashes for passwords, non-cryptographic randomness for tokens, secrets compared in non-constant time.
- **lockout by a new gate.** For every new or tightened refusal (a 401/403, a validation, a token or claim match), compare how it matches values with how the store matches them: one-sided `Trim` or `ToLower`, or a case-sensitive `==` against a collation that ignores case and trailing spaces. If a dev database is reachable and the project's rules allow it, count the stored rows the gate would refuse with an aggregate query, never row contents.
- **dependency CVEs.** Only from an audit tool you ran (`npm audit`, `dotnet list package --vulnerable`, `pip-audit`, `cargo audit`), with its output quoted. Without a run, the verdict is `not checked`.

## Findings and severity

A finding says who does what and gains what, where *who* is an unauthenticated user, any logged-in user, another tenant or an insider. For example: "`GET /api/invoices/{id}` checks login but not ownership (`InvoiceController.cs:41`), so any logged-in user who increments `id` reads other customers' invoices. Critical." A lockout finding instead names which legitimate users are refused and how many, and is **high** when stored rows match and **medium** when the system merely still accepts such values on save. If no path can be constructed, it is hardening advice. The path sets the severity:

- **critical**: unauthenticated or cross-tenant access to data, remote code execution, or secret exposure.
- **high**: privilege escalation by an authenticated user, or injection with input that really reaches the sink.
- **medium**: a path that needs a precondition the attacker doesn't control, such as a second misconfiguration or non-default settings.
- **hardening**: defense in depth, with no current path.

Zero findings is a valid result.

## Report format

Findings run most severe first. The Coverage table always has all 9 rows; on a clean pass it is the deliverable.

```
# Security review — <scope>

[<critical|high|medium>] <title> — <file:line> — <traced|unconfirmed>
Attack path: <who> does <what> → gains <what>
Fix direction: <one line, not applied>

## Hardening (no current attack path)
- <title> — <file:line> — <one-line note>

## Coverage
Each verdict is: checked (<evidence>) / not checked (<reason>) / N/A (<reason>)

| Class | Verdict |
|---|---|
| authn/authz | <verdict> |
| client-sent identity | <verdict> |
| injection | <verdict> |
| secrets | <verdict> |
| SSRF/redirects | <verdict> |
| deserialization/mass-assignment | <verdict> |
| crypto | <verdict> |
| lockout by a new gate | <verdict> |
| dependency CVEs | <verdict> |

Nothing found in the classes checked — not "secure".
```

When there are findings, the closing line becomes "This covers only the classes checked above." Never give "secure" as a verdict.
