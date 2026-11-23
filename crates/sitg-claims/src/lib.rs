//! SITG organelle C slice — claims and evidence.
//!
//! C-001 `create_claim`: exact quotation kept separate from paraphrase.
//! C-005 `register_evidence`: registration does NOT establish truth.
//! C-006 `link_evidence_to_claim`: support and contradiction are separate
//! relations. (C-002..C-004, C-007..C-010 land in Phase 2.)

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use sitg_core::{canonicalize, derive_id, namespace, sha256, BeginOutcome, CoreError, Store};
use sitg_types::{
    ClaimId, ContentHash, EdgeId, EncounterId, EpistemicStatus, EvidenceId, OperationId,
    QuotationType, Receipt, SourceRelation,
};

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS claims (
    claim_id           TEXT PRIMARY KEY,
    operation_id       TEXT NOT NULL UNIQUE REFERENCES operations(operation_id),
    encounter_id       TEXT NOT NULL REFERENCES encounters(encounter_id),
    content            TEXT NOT NULL,
    quotation_type     TEXT NOT NULL,
    attribution_status TEXT NOT NULL,
    epistemic_status   TEXT NOT NULL DEFAULT 'unknown'
);
CREATE TABLE IF NOT EXISTS artifacts (
    artifact_id  TEXT PRIMARY KEY,
    operation_id TEXT NOT NULL UNIQUE REFERENCES operations(operation_id),
    bytes        BLOB NOT NULL,
    sha256       BLOB NOT NULL
);
CREATE TABLE IF NOT EXISTS evidence (
    evidence_id      TEXT PRIMARY KEY,
    operation_id     TEXT NOT NULL UNIQUE REFERENCES operations(operation_id),
    artifact_id      TEXT NOT NULL REFERENCES artifacts(artifact_id),
    provenance       TEXT NOT NULL,
    source_relation  TEXT NOT NULL,
    integrity_status TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS claim_evidence_edges (
    edge_id       TEXT PRIMARY KEY,
    operation_id  TEXT NOT NULL UNIQUE REFERENCES operations(operation_id),
    claim_id      TEXT NOT NULL REFERENCES claims(claim_id),
    evidence_id   TEXT NOT NULL REFERENCES evidence(evidence_id),
    relation_type TEXT NOT NULL,
    rationale     TEXT NOT NULL,
    UNIQUE (claim_id, evidence_id, relation_type)
);
"#;

#[derive(Debug, thiserror::Error)]
pub enum ClaimError {
    #[error(transparent)]
    Core(#[from] CoreError),
    #[error("claim content must not be empty")]
    EmptyClaim,
    #[error("record not found: {0}")]
    NotFound(String),
    #[error("serialization: {0}")]
    Serialization(String),
}

#[derive(Serialize)]
struct CreateClaimInput<'a> {
    encounter_id: EncounterId,
    content: &'a str,
    quotation_type: QuotationType,
    attribution_status: &'a str,
}

#[derive(Serialize)]
struct RegisterEvidenceInput<'a> {
    artifact_hash: ContentHash,
    provenance: &'a str,
    source_relation: SourceRelation,
}

#[derive(Serialize)]
struct LinkEdgeInput {
    claim_id: ClaimId,
    evidence_id: EvidenceId,
    relation_type: sitg_types::EdgeRelation,
    rationale: String,
}

