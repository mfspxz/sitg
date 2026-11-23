[Active R&D Lab] — no CI runs on record; active development, expect rough edges.

# SITG — Snakes in the Grass

Idempotent, receipt-backed capture of disputed claims, evidence provenance,
bounded graph traversal, and factual reputation protection. Rust-first,
local-first, deterministic core, optional AI proposals.

**Execution doctrine:** AI proposes; deterministic validators dispose.

The machine-readable contract is
[`SITG-FUNCTION-REGISTRY-001.md`](SITG-FUNCTION-REGISTRY-001.md): 100 atomic
functions across 10 organelles (A–J), each with typed I/O, idempotency rules,
failure modes, and hostile acceptance tests.

## What it does

1. **Protect reputation and business** — capture a disputed claim, assess
   real-world impact, prepare a factual clarification, preserve the evidence.
2. **Record and organize encounters** — reliable capture, durable records,
   provenance, corrections, incident timelines.
3. **Traverse the evidence graph** — trace documented claims across one- and
   two-hop relationships without mistaking graph connections for proof.

Epistemic discipline is structural, not aspirational: `UNKNOWN`, `UNVERIFIED`,
`CONTRADICTED`, `VERIFIED` are distinct states. A reported accusation is not a
proven event. Repeated hearsay is not independent corroboration. A graph path
is not proof of coordination.

## Idempotency

Every mutation carries a caller-provided `OperationId` plus a canonical input
digest, enforced by database constraints:

- first execution → validate, commit, emit receipt
- exact replay → return the original committed outcome (no duplicates, no
  re-minted IDs)
- same ID + different digest → `IDEMPOTENCY_CONFLICT`
- concurrent replay → one logical commit
- interrupted commit → recoverable without duplicate effects

## Layout

```text
crates/
  sitg-types/       §0.2 shared types (ids, EpistemicStatus, SourceRelation, …)
  sitg-core/        Organelle A — canonicalize, op ledger, receipt hash chain,
                    audit log, idempotency gate (SQLite, transactions)
  sitg-encounters/  Organelle B slice — create_encounter, append_encounter_note
  sitg-claims/      Organelle C slice — create_claim, register_evidence,
                    link_evidence_to_claim
  sitg-disputes/    Organelle F slice — build_dispute_summary
```

## Build & test

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build
cargo test
```

Current status: [`STATUS.md`](STATUS.md).

## Absorbed projects

- **ornament** — Zack's probabilistic-inference engine (pattern recognition,
  competing hypotheses, interventions; hunch/prediction/feedback). Absorbed
  into SITG: its competing-hypotheses machinery becomes the evidence-weighing
  substrate for organelles C (claims) and G (weak signals). Ornament stays
  strictly *proposal-side* — deterministic validators dispose.
- **helnyrsh** — Zack 2026-10-10: doesn't matter. Dropped.

## Product invariant

SITG protects the user's ability to establish what happened and respond
proportionately. It does not presume strangers are lying, infer hidden
motives, or turn uncertain social connections into accusations.
