# SITG print — reputation-defense / prospect-self

Dataset: `managestrata-teardown-2026-10-10` (one dataset, printed N ways).
Epistemic policy: `demo-policy-v1` — badges below name the policy; the store keeps C-001's `unknown` default and classification is analytical.

> What can fairly be said about ManageStrata — and what cannot. The UNKNOWNs below are your shield: nobody, including us, gets to assert k4-next, and k7-nocustomers is UNVERIFIED, not proven. Fix the VERIFIED items; they are days of work.

## [VERIFIED] k1-csp

ManageStrata's login page serves Content-Security-Policy with script-src 'unsafe-inline' 'unsafe-eval'.

- quotation: `paraphrase` · attribution: teardown §2 (measured response headers)
- rationale: firsthand capture with documented methodology; no contradictions
- claim op: `8c718388-eb9b-5c39-b4eb-9eb2b13b864f` · receipt: `98009342-c341-55e8-a464-f88631857609`
- evidence `25e93577-e8c7-5190-a7e3-0f46adbe837d` (`firsthand`, sha256 `c0b56cad104d5361…`, integrity `hash-verified`)
  - edge `supported_by`: Header capture shows the exact CSP directives on the login page response.
  - provenance: TEARDOWN.md §2 Weakness 1 — captured from live response headers of managestrata.ca/login, 2026-10-11 ~01:57Z. Passive public-surface recon: DNS, headers, normal page fetches. No scanning, no auth attempts.
- unknowns (stated, not papered over):
  - no contradictions recorded — absence of contradiction is not confirmation
  - wording is Paraphrase, not a verified exact quotation

## [VERIFIED] k2-dmarc

managestrata.ca publishes no DMARC record at the apex.

- quotation: `paraphrase` · attribution: teardown §2 (measured DNS)
- rationale: firsthand capture with documented methodology; no contradictions
- claim op: `fe5898fe-4ed0-5669-a043-6a9c30ce1955` · receipt: `a2c82b4f-424d-57ff-8292-4f3b131d3441`
- evidence `eefa3a47-91a9-5ba1-9ca8-161a3e79e6f6` (`firsthand`, sha256 `b086cc28d4054c55…`, integrity `hash-verified`)
  - edge `supported_by`: DNS TXT query at the apex returned no DMARC record.
  - provenance: TEARDOWN.md §2 Weakness 2 — DNS TXT lookup against managestrata.ca apex, 2026-10-10. No DMARC record returned. Passive public-surface recon.
- unknowns (stated, not papered over):
  - no contradictions recorded — absence of contradiction is not confirmation
  - wording is Paraphrase, not a verified exact quotation

## [VERIFIED] k3-errparam

The login page reflects ?error= / ?message= query text into its banner; React-escaped (not XSS) but usable as a phishing-text primitive on the credential page.

- quotation: `paraphrase` · attribution: teardown §2 (measured page render)
- rationale: firsthand capture with documented methodology; no contradictions
- claim op: `f7b519f9-ebb2-583b-8487-4493c0a193bf` · receipt: `9aa47926-f6b9-50d5-ad85-08701010aaf1`
- evidence `03148bfa-634d-58b1-8e1b-d157b1762b2f` (`firsthand`, sha256 `d4001e0300a4d976…`, integrity `hash-verified`)
  - edge `supported_by`: Live render confirmed reflection of crafted params; React escaping confirmed in markup.
  - provenance: TEARDOWN.md §2 Weakness 3 — live page fetch with crafted query params, render observed in returned HTML, 2026-10-10. React escaping confirmed; no exploit executed. Passive public-surface recon.
- unknowns (stated, not papered over):
  - no contradictions recorded — absence of contradiction is not confirmation
  - wording is Paraphrase, not a verified exact quotation

## [UNKNOWN] k4-next

ManageStrata's post-login ?next= redirect is an open redirect.

