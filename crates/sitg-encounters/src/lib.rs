//! SITG organelle B slice — encounter capture.
//!
//! B-001 `create_encounter`: one logical encounter per operation ID.
//! B-003 `append_encounter_note`: versioned notes; replay cannot append twice.
//! (Recording sessions B-004..B-007 land in Phase 1 wave 2.)

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use sitg_core::{canonicalize, derive_id, namespace, BeginOutcome, CoreError, Store};
use sitg_types::{EncounterId, OperationId, Receipt};

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS encounters (
    encounter_id TEXT PRIMARY KEY,
    operation_id TEXT NOT NULL UNIQUE REFERENCES operations(operation_id),
    occurred_at  TEXT NOT NULL,
    location     TEXT,
    notes        TEXT
);
CREATE TABLE IF NOT EXISTS encounter_notes (
    note_id      TEXT PRIMARY KEY,
    encounter_id TEXT NOT NULL REFERENCES encounters(encounter_id),
    operation_id TEXT NOT NULL UNIQUE REFERENCES operations(operation_id),
    content      TEXT NOT NULL,
    source_type  TEXT NOT NULL
);
"#;

#[derive(Debug, thiserror::Error)]
pub enum EncounterError {
    #[error(transparent)]
    Core(#[from] CoreError),
    #[error("encounter not found: {0}")]
    NotFound(EncounterId),
    #[error("serialization: {0}")]
    Serialization(String),
    #[error("operation {0} is held by another caller and did not commit in time")]
    Contended(OperationId),
}

#[derive(Serialize)]
struct CreateEncounterInput<'a> {
    occurred_at: &'a str,
    location: Option<&'a str>,
    notes: Option<&'a str>,
}

#[derive(Serialize)]
struct AppendNoteInput<'a> {
    encounter_id: EncounterId,
    content: &'a str,
    source_type: &'a str,
}

/// B-001. Replay returns the original encounter ID and receipt; a reused
/// operation ID with different input fails with `IdempotencyConflict`.
pub fn create_encounter(
    store: &Store,
    op_id: OperationId,
    occurred_at: &str,
    location: Option<&str>,
    notes: Option<&str>,
) -> Result<(EncounterId, Receipt), EncounterError> {
    let input = CreateEncounterInput { occurred_at, location, notes };
    let (_, digest) =
        canonicalize(&input).map_err(|e| EncounterError::Serialization(e.to_string()))?;
    match store.begin_operation(op_id, digest, "b-001.create_encounter")? {
        BeginOutcome::Replay(receipt) => {
            let enc_id = fetch_encounter_by_op(store, op_id)?;
            Ok((enc_id, receipt))
        }
        BeginOutcome::InProgress => {
            // Concurrent replay: the owner will commit; wait for its receipt.
            let receipt = await_receipt(store, op_id)?;
            let enc_id = fetch_encounter_by_op(store, op_id)?;
            Ok((enc_id, receipt))
        }
        BeginOutcome::New => {
            let enc_id = derive_id(&namespace(), "encounter", &op_id);
            store.with_conn(|conn| {
                conn.execute(
                    "INSERT INTO encounters (encounter_id, operation_id, occurred_at, location, notes)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        enc_id.to_string(),
                        op_id.to_string(),
                        occurred_at,
                        location,
                        notes
                    ],
                )
                .map_err(CoreError::from)?;
                Ok(())
            })?;
            let result = serde_json::json!({ "encounter_id": enc_id }).to_string();
            let receipt = store.commit_operation(
                op_id,
                &result,
                &[format!("encounter:{enc_id}")],
                "user",
            )?;
            Ok((enc_id, receipt))
        }
    }
}

/// B-003. Notes are versioned records; the operation ID gates duplicates.
pub fn append_encounter_note(
    store: &Store,
    op_id: OperationId,
    encounter_id: EncounterId,
    content: &str,
    source_type: &str,
) -> Result<(uuid::Uuid, Receipt), EncounterError> {
    let input = AppendNoteInput { encounter_id, content, source_type };
    let (_, digest) =
        canonicalize(&input).map_err(|e| EncounterError::Serialization(e.to_string()))?;
    match store.begin_operation(op_id, digest, "b-003.append_encounter_note")? {
        BeginOutcome::Replay(receipt) => {
            let note_id = fetch_note_by_op(store, op_id)?;
            Ok((note_id, receipt))
        }
        BeginOutcome::InProgress => {
            let receipt = await_receipt(store, op_id)?;
            let note_id = fetch_note_by_op(store, op_id)?;
            Ok((note_id, receipt))
        }
        BeginOutcome::New => {
            let note_id = derive_id(&namespace(), "note", &op_id);
            store.with_conn(|conn| {
                conn.execute(
                    "INSERT INTO encounter_notes
                     (note_id, encounter_id, operation_id, content, source_type)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        note_id.to_string(),
                        encounter_id.to_string(),
                        op_id.to_string(),
                        content,
                        source_type
                    ],
                )
                .map_err(CoreError::from)?;
                Ok(())
            })?;
            let result = serde_json::json!({ "note_id": note_id }).to_string();
            let receipt = store.commit_operation(
                op_id,
                &result,
                &[format!("encounter:{encounter_id}"), format!("note:{note_id}")],
                "user",
            )?;
            Ok((note_id, receipt))
        }
    }
}

fn fetch_encounter_by_op(store: &Store, op_id: OperationId) -> Result<EncounterId, EncounterError> {
    let s: Option<String> = store.with_conn(|conn| {
        conn.query_row(
            "SELECT encounter_id FROM encounters WHERE operation_id = ?1",
            params![op_id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(CoreError::from)
    })?;
    s.ok_or(EncounterError::NotFound(derive_id(&namespace(), "encounter", &op_id)))
        .and_then(|id| {
            id.parse()
                .map_err(|e| EncounterError::Serialization(format!("bad encounter uuid: {e}")))
        })
}

fn fetch_note_by_op(store: &Store, op_id: OperationId) -> Result<uuid::Uuid, EncounterError> {
    let s: Option<String> = store.with_conn(|conn| {
        conn.query_row(
            "SELECT note_id FROM encounter_notes WHERE operation_id = ?1",
            params![op_id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(CoreError::from)
    })?;
    s.ok_or(EncounterError::Contended(op_id)).and_then(|id| {
        id.parse()
            .map_err(|e| EncounterError::Serialization(format!("bad note uuid: {e}")))
    })
}

fn await_receipt(store: &Store, op_id: OperationId) -> Result<Receipt, EncounterError> {
    for _ in 0..200 {
        if let Some(r) = store.lookup_receipt(op_id)? {
            return Ok(r);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    Err(EncounterError::Contended(op_id))
}
