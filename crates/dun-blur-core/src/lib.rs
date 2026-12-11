pub mod adapters;
pub mod calendar;
pub mod engine;
pub mod error;
pub mod graph;
pub mod intake;
pub mod lsp;
pub mod model;
pub mod ports;
pub mod schema;
pub mod search;
pub mod toml_format;

pub use adapters::{InMemoryStorage, MemorySnapshot};
#[cfg(feature = "turso-storage")]
pub use adapters::TursoStorage;
pub use calendar::{GapKind, TimeGap, find_open_gaps, parse_ics_for_date};
#[cfg(feature = "turso-storage")]
pub use engine::TursoEngine;
pub use engine::{
    DEFAULT_RETENTION_DAYS, Engine, LONG_DEFER_DAYS, RECYCLE_BIN_PURGE_DAYS,
    UNREVIEWED_CHECK_DAYS, compute_freshness,
};
pub use error::{CoreError, Result};
pub use graph::{
    ActionVerb, AddOnAction, ClarificationChip, EMBEDDING_DIM, ExplicitSyncAdapter, GraphBacklink,
    GraphDecayPrompt, GraphDecayPromptKind, GraphDecaySweep, GraphNode, GraphRepository,
    GraphRetentionChoice, GraphSymbolIndex, GraphSymbolSpan, InMemoryGraphRepository, LayerOrigin,
    LifePillar, MatchingConfig, MockTextEmbedder, Placement, ProcessTodoResult, StorageTarget,
    SyncReport, SyncService, TextEmbedder, TodoGraphEngine, TodoNote, cosine_similarity,
    l2_normalize, predefined_starter_nodes, strip_action_prefix, update_centroid_ema,
};
pub use intake::{
    AttachmentRef, ClarificationAnswer, ClarificationQuestion, IntakeBundle, NodePlacement,
    TriageOutcome,
};
pub use lsp::{BacklinkRef, PathSegment, SymbolSpan, SymbolTable};
pub use model::{
    BlockState, Bucket, DayMode, DeadBetRecord, DecayReviewKind, DecayReviewPrompt, DeskSnapshot,
    DomainLens, EnergyLevel, FireAlarm, FluidBlock, HardAnchor, Item, ItemStatus, LifecycleState,
    NewItemInput, NodeKind, RawDump, RecycleBinEntry, RetentionChoice, StoredItem, SweepReport,
    TimelineBlock, TimelineKind, TriageState,
};
pub use ports::{
    Clock, FixedClock, LlmEngine, LlmMessage, LlmRequest, LlmResponse, LlmRole, MockLlmEngine,
    NoopLlmEngine, Storage, SystemClock,
};
pub use search::{SearchHit, SearchHitKind, fuzzy_score};
pub use toml_format::{
    ImportedMindmap, MINDMAP_TOML_SCHEMA_VERSION, MindmapTomlDocument, TomlGraphNode,
    TomlTodoNote, export_mindmap_toml, import_mindmap_toml,
};

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use jiff::{Span, Timestamp};

    use super::*;

    /// Mutable clock for advancing time deterministically through 7d / 60d / 30d lifecycle tests.
    #[derive(Clone)]
    struct TestClock(Arc<Mutex<Timestamp>>);

    impl TestClock {
        fn new(iso: &str) -> Self {
            Self(Arc::new(Mutex::new(iso.parse().unwrap())))
        }
        fn advance_days(&self, days: i64) {
            let mut g = self.0.lock().unwrap();
            *g = g.checked_add(Span::new().hours(days * 24)).unwrap();
        }
    }

    impl Clock for TestClock {
        fn now(&self) -> Timestamp {
            *self.0.lock().unwrap()
        }
    }

    #[tokio::test]
    async fn memory_capture_and_decision_threshold_work() {
        let engine = Engine::with_storage(InMemoryStorage::new());
        let today = "2026-12-08";

        engine.capture_raw("Idea 1").await.unwrap();
        engine.capture_raw("Idea 2").await.unwrap();
        let snap = engine.get_desk_snapshot(today).await.unwrap();
        assert_eq!(snap.total_raw_dumps, 2);
        assert!(snap.pending_decisions.is_empty());

        engine.capture_raw("Idea 3").await.unwrap();
        let snap = engine.get_desk_snapshot(today).await.unwrap();
        assert_eq!(snap.pending_decisions.len(), 3);
    }

    #[tokio::test]
    async fn memory_rule_of_three_briefing_and_breadcrumb_work() {
        let engine = Engine::with_storage(InMemoryStorage::new());
        let today = "2026-12-08";

        assert!(engine.seed_sample_day(today).await.unwrap());
        let snap = engine.get_desk_snapshot(today).await.unwrap();
        assert!(snap.top_three.len() <= 3);
        assert!(!snap.timeline.is_empty());

        let first_item_id = snap.top_three[0].id;
        engine
            .save_breadcrumb(first_item_id, "Stopped right before running benchmarks.")
            .await
            .unwrap();

        let snap2 = engine.get_desk_snapshot(today).await.unwrap();
        let updated = snap2
            .top_three
            .iter()
            .find(|i| i.id == first_item_id)
            .unwrap();
        assert_eq!(
            updated.breadcrumb.as_deref(),
            Some("Stopped right before running benchmarks.")
        );

        let draft = snap2
            .timeline
            .iter()
            .find(|b| b.kind == TimelineKind::FluidDraft)
            .unwrap();
        let fb_id = draft.fluid_block_id.unwrap();
        engine.accept_fluid_block(fb_id).await.unwrap();

        let snap3 = engine.get_desk_snapshot(today).await.unwrap();
        let accepted = snap3
            .timeline
            .iter()
            .find(|b| b.fluid_block_id == Some(fb_id))
            .unwrap();
        assert_eq!(accepted.kind, TimelineKind::FluidAccepted);
    }

    #[test]
    fn natural_neglect_decay_rules_are_deterministic() {
        let t0: Timestamp = "2026-12-01T00:00:00Z".parse().unwrap();
        let t7: Timestamp = "2026-12-08T00:00:00Z".parse().unwrap();

        let bet = compute_freshness(
            t7,
            &t0.to_string(),
            DomainLens::Bet,
            NodeKind::Task,
            false,
            false,
            true,
        );
        assert!((bet - 0.35).abs() < 0.01);

        let maker = compute_freshness(
            t7,
            &t0.to_string(),
            DomainLens::Maker,
            NodeKind::Task,
            false,
            false,
            true,
        );
        assert!((maker - 0.675).abs() < 0.01);

        let evidence = compute_freshness(
            t7,
            &t0.to_string(),
            DomainLens::Bet,
            NodeKind::Evidence,
            false,
            false,
            true,
        );
        assert_eq!(evidence, 1.0);

        let off_duty = compute_freshness(
            t7,
            &t0.to_string(),
            DomainLens::Bet,
            NodeKind::Task,
            false,
            false,
            false,
        );
        assert_eq!(off_duty, 1.0);
    }

    #[tokio::test]
    async fn optional_llm_triage_works_with_mock_and_noop() {
        let noop_engine = Engine::with_storage(InMemoryStorage::new());
        let dump_id = noop_engine.capture_raw("Investigate Turso sync").await.unwrap();
        let suggestion = noop_engine
            .suggest_triage_category(dump_id, &["Research".into(), "Office".into()])
            .await
            .unwrap();
        assert_eq!(suggestion, None);

        let llm_engine = Engine::new(
            InMemoryStorage::new(),
            MockLlmEngine::new("Research"),
            SystemClock,
        );
        let dump_id2 = llm_engine.capture_raw("Investigate Turso sync").await.unwrap();
        let suggestion2 = llm_engine
            .suggest_triage_category(dump_id2, &["Research".into(), "Office".into()])
            .await
            .unwrap();
        assert_eq!(suggestion2.as_deref(), Some("Research"));
    }

    #[tokio::test]
    async fn intake_auto_create_passive_approval_and_decay_lifecycle_work() {
        let clock = TestClock::new("2026-12-01T09:00:00Z");
        let engine = Engine::new(InMemoryStorage::new(), NoopLlmEngine, clock.clone());

        // 1. Ambiguous prompt -> returns 2 MCQ clarification questions
        let ambiguous = IntakeBundle {
            text: Some("Think about next quarter".into()),
            attachments: vec![],
            scoped_parent_id: None,
            vault_profile: "work".into(),
        };
        let outcome = engine.submit_intake(&ambiguous, &[]).await.unwrap();
        match outcome {
            TriageOutcome::NeedsClarification { questions } => {
                assert_eq!(questions.len(), 2);
                assert!(questions[0].allow_other);
            }
            _ => panic!("expected clarification MCQ for ambiguous intake"),
        }

        // 2. Answering MCQ immediately auto-creates node in UNREVIEWED state
        let answers = vec![
            ClarificationAnswer {
                question_id: "area".into(),
                selected: "Deep Work".into(),
            },
            ClarificationAnswer {
                question_id: "placement".into(),
                selected: "Today's Desk".into(),
            },
        ];
        let created = engine.submit_intake(&ambiguous, &answers).await.unwrap();
        let item_id = match created {
            TriageOutcome::AutoCreated {
                item_id,
                lifecycle_state,
                domain_lens,
                ..
            } => {
                assert_eq!(lifecycle_state, LifecycleState::Unreviewed);
                assert_eq!(domain_lens, DomainLens::Maker);
                item_id
            }
            _ => panic!("expected AutoCreated outcome"),
        };

        // 3. Also auto-create a second UNREVIEWED node with a clear keyword (no MCQ needed)
        let clear = IntakeBundle {
            text: Some("Benchmark Rust fuzzy matcher".into()),
            attachments: vec![],
            scoped_parent_id: None,
            vault_profile: "work".into(),
        };
        let item2_id = match engine.submit_intake(&clear, &[]).await.unwrap() {
            TriageOutcome::AutoCreated {
                item_id,
                lifecycle_state,
                ..
            } => {
                assert_eq!(lifecycle_state, LifecycleState::Unreviewed);
                item_id
            }
            _ => panic!("expected immediate AutoCreated for clear intent"),
        };

        // 4. Passive approval on viewing item_id -> transitions to ACTIVE (60d timer)
        assert!(engine.on_open_node(item_id).await.unwrap());
        assert!(!engine.on_open_node(item_id).await.unwrap()); // idempotent

        // 5. Advance 8 days: item2_id triggers 7-day Unreviewed check; item_id is still fresh
        clock.advance_days(8);
        let sweep_8d = engine.run_decay_sweep().await.unwrap();
        assert_eq!(sweep_8d.due_reviews.len(), 1);
        assert_eq!(sweep_8d.due_reviews[0].item_id, item2_id);
        assert_eq!(sweep_8d.due_reviews[0].kind, DecayReviewKind::Unreviewed7Day);

        // User says "No" to item2_id -> moves to Recycle Bin
        engine.resolve_unreviewed_check(item2_id, false).await.unwrap();
        let bin = engine.list_recycle_bin().await.unwrap();
        assert_eq!(bin.len(), 1);
        assert_eq!(bin[0].item_id, item2_id);
        assert_eq!(bin[0].days_remaining, 30);

        // 6. Advance 31 days (total 39d): item2_id is hard-purged from Recycle Bin; item_id not yet 60d
        clock.advance_days(31);
        let sweep_39d = engine.run_decay_sweep().await.unwrap();
        assert_eq!(sweep_39d.purged_item_ids, vec![item2_id]);
        assert!(engine.list_recycle_bin().await.unwrap().is_empty());
        assert!(sweep_39d.due_reviews.is_empty());

        // 7. Advance 25 more days (total 64d): item_id triggers 60-day ActiveExpired check
        clock.advance_days(25);
        let sweep_64d = engine.run_decay_sweep().await.unwrap();
        assert_eq!(sweep_64d.due_reviews.len(), 1);
        assert_eq!(sweep_64d.due_reviews[0].item_id, item_id);
        assert_eq!(sweep_64d.due_reviews[0].kind, DecayReviewKind::ActiveExpired);

        // User chooses MakePermanent -> never expires again even 1000 days later
        engine
            .resolve_retention_check(item_id, RetentionChoice::MakePermanent)
            .await
            .unwrap();
        clock.advance_days(1000);
        let sweep_1064d = engine.run_decay_sweep().await.unwrap();
        assert!(sweep_1064d.due_reviews.is_empty());
    }

    #[tokio::test]
    async fn fuzzy_search_matches_partials_and_typos_and_caps_results() {
        let engine = Engine::with_storage(InMemoryStorage::new());
        engine.seed_sample_day("2026-12-08").await.unwrap();
        engine.capture_raw("Investigate Gruvbox palette contrast").await.unwrap();

        // Partial substring match
        let hits = engine.fuzzy_search("turso", 5).await.unwrap();
        assert!(!hits.is_empty());
        assert!(hits[0].title.contains("Turso"));

        // Single-typo match ("grvbox" -> "Gruvbox")
        let typo_hits = engine.fuzzy_search("grvbox", 5).await.unwrap();
        assert_eq!(typo_hits.len(), 1);
        assert_eq!(typo_hits[0].kind, SearchHitKind::RawNote);

        // Respects cap
        let capped = engine.fuzzy_search("a", 3).await.unwrap();
        assert!(capped.len() <= 3);
    }

    #[tokio::test]
    async fn lsp_symbol_table_whole_word_aliases_backlinks_and_parent_path() {
        let engine = Engine::with_storage(InMemoryStorage::new());

        let work_id = engine
            .add_item(NewItemInput {
                title: "Work".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Manager,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Steady,
                importance: 2,
                pinned: false,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: None,
                workspace_ref: None,
                due_at: None,
                est_minutes: 30,
            })
            .await
            .unwrap();

        let lab_id = engine
            .add_item(NewItemInput {
                title: "Lab".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Maker,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Deep,
                importance: 3,
                pinned: false,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: None,
                workspace_ref: None,
                due_at: None,
                est_minutes: 90,
            })
            .await
            .unwrap();
        engine
            .update_item_aliases(lab_id, &["WetLab".into(), "AI".into()]) // "AI" (<3 chars) must be skipped
            .await
            .unwrap();
        engine.reparent_item(lab_id, Some(work_id)).await.unwrap();

        let note_id = engine
            .add_item(NewItemInput {
                title: "Sensor Calibration".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Maker,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Deep,
                importance: 2,
                pinned: false,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: Some(
                    "Check label printing before visiting the Lab and WetLab for AI run.".into(),
                ),
                workspace_ref: None,
                due_at: None,
                est_minutes: 60,
            })
            .await
            .unwrap();
        engine.reparent_item(note_id, Some(lab_id)).await.unwrap();

        // Parent Path: [Work] / [Lab]
        let path = engine.get_parent_path(note_id).await.unwrap();
        assert_eq!(path.len(), 2);
        assert_eq!(path[0].title, "Work");
        assert_eq!(path[1].title, "Lab");

        // Cycle guard rejects reparenting Work under Sensor Calibration
        assert!(engine.reparent_item(work_id, Some(note_id)).await.is_err());

        // Whole-word guard: "Lab" matches "Lab" and alias "WetLab", NOT "label" and NOT 2-char "AI"
        let spans = engine
            .resolve_symbol_spans(
                note_id,
                "Check label printing before visiting the Lab and WetLab for AI run.",
            )
            .await
            .unwrap();
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].matched_text, "Lab");
        assert_eq!(spans[0].target_item_id, lab_id);
        assert_eq!(spans[1].matched_text, "WetLab");
        assert_eq!(spans[1].target_item_id, lab_id);

        // Find References (backlinks) for Lab -> Sensor Calibration
        let refs = engine.find_references(lab_id).await.unwrap();
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].source_item_id, note_id);

        // Moving Lab to Recycle Bin excludes it from LSP symbol table immediately
        engine
            .resolve_retention_check(lab_id, RetentionChoice::Delete)
            .await
            .unwrap();
        let spans_after_delete = engine
            .resolve_symbol_spans(note_id, "visiting the Lab and WetLab")
            .await
            .unwrap();
        assert!(spans_after_delete.is_empty());
    }

    #[cfg(feature = "turso-storage")]
    #[tokio::test]
    async fn turso_adapter_end_to_end() {
        let engine = TursoEngine::open(":memory:").await.unwrap();
        let today = "2026-12-08";
        assert!(engine.seed_sample_day(today).await.unwrap());
        let snap = engine.get_desk_snapshot(today).await.unwrap();
        assert!(snap.top_three.len() <= 3);
        assert!(!snap.timeline.is_empty());

        // Verify intake + passive approval + fuzzy search work over real Turso SQLite
        let bundle = IntakeBundle {
            text: Some("Refactor Turso lifecycle schema".into()),
            attachments: vec![],
            scoped_parent_id: None,
            vault_profile: "work".into(),
        };
        let item_id = match engine.submit_intake(&bundle, &[]).await.unwrap() {
            TriageOutcome::AutoCreated { item_id, .. } => item_id,
            _ => panic!("expected AutoCreated"),
        };
        assert!(engine.on_open_node(item_id).await.unwrap());
        let hits = engine.fuzzy_search("lifecycle", 5).await.unwrap();
        assert!(!hits.is_empty());
    }

    #[tokio::test]
    async fn outlook_ics_rrule_expansion_and_maker_manager_gap_finder() {
        let engine = Engine::with_storage(InMemoryStorage::new());
        // 2026-12-09 is a Wednesday (WE)
        let ics = "\
BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:standup-weekly\r\n\
SUMMARY:Engineering Standup\r\n\
DTSTART:20261202T100000Z\r\n\
DTEND:20261202T103000Z\r\n\
RRULE:FREQ=WEEKLY;BYDAY=MO,WE,FR\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:design-sync\r\n\
SUMMARY:Architecture Review\r\n\
DTSTART:20261209T140000Z\r\n\
DTEND:20261209T150000Z\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:wrong-day\r\n\
SUMMARY:Thursday Only\r\n\
DTSTART:20261210T110000Z\r\n\
DTEND:20261210T120000Z\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

        let anchors = engine
            .import_ics_feed("2026-12-09", "outlook:work", Bucket::Work, ics)
            .await
            .unwrap();
        assert_eq!(anchors.len(), 2);
        assert_eq!(anchors[0].title, "Engineering Standup");
        assert_eq!(anchors[1].title, "Architecture Review");

        // Open gaps between 09:00 and 18:00:
        // 09:00-10:00 (60m -> Manager)
        // 10:30-14:00 (210m -> Maker)
        // 15:00-18:00 (180m -> Maker)
        let gaps = engine.compute_open_gaps_for_day("2026-12-09").await.unwrap();
        assert_eq!(gaps.len(), 3);
        assert_eq!(gaps[0].kind, GapKind::Manager);
        assert_eq!(gaps[0].duration_minutes, 60);
        assert_eq!(gaps[1].kind, GapKind::Maker);
        assert_eq!(gaps[1].duration_minutes, 210);
        assert_eq!(gaps[2].kind, GapKind::Maker);
        assert_eq!(gaps[2].duration_minutes, 180);
    }

    #[tokio::test]
    async fn fire_alarms_break_through_off_duty_day_mode_and_kill_bet_logs_rationale() {
        let clock = TestClock::new("2026-12-09T09:00:00Z");
        let engine = Engine::new(InMemoryStorage::new(), NoopLlmEngine, clock);

        // Family Day mutes WORK bucket, but hard-deadline Work item still surfaces as fire alarm
        engine.set_day_mode("2026-12-09", DayMode::FamilyDay).await.unwrap();
        let urgent_work = engine
            .add_item(NewItemInput {
                title: "Submit grant compliance form".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Manager,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Low,
                importance: 3,
                pinned: false,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: None,
                workspace_ref: None,
                due_at: Some("2026-12-09T17:00:00Z".into()),
                est_minutes: 20,
            })
            .await
            .unwrap();

        let alarms = engine.detect_fire_alarms("2026-12-09").await.unwrap();
        assert_eq!(alarms.len(), 1);
        assert_eq!(alarms[0].item_id, urgent_work);
        assert!(alarms[0].off_duty);

        // Kill a BET item with append-only rationale
        let bet_id = engine
            .add_item(NewItemInput {
                title: "Test voice capture prototype".into(),
                bucket: Bucket::Passion,
                domain_lens: DomainLens::Bet,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Steady,
                importance: 2,
                pinned: false,
                waiting_on: None,
                riskiest_bet: Some("Users prefer voice over 1-tap text".into()),
                breadcrumb: None,
                workspace_ref: None,
                due_at: None,
                est_minutes: 45,
            })
            .await
            .unwrap();

        let record = engine
            .kill_bet(bet_id, "Users felt awkward speaking in open offices")
            .await
            .unwrap();
        assert_eq!(record.item_id, bet_id);
        assert!(record.kill_reason.contains("open offices"));

        let bin = engine.list_recycle_bin().await.unwrap();
        assert_eq!(bin.len(), 1);
        assert_eq!(bin[0].item_id, bet_id);
        assert!(
            engine.list_untriaged_dumps().await.unwrap().is_empty(),
            "dead bet rationale dump must be filed as FYI, not clutter untriaged inbox"
        );
    }

    #[cfg(feature = "turso-storage")]
    #[tokio::test]
    async fn capture_raw_under_50ms_and_triage_states_on_disk() {
        let unique = format!(
            "dun_blur_capture_test_{}_{}.db",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let db_path = std::env::temp_dir().join(&unique);
        let db_str = db_path.to_string_lossy().to_string();

        let engine = TursoEngine::open(&db_str).await.unwrap();
        let today = "2026-12-09";

        // Warm up WAL/connection once before timing 5 captures
        let d_warm = engine.capture_raw("Warmup stray thought").await.unwrap();
        let mut captured_ids = vec![d_warm];
        for idx in 0..5 {
            let start = std::time::Instant::now();
            let id = engine
                .capture_raw(&format!("Zero-metadata note #{idx}"))
                .await
                .unwrap();
            let elapsed = start.elapsed();
            assert!(
                elapsed.as_millis() < 50,
                "capture_raw #{idx} took {:?} (expected < 50ms)",
                elapsed
            );
            captured_ids.push(id);
        }

        // Re-open from disk to prove durability + triage state transitions
        drop(engine);
        let reopened = TursoEngine::open(&db_str).await.unwrap();
        let snap1 = reopened.get_desk_snapshot(today).await.unwrap();
        assert_eq!(snap1.total_raw_dumps, 6);
        assert_eq!(snap1.pending_decisions.len(), 6);

        // Transition dumps across FYI, DECISION, ACTION, leaving 2 UNTRIAGED (below Decision Needed threshold of 3)
        reopened
            .triage_raw_dump(captured_ids[0], TriageState::Fyi, None, None)
            .await
            .unwrap();
        reopened
            .triage_raw_dump(captured_ids[1], TriageState::Decision, None, None)
            .await
            .unwrap();
        let promoted = reopened
            .triage_raw_dump(
                captured_ids[2],
                TriageState::Action,
                Some(Bucket::Work),
                Some(DomainLens::Maker),
            )
            .await
            .unwrap()
            .expect("ACTION triage must link created item");
        reopened
            .triage_raw_dump(captured_ids[3], TriageState::Fyi, None, None)
            .await
            .unwrap();

        let d_action = reopened.storage().get_raw_dump(captured_ids[2]).await.unwrap().unwrap();
        assert_eq!(d_action.triage_state, TriageState::Action);
        assert_eq!(d_action.linked_item, Some(promoted));

        let d_decision = reopened.storage().get_raw_dump(captured_ids[1]).await.unwrap().unwrap();
        assert_eq!(d_decision.triage_state, TriageState::Decision);

        let snap2 = reopened.get_desk_snapshot(today).await.unwrap();
        assert_eq!(snap2.total_raw_dumps, 2);
        assert!(
            snap2.pending_decisions.is_empty(),
            "Decision Needed must stay hidden when < 3 untriaged dumps remain"
        );

        drop(reopened);
        let _ = std::fs::remove_file(&db_path);
        let _ = std::fs::remove_file(format!("{db_str}-wal"));
        let _ = std::fs::remove_file(format!("{db_str}-shm"));
    }

    #[tokio::test]
    async fn maker_manager_block_protection_and_one_repo_per_maker_gap() {
        let engine = Engine::with_storage(InMemoryStorage::new());
        let today = "2026-12-09";

        // Leave 09:00-10:00 (60m Manager gap) and 10:30-14:00 (210m Maker gap)
        engine
            .upsert_hard_anchor(
                "m1",
                "outlook:work",
                Bucket::Work,
                "Morning Sync",
                "2026-12-09T10:00:00",
                "2026-12-09T10:30:00",
            )
            .await
            .unwrap();
        engine
            .upsert_hard_anchor(
                "m2",
                "outlook:work",
                Bucket::Work,
                "Afternoon Reviews",
                "2026-12-09T14:00:00",
                "2026-12-09T18:00:00",
            )
            .await
            .unwrap();
        engine
            .set_energy(today, EnergyLevel::Steady)
            .await
            .unwrap();

        let mgr_id = engine
            .add_item(NewItemInput {
                title: "Approve vendor invoice".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Manager,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Steady,
                importance: 3,
                pinned: false,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: None,
                workspace_ref: None,
                due_at: None,
                est_minutes: 30,
            })
            .await
            .unwrap();
        let maker_a = engine
            .add_item(NewItemInput {
                title: "Core kernel work".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Maker,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Deep,
                importance: 3,
                pinned: false,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: None,
                workspace_ref: Some("repo-a@main".into()),
                due_at: None,
                est_minutes: 120,
            })
            .await
            .unwrap();
        let maker_b = engine
            .add_item(NewItemInput {
                title: "Web worker bridge".into(),
                bucket: Bucket::Work,
                domain_lens: DomainLens::Maker,
                node_kind: NodeKind::Task,
                energy_req: EnergyLevel::Deep,
                importance: 2,
                pinned: false,
                waiting_on: None,
                riskiest_bet: None,
                breadcrumb: None,
                workspace_ref: Some("repo-b@main".into()),
                due_at: None,
                est_minutes: 60,
            })
            .await
            .unwrap();

        let snap = engine.get_desk_snapshot(today).await.unwrap();
        let mgr_block = snap
            .timeline
            .iter()
            .find(|b| b.item_id == Some(mgr_id))
            .expect("Manager task should be drafted");
        assert_eq!(mgr_block.start_at, "2026-12-09T09:00:00");
        assert_eq!(mgr_block.end_at, "2026-12-09T09:30:00");

        let maker_a_block = snap
            .timeline
            .iter()
            .find(|b| b.item_id == Some(maker_a))
            .expect("First Maker task should get protected block");
        assert_eq!(maker_a_block.start_at, "2026-12-09T10:30:00");
        assert_eq!(maker_a_block.end_at, "2026-12-09T12:30:00");

        assert!(
            !snap.timeline.iter().any(|b| b.item_id == Some(maker_b)),
            "Second Maker task with a different repo must not share repo-a's Maker gap"
        );
    }

    #[tokio::test]
    async fn android_wiring_pin_unveto_undo_triage_and_scoped_parent_work() {
        let engine = Engine::with_storage(InMemoryStorage::new());
        let today = "2026-12-09";
        engine.seed_sample_day(today).await.unwrap();

        // 1. scoped_parent_id in submit_intake attaches child under parent
        let snap0 = engine.get_desk_snapshot(today).await.unwrap();
        let parent_id = snap0.top_three[0].id;
        let scoped = IntakeBundle {
            text: Some("Write FFI verification script".into()),
            attachments: vec![],
            scoped_parent_id: Some(parent_id),
            vault_profile: "work".into(),
        };
        let child_id = match engine.submit_intake(&scoped, &[]).await.unwrap() {
            TriageOutcome::AutoCreated { item_id, .. } => item_id,
            other => panic!("expected AutoCreated for scoped intake, got {other:?}"),
        };
        let path = engine.get_parent_path(child_id).await.unwrap();
        assert_eq!(path.len(), 1);
        assert_eq!(path[0].item_id, parent_id);

        // 2. toggle_pin_to_desk toggles pinned and switches status Active <-> Parked
        let item_before = engine.storage().get_item(child_id).await.unwrap().unwrap();
        assert!(!item_before.pinned);
        assert_eq!(item_before.status, ItemStatus::Active);

        let now_pinned = engine.toggle_pin_to_desk(child_id).await.unwrap();
        assert!(now_pinned);
        let after_pin = engine.storage().get_item(child_id).await.unwrap().unwrap();
        assert!(after_pin.pinned);
        assert_eq!(after_pin.status, ItemStatus::Active);

        let now_unpinned = engine.toggle_pin_to_desk(child_id).await.unwrap();
        assert!(!now_unpinned);
        let after_unpin = engine.storage().get_item(child_id).await.unwrap().unwrap();
        assert!(!after_unpin.pinned);
        assert_eq!(after_unpin.status, ItemStatus::Parked);

        // 3. unveto_fluid_block restores Vetoed -> Draft
        let draft = snap0
            .timeline
            .iter()
            .find(|b| b.kind == TimelineKind::FluidDraft)
            .expect("expected initial FluidDraft block");
        let fb_id = draft.fluid_block_id.unwrap();
        engine.veto_fluid_block(today, fb_id).await.unwrap();
        let snap_vetoed = engine.get_desk_snapshot(today).await.unwrap();
        assert!(!snap_vetoed.timeline.iter().any(|b| b.fluid_block_id == Some(fb_id)));

        engine.unveto_fluid_block(fb_id).await.unwrap();
        let snap_unvetoed = engine.get_desk_snapshot(today).await.unwrap();
        let restored_block = snap_unvetoed
            .timeline
            .iter()
            .find(|b| b.fluid_block_id == Some(fb_id))
            .expect("unvetoed block should return to timeline");
        assert_eq!(restored_block.kind, TimelineKind::FluidDraft);

        // 4. undo_triage_raw_dump restores Untriaged and deletes promoted item if ACTION
        let dump_id = engine.capture_raw("Draft quarterly retro notes").await.unwrap();
        let promoted_id = engine
            .triage_raw_dump(dump_id, TriageState::Action, Some(Bucket::Work), Some(DomainLens::Manager))
            .await
            .unwrap()
            .expect("ACTION triage should promote an item");
        assert!(engine.storage().get_item(promoted_id).await.unwrap().is_some());
        assert!(engine.list_untriaged_dumps().await.unwrap().is_empty());

        engine.undo_triage_raw_dump(dump_id).await.unwrap();
        assert!(engine.storage().get_item(promoted_id).await.unwrap().is_none());
        let untriaged = engine.list_untriaged_dumps().await.unwrap();
        assert_eq!(untriaged.len(), 1);
        assert_eq!(untriaged[0].id, dump_id);
        assert_eq!(untriaged[0].triage_state, TriageState::Untriaged);
    }

    #[test]
    fn two_tier_graph_decay_and_lsp_index_work() {
        let mut repo = InMemoryGraphRepository::new(StorageTarget::MobileAppData);
        assert_eq!(repo.target(), StorageTarget::MobileAppData);

        let starters = predefined_starter_nodes();
        assert_eq!(starters.len(), 7);
        assert!(repo.save_user_node(&starters[0]).is_err());

        let t0: i64 = 1_700_000_000;
        let mut engine = TodoGraphEngine::new(repo, MockTextEmbedder).unwrap();

        let node_a = GraphNode {
            id: "u-kyoto".into(),
            title: "Kyoto Trip".into(),
            note: "Stay near Gion".into(),
            origin: LayerOrigin::UserDefined,
            pillar: LifePillar::Holidays,
            parent_id: Some(LifePillar::Holidays.predefined_id().into()),
            aliases: vec!["Kansai".into(), "JP".into()], // "JP" (2 chars) must be skipped by LSP
            child_templates: vec!["Hotels".into()],
            centroid: None,
            sample_count: 0,
            lifecycle: LifecycleState::Unreviewed,
            placement: Placement::Vault,
            created_at_epoch_s: t0,
            approved_at_epoch_s: None,
            expires_at_epoch_s: None,
            deleted_at_epoch_s: None,
            last_touched_epoch_s: t0,
        };
        let node_b = GraphNode {
            id: "u-packing".into(),
            title: "Packing List".into(),
            note: "Bring rail pass for Kansai and check JP weather".into(),
            origin: LayerOrigin::UserDefined,
            pillar: LifePillar::Holidays,
            parent_id: Some("u-kyoto".into()),
            aliases: Vec::new(),
            child_templates: Vec::new(),
            centroid: None,
            sample_count: 0,
            lifecycle: LifecycleState::Active,
            placement: Placement::Desk,
            created_at_epoch_s: t0,
            approved_at_epoch_s: Some(t0),
            expires_at_epoch_s: Some(t0 + 60 * graph::SECONDS_PER_DAY),
            deleted_at_epoch_s: None,
            last_touched_epoch_s: t0,
        };
        engine.repository_mut().save_user_node(&node_a).unwrap();
        engine.repository_mut().save_user_node(&node_b).unwrap();

        // Stage 4 LSP Symbol Index: matches "Kansai", skips 2-char "JP"
        let index = engine.build_symbol_index().unwrap();
        let spans = index.find_spans(Some("u-packing"), &node_b.note);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].target_node_id, "u-kyoto");
        assert_eq!(spans[0].matched_text, "Kansai");
        let backlinks = index.find_backlinks("u-kyoto", &engine.repository().list_user_nodes().unwrap());
        assert_eq!(backlinks.len(), 1);
        assert_eq!(backlinks[0].source_node_id, "u-packing");

        // 7-day unreviewed check triggers for u-kyoto
        let sweep_8d = engine.run_decay_sweep(t0 + 8 * graph::SECONDS_PER_DAY).unwrap();
        assert_eq!(sweep_8d.prompts.len(), 1);
        assert_eq!(sweep_8d.prompts[0].kind, GraphDecayPromptKind::Unreviewed7d);

        // Passive approval on open transitions u-kyoto -> Active (+60d)
        assert!(engine.open_node("u-kyoto", t0 + 8 * graph::SECONDS_PER_DAY).unwrap());
        assert!(!engine.open_node("u-kyoto", t0 + 8 * graph::SECONDS_PER_DAY).unwrap());

        // 60-day retention check triggers for u-packing at day 61 -> Delete -> RecycleBin
        let sweep_61d = engine.run_decay_sweep(t0 + 61 * graph::SECONDS_PER_DAY).unwrap();
        assert!(sweep_61d
            .prompts
            .iter()
            .any(|p| p.node_id == "u-packing" && p.kind == GraphDecayPromptKind::Retention60d));
        engine
            .resolve_retention("u-packing", GraphRetentionChoice::Delete, t0 + 61 * graph::SECONDS_PER_DAY)
            .unwrap();

        // 30 days later (day 92) u-packing is hard-purged from RecycleBin
        let sweep_92d = engine.run_decay_sweep(t0 + 92 * graph::SECONDS_PER_DAY).unwrap();
        assert_eq!(sweep_92d.purged_node_ids, vec!["u-packing".to_string()]);
    }

    #[test]
    fn neuro_symbolic_three_stage_matching_and_ema_work() {
        assert_eq!(strip_action_prefix("Research Tokyo ramen spots"), "Tokyo ramen spots");
        assert_eq!(strip_action_prefix("book dentist appointment"), "dentist appointment");

        let t0: i64 = 1_700_000_000;
        let repo = InMemoryGraphRepository::new(StorageTarget::DesktopLocalRepo);
        let mut engine = TodoGraphEngine::new(repo, MockTextEmbedder).unwrap();

        // Seed a UserDefined node with alias
        let seed_node = GraphNode {
            id: "u-tokyo".into(),
            title: "Tokyo Trip".into(),
            note: "Autumn holiday".into(),
            origin: LayerOrigin::UserDefined,
            pillar: LifePillar::Holidays,
            parent_id: Some(LifePillar::Holidays.predefined_id().into()),
            aliases: vec!["Shinjuku".into()],
            child_templates: Vec::new(),
            centroid: None,
            sample_count: 0,
            lifecycle: LifecycleState::Active,
            placement: Placement::Vault,
            created_at_epoch_s: t0,
            approved_at_epoch_s: Some(t0),
            expires_at_epoch_s: Some(t0 + 60 * graph::SECONDS_PER_DAY),
            deleted_at_epoch_s: None,
            last_touched_epoch_s: t0,
        };
        engine.repository_mut().save_user_node(&seed_node).unwrap();

        // Stage 1: Lexical short-circuit matches "Shinjuku" alias directly -> auto-creates Unreviewed sub-node
        let lex_res = engine
            .process_todo(
                TodoNote {
                    id: "t-1".into(),
                    text: "Book Shinjuku hotel".into(),
                    created_at_epoch_s: t0 + 10,
                },
                t0 + 10,
            )
            .unwrap();
        assert!(lex_res.lexical_short_circuit);
        assert_eq!(lex_res.created_nodes.len(), 1);
        assert_eq!(lex_res.created_nodes[0].lifecycle, LifecycleState::Unreviewed);
        assert_eq!(lex_res.created_nodes[0].parent_id.as_deref(), Some("u-tokyo"));

        // Stage 2 + 3: Multi-pillar semantic match (Health + Finance -> CrossLinkPillar)
        let multi_res = engine
            .process_todo(
                TodoNote {
                    id: "t-2".into(),
                    text: "Check doctor clinic bill and health insurance budget".into(),
                    created_at_epoch_s: t0 + 20,
                },
                t0 + 20,
            )
            .unwrap();
        assert!(!multi_res.lexical_short_circuit);
        assert_eq!(multi_res.created_nodes.len(), 1);
        assert_eq!(multi_res.created_nodes[0].lifecycle, LifecycleState::Unreviewed);
        assert!(
            multi_res
                .actions
                .iter()
                .any(|a| matches!(a, AddOnAction::CrossLinkPillar { .. })),
            "expected multi-pillar CrossLinkPillar action"
        );

        // Stage 3 Ambiguous input -> surfaces 1-3 MCQ clarification chips without forcing creation
        let amb_res = engine
            .process_todo(
                TodoNote {
                    id: "t-3".into(),
                    text: "xqzv blorp".into(),
                    created_at_epoch_s: t0 + 30,
                },
                t0 + 30,
            )
            .unwrap();
        assert!(amb_res.created_nodes.is_empty());
        assert_eq!(amb_res.clarifications.len(), 1);
        assert!(!amb_res.clarifications[0].options.is_empty());

        // On-device EMA centroid learning + L2 renormalization
        let updated1 = engine
            .approve_or_move_note("u-tokyo", "Flight itinerary for Tokyo holiday", t0 + 40)
            .unwrap();
        assert_eq!(updated1.sample_count, 1);
        let c1 = updated1.centroid.as_ref().unwrap();
        assert_eq!(c1.len(), EMBEDDING_DIM);
        let norm1: f32 = c1.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((norm1 - 1.0).abs() < 1e-4);

        let updated2 = engine
            .approve_or_move_note("u-tokyo", "Reserve sushi dinner in Tokyo", t0 + 50)
            .unwrap();
        assert_eq!(updated2.sample_count, 2);
        let c2 = updated2.centroid.as_ref().unwrap();
        let norm2: f32 = c2.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((norm2 - 1.0).abs() < 1e-4);
        assert_ne!(c1, c2);
    }

    #[test]
    fn toml_mindmap_export_import_is_deterministic_and_clean() {
        let mut nodes = predefined_starter_nodes(); // Must be filtered out on export!
        nodes.push(GraphNode {
            id: "n-2".into(),
            title: "Zebra Project".into(),
            note: "Ship v1".into(),
            origin: LayerOrigin::UserDefined,
            pillar: LifePillar::Work,
            parent_id: None,
            aliases: vec!["z".into(), "zebra".into()],
            child_templates: Vec::new(),
            centroid: Some(vec![1.0, 0.0, 0.0]),
            sample_count: 3,
            lifecycle: LifecycleState::Active,
            placement: Placement::Desk,
            created_at_epoch_s: 200,
            approved_at_epoch_s: Some(200),
            expires_at_epoch_s: Some(5_000_000),
            deleted_at_epoch_s: None,
            last_touched_epoch_s: 250,
        });
        nodes.push(GraphNode {
            id: "n-1".into(),
            title: "Alpha Dinner".into(),
            note: "With parents".into(),
            origin: LayerOrigin::UserDefined,
            pillar: LifePillar::Family,
            parent_id: None,
            aliases: Vec::new(),
            child_templates: Vec::new(),
            centroid: None,
            sample_count: 0,
            lifecycle: LifecycleState::Permanent,
            placement: Placement::Vault,
            created_at_epoch_s: 100,
            approved_at_epoch_s: Some(100),
            expires_at_epoch_s: None,
            deleted_at_epoch_s: None,
            last_touched_epoch_s: 150,
        });

        let todos = vec![TodoNote {
            id: "todo-1".into(),
            text: "Buy groceries".into(),
            created_at_epoch_s: 300,
        }];

        let toml_a = export_mindmap_toml("Personal", &nodes, &todos).unwrap();
        let mut reversed = nodes.clone();
        reversed.reverse();
        let toml_b = export_mindmap_toml("Personal", &reversed, &todos).unwrap();

        // Deterministic output regardless of input order
        assert_eq!(toml_a, toml_b);
        assert!(toml_a.contains("schema_version = 1"));
        assert!(!toml_a.contains("predefined:"));
        assert!(!toml_a.contains("centroid"));

        let imported = import_mindmap_toml(&toml_a).unwrap();
        assert_eq!(imported.vault_name, "Personal");
        assert_eq!(imported.nodes.len(), 2);
        assert_eq!(imported.nodes[0].title, "Alpha Dinner");
        assert_eq!(imported.nodes[1].title, "Zebra Project");
        assert!(imported.nodes.iter().all(|n| n.origin == LayerOrigin::UserDefined && n.centroid.is_none()));
        assert_eq!(imported.todos, todos);

        // Reject unsupported schema_version
        let bad = toml_a.replace("schema_version = 1", "schema_version = 99");
        assert!(import_mindmap_toml(&bad).is_err());
    }
}