- quotation: `paraphrase` · attribution: teardown §2 — explicitly NOT verified
- rationale: no supporting evidence attached — the claim is asserted, not established
- claim op: `a9250c19-1477-558c-b4f5-bb932b87c186` · receipt: `de4b702d-df16-58de-a656-fd3c2310c471`
- evidence `33b45e57-7582-546e-81b7-b2d06c239ab7` (`firsthand`, sha256 `8d3cb0c364099d24…`, integrity `hash-verified`)
  - edge `reported_by`: Teardown documents the redirect check as NOT performed. This edge records the investigation boundary; it does not support the claim.
  - provenance: TEARDOWN.md §2 Weakness 4 — the redirect check was NOT performed; logged as UNKNOWN in SOURCES.md. This evidence documents the boundary of the investigation, not a vulnerability.
- unknowns (stated, not papered over):
  - no contradictions recorded — absence of contradiction is not confirmation
  - wording is Paraphrase, not a verified exact quotation

## [SUPPORTED] k5-pricing

ManageStrata prices 2–5× above market at most sizes (e.g. $99/mo vs StrataPress $31.25/mo at 25 units).

- quotation: `paraphrase` · attribution: teardown §3 (computed from public pricing pages)
- rationale: inference from measured inputs; model-dependent, stated as such
- claim op: `e1b0aa7e-2043-55d2-8d80-db982545c767` · receipt: `83637efc-7f7c-5567-807f-f4384ce9878c`
- evidence `1691a365-91ca-50cb-bf3f-6a9e19738224` (`firsthand`, sha256 `52466af2cd30b07c…`, integrity `hash-verified`)
  - edge `supported_by`: Both prices read from public pricing pages; ratio computed from the two numbers.
  - provenance: TEARDOWN.md §3 — both figures read from the vendors' public pricing pages, 2026-10-10. Ratio computed from the two published numbers.
- unknowns (stated, not papered over):
  - no contradictions recorded — absence of contradiction is not confirmation
  - wording is Paraphrase, not a verified exact quotation

## [SUPPORTED] k6-allowance

ManageStrata's flat 1,000-AI-action allowance against per-usage inference cost is a structural margin compression: ~$8–$35/mo raw LLM cost inside a $99/mo plan.

- quotation: `paraphrase` · attribution: teardown §3 (inference on API rates)
- rationale: inference from measured inputs; model-dependent, stated as such
- claim op: `8c58e614-05a3-5f21-9de6-59e89818a109` · receipt: `819d3b02-d969-5ce2-86dd-96b289cc0796`
- evidence `24548381-2a21-55f1-96ec-47ac0c1742d4` (`inference`, sha256 `d46403e7c98bbca6…`, integrity `hash-verified`)
  - edge `supported_by`: Allowance from the pricing page; unit cost from published API rates. The conclusion is inference, stated as such.
  - provenance: TEARDOWN.md §3 — INFERENCE, not measurement. Allowance figure from ManageStrata's public pricing page; token math from published mid-tier API rates. Model assumptions stated in the teardown.
- unknowns (stated, not papered over):
  - no firsthand evidence: the claim rests on reports, not direct capture
  - no contradictions recorded — absence of contradiction is not confirmation
  - wording is Paraphrase, not a verified exact quotation

## [UNVERIFIED] k7-nocustomers

ManageStrata has no disclosed customers or revenue.

- quotation: `paraphrase` · attribution: absence across public pages (observed 2026-10-10)
- rationale: rests on absence across public pages; absence of disclosure is not proof
- claim op: `0b438735-c2f1-55c1-ae24-d13f18464439` · receipt: `2a2a16b0-020f-5d60-92f9-4c2f6b99e99f`
- evidence `1dc896c1-03a2-59da-a056-183fe16caebc` (`inference`, sha256 `90d658e4a1a8338b…`, integrity `hash-verified`)
  - edge `supported_by`: No logos, names, or case studies found on public pages. Absence of disclosure observed; not proof of zero customers.
  - provenance: TEARDOWN.md §4 — absence observed across ManageStrata's public pages (site, registry, socials), 2026-10-10. Absence of public disclosure is not proof of zero customers; the burden of disclosure is the seller's.
- unknowns (stated, not papered over):
  - no firsthand evidence: the claim rests on reports, not direct capture
  - no contradictions recorded — absence of contradiction is not confirmation
  - wording is Paraphrase, not a verified exact quotation

_Every claim above traces to a receipt. Re-run this driver: all 28 ops replay, zero new rows, byte-identical prints._
