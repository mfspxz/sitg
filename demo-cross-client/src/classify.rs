//! Demo-layer epistemic policy, version `demo-policy-v1`.
//!
//! Mirrors the registry's C-010 contract (deterministic policy; insufficient
//! evidence yields Unknown or Unverified, never a guessed verdict). The SITG
//! store itself keeps C-001's `unknown` default — classification is an
//! analytical layer over receipt-backed claims + evidence, and every printed
//! badge names this policy version so the verdict is auditable.
//!
//! Rules (applied in order):
//! 1. Any ContradictedBy edge → CONTRADICTED.
//! 2. No SupportedBy edge → UNKNOWN (nothing backs it; k4-next lives here).
//! 3. Basis::Absence → UNVERIFIED (absence of evidence is not evidence of
//!    absence; k7-nocustomers lives here).
//! 4. Basis::Computed → SUPPORTED (inference from measured inputs).
//! 5. Basis::Measured + firsthand SupportedBy → VERIFIED.

use crate::dataset::{Basis, ClaimDef};
use sitg_types::{EdgeRelation, EpistemicStatus, SourceRelation};

pub const POLICY_VERSION: &str = "demo-policy-v1";

pub struct EdgeView {
    pub relation: EdgeRelation,
    pub evidence_relation: SourceRelation,
}

/// Deterministic classification of one claim given its linked evidence.
pub fn classify(
    claim: &ClaimDef,
    edges: &[EdgeView],
) -> (EpistemicStatus, &'static str) {
    if edges.iter().any(|e| e.relation == EdgeRelation::ContradictedBy) {
        return (
            EpistemicStatus::Contradicted,
            "contradicting evidence is on record for this claim",
        );
    }
    let supporting: Vec<&EdgeView> = edges
        .iter()
        .filter(|e| e.relation == EdgeRelation::SupportedBy)
        .collect();
    if supporting.is_empty() {
        return (
            EpistemicStatus::Unknown,
            "no supporting evidence attached — the claim is asserted, not established",
        );
    }
    match claim.basis {
        Basis::Absence => (
            EpistemicStatus::Unverified,
            "rests on absence across public pages; absence of disclosure is not proof",
        ),
        Basis::Computed => (
            EpistemicStatus::Supported,
            "inference from measured inputs; model-dependent, stated as such",
        ),
        Basis::Measured => {
            if supporting.iter().any(|e| e.evidence_relation.is_firsthand()) {
                (
                    EpistemicStatus::Verified,
                    "firsthand capture with documented methodology; no contradictions",
                )
            } else {
                (
                    EpistemicStatus::Supported,
                    "measured but not firsthand-grade; treated as supported, not verified",
                )
            }
        }
    }
}

pub fn badge(s: EpistemicStatus) -> &'static str {
    match s {
        EpistemicStatus::Unknown => "UNKNOWN",
        EpistemicStatus::Unverified => "UNVERIFIED",
        EpistemicStatus::Supported => "SUPPORTED",
        EpistemicStatus::Contradicted => "CONTRADICTED",
        EpistemicStatus::Verified => "VERIFIED",
        EpistemicStatus::Retracted => "RETRACTED",
    }
}