/// C-001. A reported accusation is not a proven event: new claims start at
/// `Unknown` and only move via the Phase-2 classification policy.
pub fn create_claim(
    store: &Store,
    op_id: OperationId,
    encounter_id: EncounterId,
    content: &str,
    quotation_type: QuotationType,
    attribution_status: &str,
) -> Result<(ClaimId, Receipt), ClaimError> {
    if content.trim().is_empty() {
        return Err(ClaimError::EmptyClaim);
    }
    let input = CreateClaimInput { encounter_id, content, quotation_type, attribution_status };
    let (_, digest) =
        canonicalize(&input).map_err(|e| ClaimError::Serialization(e.to_string()))?;
    let op_type = "c-001.create_claim";
    match store.begin_operation(op_id, digest, op_type)? {
        BeginOutcome::Replay(receipt) => Ok((fetch_claim_by_op(store, op_id)?, receipt)),
        BeginOutcome::InProgress => Err(ClaimError::NotFound(format!("contended {op_id}"))),
        BeginOutcome::New => {
            let claim_id = derive_id(&namespace(), "claim", &op_id);
            store.with_conn(|conn| {
                conn.execute(
                    "INSERT INTO claims
                     (claim_id, operation_id, encounter_id, content, quotation_type,
                      attribution_status, epistemic_status)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'unknown')",
                    params![
                        claim_id.to_string(),
                        op_id.to_string(),
                        encounter_id.to_string(),
                        content,
                        serde_json::to_value(quotation_type)
                            .unwrap()
                            .as_str()
                            .unwrap(),
                        attribution_status,
                    ],
                )
                .map_err(CoreError::from)?;
                Ok(())
            })?;
            let result = serde_json::json!({ "claim_id": claim_id }).to_string();
            let receipt = store.commit_operation(
                op_id,
                &result,
                &[format!("claim:{claim_id}")],
                "user",
            )?;
            Ok((claim_id, receipt))
        }
    }
}

/// C-005. Stores the artifact bytes, hashes them, records provenance.
/// Integrity check only — truth of the claim is untouched.
pub fn register_evidence(
    store: &Store,
    op_id: OperationId,
    artifact_bytes: &[u8],
    provenance: &str,
    source_relation: SourceRelation,
) -> Result<(EvidenceId, Receipt), ClaimError> {
    let artifact_hash = sha256(artifact_bytes);
    let input = RegisterEvidenceInput { artifact_hash, provenance, source_relation };
    let (_, digest) =
        canonicalize(&input).map_err(|e| ClaimError::Serialization(e.to_string()))?;
    match store.begin_operation(op_id, digest, "c-005.register_evidence")? {
        BeginOutcome::Replay(receipt) => Ok((fetch_evidence_by_op(store, op_id)?, receipt)),
        BeginOutcome::InProgress => Err(ClaimError::NotFound(format!("contended {op_id}"))),
        BeginOutcome::New => {
            let evidence_id = derive_id(&namespace(), "evidence", &op_id);
            let artifact_id = derive_id(&namespace(), "artifact", &op_id);
            store.with_conn(|conn| {
                conn.execute(
                    "INSERT INTO artifacts (artifact_id, operation_id, bytes, sha256)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![
                        artifact_id.to_string(),
                        op_id.to_string(),
                        artifact_bytes,
                        &artifact_hash[..]
                    ],
                )
                .map_err(CoreError::from)?;
                conn.execute(
                    "INSERT INTO evidence
                     (evidence_id, operation_id, artifact_id, provenance,
                      source_relation, integrity_status)
                     VALUES (?1, ?2, ?3, ?4, ?5, 'hash-verified')",
                    params![
                        evidence_id.to_string(),
                        op_id.to_string(),
                        artifact_id.to_string(),
                        provenance,
                        serde_json::to_value(source_relation).unwrap().as_str().unwrap(),
                    ],
                )
                .map_err(CoreError::from)?;
                Ok(())
            })?;
            let result = serde_json::json!({
                "evidence_id": evidence_id,
                "artifact_hash": hex_of(&artifact_hash),
            })
            .to_string();
            let receipt = store.commit_operation(
                op_id,
                &result,
                &[format!("evidence:{evidence_id}")],
                "user",
            )?;
            Ok((evidence_id, receipt))
        }
    }
}

