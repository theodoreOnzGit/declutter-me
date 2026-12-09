pub mod adapters;
pub mod engine;
pub mod error;
pub mod model;
pub mod ports;
pub mod schema;

pub use adapters::InMemoryStorage;
#[cfg(feature = "turso-storage")]
pub use adapters::TursoStorage;
#[cfg(feature = "turso-storage")]
pub use engine::TursoEngine;
pub use engine::{Engine, compute_freshness};
pub use error::{CoreError, Result};
pub use model::{
    BlockState, Bucket, DayMode, DeskSnapshot, DomainLens, EnergyLevel, FluidBlock, HardAnchor,
    Item, ItemStatus, NewItemInput, NodeKind, RawDump, StoredItem, TimelineBlock, TimelineKind,
    TriageState,
};
pub use ports::{
    Clock, FixedClock, LlmEngine, LlmMessage, LlmRequest, LlmResponse, LlmRole, MockLlmEngine,
    NoopLlmEngine, Storage, SystemClock,
};

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::*;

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
        let t7: Timestamp = "2026-12-08T00:00:00Z".parse().unwrap(); // +7 days

        // BET decays completely to 0.35 floor in 7 days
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

        // MAKER decays at half speed (14-day window -> ~0.675 after 7 days)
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

        // EVIDENCE never decays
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

        // Off-duty bucket freezes decay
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
        // Zero-AI default returns None gracefully
        let noop_engine = Engine::with_storage(InMemoryStorage::new());
        let dump_id = noop_engine.capture_raw("Investigate Turso sync").await.unwrap();
        let suggestion = noop_engine
            .suggest_triage_category(dump_id, &["Research".into(), "Office".into()])
            .await
            .unwrap();
        assert_eq!(suggestion, None);

        // Mock LLM returns deterministic classification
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

    #[cfg(feature = "turso-storage")]
    #[tokio::test]
    async fn turso_adapter_end_to_end() {
        let engine = TursoEngine::open(":memory:").await.unwrap();
        let today = "2026-12-08";
        assert!(engine.seed_sample_day(today).await.unwrap());
        let snap = engine.get_desk_snapshot(today).await.unwrap();
        assert!(snap.top_three.len() <= 3);
        assert!(!snap.timeline.is_empty());
    }
}
