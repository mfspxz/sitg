//! SITG organelle F slice — reputation and business protection.
//!
//! F-004 `build_dispute_summary`: structured summary separating facts,
//! reports, contradictions, and unknowns. Preserves uncertainty and source
//! attribution; never invents speakers, motives, quotations, or losses.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use sitg_core::{CoreError, Store};
use sitg_types::{ClaimId, EpistemicStatus, EvidenceId, QuotationType, SourceRelation};

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum DisputeError {
    #[error(transparent)]
    Core(#[from] CoreError),
    #[error("claim not found: {0}")]
    ClaimNotFound(ClaimId),
    #[error("serialization: {0}")]
    Serialization(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceEntry {
    pub evidence_id: EvidenceId,
    pub source_relation: SourceRelation,
    pub provenance: String,
    pub integrity_status: String,
    pub edge_relation: String,
    pub edge_rationale: String,
}

/// F-004 output. Facts, reports, contradictions, unknowns — kept apart.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisputeSummary {
    pub claim_id: ClaimId,
    pub content: String,
    pub quotation_type: QuotationType,
    pub epistemic_status: EpistemicStatus,
    pub attribution_status: String,
    pub sources: Vec<SourceEntry>,
    pub contradiction_rationales: Vec<String>,
    pub unknowns: Vec<String>,
    pub schema_version: u32,
}

fn parse_source_relation(s: &str) -> Result<SourceRelation, DisputeError> {
    match s {
        "firsthand" => Ok(SourceRelation::Firsthand),
        "direct_recording" => Ok(SourceRelation::DirectRecording),
        "direct_message" => Ok(SourceRelation::DirectMessage),
        "witness_report" => Ok(SourceRelation::WitnessReport),
        "secondhand_report" => Ok(SourceRelation::SecondhandReport),
        "inference" => Ok(SourceRelation::Inference),
        "unknown" => Ok(SourceRelation::Unknown),
        other => Err(DisputeError::Serialization(format!("bad source_relation {other}"))),
    }
}

/// F-004 — build_dispute_summary. Read-only and deterministic for a fixed
/// snapshot: rows come back `ORDER BY evidence_id`.
pub fn build_dispute_summary(
    store: &Store,
    claim_id: ClaimId,
) -> Result<DisputeSummary, DisputeError> {
    // Raw reads stay inside the closure (CoreError); parsing into domain
    // types (DisputeError) happens outside.
    let claim: Option<(String, String, String, String)> = store.with_conn(|conn| {
        conn.query_row(
            "SELECT content, quotation_type, epistemic_status, attribution_status
             FROM claims WHERE claim_id = ?1",
            params![claim_id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .map_err(CoreError::from)
    })?;
    let (content, quotation_type_s, epistemic_s, attribution_status) =
        claim.ok_or(DisputeError::ClaimNotFound(claim_id))?;

    let quotation_type = match quotation_type_s.as_str() {
        "exact_quote" => QuotationType::ExactQuote,
        "paraphrase" => QuotationType::Paraphrase,
        "uncertain" => QuotationType::Uncertain,
        other => {
            return Err(DisputeError::Serialization(format!(
                "bad quotation_type {other}"
            )))
        }
    };
    let epistemic_status = match epistemic_s.as_str() {
        "unknown" => EpistemicStatus::Unknown,
        "unverified" => EpistemicStatus::Unverified,
        "supported" => EpistemicStatus::Supported,
        "contradicted" => EpistemicStatus::Contradicted,
        "verified" => EpistemicStatus::Verified,
        "retracted" => EpistemicStatus::Retracted,
        other => {
            return Err(DisputeError::Serialization(format!(
                "bad epistemic_status {other}"
            )))
        }
    };

    let rows: Vec<(String, String, String, String, String, String)> =
        store.with_conn(|conn| {
            let mut stmt = conn
                .prepare(
                    "SELECT e.evidence_id, e.source_relation, e.provenance, e.integrity_status,
                            ce.relation_type, ce.rationale
                     FROM claim_evidence_edges ce
                     JOIN evidence e ON e.evidence_id = ce.evidence_id
                     WHERE ce.claim_id = ?1
                     ORDER BY e.evidence_id",
                )
                .map_err(CoreError::from)?;
            let mapped = stmt
                .query_map(params![claim_id.to_string()], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                    ))
                })
                .map_err(CoreError::from)?;
            let mut out = Vec::new();
            for row in mapped {
                out.push(row.map_err(CoreError::from)?);
            }
            Ok(out)
        })?;

    let mut sources = Vec::new();
    let mut contradiction_rationales = Vec::new();
    for (eid_s, rel_s, prov, integ, edge_rel, rationale) in rows {
        let evidence_id: EvidenceId = eid_s
            .parse()
            .map_err(|e| DisputeError::Serialization(format!("bad evidence uuid: {e}")))?;
        let source_relation = parse_source_relation(&rel_s)?;
        if edge_rel == "contradicted_by" {
            contradiction_rationales.push(rationale.clone());
        }
        sources.push(SourceEntry {
            evidence_id,
            source_relation,
            provenance: prov,
            integrity_status: integ,
            edge_relation: edge_rel,
            edge_rationale: rationale,
        });
    }

    // Unknowns: what is missing is stated, never papered over.
    let mut unknowns = Vec::new();
    if sources.is_empty() {
        unknowns.push("no evidence attached to this claim at all".to_string());
    } else if !sources.iter().any(|s| s.source_relation.is_firsthand()) {
        unknowns.push(
            "no firsthand evidence: the claim rests on reports, not direct capture".to_string(),
        );
    }
    if attribution_status.trim().is_empty()
        || attribution_status.to_lowercase().contains("unknown")
    {
        unknowns.push("speaker attribution is unverified — do not invent a speaker".to_string());
    }
    if contradiction_rationales.is_empty() {
        unknowns.push(
            "no contradictions recorded — absence of contradiction is not confirmation".to_string(),
        );
    }
    if !matches!(quotation_type, QuotationType::ExactQuote) {
        unknowns.push(format!(
            "wording is {quotation_type:?}, not a verified exact quotation"
        ));
    }

    Ok(DisputeSummary {
        claim_id,
        content,
        quotation_type,
        epistemic_status,
        attribution_status,
        sources,
        contradiction_rationales,
        unknowns,
        schema_version: SCHEMA_VERSION,
    })
}
