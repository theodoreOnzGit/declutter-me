pub mod engine;
pub mod model;
pub mod schema;

pub use engine::{CoreError, Engine, Result};
pub use model::{
    BlockState, Bucket, DayMode, DeskSnapshot, DomainLens, EnergyLevel, Item, ItemStatus,
    NewItemInput, NodeKind, RawDump, TimelineBlock, TimelineKind, TriageState,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn capture_and_decision_threshold_work() {
        let engine = Engine::open(":memory:").await.unwrap();
        let today = "2026-12-08";

        engine.capture_raw("Idea 1").await.unwrap();
        engine.capture_raw("Idea 2").await.unwrap();
        let snap = engine.get_desk_snapshot(today).await.unwrap();
        assert_eq!(snap.total_raw_dumps, 2);
        // Hidden until 3+ cluster
        assert!(snap.pending_decisions.is_empty());

        engine.capture_raw("Idea 3").await.unwrap();
        let snap = engine.get_desk_snapshot(today).await.unwrap();
        assert_eq!(snap.pending_decisions.len(), 3);
    }

    #[tokio::test]
    async fn rule_of_three_briefing_and_breadcrumb_work() {
        let engine = Engine::open(":memory:").await.unwrap();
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

        // Propose & Veto on a draft fluid block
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
}
