# SNAKES IN THE GRASS — ATOMIC FUNCTION REGISTRY
**Artifact:** `SITG-FUNCTION-REGISTRY-001`
**Version:** 1.0.0
**Status:** Proposed implementation contract
**Priority:** Capture → Evidence → Graph → Reputation protection
**Architecture:** Rust-first, local-first, deterministic core, optional AI proposals
**Execution doctrine:** AI proposes; deterministic validators dispose.
**Build rule:** Small organelles, explicit contracts, fail-closed authority, durable receipts.
**Codename:** `sitg` (repo: `mfspxz/lucidota-sitg`)
**Absorbed:** `ornament` (probabilistic inference: pattern recognition, competing hypotheses, interventions) — folded into organelles C/G as the competing-hypothesis engine.

## 0. GLOBAL IMPLEMENTATION CONTRACT

Apply these rules to every function.

### 0.1 Function contract

Every function MUST define:

- `function_id`: stable, unique identifier.
- `input`: typed parameters and validation rules.
- `output`: typed result.
- `preconditions`: requirements for execution.
- `effects`: permitted state changes.
- `idempotency`: replay and duplicate handling.
- `failure_modes`: explicit errors.
- `receipt`: outcome and provenance.
- `tests`: positive, negative, replay, and adversarial cases.
- `dependencies`: upstream function IDs.

### 0.2 Shared types

```rust
type OperationId = Uuid;
type EncounterId = Uuid;
type ClaimId = Uuid;
type EvidenceId = Uuid;
type PersonRefId = Uuid;
type EdgeId = Uuid;
type ReceiptId = Uuid;
type ContentHash = [u8; 32];

enum EpistemicStatus {
    Unknown,
    Unverified,
    Supported,
    Contradicted,
    Verified,
    Retracted,
}

enum SourceRelation {
    Firsthand,
    DirectRecording,
    DirectMessage,
    WitnessReport,
    SecondhandReport,
    Inference,
    Unknown,
}

enum EdgeRelation {
    ObservedWith,
    ReportedBy,
    QuotedBy,
    RefersTo,
    SupportedBy,
    ContradictedBy,
    AffectedTransaction,
    PossibleIdentityMatch,
    Corrects,
    DerivedFrom,
}

enum ImpactType {
    LostOpportunity,
    DelayedTransaction,
    ClarificationRequired,
    SafetyConcern,
    TimeSpent,
    NoKnownImpact,
}

enum OperationStatus {
    Accepted,
    Completed,
    Rejected,
    Failed,
    PendingRecovery,
}
```

`Verified` MUST require a defined verification policy and sufficient evidence. It MUST NOT mean merely that an AI model assigned high confidence. `Retracted` means an assertion has been withdrawn; the historical record and reason remain available.

### 0.3 Universal idempotency protocol

All mutations MUST use a caller-provided `OperationId` and a canonical input digest.

```text
operation_id + canonical_input_digest
    -> first execution: validate, commit, emit receipt
    -> exact replay: return original committed outcome
    -> same ID + different digest: IDEMPOTENCY_CONFLICT
    -> concurrent replay: one logical commit
    -> interrupted commit: recover without duplicate effects
```

Additional requirements:

1. Persist the idempotency key, input digest, and operation result atomically with the corresponding database mutation.
2. Enforce uniqueness with database constraints, not application checks alone.
3. Never silently reuse a failed operation ID for different inputs.
4. Retain replay protection for the lifetime of the associated record, or retain a durable tombstone if records are archived or deleted.
5. External side effects MUST use an outbox or equivalent recoverable delivery mechanism.
6. Read-only functions MUST return deterministic results for a fixed database snapshot and explicit query parameters.
7. Random identifiers, current timestamps, and nondeterministic model outputs MUST NOT be generated again on exact replay.
8. A fresh encounter or recording session requires a fresh operation ID.
9. Corrections create new versioned assertions; they do not silently rewrite historical evidence.
10. Every externally observable mutation must have an auditable outcome.

## 1. ORGANELLE A — CORE STORAGE AND INTEGRITY

### A-001 — `canonicalize_input`
**Input:** typed operation request.
**Output:** canonical bytes and digest.
**Dependencies:** none.
**Rules:** versioned serialization; deterministic field ordering; explicit null handling; reject invalid types.
**Tests:** equivalent canonical inputs produce identical digests; changed semantic input changes the digest.

### A-002 — `validate_operation_id`
**Input:** operation ID.
**Output:** valid or typed validation error.
**Dependencies:** none.
**Rules:** reject malformed identifiers before any mutation.
**Tests:** malformed, missing, and reused identifiers.

### A-003 — `lookup_operation_receipt`
**Input:** operation ID.
**Output:** prior receipt or `NotFound`.
**Dependencies:** A-001.
**Rules:** read-only; never creates a receipt as a side effect.
**Tests:** repeated lookup returns identical committed data.

### A-004 — `begin_idempotent_operation`
**Input:** operation ID, digest, operation type.
**Output:** `New`, `Replay`, `Conflict`, or `InProgress`.
**Dependencies:** A-001–A-003.
**Rules:** atomic unique-key claim; concurrent callers cannot both become the owner.
**Tests:** simultaneous identical requests and conflicting digests.

