//! SQLite-backed operation ledger, receipt chain, and audit log.
//! Registry: A-003..A-006, A-008, I-001, I-002.
//!
//! The `operations` table is the idempotency gate: `operation_id` is the
//! PRIMARY KEY, so the database — not application code — decides who owns an
//! operation. Mutation + receipt commit atomically in one transaction.

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use sitg_types::{ContentHash, OperationId, Receipt, ReceiptId};
use std::sync::Mutex;

use super::{sha256, CoreError};

/// Core schema. Domain crates add their own tables via [`Store::migrate`].
pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS operations (
    operation_id   TEXT PRIMARY KEY,
    input_digest   BLOB NOT NULL,
    operation_type TEXT NOT NULL,
    state          TEXT NOT NULL, -- new | in_progress | committed | failed
    result_json    TEXT,
    created_at     TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS receipts (
    receipt_id           TEXT PRIMARY KEY,
    operation_id         TEXT NOT NULL UNIQUE REFERENCES operations(operation_id),
    input_digest         BLOB NOT NULL,
    result_digest        BLOB NOT NULL,
    previous_receipt_hash BLOB NOT NULL,
    chain_hash           BLOB NOT NULL,
    committed_at         TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS audit_events (
    seq        INTEGER PRIMARY KEY AUTOINCREMENT,
    actor      TEXT NOT NULL,
    operation  TEXT NOT NULL,
    object_ref TEXT NOT NULL,
    outcome    TEXT NOT NULL,
    ts         TEXT NOT NULL
);
"#;

pub struct Store {
    inner: Mutex<Connection>,
}

/// A-004 outcome.
#[derive(Debug)]
pub enum BeginOutcome {
    /// Caller owns this operation; do the work, then commit.
    New,
    /// Exact replay; nothing to do.
    Replay(Receipt),
    /// Another caller holds it; wait or retry.
    InProgress,
}

#[derive(Debug)]
pub struct ChainVerdict {
    pub valid: bool,
    pub checked: usize,
    pub first_bad: Option<ReceiptId>,
}

fn hash_from_db(v: Vec<u8>) -> Result<ContentHash, CoreError> {
    v.try_into()
        .map_err(|_| CoreError::Serialization("stored hash has wrong length".into()))
}

fn now_utc() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

impl Store {
    pub fn open_in_memory() -> Result<Self, CoreError> {
        let conn = Connection::open_in_memory()?;
        let s = Store { inner: Mutex::new(conn) };
        s.migrate(SCHEMA)?;
        Ok(s)
    }

    pub fn open(path: &str) -> Result<Self, CoreError> {
        let conn = Connection::open(path)?;
        let s = Store { inner: Mutex::new(conn) };
        s.migrate(SCHEMA)?;
        s.migrate("PRAGMA journal_mode=WAL;")?;
        s.migrate("PRAGMA foreign_keys=ON;")?;
        Ok(s)
    }

    /// Apply additional DDL (domain-crate schemas).
    pub fn migrate(&self, sql: &str) -> Result<(), CoreError> {
        let conn = self.inner.lock().expect("store mutex poisoned");
        conn.execute_batch(sql)?;
        Ok(())
    }

    /// A-002 — validate_operation_id: reject malformed identifiers before any
    /// mutation. (Uuid parsing already guarantees shape; nil is rejected.)
    pub fn validate_operation_id(op_id: &OperationId) -> Result<(), CoreError> {
        if op_id.is_nil() {
            return Err(CoreError::InvalidOperationId("nil UUID".into()));
        }
        Ok(())
    }

    /// A-004 — begin_idempotent_operation. Atomic unique-key claim.
    pub fn begin_operation(
        &self,
        op_id: OperationId,
        digest: ContentHash,
        op_type: &str,
    ) -> Result<BeginOutcome, CoreError> {
        Self::validate_operation_id(&op_id)?;
        let mut conn = self.inner.lock().expect("store mutex poisoned");
        let tx = conn.transaction()?;
        let inserted = tx.execute(
            "INSERT OR IGNORE INTO operations
             (operation_id, input_digest, operation_type, state, created_at)
             VALUES (?1, ?2, ?3, 'new', ?4)",
            params![op_id.to_string(), &digest[..], op_type, now_utc()],
        )?;
        if inserted == 1 {
            tx.commit()?;
            return Ok(BeginOutcome::New);
        }
        let (state, stored): (String, Vec<u8>) = tx.query_row(
            "SELECT state, input_digest FROM operations WHERE operation_id = ?1",
            params![op_id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if stored.as_slice() != digest {
            // Never silently reuse an operation ID for different inputs.
            return Err(CoreError::IdempotencyConflict(op_id));
        }
        let outcome = match state.as_str() {
            "committed" => {
                let receipt = lookup_receipt_tx(&tx, op_id)?.ok_or(CoreError::NotFound(op_id))?;
                BeginOutcome::Replay(receipt)
            }
            _ => BeginOutcome::InProgress,
        };
        tx.commit()?;
        Ok(outcome)
    }

    /// A-005 — commit_operation_result. Mutation, receipt, and audit commit
    /// atomically. Re-committing a committed op returns the original receipt.
    pub fn commit_operation(
        &self,
        op_id: OperationId,
        result_json: &str,
        affected: &[String],
        actor: &str,
    ) -> Result<Receipt, CoreError> {
        let mut conn = self.inner.lock().expect("store mutex poisoned");
        let tx = conn.transaction()?;
        let state: Option<String> = tx
            .query_row(
                "SELECT state FROM operations WHERE operation_id = ?1",
                params![op_id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        match state.as_deref() {
            None => return Err(CoreError::NotFound(op_id)),
            Some("committed") => {
                let receipt = lookup_receipt_tx(&tx, op_id)?.ok_or(CoreError::NotFound(op_id))?;
                tx.commit()?;
                return Ok(receipt);
            }
            Some("failed") => return Err(CoreError::FailedState(op_id)),
            _ => {}
        }
        let input_digest: Vec<u8> = tx.query_row(
            "SELECT input_digest FROM operations WHERE operation_id = ?1",
            params![op_id.to_string()],
            |r| r.get(0),
        )?;
        let input_digest = hash_from_db(input_digest)?;
        let result_digest = sha256(result_json.as_bytes());
        let receipt_id = super::derive_id(&super::namespace(), "receipt", &op_id);
        let prev: Option<Vec<u8>> = tx
            .query_row("SELECT chain_hash FROM receipts ORDER BY rowid DESC LIMIT 1", [], |r| {
                r.get(0)
            })
            .optional()?;
        let previous_receipt_hash = prev.map(hash_from_db).transpose()?.unwrap_or([0u8; 32]);

        let mut chain_input = Vec::with_capacity(32 + 16 + 16 + 32 + 32);
        chain_input.extend_from_slice(&previous_receipt_hash);
        chain_input.extend_from_slice(receipt_id.as_bytes());
        chain_input.extend_from_slice(op_id.as_bytes());
        chain_input.extend_from_slice(&input_digest);
        chain_input.extend_from_slice(&result_digest);
        let chain_hash = sha256(&chain_input);

        let committed_at = now_utc();
        tx.execute(
            "INSERT INTO receipts
             (receipt_id, operation_id, input_digest, result_digest,
              previous_receipt_hash, chain_hash, committed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                receipt_id.to_string(),
                op_id.to_string(),
                &input_digest[..],
                &result_digest[..],
                &previous_receipt_hash[..],
                &chain_hash[..],
                committed_at,
            ],
        )?;
        tx.execute(
            "UPDATE operations SET state = 'committed', result_json = ?2 WHERE operation_id = ?1",
            params![op_id.to_string(), result_json],
        )?;
        for object_ref in affected {
            tx.execute(
                "INSERT INTO audit_events (actor, operation, object_ref, outcome, ts)
                 VALUES (?1, ?2, ?3, 'committed', ?4)",
                params![actor, op_id.to_string(), object_ref, committed_at],
            )?;
        }
        tx.commit()?;
        Ok(Receipt {
            receipt_id,
            operation_id: op_id,
            input_digest,
            result_digest,
            previous_receipt_hash,
            committed_at,
        })
    }

    /// Mark an operation failed (A-008 recovery bookkeeping).
    pub fn fail_operation(&self, op_id: OperationId, reason: &str) -> Result<(), CoreError> {
        let conn = self.inner.lock().expect("store mutex poisoned");
        conn.execute(
            "UPDATE operations SET state = 'failed' WHERE operation_id = ?1",
            params![op_id.to_string()],
        )?;
        conn.execute(
            "INSERT INTO audit_events (actor, operation, object_ref, outcome, ts)
             VALUES ('system', ?1, ?1, ?2, ?3)",
            params![op_id.to_string(), format!("failed: {reason}"), now_utc()],
        )?;
        Ok(())
    }

    /// A-003 — lookup_operation_receipt. Read-only; never creates a receipt.
    pub fn lookup_receipt(&self, op_id: OperationId) -> Result<Option<Receipt>, CoreError> {
        let conn = self.inner.lock().expect("store mutex poisoned");
        lookup_receipt_conn(&conn, op_id)
    }

    /// A-006 — append_audit_event. Append-only; no updates or deletes exist.
    pub fn append_audit_event(
        &self,
        actor: &str,
        operation: &str,
        object_ref: &str,
        outcome: &str,
    ) -> Result<(), CoreError> {
        let conn = self.inner.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO audit_events (actor, operation, object_ref, outcome, ts)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![actor, operation, object_ref, outcome, now_utc()],
        )?;
        Ok(())
    }

    /// I-002 — verify_receipt_chain. Walks the chain; reports the first
    /// inconsistency. Trust still requires a protected checkpoint (registry).
    pub fn verify_receipt_chain(&self) -> Result<ChainVerdict, CoreError> {
        let conn = self.inner.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT receipt_id, operation_id, input_digest, result_digest,
                    previous_receipt_hash, chain_hash
             FROM receipts ORDER BY rowid",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Vec<u8>>(2)?,
                r.get::<_, Vec<u8>>(3)?,
                r.get::<_, Vec<u8>>(4)?,
                r.get::<_, Vec<u8>>(5)?,
            ))
        })?;
        let mut expected_prev = [0u8; 32];
        let mut checked = 0;
        for row in rows {
            let (rid_s, oid_s, in_d, res_d, prev_h, chain_h) = row?;
            checked += 1;
            let receipt_id: ReceiptId = rid_s.parse().map_err(|_| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Text,
                    Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "bad receipt uuid",
                    )),
                )
            })?;
            let op_id: OperationId = oid_s.parse().map_err(|_| {
                rusqlite::Error::FromSqlConversionFailure(
                    1,
                    rusqlite::types::Type::Text,
                    Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "bad operation uuid",
                    )),
                )
            })?;
            let input_digest = hash_from_db(in_d)?;
            let result_digest = hash_from_db(res_d)?;
            let prev_hash = hash_from_db(prev_h)?;
            let stored_chain = hash_from_db(chain_h)?;
            if prev_hash != expected_prev {
                return Ok(ChainVerdict { valid: false, checked, first_bad: Some(receipt_id) });
            }
            let mut chain_input = Vec::with_capacity(112);
            chain_input.extend_from_slice(&prev_hash);
            chain_input.extend_from_slice(receipt_id.as_bytes());
            chain_input.extend_from_slice(op_id.as_bytes());
            chain_input.extend_from_slice(&input_digest);
            chain_input.extend_from_slice(&result_digest);
            if sha256(&chain_input) != stored_chain {
                return Ok(ChainVerdict { valid: false, checked, first_bad: Some(receipt_id) });
            }
            expected_prev = stored_chain;
        }
        Ok(ChainVerdict { valid: true, checked, first_bad: None })
    }

    /// Raw handle for domain crates' read queries.
    pub fn with_conn<T, F>(&self, f: F) -> Result<T, CoreError>
    where
        F: FnOnce(&Connection) -> Result<T, CoreError>,
    {
        let conn = self.inner.lock().expect("store mutex poisoned");
        f(&conn)
    }
}

