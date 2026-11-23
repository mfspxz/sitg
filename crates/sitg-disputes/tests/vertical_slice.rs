//! First vertical slice (registry §14):
//! create encounter → append note → register evidence → build claim →
//! link evidence → provenance-linked dispute summary → replay everything
//! without duplicates.
//!
//! Also covers red-team fixtures 9 (reused op ID, changed input → conflict)
//! and 10 (concurrent same op ID → one logical commit).

use sitg_claims as claims;
use sitg_core::{CoreError, Store};
use sitg_disputes::build_dispute_summary;
use sitg_encounters as encounters;
use sitg_types::{EdgeRelation, EpistemicStatus, QuotationType, SourceRelation};
use std::sync::Arc;
use uuid::Uuid;

fn fresh_store() -> Store {
    let store = Store::open_in_memory().expect("open");
    store.migrate(encounters::SCHEMA).expect("encounters schema");
    store.migrate(claims::SCHEMA).expect("claims schema");
    store
}

fn count(store: &Store, table: &str) -> i64 {
    store
        .with_conn(|conn| {
            let n: i64 = conn
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .map_err(CoreError::from)?;
            Ok(n)
        })
        .expect("count")
}

/// The full slice, then exact replay of every operation.
#[test]
fn vertical_slice_then_exact_replay_is_duplicate_free() {
    let store = fresh_store();

    // 1. encounter
    let op_enc = Uuid::new_v4();
    let (enc_id, r_enc) = encounters::create_encounter(
        &store,
        op_enc,
        "2026-10-10T14:00:00-07:00",
        Some("New Westminster"),
        Some("overheard a disputed claim about a deal"),
    )
    .expect("create_encounter");

    // 2. note
    let op_note = Uuid::new_v4();
    let (note_id, _) = encounters::append_encounter_note(
        &store,
        op_note,
        enc_id,
        "speaker unknown; two others present",
        "firsthand",
    )
    .expect("append_note");

    // 3. evidence
    let op_ev = Uuid::new_v4();
    let (ev_id, _) = claims::register_evidence(
        &store,
        op_ev,
        b"fake screenshot bytes",
        "screenshot received via DM from a contact",
        SourceRelation::SecondhandReport,
    )
    .expect("register_evidence");

    // 4. claim
    let op_claim = Uuid::new_v4();
    let (claim_id, _) = claims::create_claim(
        &store,
        op_claim,
        enc_id,
        "the deal fell through because someone talked",
        QuotationType::Paraphrase,
        "unknown-speaker",
    )
    .expect("create_claim");

    // 5. link evidence → claim
    let op_edge = Uuid::new_v4();
    let (_edge_id, _) = claims::link_evidence_to_claim(
        &store,
        op_edge,
        claim_id,
        ev_id,
        EdgeRelation::ReportedBy,
        "screenshot reports the claim secondhand; it does not prove it",
    )
    .expect("link");

    // 6. dispute summary: provenance-linked, uncertainty preserved
    let summary = build_dispute_summary(&store, claim_id).expect("summary");
    assert_eq!(summary.epistemic_status, EpistemicStatus::Unknown);
    assert_eq!(summary.sources.len(), 1);
    assert_eq!(summary.sources[0].source_relation, SourceRelation::SecondhandReport);
    // No firsthand evidence, unknown speaker, no contradictions → unknowns listed.
    assert!(summary.unknowns.iter().any(|u| u.contains("firsthand")));
    assert!(summary.unknowns.iter().any(|u| u.contains("attribution")));
    assert!(summary.unknowns.iter().any(|u| u.contains("contradiction")));

    let counts_before = [
        count(&store, "encounters"),
        count(&store, "encounter_notes"),
        count(&store, "evidence"),
        count(&store, "claims"),
        count(&store, "claim_evidence_edges"),
        count(&store, "receipts"),
    ];

    // 7. exact replay of every op: identical results, zero new rows.
    let (enc_id2, r_enc2) = encounters::create_encounter(
        &store,
        op_enc,
        "2026-10-10T14:00:00-07:00",
        Some("New Westminster"),
        Some("overheard a disputed claim about a deal"),
    )
    .expect("replay encounter");
    assert_eq!(enc_id, enc_id2);
    assert_eq!(r_enc.receipt_id, r_enc2.receipt_id);

    let (note_id2, _) = encounters::append_encounter_note(
        &store, op_note, enc_id, "speaker unknown; two others present", "firsthand",
    )
    .expect("replay note");
    assert_eq!(note_id, note_id2);

    let (ev_id2, _) = claims::register_evidence(
        &store,
        op_ev,
        b"fake screenshot bytes",
        "screenshot received via DM from a contact",
        SourceRelation::SecondhandReport,
    )
    .expect("replay evidence");
    assert_eq!(ev_id, ev_id2);

    let (claim_id2, _) = claims::create_claim(
        &store,
        op_claim,
        enc_id,
        "the deal fell through because someone talked",
        QuotationType::Paraphrase,
        "unknown-speaker",
    )
    .expect("replay claim");
    assert_eq!(claim_id, claim_id2);

    let counts_after = [
        count(&store, "encounters"),
        count(&store, "encounter_notes"),
        count(&store, "evidence"),
        count(&store, "claims"),
        count(&store, "claim_evidence_edges"),
        count(&store, "receipts"),
    ];
    assert_eq!(counts_before, counts_after, "replay must not create duplicates");

    // Receipt chain verifies end to end.
    let verdict = store.verify_receipt_chain().expect("chain verify");
    assert!(verdict.valid);
    assert_eq!(verdict.checked, 5);
}