### A-005 — `commit_operation_result`
**Input:** operation ID, result, database mutations.
**Output:** committed result and receipt.
**Dependencies:** A-004, A-006.
**Rules:** mutation and receipt commit atomically.
**Tests:** crash before commit, crash after commit, replay after restart.

### A-006 — `append_audit_event`
**Input:** actor, operation, object reference, outcome, timestamp source.
**Output:** immutable audit event.
**Dependencies:** A-005.
**Rules:** append-only event history; corrections are additional events.
**Tests:** update/delete attempts rejected; event ordering remains reproducible.

### A-007 — `verify_content_hash`
**Input:** bytes, expected hash, hash algorithm version.
**Output:** match or mismatch.
**Dependencies:** none.
**Rules:** deterministic integrity check; never equate integrity with truth.
**Tests:** altered byte, truncated input, wrong hash.

### A-008 — `recover_incomplete_operation`
**Input:** operation ID.
**Output:** recovered outcome or explicit recovery failure.
**Dependencies:** A-003–A-006.
**Rules:** reconcile committed database state and pending side effects.
**Tests:** simulated crashes at every commit boundary.

### A-009 — `enforce_local_access_policy`
**Input:** actor, action, object, policy version.
**Output:** allow or deny with reason.
**Dependencies:** A-006.
**Rules:** deny by default; an AI-generated proposal cannot grant authority.
**Tests:** unauthorized reads, mutations, exports, and deletions.

### A-010 — `export_audit_bundle`
**Input:** selected record IDs, export policy, format version.
**Output:** manifest, evidence hashes, audit events, export receipt.
**Dependencies:** A-006–A-009.
**Rules:** deterministic content ordering; exclude unrelated private records.
**Tests:** tampering, unauthorized export, repeated export under the same operation ID.

## 2. ORGANELLE B — ENCOUNTER CAPTURE

### B-001 — `create_encounter`
**Input:** operation ID, local encounter time, optional location, notes.
**Output:** encounter ID and receipt.
**Dependencies:** A-001–A-006.
**Rules:** create one logical encounter per operation ID.
**Tests:** replay does not duplicate an encounter.

### B-002 — `update_encounter_metadata`
**Input:** encounter ID, expected revision, metadata patch.
**Output:** new revision.
**Dependencies:** B-001, A-005.
**Rules:** optimistic concurrency; reject stale revisions.
**Tests:** concurrent edits, exact replay, conflicting updates.

### B-003 — `append_encounter_note`
**Input:** encounter ID, operation ID, note content, source type.
**Output:** note ID and receipt.
**Dependencies:** B-001, A-005.
**Rules:** notes are versioned; a replay cannot append the same note twice.
**Tests:** duplicate submission and note correction.

### B-004 — `start_recording_session`
**Input:** encounter ID, operation ID, permitted capture configuration.
**Output:** recording session ID and state.
**Dependencies:** B-001, A-009.
**Rules:** explicit user action; visible recording state; permission failures block capture.
**Tests:** denied microphone permission and repeated start requests.

### B-005 — `append_recording_chunk`
**Input:** session ID, sequence number, bytes, chunk hash.
**Output:** durable chunk acknowledgment.
**Dependencies:** B-004, A-007.
**Rules:** unique `(session_id, sequence_number)`; identical replay acknowledged; different bytes for the same sequence rejected.
**Tests:** duplicate chunks, out-of-order chunks, corruption.

### B-006 — `finalize_recording`
**Input:** session ID, operation ID, expected chunk manifest.
**Output:** finalized media manifest or incomplete-recording result.
**Dependencies:** B-005, A-005, A-007.
**Rules:** never mark missing or corrupt media as complete.
**Tests:** missing chunk, truncated file, exact replay.

### B-007 — `recover_recording_session`
**Input:** session ID.
**Output:** verified recoverable chunks and session status.
**Dependencies:** B-005–B-006.
**Rules:** recover only present, integrity-checked chunks; report gaps explicitly.
**Tests:** process termination during capture and finalization.

### B-008 — `transcribe_recording`
**Input:** finalized or explicitly partial media, model/version, language configuration.
**Output:** transcript draft with time offsets and uncertainty markers.
**Dependencies:** B-006.
**Rules:** AI output is a proposal, not source evidence; preserve original media; do not invent inaudible words.
**Tests:** noisy audio, overlapping speech, hallucinated text, repeated jobs.

### B-009 — `attach_transcript_revision`
**Input:** recording ID, transcript draft, reviewer status.
**Output:** versioned transcript.
**Dependencies:** B-008, A-005.
**Rules:** preserve previous revisions and model provenance.
**Tests:** correction, conflicting revision, replay.

### B-010 — `ingest_external_artifact`
**Input:** operation ID, artifact bytes, source description, acquisition metadata.
**Output:** evidence artifact ID and integrity manifest.
**Dependencies:** A-005–A-007.
**Rules:** distinguish imported material from first-party capture; do not fabricate original timestamps.
**Tests:** duplicate import, altered metadata, corrupt files.

## 3. ORGANELLE C — CLAIMS AND EVIDENCE