/// C-006. Typed edge between claim and evidence. Support and contradiction
/// stay separate relations; duplicate edges are rejected by UNIQUE.
pub fn link_evidence_to_claim(
    store: &Store,
    op_id: OperationId,
    claim_id: ClaimId,
    evidence_id: EvidenceId,
    relation_type: sitg_types::EdgeRelation,
    rationale: &str,
) -> Result<(EdgeId, Receipt), ClaimError> {
    let input = LinkEdgeInput {
        claim_id,
        evidence_id,
        relation_type,
        rationale: rationale.to_string(),
    };
    let (_, digest) =
        canonicalize(&input).map_err(|e| ClaimError::Serialization(e.to_string()))?;
    match store.begin_operation(op_id, digest, "c-006.link_evidence_to_claim")? {
        BeginOutcome::Replay(receipt) => Ok((fetch_edge_by_op(store, op_id)?, receipt)),
        BeginOutcome::InProgress => Err(ClaimError::NotFound(format!("contended {op_id}"))),
        BeginOutcome::New => {
            let edge_id = derive_id(&namespace(), "edge", &op_id);
            store.with_conn(|conn| {
                conn.execute(
                    "INSERT INTO claim_evidence_edges
                     (edge_id, operation_id, claim_id, evidence_id, relation_type, rationale)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        edge_id.to_string(),
                        op_id.to_string(),
                        claim_id.to_string(),
                        evidence_id.to_string(),
                        serde_json::to_value(relation_type).unwrap().as_str().unwrap(),
                        rationale,
                    ],
                )
                .map_err(CoreError::from)?;
                Ok(())
            })?;
            let result = serde_json::json!({ "edge_id": edge_id }).to_string();
            let receipt = store.commit_operation(
                op_id,
                &result,
                &[format!("claim:{claim_id}"), format!("edge:{edge_id}")],
                "user",
            )?;
            Ok((edge_id, receipt))
        }
    }
}

fn hex_of(h: &ContentHash) -> String {
    h.iter().map(|b| format!("{b:02x}")).collect()
}

fn fetch_claim_by_op(store: &Store, op_id: OperationId) -> Result<ClaimId, ClaimError> {
    let s: Option<String> = store.with_conn(|conn| {
        conn.query_row(
            "SELECT claim_id FROM claims WHERE operation_id = ?1",
            params![op_id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(CoreError::from)
    })?;
    s.ok_or_else(|| ClaimError::NotFound(format!("claim for op {op_id}")))
        .and_then(|id| {
            id.parse()
                .map_err(|e| ClaimError::Serialization(format!("bad claim uuid: {e}")))
        })
}

fn fetch_evidence_by_op(store: &Store, op_id: OperationId) -> Result<EvidenceId, ClaimError> {
    let s: Option<String> = store.with_conn(|conn| {
        conn.query_row(
            "SELECT evidence_id FROM evidence WHERE operation_id = ?1",
            params![op_id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(CoreError::from)
    })?;
    s.ok_or_else(|| ClaimError::NotFound(format!("evidence for op {op_id}")))
        .and_then(|id| {
            id.parse()
                .map_err(|e| ClaimError::Serialization(format!("bad evidence uuid: {e}")))
        })
}

fn fetch_edge_by_op(store: &Store, op_id: OperationId) -> Result<EdgeId, ClaimError> {
    let s: Option<String> = store.with_conn(|conn| {
        conn.query_row(
            "SELECT edge_id FROM claim_evidence_edges WHERE operation_id = ?1",
            params![op_id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(CoreError::from)
    })?;
    s.ok_or_else(|| ClaimError::NotFound(format!("edge for op {op_id}")))
        .and_then(|id| {
            id.parse()
                .map_err(|e| ClaimError::Serialization(format!("bad edge uuid: {e}")))
        })
}

/// Epistemic status read helper (Phase 2 will add the classifier C-010).
pub fn epistemic_status_of(store: &Store, claim_id: ClaimId) -> Result<EpistemicStatus, ClaimError> {
    let s: Option<String> = store.with_conn(|conn| {
        conn.query_row(
            "SELECT epistemic_status FROM claims WHERE claim_id = ?1",
            params![claim_id.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(CoreError::from)
    })?;
    let s = s.ok_or_else(|| ClaimError::NotFound(format!("claim {claim_id}")))?;
    match s.as_str() {
        "unknown" => Ok(EpistemicStatus::Unknown),
        "unverified" => Ok(EpistemicStatus::Unverified),
        "supported" => Ok(EpistemicStatus::Supported),
        "contradicted" => Ok(EpistemicStatus::Contradicted),
        "verified" => Ok(EpistemicStatus::Verified),
        "retracted" => Ok(EpistemicStatus::Retracted),
        other => Err(ClaimError::Serialization(format!("bad status {other}"))),
    }
}
