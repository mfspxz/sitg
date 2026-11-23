//! SITG cross-domain × cross-client demo.
//!
//! ONE dataset (ManageStrata teardown, receipt-backed) printed across
//! 3 domains × 2 client shapes = 6 receipt-backed products.
//! Every op carries a deterministic OperationId: re-running the driver
//! replays every op, mints nothing new, and prints byte-identical files.

pub mod classify;
pub mod dataset;

use classify::{badge, classify as classify_claim, EdgeView, POLICY_VERSION};
use dataset::{claims_for_domain, CLIENTS, DOMAINS};
use serde::Serialize;
use sitg_core::{canonicalize, sha256, BeginOutcome, Store};
use sitg_types::{
    ClaimId, ContentHash, EdgeRelation, EvidenceId, OperationId, QuotationType, Receipt,
    SourceRelation,
};
use std::collections::HashMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use uuid::Uuid;

fn op_id(name: &str) -> OperationId {
    Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!("sitg-demo-cross-client:{name}").as_bytes(),
    )
}

fn hex(h: &[u8]) -> String {
    h.iter().map(|b| format!("{b:02x}")).collect()
}

fn edge_relation_of(s: &str) -> EdgeRelation {
    match s {
        "supported_by" => EdgeRelation::SupportedBy,
        "contradicted_by" => EdgeRelation::ContradictedBy,
        "reported_by" => EdgeRelation::ReportedBy,
        "observed_with" => EdgeRelation::ObservedWith,
        "quoted_by" => EdgeRelation::QuotedBy,
        "refers_to" => EdgeRelation::RefersTo,
        _ => EdgeRelation::DerivedFrom,
    }
}

fn quotation_str(q: QuotationType) -> &'static str {
    match q {
        QuotationType::ExactQuote => "exact_quote",
        QuotationType::Paraphrase => "paraphrase",
        QuotationType::Uncertain => "uncertain",
    }
}

fn source_relation_str(s: SourceRelation) -> &'static str {
    match s {
        SourceRelation::Firsthand => "firsthand",
        SourceRelation::DirectRecording => "direct_recording",
        SourceRelation::DirectMessage => "direct_message",
        SourceRelation::WitnessReport => "witness_report",
        SourceRelation::SecondhandReport => "secondhand_report",
        SourceRelation::Inference => "inference",
        SourceRelation::Unknown => "unknown",
    }
}

struct Ids {
    _encounter: sitg_types::EncounterId,
    claims: HashMap<&'static str, (ClaimId, Receipt)>,
    evidence: HashMap<&'static str, (EvidenceId, Receipt, String)>, // + sha256 hex
}

#[derive(Debug)]
pub struct PrintRecord {
    pub domain: String,
    pub client: String,
    pub md_path: PathBuf,
    pub json_path: PathBuf,
    pub op_id: OperationId,
    pub receipt_id: uuid::Uuid,
    pub replayed: bool,
}

#[derive(Debug)]
pub struct RunReport {
    pub ops_committed: usize,
    pub ops_replayed: usize,
    pub prints: Vec<PrintRecord>,
    pub chain_checked: usize,
    pub chain_valid: bool,
    pub db_path: PathBuf,
}

fn was_replay(store: &Store, op: OperationId) -> Result<bool, Box<dyn Error>> {
    Ok(store.lookup_receipt(op)?.is_some())
}

