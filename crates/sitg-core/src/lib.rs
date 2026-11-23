//! SITG organelle A — core storage and integrity.
//!
//! Implements the universal idempotency protocol (§0.3):
//! `operation_id + canonical_input_digest`
//!   → first execution: validate, commit, emit receipt
//!   → exact replay: return original committed outcome
//!   → same ID + different digest: IDEMPOTENCY_CONFLICT
//!   → concurrent replay: one logical commit
//! Uniqueness is enforced by DB constraints, not application checks alone.

pub mod store;

pub use store::{BeginOutcome, ChainVerdict, Store};

use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sitg_types::ContentHash;
use std::collections::BTreeMap;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("invalid operation id: {0}")]
    InvalidOperationId(String),
    #[error("idempotency conflict: operation {0} was already committed with a different input digest")]
    IdempotencyConflict(sitg_types::OperationId),
    #[error("operation not found: {0}")]
    NotFound(sitg_types::OperationId),
    #[error("operation {0} is in failed state and cannot be committed")]
    FailedState(sitg_types::OperationId),
    #[error("storage error: {0}")]
    Storage(#[from] rusqlite::Error),
    #[error("serialization error: {0}")]
    Serialization(String),
}

/// A-001 — canonicalize_input. Deterministic bytes + SHA-256 digest.
/// Struct field order is fixed by declaration; raw JSON objects get their
/// keys sorted recursively so equivalent inputs digest identically.
pub fn canonicalize<T: Serialize>(v: &T) -> Result<(Vec<u8>, ContentHash), CoreError> {
    let val = serde_json::to_value(v).map_err(|e| CoreError::Serialization(e.to_string()))?;
    let canon = canonical_value(val);
    let bytes =
        serde_json::to_vec(&canon).map_err(|e| CoreError::Serialization(e.to_string()))?;
    let digest = sha256(&bytes);
    Ok((bytes, digest))
}

fn canonical_value(v: Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut sorted = BTreeMap::new();
            for (k, v) in map {
                sorted.insert(k, canonical_value(v));
            }
            Value::Object(sorted.into_iter().collect())
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(canonical_value).collect()),
        other => other,
    }
}

/// A-007 — verify_content_hash. Integrity only; never equated with truth.
pub fn sha256(bytes: &[u8]) -> ContentHash {
    let mut h = [0u8; 32];
    h.copy_from_slice(&Sha256::digest(bytes));
    h
}

/// Deterministic derived identifiers. Replay must never mint new random IDs
/// (protocol rule 7), so every record ID is derived from its operation ID.
pub fn derive_id(namespace: &uuid::Uuid, tag: &str, op_id: &sitg_types::OperationId) -> uuid::Uuid {
    uuid::Uuid::new_v5(namespace, format!("sitg:{tag}:{op_id}").as_bytes())
}

/// The v5 namespace for all SITG-derived record IDs.
pub fn namespace() -> uuid::Uuid {
    // Fixed namespace UUID for SITG record derivation (generated once, stable).
    uuid::Uuid::parse_str("7e9f1c2a-4b3d-4e5f-8a6b-9c0d1e2f3a4b").expect("static namespace")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;

    #[derive(Serialize)]
    struct Op {
        b_field: String,
        a_field: u32,
        nested: std::collections::HashMap<String, i32>,
    }

    #[test]
    fn canonicalize_is_deterministic_and_order_insensitive() {
        let mut n1 = std::collections::HashMap::new();
        n1.insert("z".to_string(), 1);
        n1.insert("a".to_string(), 2);
        let mut n2 = std::collections::HashMap::new();
        n2.insert("a".to_string(), 2);
        n2.insert("z".to_string(), 1);
        let o1 = Op { b_field: "x".into(), a_field: 7, nested: n1 };
        let o2 = Op { b_field: "x".into(), a_field: 7, nested: n2 };
        let (bytes1, d1) = canonicalize(&o1).unwrap();
        let (bytes2, d2) = canonicalize(&o2).unwrap();
        assert_eq!(bytes1, bytes2);
        assert_eq!(d1, d2);
    }

    #[test]
    fn changed_semantic_input_changes_digest() {
        let o1 = Op { b_field: "x".into(), a_field: 7, nested: Default::default() };
        let o2 = Op { b_field: "y".into(), a_field: 7, nested: Default::default() };
        assert_ne!(canonicalize(&o1).unwrap().1, canonicalize(&o2).unwrap().1);
    }
}