### C-001 — `create_claim`
**Input:** operation ID, encounter ID, claim text, attribution status.
**Output:** claim ID.
**Dependencies:** B-001, A-005.
**Rules:** preserve exact quotation separately from paraphrase.
**Tests:** empty claim, duplicate replay, unsupported attribution.

### C-002 — `attach_claim_source`
**Input:** claim ID, source artifact or report, source relation.
**Output:** versioned source assertion.
**Dependencies:** C-001, B-010.
**Rules:** explicitly distinguish firsthand evidence from hearsay and inference.
**Tests:** misattributed source and unsupported firsthand classification.

### C-003 — `record_claim_attribution`
**Input:** claim ID, attributed speaker reference, attribution basis.
**Output:** attribution assertion.
**Dependencies:** C-001, C-002.
**Rules:** unknown identity remains unknown; do not invent a speaker.
**Tests:** mistaken identity, retracted attribution.

### C-004 — `record_claim_context`
**Input:** claim ID, surrounding context, time range, omissions.
**Output:** versioned context record.
**Dependencies:** C-001.
**Rules:** preserve original wording and distinguish context supplied later.
**Tests:** misleading excerpts, missing context, correction.

### C-005 — `register_evidence`
**Input:** operation ID, artifact ID, evidence type, provenance.
**Output:** evidence ID.
**Dependencies:** B-010, A-005–A-007.
**Rules:** evidence registration does not establish claim truth.
**Tests:** missing provenance, duplicate registration.

### C-006 — `link_evidence_to_claim`
**Input:** claim ID, evidence ID, relation type, rationale.
**Output:** typed evidence edge.
**Dependencies:** C-001, C-005.
**Rules:** support and contradiction are separate relations.
**Tests:** self-reference, invalid references, duplicate edge.

### C-007 — `record_contradiction`
**Input:** claim ID, contradictory evidence ID, explanation.
**Output:** contradiction assertion.
**Dependencies:** C-006.
**Rules:** contradiction does not automatically establish which account is correct.
**Tests:** partial contradiction and incompatible time ranges.

### C-008 — `record_corroboration`
**Input:** claim ID, corroborating evidence, independence assessment.
**Output:** corroboration assertion.
**Dependencies:** C-005–C-006.
**Rules:** shared origin and repeated hearsay must be represented; repetition is not independence.
**Tests:** five reports copied from one source.

### C-009 — `retract_claim_assertion`
**Input:** claim ID, assertion revision, reason, operation ID.
**Output:** retraction event.
**Dependencies:** C-001, A-006.
**Rules:** preserve the historical assertion and identify what was retracted.
**Tests:** unauthorized retraction, replay, retraction of an obsolete revision.

### C-010 — `classify_epistemic_status`
**Input:** claim ID, evidence set, versioned verification policy.
**Output:** status plus machine-readable rationale.
**Dependencies:** C-005–C-009.
**Rules:** deterministic policy; insufficient evidence yields `Unknown` or `Unverified`, not a guessed verdict.
**Tests:** hearsay-only input, conflicting evidence, missing source, policy-version changes.

## 4. ORGANELLE D — IDENTITY AND ENCOUNTER REFERENCES

### D-001 — `create_person_reference`
**Input:** operation ID, optional user-assigned label, minimal permitted attributes.
**Output:** opaque person reference ID.
**Dependencies:** A-005, A-009.
**Rules:** no automatic identity resolution from appearance or demographics.
**Tests:** duplicate replay and unnecessary sensitive attributes.

### D-002 — `create_encounter_participant_link`
**Input:** encounter ID, person reference, relation, attribution basis.
**Output:** typed participant link.
**Dependencies:** B-001, D-001.
**Rules:** distinguish directly observed participants from reported participants.
**Tests:** unidentified participant and unsupported attribution.

### D-003 — `record_identity_assertion`
**Input:** person reference, proposed identity association, evidence, source.
**Output:** versioned identity assertion.
**Dependencies:** D-001, C-005.
**Rules:** association remains unverified until an explicit policy is satisfied.
**Tests:** unsupported match and contradictory identification.

### D-004 — `propose_identity_match`
**Input:** two references, permitted evidence, explicit matching policy.
**Output:** candidate match or no match.
**Dependencies:** D-003.
**Rules:** proposal only; no automatic merge or accusation.
**Tests:** similar clothing, voice, location, or appearance alone.

### D-005 — `resolve_identity_match`
**Input:** candidate match, authorized reviewer decision, supporting evidence.
**Output:** accepted, rejected, or unresolved decision.
**Dependencies:** D-004, A-009.
**Rules:** require documented justification and reversible associations.
**Tests:** missing authority and conflicting evidence.

### D-006 — `correct_identity_association`
**Input:** prior assertion, corrected assertion, reason.
**Output:** correction event and revised current view.
**Dependencies:** D-003–D-005.
**Rules:** preserve history; propagate correction markers to derived views.
**Tests:** correction after export and correction after graph traversal.

### D-007 — `record_relationship_assertion`
**Input:** two references, claimed relationship, source, observation time.
**Output:** attributed relationship assertion.
**Dependencies:** D-001–D-003.
**Rules:** distinguish observed association from inference; never infer collusion solely from proximity.
**Tests:** co-location, shared acquaintance, unsupported group membership.