/// Run the full demo plan: ingest the one dataset, print 6 products.
pub fn run_demo(db_path: &Path, out_dir: &Path) -> Result<RunReport, Box<dyn Error>> {
    let store = Store::open(db_path.to_str().unwrap())?;
    store.migrate(sitg_encounters::SCHEMA)?;
    store.migrate(sitg_claims::SCHEMA)?;

    let mut committed = 0usize;
    let mut replayed = 0usize;
    let mut note = |r: bool| {
        if r {
            replayed += 1;
        } else {
            committed += 1;
        }
    };

    // ---- 1. encounter: the recon itself ---------------------------------
    let op = op_id(dataset::ENCOUNTER_OP);
    note(was_replay(&store, op)?);
    let (encounter, _r_enc) = sitg_encounters::create_encounter(
        &store,
        op,
        "2026-10-10T18:00:00-07:00",
        Some("managestrata.ca public web surface (passive)"),
        Some("Passive recon: DNS, response headers, normal page fetches. No scanning, no auth attempts, no contact. See SOURCES.md."),
    )?;

    // ---- 2. evidence: the dataset artifacts, hash-verified ----------------
    let mut evidence: HashMap<&'static str, (EvidenceId, Receipt, String)> = HashMap::new();
    for ev in dataset::EVIDENCE {
        let op = op_id(&format!("evidence:{}", ev.key));
        note(was_replay(&store, op)?);
        let (eid, receipt) =
            sitg_claims::register_evidence(&store, op, ev.excerpt.as_bytes(), ev.provenance, ev.relation)?;
        let h = hex(&sha256(ev.excerpt.as_bytes()));
        evidence.insert(ev.key, (eid, receipt, h));
    }

    // ---- 3. claims ---------------------------------------------------------
    let mut claims: HashMap<&'static str, (ClaimId, Receipt)> = HashMap::new();
    for cl in dataset::CLAIMS {
        let op = op_id(&format!("claim:{}", cl.key));
        note(was_replay(&store, op)?);
        let (cid, receipt) = sitg_claims::create_claim(
            &store,
            op,
            encounter,
            cl.content,
            cl.quotation,
            cl.attribution,
        )?;
        claims.insert(cl.key, (cid, receipt));
    }

    // ---- 4. edges: typed claim↔evidence links -------------------------------
    for ed in dataset::EDGES {
        let op = op_id(&format!("edge:{}:{}", ed.claim, ed.evidence));
        note(was_replay(&store, op)?);
        let (cid, _) = claims[ed.claim];
        let (eid, _, _) = &evidence[ed.evidence];
        sitg_claims::link_evidence_to_claim(&store, op, cid, *eid, ed.relation, ed.rationale)?;
    }

    let ids = Ids { _encounter: encounter, claims, evidence };

    // ---- 5. prints: 3 domains × 2 client shapes -------------------------------
    let mut prints = Vec::new();
    for domain in DOMAINS {
        for client in CLIENTS {
            prints.push(print_product(&store, &ids, domain, client, out_dir, &mut note)?);
        }
    }

    // ---- 6. receipt chain verification ---------------------------------------
    let verdict = store.verify_receipt_chain()?;

    Ok(RunReport {
        ops_committed: committed,
        ops_replayed: replayed,
        prints,
        chain_checked: verdict.checked,
        chain_valid: verdict.valid,
        db_path: db_path.to_path_buf(),
    })
}

#[derive(Serialize)]
struct PrintInput<'a> {
    domain: &'a str,
    client: &'a str,
    content_sha256: ContentHash,
    policy_version: &'a str,
}

#[derive(Serialize)]
struct EvidencePrint {
    evidence_id: String,
    sha256: String,
    provenance: String,
    source_relation: String,
    integrity_status: String,
    edge_relation: String,
    edge_rationale: String,
    evidence_op_id: String,
    evidence_receipt_id: String,
}

#[derive(Serialize)]
struct ClaimPrint {
    key: String,
    claim_id: String,
    content: String,
    quotation_type: String,
    attribution: String,
    epistemic_status: String,
    epistemic_rationale: String,
    policy_version: String,
    claim_op_id: String,
    claim_receipt_id: String,
    evidence: Vec<EvidencePrint>,
    contradictions: Vec<String>,
    unknowns: Vec<String>,
}

#[derive(Serialize)]
struct Manifest {
    product: String,
    domain: String,
    client_shape: String,
    dataset: String,
    dataset_encounter_op: String,
    policy_version: String,
    print_op_id: String,
    print_receipt_id: String,
    // NOTE: receipt-chain counts are deliberately NOT embedded here: on run 1
    // prints commit incrementally (22..27 receipts visible), on run 2 all 28
    // exist. Embedding the live count would make prints order-dependent.
    // The final chain verdict is reported by the driver, not the print.
    claims: Vec<ClaimPrint>,
}

