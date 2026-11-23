# SITG build status

Registry: `SITG-FUNCTION-REGISTRY-001.md` v1.0.0
Repo: `mfspxz/lucidota-sitg` (private)

## Proven (tested, 2026-10-10)

**First vertical slice (registry §14):**
create encounter → append note → register evidence → build claim →
link evidence → provenance-linked dispute summary → replay all ops with
zero duplicates. `cargo test`: 6/6 green.

| Function | Path | Evidence |
|---|---|---|
| A-001 canonicalize_input | `crates/sitg-core/src/lib.rs` | 2 unit tests: order-insensitive determinism, digest sensitivity |
| A-002 validate_operation_id | `crates/sitg-core/src/store.rs` | rejects nil UUID before any mutation |
| A-003 lookup_operation_receipt | `crates/sitg-core/src/store.rs` | read-only; replay path |
| A-004 begin_idempotent_operation | `crates/sitg-core/src/store.rs` | atomic PK claim; New/Replay/InProgress/Conflict |
| A-005 commit_operation_result | `crates/sitg-core/src/store.rs` | mutation + receipt + audit in one tx |
| A-006 append_audit_event | `crates/sitg-core/src/store.rs` | append-only table, no update/delete path |
| A-007 verify_content_hash | `crates/sitg-core/src/lib.rs` (`sha256`) | — |
| A-008 recover_incomplete_operation | `crates/sitg-core/src/store.rs` | `fail_operation`; re-commit returns original receipt |
| I-001 create_operation_receipt | `crates/sitg-core/src/store.rs` | bound to op + input + result digest |
| I-002 verify_receipt_chain | `crates/sitg-core/src/store.rs` | recomputed linkage, first-bad reporting |
| B-001 create_encounter | `crates/sitg-encounters/src/lib.rs` | replay returns original ID + receipt |
| B-003 append_encounter_note | `crates/sitg-encounters/src/lib.rs` | replay cannot append twice |
| C-001 create_claim | `crates/sitg-claims/src/lib.rs` | empty content rejected; starts `Unknown` |
| C-005 register_evidence | `crates/sitg-claims/src/lib.rs` | hash-verified, provenance recorded |
| C-006 link_evidence_to_claim | `crates/sitg-claims/src/lib.rs` | UNIQUE(claim, evidence, relation) |
| F-004 build_dispute_summary | `crates/sitg-disputes/src/lib.rs` | facts/reports/contradictions/unknowns separated |

**Red-team fixtures exercised:** #9 (reused op ID + changed input → `IDEMPOTENCY_CONFLICT`),
#10 (8 concurrent identical writes → one encounter, one receipt).

## Queued (Phase 1 remainder)

A-009 access policy, A-010 export bundle, B-002 metadata revision,
B-004–B-007 recording sessions, B-008/B-009 transcription, B-010 external
artifact ingest (partial: artifact storage exists under C-005), I-004
idempotency suite harness, J-001 quick capture, J-002 quick incident,
J-006 record status.

## Queued (later phases)

Phase 2: C-002–C-004, C-007–C-010 (incl. `classify_epistemic_status`), G-001–G-006, J-003.
Phase 3: D-001–D-010, E-001–E-010, I-005.
Phase 4: F-001–F-003, F-005–F-010, G-007–G-010, J-004, J-010.
Phase 5: H-001–H-010, I-003, I-006–I-010, J-005, J-008–J-009.

## Open questions

- **helnyrsh**: dropped per Zack 2026-10-10 ("don't matter").
- **ornament**: absorbed as competing-hypotheses proposal engine for
  organelles C/G. Implementation of the ornament substrate itself is queued
  behind Phase 2 (needs C-008 corroboration + G-006 lineage to attach to).