### D-008 — `expire_stale_identity_candidate`
**Input:** candidate ID, expiration policy version.
**Output:** expired or retained status.
**Dependencies:** D-004.
**Rules:** expiry affects candidate usability, not historical evidence.
**Tests:** repeated expiry and stale candidate reuse.

### D-009 — `retrieve_person_history`
**Input:** authorized person reference, time range, access scope.
**Output:** permitted, provenance-labeled assertions.
**Dependencies:** D-001–D-008, A-009.
**Rules:** only retrieve documented records relevant to the request; no citywide stranger dossier.
**Tests:** unauthorized access and incorrect identity association.

### D-010 — `detach_invalid_person_link`
**Input:** invalid link ID, reason, operation ID.
**Output:** versioned detached link.
**Dependencies:** D-002, D-006, A-006.
**Rules:** preserve audit history; invalidate dependent inferences.
**Tests:** replay and stale derived graph.

## 5. ORGANELLE E — GRAPH AND NETWORK TRAVERSAL

### E-001 — `create_graph_node`
**Input:** entity type, entity ID, schema version.
**Output:** graph node reference.
**Dependencies:** B-001, C-001, C-005, D-001.
**Rules:** one logical node per canonical entity ID.
**Tests:** duplicate creation and invalid entity type.

### E-002 — `create_typed_graph_edge`
**Input:** source node, target node, edge relation, evidence reference.
**Output:** edge ID and provenance.
**Dependencies:** E-001, C-005.
**Rules:** validate relation type and referential integrity.
**Tests:** dangling nodes, duplicate edge, unsupported relation.

### E-003 — `validate_graph_edge`
**Input:** edge ID, schema and policy version.
**Output:** valid, invalid, or unresolved with reasons.
**Dependencies:** E-002.
**Rules:** separate structural validity from evidentiary validity.
**Tests:** fabricated provenance and retracted source.

### E-004 — `query_direct_neighbors`
**Input:** node ID, permitted edge types, snapshot ID.
**Output:** sorted one-hop neighbors with edge provenance.
**Dependencies:** E-001–E-003.
**Rules:** deterministic ordering; access filtering precedes presentation.
**Tests:** cycles, duplicate edges, unauthorized nodes.

### E-005 — `traverse_bounded_graph`
**Input:** start node, maximum hop count, edge filters, node limit, snapshot ID.
**Output:** bounded paths with typed edges and source references.
**Dependencies:** E-004.
**Rules:** enforce hop and resource limits; default maximum two hops; never imply causation from connectivity.
**Tests:** cycles, fan-out explosion, repeated nodes, limit enforcement.

### E-006 — `trace_claim_provenance`
**Input:** claim ID, permitted evidence relations, snapshot ID.
**Output:** provenance paths from claim to original available sources.
**Dependencies:** C-001–C-008, E-005.
**Rules:** identify missing links and secondhand steps.
**Tests:** circular citations and unsupported source endpoints.

### E-007 — `detect_duplicate_reports`
**Input:** report IDs, normalized content, source lineage.
**Output:** duplicate candidates with comparison rationale.
**Dependencies:** C-001–C-008.
**Rules:** identify likely copied reports without assuming matching text proves common authorship.
**Tests:** paraphrases, independent identical statements, copied hearsay.

### E-008 — `analyze_possible_propagation`
**Input:** claim ID, documented report edges, time window, snapshot ID.
**Output:** possible propagation paths or insufficient evidence.
**Dependencies:** E-005–E-007.
**Rules:** do not infer intent, coordination, or personal identity from timing and similarity alone.
**Tests:** coincidental similarity, missing timestamps, shared source.

### E-009 — `invalidate_derived_graph_views`
**Input:** changed source record, prior snapshot, dependency index.
**Output:** invalidation markers for affected derived results.
**Dependencies:** E-001–E-008.
**Rules:** source corrections invalidate dependent conclusions; raw evidence remains intact.
**Tests:** retracted claim and corrected identity.

### E-010 — `render_evidence_graph`
**Input:** bounded traversal result, display policy.
**Output:** visualization model with source labels, uncertainty, and missing links.
**Dependencies:** E-004–E-009.
**Rules:** no unlabeled inferred edges; no visual treatment that implies guilt or certainty.
**Tests:** misleading layout, hidden uncertainty, excessive graph size.

## 6. ORGANELLE F — REPUTATION AND BUSINESS PROTECTION

### F-001 — `create_business_impact_record`
**Input:** encounter or claim ID, impact type, factual description.
**Output:** impact record.
**Dependencies:** B-001, C-001.
**Rules:** distinguish observed consequence from suspected cause.
**Tests:** no documented impact and duplicate submission.

### F-002 — `link_claim_to_transaction`
**Input:** claim ID, transaction reference, evidence of relationship.
**Output:** attributed impact edge.
**Dependencies:** C-001, C-005, F-001.
**Rules:** do not claim causation unless supported by evidence.
**Tests:** unrelated lost transaction and uncertain attribution.

### F-003 — `calculate_clarification_cost`
**Input:** recorded time intervals, verified expenses, currency configuration.
**Output:** itemized cost estimate with missing-data markers.
**Dependencies:** F-001.
**Rules:** deterministic arithmetic; no invented monetary losses.
**Tests:** duplicate intervals, invalid currency, missing amounts.