fn framing(domain: &str, client: &str) -> &'static str {
    match (domain, client) {
        ("reputation-defense", "prospect-self") => "What can fairly be said about ManageStrata — and what cannot. The UNKNOWNs below are your shield: nobody, including us, gets to assert k4-next, and k7-nocustomers is UNVERIFIED, not proven. Fix the VERIFIED items; they are days of work.",
        ("reputation-defense", "competitor") => "The verified attack surface — and the claims you must NOT repeat. SITG protects its user from becoming the liar: k4-next is UNKNOWN. Assert it without evidence and you own the falsehood. Strike only where the receipts are.",
        ("competitive-intel", "prospect-self") => "Read as a competitor would read you. Your alpha leak, priced in public: the AI allowance math and the 3.2× price gap are the two lines that kill your demo. Both are receipt-backed; both are fixable.",
        ("competitive-intel", "competitor") => "The kill line, receipt-backed. Every number below traces to a captured artifact with a hash. $99 vs $31.25 at 25 units. ~$8–$35 of inference inside the $99 plan. No disclosed customers to hide behind.",
        ("prospecting", "prospect-self") => "The evidence pack behind the message sent 2026-10-10. Three findings, three receipts. Nothing in the outreach exceeds what the evidence supports — the ?next= item was deliberately left UNKNOWN and left out of the message.",
        ("prospecting", "competitor") => "The same machine, pointed at anyone. This is what a dossier on you would look like: passive capture, hashed artifacts, typed claims, epistemic discipline. The cost to produce it twice is near zero.",
        _ => "",
    }
}

fn print_product(
    store: &Store,
    ids: &Ids,
    domain: &str,
    client: &str,
    out_dir: &Path,
    note: &mut impl FnMut(bool),
) -> Result<PrintRecord, Box<dyn Error>> {
    // Build the deterministic content first. (No live chain counts here —
    // see the Manifest note: they would make prints order-dependent.)
    let mut claim_prints = Vec::new();
    for cl in claims_for_domain(domain) {
        let (cid, claim_receipt) = &ids.claims[cl.key];
        let summary = sitg_disputes::build_dispute_summary(store, *cid)?;
        let views: Vec<EdgeView> = summary
            .sources
            .iter()
            .map(|s| EdgeView {
                relation: edge_relation_of(&s.edge_relation),
                evidence_relation: {
                    let r = s.source_relation;
                    r
                },
            })
            .collect();
        let (status, rationale) = classify_claim(cl, &views);
        let mut ev_prints = Vec::new();
        for s in &summary.sources {
            let (eid_key, erec, ehash) = ids
                .evidence
                .iter()
                .find(|(_, (eid, _, _))| *eid == s.evidence_id)
                .map(|(k, (_, r, h))| (*k, r.clone(), h.clone()))
                .unwrap();
            ev_prints.push(EvidencePrint {
                evidence_id: s.evidence_id.to_string(),
                sha256: ehash,
                provenance: s.provenance.clone(),
                source_relation: source_relation_str(s.source_relation).to_string(),
                integrity_status: s.integrity_status.clone(),
                edge_relation: s.edge_relation.clone(),
                edge_rationale: s.edge_rationale.clone(),
                evidence_op_id: op_id(&format!("evidence:{eid_key}")).to_string(),
                evidence_receipt_id: erec.receipt_id.to_string(),
            });
        }
        claim_prints.push(ClaimPrint {
            key: cl.key.to_string(),
            claim_id: cid.to_string(),
            content: cl.content.to_string(),
            quotation_type: quotation_str(summary.quotation_type).to_string(),
            attribution: summary.attribution_status.clone(),
            epistemic_status: badge(status).to_string(),
            epistemic_rationale: rationale.to_string(),
            policy_version: POLICY_VERSION.to_string(),
            claim_op_id: op_id(&format!("claim:{}", cl.key)).to_string(),
            claim_receipt_id: claim_receipt.receipt_id.to_string(),
            evidence: ev_prints,
            contradictions: summary.contradiction_rationales.clone(),
            unknowns: summary.unknowns.clone(),
        });
    }

    let md = render_markdown(domain, client, &claim_prints);
    let manifest = Manifest {
        product: format!("sitg-demo:{domain}:{client}"),
        domain: domain.to_string(),
        client_shape: client.to_string(),
        dataset: "managestrata-teardown-2026-10-10".to_string(),
        dataset_encounter_op: op_id(dataset::ENCOUNTER_OP).to_string(),
        policy_version: POLICY_VERSION.to_string(),
        print_op_id: String::new(), // filled after op id known
        print_receipt_id: String::new(),
        claims: claim_prints,
    };
    // Placeholder replaced below; render JSON after we know the receipt.
    let content_hash = sha256(md.as_bytes());
    let op = op_id(&format!("print:{domain}:{client}"));
    let input = PrintInput { domain, client, content_sha256: content_hash, policy_version: POLICY_VERSION };
    let (_, digest) = canonicalize(&input).map_err(|e| format!("canonicalize: {e}"))?;

    let dir = out_dir.join(domain);
    std::fs::create_dir_all(&dir)?;
    let md_path = dir.join(format!("{client}.md"));
    let json_path = dir.join(format!("{client}.json"));

    let replayed = was_replay(store, op)?;
    let receipt = match store.begin_operation(op, digest, "demo.print")? {
        BeginOutcome::Replay(r) => r,
        BeginOutcome::InProgress => return Err("print op contended".into()),
        BeginOutcome::New => {
            let result = serde_json::json!({
                "sha256": hex(&content_hash),
                "domain": domain,
                "client": client,
            })
            .to_string();
            store.commit_operation(op, &result, &[format!("print:{domain}:{client}")], "demo")?
        }
    };
    // Materialize the files. Bytes are deterministic in (domain, client,
    // content); writing on replay is idempotent. If a file already exists
    // with different bytes, the print is not deterministic — fail loudly.
    if md_path.exists() {
        let on_disk = std::fs::read(&md_path)?;
        assert_eq!(
            on_disk, md.as_bytes(),
            "print for {domain}/{client} is not deterministic"
        );
    } else {
        std::fs::write(&md_path, md.as_bytes())?;
    }
    let mut m = manifest;
    m.print_op_id = op.to_string();
    m.print_receipt_id = receipt.receipt_id.to_string();
    let json_bytes = serde_json::to_string_pretty(&m)?.into_bytes();
    if json_path.exists() {
        let on_disk = std::fs::read(&json_path)?;
        assert_eq!(
            on_disk, json_bytes,
            "manifest for {domain}/{client} is not deterministic"
        );
    } else {
        std::fs::write(&json_path, json_bytes)?;
    }
    note(replayed);

    Ok(PrintRecord {
        domain: domain.to_string(),
        client: client.to_string(),
        md_path,
        json_path,
        op_id: op,
        receipt_id: receipt.receipt_id,
        replayed,
    })
}