fn lookup_receipt_conn(conn: &Connection, op_id: OperationId) -> Result<Option<Receipt>, CoreError> {
    let row: Option<(String, Vec<u8>, Vec<u8>, Vec<u8>, String)> = conn
        .query_row(
            "SELECT receipt_id, input_digest, result_digest, previous_receipt_hash, committed_at
             FROM receipts WHERE operation_id = ?1",
            params![op_id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()?;
    match row {
        None => Ok(None),
        Some((rid, in_d, res_d, prev_h, committed_at)) => Ok(Some(Receipt {
            receipt_id: rid.parse().map_err(|e| {
                CoreError::Serialization(format!("bad receipt uuid: {e}"))
            })?,
            operation_id: op_id,
            input_digest: hash_from_db(in_d)?,
            result_digest: hash_from_db(res_d)?,
            previous_receipt_hash: hash_from_db(prev_h)?,
            committed_at,
        })),
    }
}

fn lookup_receipt_tx(
    tx: &rusqlite::Transaction,
    op_id: OperationId,
) -> Result<Option<Receipt>, CoreError> {
    let row: Option<(String, Vec<u8>, Vec<u8>, Vec<u8>, String)> = tx
        .query_row(
            "SELECT receipt_id, input_digest, result_digest, previous_receipt_hash, committed_at
             FROM receipts WHERE operation_id = ?1",
            params![op_id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()?;
    match row {
        None => Ok(None),
        Some((rid, in_d, res_d, prev_h, committed_at)) => Ok(Some(Receipt {
            receipt_id: rid.parse().map_err(|e| {
                CoreError::Serialization(format!("bad receipt uuid: {e}"))
            })?,
            operation_id: op_id,
            input_digest: hash_from_db(in_d)?,
            result_digest: hash_from_db(res_d)?,
            previous_receipt_hash: hash_from_db(prev_h)?,
            committed_at,
        })),
    }
}
