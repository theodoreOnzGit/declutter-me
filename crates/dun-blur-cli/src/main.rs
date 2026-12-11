use std::env;

use dun_blur_core::{IntakeBundle, TriageOutcome, TursoEngine};
use jiff::Zoned;

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let mut db_path = env::var("DUN_BLUR_DB").unwrap_or_else(|_| "work_human.db".into());

    // Optional --db <path> flag
    if let Some(pos) = args.iter().position(|a| a == "--db") {
        if pos + 1 < args.len() {
            db_path = args[pos + 1].clone();
            args.drain(pos..=pos + 1);
        }
    }

    let cmd = args.first().map(String::as_str).unwrap_or("help");
    let today = Zoned::now().date().to_string();

    match cmd {
        "add" | "capture" => {
            let text = args[1..].join(" ");
            let engine = TursoEngine::open(&db_path).await?;
            let id = engine.capture_raw(&text).await?;
            println!("Saved raw capture #{id} to {db_path}");
        }
        "seed" => {
            let engine = TursoEngine::open(&db_path).await?;
            let seeded = engine.seed_sample_day(&today).await?;
            if seeded {
                println!("Seeded sample day ({today}) in {db_path}");
            } else {
                println!("Database {db_path} already has items; skipped seeding.");
            }
        }
        "desk" => {
            let engine = TursoEngine::open(&db_path).await?;
            let snap = engine.get_desk_snapshot(&today).await?;
            println!(
                "=== dun-blur ({}) · {:?} · {:?} ===",
                snap.date, snap.day_mode, snap.energy_level
            );
            println!("Top 3:");
            for (idx, item) in snap.top_three.iter().enumerate() {
                println!(
                    "  {}. [#{}] [{:?} · {}m] {}",
                    idx + 1,
                    item.id,
                    item.domain_lens,
                    item.est_minutes,
                    item.title
                );
                if let Some(bc) = &item.breadcrumb {
                    println!("       \"{bc}\"");
                }
            }
            println!(
                "Vault: {} items · Raw notes: {} (Pending decisions: {})",
                snap.vault_count,
                snap.total_raw_dumps,
                snap.pending_decisions.len()
            );
        }
        "search" => {
            let query = args[1..].join(" ");
            let engine = TursoEngine::open(&db_path).await?;
            let hits = engine.fuzzy_search(&query, 5).await?;
            if hits.is_empty() {
                println!("No matches for \"{query}\"");
            } else {
                for h in hits {
                    println!("  [{:?}] #{} {} (score {})", h.kind, h.id, h.title, h.score);
                }
            }
        }
        "sweep" => {
            let engine = TursoEngine::open(&db_path).await?;
            let report = engine.run_decay_sweep().await?;
            println!(
                "Decay sweep: {} due review(s), {} purged from Recycle Bin",
                report.due_reviews.len(),
                report.purged_item_ids.len()
            );
            for r in report.due_reviews {
                println!("  - #{} ({:?}, {}d): {}", r.item_id, r.kind, r.age_days, r.title);
            }
        }
        "intake" => {
            let text = args[1..].join(" ");
            let engine = TursoEngine::open(&db_path).await?;
            let bundle = IntakeBundle {
                text: Some(text),
                attachments: vec![],
                scoped_parent_id: None,
                vault_profile: "work".into(),
            };
            match engine.submit_intake(&bundle, &[]).await? {
                TriageOutcome::NeedsClarification { questions } => {
                    println!("Clarification needed:");
                    for q in questions {
                        println!("  ? {} -> [{}]", q.prompt, q.options.join(" | "));
                    }
                }
                TriageOutcome::AutoCreated {
                    item_id,
                    title,
                    domain_lens,
                    lifecycle_state,
                    ..
                } => {
                    println!(
                        "Auto-created #{item_id} [{domain_lens:?} · {lifecycle_state:?}]: {title}"
                    );
                }
            }
        }
        "export-toml" => {
            let engine = TursoEngine::open(&db_path).await?;
            let toml = engine.export_mindmap_toml("CLI").await?;
            if let Some(out_path) = args.get(1) {
                std::fs::write(out_path, &toml)?;
                println!("Exported mindmap TOML to {out_path}");
            } else {
                print!("{toml}");
            }
        }
        "import-toml" => {
            let Some(in_path) = args.get(1) else {
                return Err("usage: dun-blur import-toml <path>".into());
            };
            let raw = std::fs::read_to_string(in_path)?;
            let engine = TursoEngine::open(&db_path).await?;
            let count = engine.import_mindmap_toml(&raw).await?;
            println!("Imported {count} mindmap item(s)/note(s) from {in_path} into {db_path}");
        }
        _ => {
            println!(
                "dun-blur CLI — fast local runner for dun-blur-core\n\n\
                 Usage: dun-blur [--db <path>] <command>\n\n\
                 Commands:\n  \
                   add <text>          Capture a raw thought into raw_dumps\n  \
                   seed                Seed a sample day into an empty vault\n  \
                   desk                Print Top 3 Desk snapshot\n  \
                   search <query>      Fuzzy-find across items and notes (top 5)\n  \
                   intake <text>       Run Auto-Create intake triage\n  \
                   sweep               Run Decay-by-Default sweep & Recycle Bin purge\n  \
                   export-toml [path]  Export mindmap as human-readable TOML\n  \
                   import-toml <path>  Import mindmap nodes & notes from TOML"
            );
        }
    }

    Ok(())
}
