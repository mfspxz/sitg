//! The point, proven: run the whole plan twice. Second run must replay
//! every op, add zero rows, and print byte-identical files.

use sitg_demo_cross_client::{run_demo, table_counts};
use std::path::PathBuf;

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sitg-demo-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn read_prints(out: &PathBuf) -> Vec<(String, Vec<u8>)> {
    let mut v = Vec::new();
    for domain in ["reputation-defense", "competitive-intel", "prospecting"] {
        for client in ["prospect-self", "competitor"] {
            for ext in ["md", "json"] {
                let p = out.join(domain).join(format!("{client}.{ext}"));
                let label = format!("{domain}/{client}.{ext}");
                v.push((label, std::fs::read(&p).unwrap()));
            }
        }
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

#[test]
fn full_plan_then_exact_replay_is_duplicate_free() {
    let dir = tmpdir("replay");
    let db = dir.join("demo.db");
    let out1 = dir.join("out1");
    let out2 = dir.join("out2");

    // Run 1: everything commits.
    std::fs::create_dir_all(&out1).unwrap();
    std::fs::create_dir_all(&out2).unwrap();
    let r1 = run_demo(&db, &out1).expect("run 1");
    assert_eq!(r1.ops_committed, 28, "plan has 28 ops: 1+7+7+7+6");
    assert_eq!(r1.ops_replayed, 0);
    assert!(r1.chain_valid);
    assert_eq!(r1.prints.len(), 6);
    let counts1 = table_counts(&db).expect("counts");
    assert_eq!(counts1["claims"], 7);
    assert_eq!(counts1["evidence"], 7);
    assert_eq!(counts1["claim_evidence_edges"], 7);
    let files1 = read_prints(&out1);
    assert_eq!(files1.len(), 12, "6 prints × md+json");

    // Run 2: same DB, every op must replay; zero new rows.
    let r2 = run_demo(&db, &out2).expect("run 2");
    assert_eq!(r2.ops_committed, 0, "second run must commit nothing");
    assert_eq!(r2.ops_replayed, 28);
    assert!(r2.chain_valid);
    let counts2 = table_counts(&db).expect("counts");
    assert_eq!(counts1, counts2, "replay must not add rows");

    // Byte-identical prints across runs and out dirs.
    let files2 = read_prints(&out2);
    assert_eq!(files1, files2, "prints must be byte-identical");

    // Epistemic badges land where the policy says.
    let rep_md = std::fs::read_to_string(out1.join("reputation-defense").join("prospect-self.md")).unwrap();
    for badge in ["[VERIFIED] k1-csp", "[VERIFIED] k2-dmarc", "[VERIFIED] k3-errparam", "[UNKNOWN] k4-next", "[SUPPORTED] k5-pricing", "[SUPPORTED] k6-allowance", "[UNVERIFIED] k7-nocustomers"] {
        assert!(rep_md.contains(badge), "missing badge {badge}");
    }
    // The UNKNOWN is stated, not papered over.
    assert!(rep_md.contains("not verified either way") || rep_md.contains("UNKNOWN"));

    let _ = std::fs::remove_dir_all(&dir);
}