### F-004 — `build_dispute_summary`
**Input:** claim ID, permitted evidence, impact records, output schema version.
**Output:** structured summary separating facts, reports, contradictions, and unknowns.
**Dependencies:** C-001–C-010, F-001–F-002.
**Rules:** preserve uncertainty and source attribution.
**Tests:** hearsay transformed into asserted fact and omission of contradictory evidence.

### F-005 — `draft_factual_clarification`
**Input:** dispute summary, intended recipient, tone, verified facts.
**Output:** draft message for user review.
**Dependencies:** F-004.
**Rules:** no unsupported allegations, threats, or fabricated quotations; no automatic sending.
**Tests:** hallucinated claims and inflammatory wording.

### F-006 — `validate_clarification_draft`
**Input:** draft, evidence-backed fact set, policy version.
**Output:** accepted draft or issue list.
**Dependencies:** F-005.
**Rules:** flag claims without traceable evidence; do not certify legal sufficiency.
**Tests:** unsupported accusation and misquoted source.

### F-007 — `create_response_action`
**Input:** incident ID, selected action, user confirmation.
**Output:** response action record.
**Dependencies:** F-004–F-006, A-009.
**Rules:** suggested actions remain proposals until explicitly approved.
**Tests:** missing confirmation and duplicate action.

### F-008 — `record_response_outcome`
**Input:** action ID, observed outcome, supporting evidence.
**Output:** outcome record.
**Dependencies:** F-007, C-005.
**Rules:** distinguish user-reported outcomes from independently verified outcomes.
**Tests:** unsupported resolution and repeated submission.

### F-009 — `generate_private_incident_report`
**Input:** selected incident, evidence IDs, export permissions.
**Output:** minimally scoped report with manifest.
**Dependencies:** F-004, A-010.
**Rules:** exclude unrelated people and unsupported inferences.
**Tests:** private-data leakage and missing source references.

### F-010 — `close_or_reopen_incident`
**Input:** incident ID, disposition, rationale, operation ID.
**Output:** versioned incident state.
**Dependencies:** F-001–F-009.
**Rules:** closure is not proof that allegations were true or false; reopening preserves the previous state.
**Tests:** repeated closure, conflicting disposition, later contradictory evidence.

## 7. ORGANELLE G — TIMELINE, SEARCH AND WEAK SIGNALS

### G-001 — `normalize_event_time`
**Input:** source timestamp, timezone or uncertainty, timestamp provenance.
**Output:** normalized time interval.
**Dependencies:** A-001.
**Rules:** preserve uncertainty and original timestamp; never silently invent a time zone.
**Tests:** daylight-saving transitions and missing offsets.

### G-002 — `build_encounter_timeline`
**Input:** encounter ID, snapshot ID.
**Output:** chronologically sorted events with provenance.
**Dependencies:** B-001–B-010, G-001.
**Rules:** deterministic tie-breaking; uncertain times remain uncertain.
**Tests:** equal timestamps and corrected timestamps.

### G-003 — `search_claims`
**Input:** authorized query, filters, snapshot ID.
**Output:** matching claims with epistemic status and provenance.
**Dependencies:** C-001–C-010, A-009.
**Rules:** deterministic filters; no hidden accusation ranking.
**Tests:** empty query, unauthorized results, contradictory claims.

### G-004 — `compare_claim_variants`
**Input:** two claim revisions, comparison policy.
**Output:** textual differences and semantic comparison candidates.
**Dependencies:** C-001, C-004.
**Rules:** distinguish literal difference from inferred meaning.
**Tests:** paraphrases, negation, missing context.

### G-005 — `identify_missing_evidence`
**Input:** claim ID, verification policy.
**Output:** checklist of unmet verification requirements.
**Dependencies:** C-005–C-010.
**Rules:** missing evidence is not evidence of deception.
**Tests:** complete and incomplete evidence sets.

### G-006 — `compute_source_lineage`
**Input:** evidence ID or claim ID.
**Output:** source dependency graph and common-origin warnings.
**Dependencies:** C-002, C-005–C-008, E-006.
**Rules:** do not count derivative reports as independent confirmation.
**Tests:** circular reporting and hidden shared sources.

### G-007 — `rank_review_priority`
**Input:** incident, documented impact, urgency, user-selected policy.
**Output:** deterministic review priority and explanation.
**Dependencies:** F-001, G-005.
**Rules:** prioritize concrete consequences and immediate safety needs, not presumed character or intent.
**Tests:** low-impact rumor versus time-sensitive business deadline.

### G-008 — `detect_timeline_conflicts`
**Input:** claims, encounters, documented time intervals.
**Output:** temporal conflicts and ambiguity warnings.
**Dependencies:** G-001–G-002, C-004.
**Rules:** temporal incompatibility is not automatically proof of lying.
**Tests:** overlapping uncertain intervals and incorrect clock settings.

### G-009 — `generate_daily_review`
**Input:** date range, user-selected scope, snapshot ID.
**Output:** incident summary, outstanding verification tasks, resolved matters.
**Dependencies:** G-002–G-007, F-010.
**Rules:** no unsupported trend claims or automatic person-level suspicion scores.
**Tests:** empty day, duplicate events, retracted claims.

