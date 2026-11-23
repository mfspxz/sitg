//! THE ONE DATASET. Everything printed by this demo traces to these
//! receipt-backed rows. Excerpts are verbatim copies from
//! `~/workspace/saas-wreck/managestrata/TEARDOWN.md` (2026-10-10/11,
//! passive public-surface recon only).

use sitg_types::{EdgeRelation, QuotationType, SourceRelation};

/// Basis of a claim: how the evidence was produced. Drives the demo
/// epistemic policy (see classify.rs). Not a verdict — a description.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// The machine captured it directly (header bytes, DNS answer, page render).
    Measured,
    /// Computed from measured inputs (price ratios, cost models).
    Computed,
    /// Inferred from absence across public pages (no logos, no names found).
    Absence,
}

pub struct EvidenceDef {
    pub key: &'static str,
    pub excerpt: &'static str,
    pub provenance: &'static str,
    pub relation: SourceRelation,
}

pub struct ClaimDef {
    pub key: &'static str,
    pub content: &'static str,
    pub quotation: QuotationType,
    pub attribution: &'static str,
    pub basis: Basis,
}

pub struct EdgeDef {
    pub claim: &'static str,
    pub evidence: &'static str,
    pub relation: EdgeRelation,
    pub rationale: &'static str,
}

pub const ENCOUNTER_OP: &str = "encounter:managestrata-recon-2026-10";

pub const EVIDENCE: &[EvidenceDef] = &[
    EvidenceDef {
        key: "ev-csp",
        excerpt: "**Weakness 1 — Decorative CSP on the login page.** `script-src 'unsafe-inline' 'unsafe-eval'`, wildcard `*.supabase.co` in `connect-src`/`img-src`. Strata councils hand over corporation records and money workflows; a single XSS on any authed page = full session theft against a treasurer with levy-collection authority. The CSP provides zero mitigation. Cheapest fix: drop `'unsafe-eval'` today; move to nonce-based `script-src` (documented Next.js pattern); pin the exact Supabase host.",
        provenance: "TEARDOWN.md §2 Weakness 1 — captured from live response headers of managestrata.ca/login, 2026-10-11 ~01:57Z. Passive public-surface recon: DNS, headers, normal page fetches. No scanning, no auth attempts.",
        relation: SourceRelation::Firsthand,
    },
    EvidenceDef {
        key: "ev-dmarc",
        excerpt: "**Weakness 2 — No DMARC, no MX/TXT at apex.** Without DMARC, anyone can spoof lookalike mail to council members and phish invoices or \"urgent levy\" payments. Strata fraud is a known recurring BC pattern. Cheapest fix: publish `v=DMARC1; p=reject` + SPF/DKIM for the sending subdomain. One DNS change.",
        provenance: "TEARDOWN.md §2 Weakness 2 — DNS TXT lookup against managestrata.ca apex, 2026-10-10. No DMARC record returned. Passive public-surface recon.",
        relation: SourceRelation::Firsthand,
    },
    EvidenceDef {
        key: "ev-errparam",
        excerpt: "**Weakness 3 — Reflected `?error=` / `?message=` on the credential page.** Query params render into the login banner (React-escaped — not XSS, but a phishing-text primitive *on the page where users type passwords*). `?error=Your+account+is+locked,+call+1-800-…` needs no exploit. Council members are not security-trained. Cheapest fix: enum of error codes mapped server-side; never render free text from the URL.",
        provenance: "TEARDOWN.md §2 Weakness 3 — live page fetch with crafted query params, render observed in returned HTML, 2026-10-10. React escaping confirmed; no exploit executed. Passive public-surface recon.",
        relation: SourceRelation::Firsthand,
    },
    EvidenceDef {
        key: "ev-next",
        excerpt: "**Weakness 4 — Unverified `?next=` redirect target.** Status UNKNOWN (not verified either way). If open, it enables convincing credential-harvest chains on the authenticated flow. Cheapest fix: allowlist relative paths only.",
        provenance: "TEARDOWN.md §2 Weakness 4 — the redirect check was NOT performed; logged as UNKNOWN in SOURCES.md. This evidence documents the boundary of the investigation, not a vulnerability.",
        relation: SourceRelation::Firsthand,
    },
    EvidenceDef {
        key: "ev-pricing",
        excerpt: "**Broken — the AI allowance math (INFERENCE on API rates):** 1,000 AI actions/mo on Council. One action (doc Q&A, minute draft, arrears letter) is plausibly 2k–8k input tokens + 300–800 output with retrieval overhead. At mid-tier API pricing (~$3/M input, ~$15/M output), one action ≈ $0.008–$0.035. So 1,000 actions ≈ **$8–$35/mo raw LLM cost** — before evals, embeddings, re-ranks, storage, retries.",
        provenance: "TEARDOWN.md §3 — INFERENCE, not measurement. Allowance figure from ManageStrata's public pricing page; token math from published mid-tier API rates. Model assumptions stated in the teardown.",
        relation: SourceRelation::Inference,
    },
    EvidenceDef {
        key: "ev-pricecompare",
        excerpt: "**Most damaging comparison-page fact:** *\"ManageStrata charges $99/mo for 25 units. StrataPress charges $31.25/mo for the same 25 units. You pay 3.2× more for an AI allowance that costs him ~$20 in API calls.\"* One line. Kills the demo.",
        provenance: "TEARDOWN.md §3 — both figures read from the vendors' public pricing pages, 2026-10-10. Ratio computed from the two published numbers.",
        relation: SourceRelation::Firsthand,
    },
    EvidenceDef {
        key: "ev-nocust",
        excerpt: "**1. No disclosed customers or revenue — ever.** Structural: a solo founder shipping 9 products in 8 months has no reference logos, no case studies, no retention data. You can't fake a customer base in a sales call. Rivals cite named buildings; he cites a registry.",
        provenance: "TEARDOWN.md §4 — absence observed across ManageStrata's public pages (site, registry, socials), 2026-10-10. Absence of public disclosure is not proof of zero customers; the burden of disclosure is the seller's.",
        relation: SourceRelation::Inference,
    },
];

