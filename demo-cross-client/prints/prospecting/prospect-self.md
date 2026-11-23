# SITG print — prospecting / prospect-self

Dataset: `managestrata-teardown-2026-10-10` (one dataset, printed N ways).
Epistemic policy: `demo-policy-v1` — badges below name the policy; the store keeps C-001's `unknown` default and classification is analytical.

> The evidence pack behind the message sent 2026-10-10. Three findings, three receipts. Nothing in the outreach exceeds what the evidence supports — the ?next= item was deliberately left UNKNOWN and left out of the message.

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

_Every claim above traces to a receipt. Re-run this driver: all 28 ops replay, zero new rows, byte-identical prints._