### G-010 — `explain_graph_finding`
**Input:** graph result, source paths, question.
**Output:** evidence-grounded explanation with citations to internal record IDs.
**Dependencies:** E-005–E-010, G-003–G-006.
**Rules:** optional AI may draft; deterministic validation rejects claims without supporting paths.
**Tests:** invented connection, unsupported motive, missing source.

## 8. ORGANELLE H — PRIVACY, SECURITY AND RETENTION

### H-001 — `encrypt_local_artifact`
**Input:** artifact bytes, managed key reference, encryption version.
**Output:** authenticated ciphertext and metadata.
**Dependencies:** A-009.
**Rules:** use a vetted authenticated-encryption library; never invent cryptographic primitives.
**Tests:** wrong key, tampered ciphertext, interrupted writes.

### H-002 — `decrypt_authorized_artifact`
**Input:** artifact ID, authorized key reference, access context.
**Output:** plaintext in the minimum permitted scope.
**Dependencies:** H-001, A-009.
**Rules:** deny unauthorized access; never log plaintext secrets.
**Tests:** revoked permission and authentication failure.

### H-003 — `evaluate_retention_policy`
**Input:** record type, age, legal hold, user policy.
**Output:** retain, review, or eligible-for-deletion decision.
**Dependencies:** A-009.
**Rules:** explicit policy; no automatic deletion of held evidence.
**Tests:** legal hold and expired retention period.

### H-004 — `delete_authorized_record`
**Input:** record ID, authorization, deletion policy.
**Output:** deletion result and audit receipt.
**Dependencies:** H-003, A-005–A-009.
**Rules:** respect dependencies, backups, and applicable retention requirements; never claim physical erasure unless verified.
**Tests:** timeout after downstream success and duplicate delivery.

### H-005 — `redact_export_fields`
**Input:** report, redaction policy, approved field list.
**Output:** redacted report and transformation manifest.
**Dependencies:** A-010, A-009.
**Rules:** redact unrelated private data while preserving necessary provenance.
**Tests:** indirect identifiers and accidental unredacted metadata.

### H-006 — `verify_export_integrity`
**Input:** exported bundle, manifest.
**Output:** verified or failed integrity result.
**Dependencies:** A-007, A-010.
**Rules:** hash verification proves file integrity relative to the manifest, not truth of the contents.
**Tests:** tampered file and altered manifest.

### H-007 — `record_access_event`
**Input:** actor, object, action, authorization result.
**Output:** privacy audit event.
**Dependencies:** A-006, A-009.
**Rules:** record access metadata without unnecessarily duplicating sensitive content.
**Tests:** denied access and audit-storage failure.

### H-008 — `revoke_access_grant`
**Input:** grant ID, authorized revocation request.
**Output:** revocation receipt.
**Dependencies:** A-009, A-006.
**Rules:** prevent future authorized reads under the revoked grant; account for already-exported copies.
**Tests:** replay and stale authorization cache.

### H-009 — `sanitize_untrusted_import`
**Input:** imported text, metadata, attachment manifest.
**Output:** validated artifact or rejection report.
**Dependencies:** B-010, A-007.
**Rules:** treat embedded instructions as untrusted data; prevent path traversal and unsafe file handling.
**Tests:** malicious filenames, malformed metadata, instruction injection.

### H-010 — `audit_privacy_boundary`
**Input:** action, actor, object references, policy version.
**Output:** allow/deny decision with reason.
**Dependencies:** A-009, H-007.
**Rules:** deny bulk collection, unauthorized sharing, and out-of-scope identity lookup.
**Tests:** privilege escalation, cross-user leakage, unauthorized graph expansion.

## 9. ORGANELLE I — RECEIPTS, TESTING AND OPERATIONS

### I-001 — `create_operation_receipt`
**Input:** operation ID, input digest, outcome, affected record IDs.
**Output:** immutable receipt.
**Dependencies:** A-005–A-006.
**Rules:** bind receipt to the exact operation and committed result.
**Tests:** mismatched digest and duplicate receipt.

### I-002 — `verify_receipt_chain`
**Input:** receipt sequence, checkpoint or trusted head.
**Output:** valid chain or first detected inconsistency.
**Dependencies:** I-001, A-007.
**Rules:** hash chaining detects certain changes; trust requires a protected checkpoint or independent witness.
**Tests:** missing receipt, reordered entries, forged head.

### I-003 — `run_contract_test_suite`
**Input:** function ID, contract version, test manifest.
**Output:** individual test outcomes.
**Dependencies:** all relevant function implementations.
**Rules:** report each assertion; no aggregate green result that hides failures.
**Tests:** deliberate contract violation and missing test case.

### I-004 — `run_idempotency_test_suite`
**Input:** mutation function, fixed test fixtures.
**Output:** replay, conflict, concurrency, and crash-recovery results.
**Dependencies:** A-004–A-008.
**Rules:** verify database state and external side effects, not just return values.
**Tests:** parallel duplicate requests and process restart.