pub const CLAIMS: &[ClaimDef] = &[
    ClaimDef {
        key: "k1-csp",
        content: "ManageStrata's login page serves Content-Security-Policy with script-src 'unsafe-inline' 'unsafe-eval'.",
        quotation: QuotationType::Paraphrase,
        attribution: "teardown §2 (measured response headers)",
        basis: Basis::Measured,
    },
    ClaimDef {
        key: "k2-dmarc",
        content: "managestrata.ca publishes no DMARC record at the apex.",
        quotation: QuotationType::Paraphrase,
        attribution: "teardown §2 (measured DNS)",
        basis: Basis::Measured,
    },
    ClaimDef {
        key: "k3-errparam",
        content: "The login page reflects ?error= / ?message= query text into its banner; React-escaped (not XSS) but usable as a phishing-text primitive on the credential page.",
        quotation: QuotationType::Paraphrase,
        attribution: "teardown §2 (measured page render)",
        basis: Basis::Measured,
    },
    ClaimDef {
        key: "k4-next",
        content: "ManageStrata's post-login ?next= redirect is an open redirect.",
        quotation: QuotationType::Paraphrase,
        attribution: "teardown §2 — explicitly NOT verified",
        basis: Basis::Measured,
    },
    ClaimDef {
        key: "k5-pricing",
        content: "ManageStrata prices 2–5× above market at most sizes (e.g. $99/mo vs StrataPress $31.25/mo at 25 units).",
        quotation: QuotationType::Paraphrase,
        attribution: "teardown §3 (computed from public pricing pages)",
        basis: Basis::Computed,
    },
    ClaimDef {
        key: "k6-allowance",
        content: "ManageStrata's flat 1,000-AI-action allowance against per-usage inference cost is a structural margin compression: ~$8–$35/mo raw LLM cost inside a $99/mo plan.",
        quotation: QuotationType::Paraphrase,
        attribution: "teardown §3 (inference on API rates)",
        basis: Basis::Computed,
    },
    ClaimDef {
        key: "k7-nocustomers",
        content: "ManageStrata has no disclosed customers or revenue.",
        quotation: QuotationType::Paraphrase,
        attribution: "absence across public pages (observed 2026-10-10)",
        basis: Basis::Absence,
    },
];

pub const EDGES: &[EdgeDef] = &[
    EdgeDef {
        claim: "k1-csp",
        evidence: "ev-csp",
        relation: EdgeRelation::SupportedBy,
        rationale: "Header capture shows the exact CSP directives on the login page response.",
    },
    EdgeDef {
        claim: "k2-dmarc",
        evidence: "ev-dmarc",
        relation: EdgeRelation::SupportedBy,
        rationale: "DNS TXT query at the apex returned no DMARC record.",
    },
    EdgeDef {
        claim: "k3-errparam",
        evidence: "ev-errparam",
        relation: EdgeRelation::SupportedBy,
        rationale: "Live render confirmed reflection of crafted params; React escaping confirmed in markup.",
    },
    EdgeDef {
        claim: "k4-next",
        evidence: "ev-next",
        relation: EdgeRelation::ReportedBy,
        rationale: "Teardown documents the redirect check as NOT performed. This edge records the investigation boundary; it does not support the claim.",
    },
    EdgeDef {
        claim: "k5-pricing",
        evidence: "ev-pricecompare",
        relation: EdgeRelation::SupportedBy,
        rationale: "Both prices read from public pricing pages; ratio computed from the two numbers.",
    },
    EdgeDef {
        claim: "k6-allowance",
        evidence: "ev-pricing",
        relation: EdgeRelation::SupportedBy,
        rationale: "Allowance from the pricing page; unit cost from published API rates. The conclusion is inference, stated as such.",
    },
    EdgeDef {
        claim: "k7-nocustomers",
        evidence: "ev-nocust",
        relation: EdgeRelation::SupportedBy,
        rationale: "No logos, names, or case studies found on public pages. Absence of disclosure observed; not proof of zero customers.",
    },
];

/// Which claims each domain prints.
pub fn claims_for_domain(domain: &str) -> Vec<&'static ClaimDef> {
    let keys: &[&str] = match domain {
        "reputation-defense" => &["k1-csp", "k2-dmarc", "k3-errparam", "k4-next", "k5-pricing", "k6-allowance", "k7-nocustomers"],
        "competitive-intel" => &["k5-pricing", "k6-allowance", "k7-nocustomers", "k1-csp", "k2-dmarc"],
        "prospecting" => &["k1-csp", "k2-dmarc", "k3-errparam"],
        _ => &[],
    };
    keys.iter()
        .filter_map(|k| CLAIMS.iter().find(|c| c.key == *k))
        .collect()
}

pub const DOMAINS: &[&str] = &["reputation-defense", "competitive-intel", "prospecting"];
/// Client shapes: the prospect themselves vs a hypothetical competitor-client.
pub const CLIENTS: &[&str] = &["prospect-self", "competitor"];