fn render_markdown(domain: &str, client: &str, claims: &[ClaimPrint]) -> String {
    let mut md = String::new();
    md.push_str(&format!(
        "# SITG print — {domain} / {client}\n\n\
         Dataset: `managestrata-teardown-2026-10-10` (one dataset, printed N ways).\n\
         Epistemic policy: `{POLICY_VERSION}` — badges below name the policy; \
         the store keeps C-001's `unknown` default and classification is analytical.\n\n\
         > {}\n\n",
        framing(domain, client)
    ));
    for c in claims {
        md.push_str(&format!("## [{}] {}\n\n", c.epistemic_status, c.key));
        md.push_str(&format!("{}\n\n", c.content));
        md.push_str(&format!(
            "- quotation: `{}` · attribution: {}\n- rationale: {}\n- claim op: `{}` · receipt: `{}`\n",
            c.quotation_type, c.attribution, c.epistemic_rationale, c.claim_op_id, c.claim_receipt_id
        ));
        for e in &c.evidence {
            md.push_str(&format!(
                "- evidence `{}` (`{}`, sha256 `{:.16}…`, integrity `{}`)\n  - edge `{}`: {}\n  - provenance: {}\n",
                e.evidence_id,
                e.source_relation,
                e.sha256,
                e.integrity_status,
                e.edge_relation,
                e.edge_rationale,
                e.provenance
            ));
        }
        if !c.contradictions.is_empty() {
            md.push_str("- contradictions on record:\n");
            for k in &c.contradictions {
                md.push_str(&format!("  - {k}\n"));
            }
        }
        if !c.unknowns.is_empty() {
            md.push_str("- unknowns (stated, not papered over):\n");
            for u in &c.unknowns {
                md.push_str(&format!("  - {u}\n"));
            }
        }
        md.push('\n');
    }
    md.push_str(
        "_Every claim above traces to a receipt. Re-run this driver: all 28 ops replay, \
         zero new rows, byte-identical prints._\n",
    );
    md
}

/// Rows in domain tables — for the idempotency test.
pub fn table_counts(db_path: &Path) -> Result<HashMap<String, i64>, Box<dyn Error>> {
    let store = Store::open(db_path.to_str().unwrap())?;
    let mut out = HashMap::new();
    for t in [
        "operations",
        "receipts",
        "encounters",
        "evidence",
        "claims",
        "claim_evidence_edges",
    ] {
        let n: i64 = store.with_conn(|conn| {
            let n: i64 = conn
                .query_row(&format!("SELECT COUNT(*) FROM {t}"), [], |r| r.get(0))
                .map_err(sitg_core::CoreError::from)?;
            Ok(n)
        })?;
        out.insert(t.to_string(), n);
    }
    Ok(out)
}