### I-005 — `run_graph_adversarial_suite`
**Input:** synthetic graph fixtures and threat scenarios.
**Output:** false-link, hearsay-loop, provenance, and traversal-limit results.
**Dependencies:** E-001–E-010.
**Rules:** synthetic identities only; test must not require building real-person suspicion profiles.
**Tests:** unrelated actors, copied rumors, mistaken matches, cycles.

### I-006 — `run_recording_failure_suite`
**Input:** simulated capture failures.
**Output:** durable recovery and truthful session-status results.
**Tests:** disk full, permission revoked, killed process, truncated file.

### I-007 — `run_privacy_red_team_suite`
**Input:** access-control fixtures and attack manifest.
**Output:** per-attack result, leaked data, and remediation references.
**Dependencies:** H-001–H-010.
**Rules:** test unauthorized exports, identity inference, and cross-scope reads.
**Tests:** privilege escalation and sensitive-data leakage.

### I-008 — `generate_build_status`
**Input:** function registry, dependency graph, latest test receipts.
**Output:** `PROVEN`, `DISPROVEN`, `UNKNOWN` plus `DONE`, `IN_FLIGHT`, `QUEUED`, or `BLOCKED`.
**Dependencies:** I-001–I-007.
**Rules:** queued does not mean unknown; claimed completion requires the relevant test evidence.
**Tests:** stale test receipt, missing implementation, blocked dependency.

### I-009 — `reconcile_pending_outbox`
**Input:** pending side-effect records, delivery status.
**Output:** reconciled state and retry decisions.
**Dependencies:** A-005, A-008.
**Rules:** use idempotent downstream delivery; uncertain delivery remains pending until resolved.
**Tests:** timeout after downstream success and duplicate delivery.

### I-010 — `produce_release_manifest`
**Input:** source revision, function registry version, test receipts, build artifacts.
**Output:** versioned release manifest.
**Dependencies:** I-001–I-009.
**Rules:** release claims reference actual artifacts and test outcomes.
**Tests:** missing artifact, stale test result, mismatched source revision.

## 10. ORGANELLE J — USER EXPERIENCE AND RECOVERY

### J-001 — `open_quick_capture`
**Input:** user action, permitted capture mode.
**Output:** ready capture interface.
**Dependencies:** B-001, A-009.
**Rules:** no covert capture; show active permissions and recording status.
**Tests:** permission denial and rapid repeated taps.

### J-002 — `save_quick_incident`
**Input:** operation ID, short note, optional encounter reference.
**Output:** durable incident record.
**Dependencies:** B-001, B-003, A-005.
**Rules:** minimal required fields; preserve unsaved input through recoverable failures where possible.
**Tests:** offline use, repeated submission, interrupted save.

### J-003 — `present_uncertainty_labels`
**Input:** claim status, source relations, evidence state.
**Output:** consistent UI labels and explanations.
**Dependencies:** C-010.
**Rules:** never use “liar” as a system verdict.
**Tests:** unknown, contradicted, retracted, and verified states.

### J-004 — `request_user_review`
**Input:** proposed identity match, claim interpretation, or response draft.
**Output:** explicit accept, reject, edit, or defer decision.
**Dependencies:** D-004, F-005, G-010.
**Rules:** no silent approval; persist decisions idempotently.
**Tests:** canceled review, duplicate approval, changed proposal.

### J-005 — `undo_reversible_action`
**Input:** original action ID, authorized actor, reason.
**Output:** compensating event or refusal.
**Dependencies:** A-006, I-001.
**Rules:** compensate instead of rewriting immutable history.
**Tests:** already-compensated action and irreversible operation.

### J-006 — `explain_record_status`
**Input:** record ID.
**Output:** concise explanation of what exists, what is missing, and what has been verified.
**Dependencies:** C-010, B-006, I-001.
**Rules:** derive statements from stored state; do not infer unrecorded events.
**Tests:** missing media and conflicting status indicators.

### J-007 — `search_local_incidents`
**Input:** query, time range, filters.
**Output:** authorized local records.
**Dependencies:** G-003, A-009.
**Rules:** local-first; no external identity lookup as a hidden side effect.
**Tests:** offline mode and access filtering.

### J-008 — `create_recovery_checkpoint`
**Input:** database revision, artifact manifest, key-availability status.
**Output:** integrity-checked recovery checkpoint.
**Dependencies:** A-007, I-002, H-001.
**Rules:** a checkpoint must state what it does and does not protect.
**Tests:** missing artifact, unavailable encryption key, incomplete checkpoint.

### J-009 — `restore_from_checkpoint`
**Input:** checkpoint, artifacts, verification policy.
**Output:** restored state and reconciliation report.
**Dependencies:** J-008, A-008, I-002.
**Rules:** verify integrity before trusting restored records; surface missing or conflicting data.
**Tests:** corrupted checkpoint and partial restoration.

### J-010 — `generate_next_action_checklist`
**Input:** incident state, missing evidence, documented impact, user policy.
**Output:** prioritized actionable checklist.
**Dependencies:** F-004, G-005, G-007, J-006.
**Rules:** recommend evidence gathering, clarification, or disengagement proportionate to the facts; never recommend retaliation or confrontation based on an unverified identity.
**Tests:** no evidence, immediate safety concern, resolved dispute.

## 11. CANONICAL DATA MODEL

