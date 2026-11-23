# SITG cross-domain × cross-client demo

One dataset (ManageStrata teardown, 2026-10-10) → 6 receipt-backed products
(3 domains × 2 client shapes). Rust driver over the proven SITG slice
(A-001..A-008, I-001/002, B-001/003, C-001/005/006, F-004).

## Run it

```sh
export PATH="$HOME/.cargo/bin:$PATH"
./target/debug/sitg-demo demo.db prints   # run 1: 28 ops commit
./target/debug/sitg-demo demo.db prints   # run 2: 28 ops replay, 0 new rows
cargo test                                 # replay test: byte-identical prints
```

All OperationIds are deterministic (UUID v5), so re-runs replay.

## Layout

- `src/dataset.rs` — the ONE dataset: 7 evidence excerpts (verbatim from
  TEARDOWN.md), 7 claims, 7 typed edges, domain→claim selection.
- `src/classify.rs` — `demo-policy-v1`: deterministic epistemic badges
  (UNKNOWN/UNVERIFIED/SUPPORTED/CONTRADICTED/VERIFIED). The store keeps
  C-001's `unknown`; classification is analytical and labeled.
- `src/lib.rs` — plan runner + print engine (each print is its own
  idempotent op, `demo.print`).
- `prints/<domain>/<client>.{md,json}` — the 6 products.
- `POINT.md` — the argument, one page.

## The matrix

| | prospect-self | competitor |
|---|---|---|
| reputation-defense | ✓ | ✓ |
| competitive-intel | ✓ | ✓ |
| prospecting | ✓ | ✓ |
