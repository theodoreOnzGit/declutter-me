//! Strictly opt-in synchronization adapter (`ExplicitSyncAdapter`, #39).
//!
//! Guarantees:
//! - Never coupled into `TodoGraphEngine`; invoked exclusively by explicit user action (`sync_now`).
//! - Syncs only `LayerOrigin::UserDefined` nodes and `TodoNote`s.
//! - Deterministic conflict resolution on `last_touched_epoch_s`, preserving `RecycleBin` tombstones
//!   until the 30-day purge so deleted items do not resurrect across devices.

use std::collections::BTreeMap;
use std::path::Path;

use dun_blur_core::{
    ExplicitSyncAdapter, GraphNode, GraphRepository, LayerOrigin, LifecycleState, Result,
    SyncReport, SyncService, TodoNote,
};
use dun_blur_repo_git::GitTomlGraphRepository;

/// Deterministic two-way reconciliation between a local `GraphRepository` and a remote `GraphRepository`.
pub fn reconcile_repositories(
    service_name: impl Into<String>,
    local: &mut dyn GraphRepository,
    remote: &mut dyn GraphRepository,
) -> Result<SyncReport> {
    let mut report = SyncReport {
        service_name: service_name.into(),
        ..SyncReport::default()
    };

    let local_nodes: BTreeMap<String, GraphNode> = local
        .list_user_nodes()?
        .into_iter()
        .filter(|n| n.origin == LayerOrigin::UserDefined)
        .map(|n| (n.id.clone(), n))
        .collect();

    let remote_nodes: BTreeMap<String, GraphNode> = remote
        .list_user_nodes()?
        .into_iter()
        .filter(|n| n.origin == LayerOrigin::UserDefined)
        .map(|n| (n.id.clone(), n))
        .collect();

    let mut all_node_ids = BTreeMap::new();
    for id in local_nodes.keys().chain(remote_nodes.keys()) {
        all_node_ids.insert(id.clone(), ());
    }

    for id in all_node_ids.keys() {
        match (local_nodes.get(id), remote_nodes.get(id)) {
            (Some(l), None) => {
                remote.save_user_node(l)?;
                report.pushed_nodes += 1;
                if l.lifecycle == LifecycleState::RecycleBin {
                    report.tombstones_propagated += 1;
                }
            }
            (None, Some(r)) => {
                local.save_user_node(r)?;
                report.pulled_nodes += 1;
                if r.lifecycle == LifecycleState::RecycleBin {
                    report.tombstones_propagated += 1;
                }
            }
            (Some(l), Some(r)) => {
                if l == r {
                    continue;
                }
                let local_wins = match l.last_touched_epoch_s.cmp(&r.last_touched_epoch_s) {
                    std::cmp::Ordering::Greater => true,
                    std::cmp::Ordering::Less => false,
                    std::cmp::Ordering::Equal => {
                        // Deterministic tie-breaker: preserve RecycleBin tombstone over non-deleted state
                        match (
                            l.lifecycle == LifecycleState::RecycleBin,
                            r.lifecycle == LifecycleState::RecycleBin,
                        ) {
                            (true, false) => true,
                            (false, true) => false,
                            _ => l.title >= r.title,
                        }
                    }
                };

                if local_wins {
                    remote.save_user_node(l)?;
                    report.pushed_nodes += 1;
                    report.conflicts_resolved_local_wins += 1;
                    if l.lifecycle == LifecycleState::RecycleBin {
                        report.tombstones_propagated += 1;
                    }
                } else {
                    local.save_user_node(r)?;
                    report.pulled_nodes += 1;
                    report.conflicts_resolved_remote_wins += 1;
                    if r.lifecycle == LifecycleState::RecycleBin {
                        report.tombstones_propagated += 1;
                    }
                }
            }
            (None, None) => {}
        }
    }

    // Reconcile TodoNotes (append-only union by id)
    let local_todos: BTreeMap<String, TodoNote> = local
        .list_todo_notes()?
        .into_iter()
        .map(|t| (t.id.clone(), t))
        .collect();
    let remote_todos: BTreeMap<String, TodoNote> = remote
        .list_todo_notes()?
        .into_iter()
        .map(|t| (t.id.clone(), t))
        .collect();

    for (id, note) in &local_todos {
        if !remote_todos.contains_key(id) {
            remote.save_todo_note(note)?;
            report.synced_todos += 1;
        }
    }
    for (id, note) in &remote_todos {
        if !local_todos.contains_key(id) {
            local.save_todo_note(note)?;
            report.synced_todos += 1;
        }
    }

    Ok(report)
}

/// Opt-in Git/folder remote sync adapter backed by a remote `GitTomlGraphRepository`.
pub struct GitRemoteSyncAdapter {
    service: SyncService,
    remote_repo: GitTomlGraphRepository,
}