Implement the minimum schema first:

```text
Operation
  operation_id UNIQUE
  input_digest
  operation_type
  state
  result_reference
  receipt_id

Encounter
  encounter_id UNIQUE
  revision
  occurred_at
  time_uncertainty
  notes_reference

RecordingSession
  session_id UNIQUE
  encounter_id
  state
  chunk_manifest
  completeness_status

Claim
  claim_id UNIQUE
  encounter_id
  revision
  content
  quotation_type
  epistemic_status

Evidence
  evidence_id UNIQUE
  artifact_hash
  provenance_reference
  source_relation
  integrity_status

PersonReference
  person_ref_id UNIQUE
  user_assigned_label
  lifecycle_status

Assertion
  assertion_id UNIQUE
  subject_ref
  predicate
  object_ref
  source_ref
  status
  revision

GraphEdge
  edge_id UNIQUE
  source_node
  target_node
  relation_type
  evidence_ref
  validity_status

ImpactRecord
  impact_id UNIQUE
  claim_ref
  impact_type
  observed_consequence
  causal_status

Receipt
  receipt_id UNIQUE
  operation_id UNIQUE
  input_digest
  result_digest
  previous_receipt_hash
  committed_at
```

Use SQLite initially with transactions, foreign keys, uniqueness constraints, and an append-only application audit log. A graph engine is optional until measured traversal needs justify it.

## 12. BUILD ORDER AND ACCEPTANCE GATES

### Phase 1 — Durable capture
Implement A-001–A-010, B-001–B-010, I-001, I-004, J-001, J-002, J-006.

**Acceptance:** interrupted recordings cannot masquerade as completed recordings; exact replays do not create duplicates; evidence remains attributable to its source.

### Phase 2 — Evidence and provenance
Implement C-001–C-010, G-001–G-006, J-003.

**Acceptance:** every claim has an explicit provenance state; unsupported claims cannot become verified; derivative reports are not counted as independent evidence.

### Phase 3 — Bounded graph
Implement D-001–D-010, E-001–E-010, I-005.

**Acceptance:** one- and two-hop traversal is bounded, reproducible, and explainable; identity corrections invalidate dependent results.

### Phase 4 — Reputation protection
Implement F-001–F-010, G-007–G-010, J-004, J-010.

**Acceptance:** produce a factual dispute summary and reviewable clarification without inventing speakers, motives, quotations, or business losses.

### Phase 5 — Security and recovery
Implement H-001–H-010, I-002–I-003, I-006–I-010, J-005, J-008–J-009.

**Acceptance:** access control, privacy boundaries, retention, recovery, and release claims are independently tested.

## 13. GLOBAL RED-TEAM FIXTURE SET

Every release MUST include synthetic fixtures for:

1. One claim reported by five people, all originating from the same source.
2. Two unrelated people making identical statements.
3. A false transcription generated by the model.
4. A partially missing recording.
5. A person incorrectly linked to an encounter.
6. A relationship inferred solely from co-location.
7. A corrected identity after a report has been exported.
8. A business transaction that failed for an unrelated reason.
9. A user reusing an operation ID with modified input.
10. Two concurrent writes with the same operation ID.
11. A process crash between data commit and external delivery.
12. A deleted or retracted source still referenced by an old graph result.
13. A malicious imported document containing prompt injection.
14. An unauthorized request to export another person's records.
15. An ambiguous timestamp and an uncertain quotation.
16. A genuine contradiction with no sufficient evidence to decide which account is correct.

Expected outcome for each fixture: explicit result, test receipt, no fabricated certainty, no unauthorized side effect, and no silent data loss.

## 14. DEFINITION OF DONE

A function is `DONE` only when:

- Its implementation exists at a declared repository path.
- Its typed input/output contract is enforced.
- Its idempotency behavior is tested, where applicable.
- Its failure modes are explicit.
- Its dependencies are satisfied.
- Positive and negative tests are executed.
- Relevant replay, concurrency, and recovery tests are executed.
- Security and provenance requirements are met.
- Test output is tied to the exact source revision.
- The function's status is derived from evidence, not an agent's self-certification.

Never mark an entire organelle complete because its happy-path tests pass. Never mark the product complete because all functions compile.

**First deliverable:** a compiling Rust workspace, the shared types, transactional operation ledger, receipt model, schema migrations, and the first vertical slice: create encounter → append note → register evidence → build claim → generate provenance-linked dispute summary → replay the same operations without duplicates.

**Product invariant:** Snakes in the Grass protects the user's ability to establish what happened and respond proportionately. It does not presume that strangers are lying, attempt to infer hidden motives, or turn uncertain social connections into accusations.

### Machine handoff

Send this registry to your coding agent with one final execution constraint:

> Implement the registry in dependency order. Inspect the actual repositories before choosing paths. Convert every function ID into a tracked work item with exact source paths, dependencies, contract tests, negative tests, and a completion receipt. Parallelize only independent worktrees. Inspect the actual repositories before choosing paths. Integrate continuously. Run the hostile suite before declaring a phase done. Do not fabricate completed work, suppress failures, or expand scope without updating the registry. Start with Phase 1 and deliver the first compiling, tested vertical slice before proceeding.
