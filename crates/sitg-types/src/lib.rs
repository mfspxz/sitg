//! SITG shared types — registry §0.2.
//!
//! Every function in the registry builds on these. `Verified` requires a
//! defined verification policy and sufficient evidence; it MUST NOT mean an
//! AI model assigned high confidence.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type OperationId = Uuid;
pub type EncounterId = Uuid;
pub type ClaimId = Uuid;
pub type EvidenceId = Uuid;
pub type PersonRefId = Uuid;
pub type EdgeId = Uuid;
pub type ReceiptId = Uuid;
pub type ContentHash = [u8; 32];

/// Trinary-plus epistemics. `Verified` needs a policy + evidence, never a
/// model confidence score. `Retracted` keeps the historical record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EpistemicStatus {
    Unknown,
    Unverified,
    Supported,
    Contradicted,
    Verified,
    Retracted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceRelation {
    Firsthand,
    DirectRecording,
    DirectMessage,
    WitnessReport,
    SecondhandReport,
    Inference,
    Unknown,
}

impl SourceRelation {
    /// Firsthand-grade sources: the machine saw it, not heard about it.
    pub fn is_firsthand(&self) -> bool {
        matches!(
            self,
            SourceRelation::Firsthand
                | SourceRelation::DirectRecording
                | SourceRelation::DirectMessage
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeRelation {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImpactType {
    LostOpportunity,
    DelayedTransaction,
    ClarificationRequired,
    SafetyConcern,
    TimeSpent,
    NoKnownImpact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationStatus {
    Accepted,
    Completed,
    Rejected,
    Failed,
    PendingRecovery,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotationType {
    ExactQuote,
    Paraphrase,
    Uncertain,
}

/// Immutable receipt bound to one operation and its committed result.
/// Registry I-001 / A-005.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Receipt {
    pub receipt_id: ReceiptId,
    pub operation_id: OperationId,
    pub input_digest: ContentHash,
    pub result_digest: ContentHash,
    pub previous_receipt_hash: ContentHash,
    pub committed_at: String,
}