/// Red-team fixture 9: same operation ID, changed input → IDEMPOTENCY_CONFLICT.
#[test]
fn reused_operation_id_with_changed_input_conflicts() {
    let store = fresh_store();
    let op = Uuid::new_v4();
    encounters::create_encounter(&store, op, "2026-10-10T14:00:00-07:00", None, Some("a"))
        .expect("first");
    let err = encounters::create_encounter(&store, op, "2026-10-10T15:00:00-07:00", None, Some("b"))
        .expect_err("must conflict");
    assert!(
        matches!(err, encounters::EncounterError::Core(CoreError::IdempotencyConflict(_))),
        "unexpected error: {err:?}"
    );
    assert_eq!(count(&store, "encounters"), 1);
}

/// Red-team fixture 10: concurrent identical writes → one logical commit.
#[test]
fn concurrent_identical_writes_yield_one_commit() {
    let store = Arc::new(fresh_store());
    let op = Uuid::new_v4();
    let mut handles = Vec::new();
    for _ in 0..8 {
        let s = Arc::clone(&store);
        handles.push(std::thread::spawn(move || {
            encounters::create_encounter(
                &s,
                op,
                "2026-10-10T14:00:00-07:00",
                Some("New Westminster"),
                Some("concurrent"),
            )
        }));
    }
    let mut ids = Vec::new();
    for h in handles {
        let (id, _r) = h.join().expect("thread").expect("create");
        ids.push(id);
    }
    assert!(ids.iter().all(|id| *id == ids[0]), "all must see one encounter");
    assert_eq!(count(&store, "encounters"), 1);
    assert_eq!(count(&store, "receipts"), 1);
}

/// Empty claim content is rejected before any mutation.
#[test]
fn empty_claim_rejected() {
    let store = fresh_store();
    let op_enc = Uuid::new_v4();
    let (enc_id, _) =
        encounters::create_encounter(&store, op_enc, "2026-10-10T14:00:00-07:00", None, None)
            .expect("encounter");
    let err = claims::create_claim(
        &store,
        Uuid::new_v4(),
        enc_id,
        "   ",
        QuotationType::Uncertain,
        "unknown",
    )
    .expect_err("empty claim must fail");
    assert!(matches!(err, claims::ClaimError::EmptyClaim));
    assert_eq!(count(&store, "claims"), 0);
}
