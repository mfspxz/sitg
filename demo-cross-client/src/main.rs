//! Demo driver binary: `sitg-demo [db_path] [out_dir]`.

use sitg_demo_cross_client::run_demo;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let db = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("demo.db"));
    let out = args
        .get(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("prints-out"));
    std::fs::create_dir_all(&out).expect("out dir");

    match run_demo(&db, &out) {
        Ok(rep) => {
            println!("=== SITG cross-domain × cross-client demo ===");
            println!("db: {}", rep.db_path.display());
            println!(
                "ops: {} committed, {} replayed (28 total plan ops)",
                rep.ops_committed, rep.ops_replayed
            );
            println!(
                "receipt chain: checked={}, valid={}",
                rep.chain_checked, rep.chain_valid
            );
            println!("prints:");
            for p in &rep.prints {
                println!(
                    "  {:<20} {:<14} replayed={:<5} receipt={}",
                    p.domain,
                    p.client,
                    p.replayed,
                    p.receipt_id
                );
                println!("    md:   {}", p.md_path.display());
                println!("    json: {}", p.json_path.display());
            }
            if rep.ops_committed == 0 {
                println!("pure replay run: zero new rows, zero new receipts.");
            }
        }
        Err(e) => {
            eprintln!("demo failed: {e}");
            std::process::exit(1);
        }
    }
}