impl GitRemoteSyncAdapter {
    pub fn new(
        service: SyncService,
        remote_dir: impl AsRef<Path>,
        vault_name: impl Into<String>,
    ) -> Result<Self> {
        let remote_repo = GitTomlGraphRepository::open(remote_dir, vault_name)?;
        Ok(Self {
            service,
            remote_repo,
        })
    }

    pub fn remote_repo(&self) -> &GitTomlGraphRepository {
        &self.remote_repo
    }
}

impl ExplicitSyncAdapter for GitRemoteSyncAdapter {
    fn service(&self) -> SyncService {
        self.service
    }

    fn sync_now(&mut self, repo: &mut dyn GraphRepository) -> Result<SyncReport> {
        let name = match self.service {
            SyncService::Google => "Google",
            SyncService::GitRemote => "GitRemote",
            SyncService::CustomEndpoint => "CustomEndpoint",
        };
        reconcile_repositories(name, repo, &mut self.remote_repo)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use dun_blur_core::{
        ExplicitSyncAdapter, GraphNode, GraphRepository, InMemoryGraphRepository, LayerOrigin,
        LifePillar, LifecycleState, Placement, StorageTarget, SyncService,
    };

    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("dun_blur_sync_{tag}_{nanos}"))
    }

    fn make_node(id: &str, title: &str, lifecycle: LifecycleState, touched: i64) -> GraphNode {
        GraphNode {
            id: id.into(),
            title: title.into(),
            note: String::new(),
            origin: LayerOrigin::UserDefined,
            pillar: LifePillar::Work,
            parent_id: None,
            aliases: Vec::new(),
            child_templates: Vec::new(),
            centroid: None,
            sample_count: 0,
            lifecycle,
            placement: Placement::Vault,
            created_at_epoch_s: 1_000,
            approved_at_epoch_s: Some(1_000),
            expires_at_epoch_s: Some(100_000),
            deleted_at_epoch_s: if lifecycle == LifecycleState::RecycleBin {
                Some(touched)
            } else {
                None
            },
            last_touched_epoch_s: touched,
        }
    }

    #[test]
    fn opt_in_sync_resolves_conflicts_deterministically_and_propagates_tombstones() {
        let remote_dir = temp_dir("remote");
        let mut device_a = InMemoryGraphRepository::new(StorageTarget::MobileAppData);
        let mut device_b = InMemoryGraphRepository::new(StorageTarget::WebBrowserCache);

        // Device A edits node-1 later (t=200) and soft-deletes node-2 (RecycleBin tombstone at t=300)
        device_a
            .save_user_node(&make_node("node-1", "Device A Newer", LifecycleState::Active, 200))
            .unwrap();
        device_a
            .save_user_node(&make_node("node-2", "Deleted Note", LifecycleState::RecycleBin, 300))
            .unwrap();

        // Device B has older node-1 (t=100), active node-2 (t=150), and unique node-3 (t=250)
        device_b
            .save_user_node(&make_node("node-1", "Device B Older", LifecycleState::Active, 100))
            .unwrap();
        device_b
            .save_user_node(&make_node("node-2", "Deleted Note", LifecycleState::Active, 150))
            .unwrap();
        device_b
            .save_user_node(&make_node("node-3", "Device B Only", LifecycleState::Active, 250))
            .unwrap();

        let mut adapter = GitRemoteSyncAdapter::new(SyncService::GitRemote, &remote_dir, "Work").unwrap();
        assert_eq!(adapter.service(), SyncService::GitRemote);

        // 1. Device A syncs up to remote
        let rep_a1 = adapter.sync_now(&mut device_a).unwrap();
        assert_eq!(rep_a1.pushed_nodes, 2);
        assert_eq!(rep_a1.tombstones_propagated, 1);

        // 2. Device B syncs with remote: pulls A's newer node-1 + node-2 tombstone, pushes node-3
        let rep_b = adapter.sync_now(&mut device_b).unwrap();
        assert_eq!(rep_b.pushed_nodes, 1);
        assert_eq!(rep_b.pulled_nodes, 2);
        assert_eq!(rep_b.conflicts_resolved_remote_wins, 2);
        assert_eq!(rep_b.tombstones_propagated, 1);

        // 3. Device A syncs again: pulls node-3
        let rep_a2 = adapter.sync_now(&mut device_a).unwrap();
        assert_eq!(rep_a2.pulled_nodes, 1);

        // Both devices converged identically, with node-2 staying in RecycleBin
        let nodes_a = device_a.list_user_nodes().unwrap();
        let nodes_b = device_b.list_user_nodes().unwrap();
        assert_eq!(nodes_a, nodes_b);
        let n1 = nodes_a.iter().find(|n| n.id == "node-1").unwrap();
        let n2 = nodes_a.iter().find(|n| n.id == "node-2").unwrap();
        assert_eq!(n1.title, "Device A Newer");
        assert_eq!(n2.lifecycle, LifecycleState::RecycleBin);

        let _ = fs::remove_dir_all(&remote_dir);
    }
}
