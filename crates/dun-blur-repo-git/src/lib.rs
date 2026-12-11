//! Local desktop directory / Git repository storage adapter (`StorageTarget::DesktopLocalRepo`).
//!
//! Stores user-generated mindmap nodes and `TodoNote`s in a clean, human-readable `mindmap.toml`
//! file with deterministic sorting for readable Git diffs, while keeping derived 384-dim
//! embedding centroids in a separate `.dun-blur-centroids.json` sidecar cache.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use dun_blur_core::{
    CoreError, GraphNode, GraphRepository, LayerOrigin, Result, StorageTarget, TodoNote,
    export_mindmap_toml, import_mindmap_toml,
};

pub const MINDMAP_FILE_NAME: &str = "mindmap.toml";
pub const CENTROID_SIDECAR_FILE_NAME: &str = ".dun-blur-centroids.json";

#[derive(Debug, Clone)]
pub struct GitTomlGraphRepository {
    root_dir: PathBuf,
    vault_name: String,
}

impl GitTomlGraphRepository {
    pub fn open(root_dir: impl AsRef<Path>, vault_name: impl Into<String>) -> Result<Self> {
        let root_dir = root_dir.as_ref().to_path_buf();
        fs::create_dir_all(&root_dir)
            .map_err(|e| CoreError::Storage(format!("failed to create repo dir: {e}")))?;
        Ok(Self {
            root_dir,
            vault_name: vault_name.into(),
        })
    }

    pub fn mindmap_path(&self) -> PathBuf {
        self.root_dir.join(MINDMAP_FILE_NAME)
    }

    pub fn centroid_sidecar_path(&self) -> PathBuf {
        self.root_dir.join(CENTROID_SIDECAR_FILE_NAME)
    }

    pub fn vault_name(&self) -> &str {
        &self.vault_name
    }

    fn load_state(&self) -> Result<(BTreeMap<String, GraphNode>, BTreeMap<String, TodoNote>)> {
        let mindmap_path = self.mindmap_path();
        if !mindmap_path.exists() {
            return Ok((BTreeMap::new(), BTreeMap::new()));
        }

        let raw = fs::read_to_string(&mindmap_path)
            .map_err(|e| CoreError::Storage(format!("failed to read {}: {e}", mindmap_path.display())))?;
        let imported = import_mindmap_toml(&raw)?;

        let centroids = self.load_centroids()?;
        let mut nodes = BTreeMap::new();
        for mut node in imported.nodes {
            if let Some(vec) = centroids.get(&node.id) {
                node.centroid = Some(vec.clone());
            }
            nodes.insert(node.id.clone(), node);
        }

        let mut todos = BTreeMap::new();
        for todo in imported.todos {
            todos.insert(todo.id.clone(), todo);
        }

        Ok((nodes, todos))
    }

    fn save_state(
        &self,
        nodes: &BTreeMap<String, GraphNode>,
        todos: &BTreeMap<String, TodoNote>,
    ) -> Result<()> {
        let node_list: Vec<GraphNode> = nodes.values().cloned().collect();
        let todo_list: Vec<TodoNote> = todos.values().cloned().collect();

        let toml_text = export_mindmap_toml(&self.vault_name, &node_list, &todo_list)?;
        atomic_write(&self.mindmap_path(), toml_text.as_bytes())?;

        // Persist derived centroids separately so human-edited mindmap.toml stays clean
        let mut centroids: BTreeMap<String, Vec<f32>> = BTreeMap::new();
        for node in &node_list {
            if let Some(c) = &node.centroid {
                centroids.insert(node.id.clone(), c.clone());
            }
        }
        let sidecar_path = self.centroid_sidecar_path();
        if centroids.is_empty() {
            if sidecar_path.exists() {
                let _ = fs::remove_file(&sidecar_path);
            }
        } else {
            let json = serde_json::to_vec(&centroids)
                .map_err(|e| CoreError::Storage(format!("failed to serialize centroid sidecar: {e}")))?;
            atomic_write(&sidecar_path, &json)?;
        }

        Ok(())
    }

    fn load_centroids(&self) -> Result<BTreeMap<String, Vec<f32>>> {
        let path = self.centroid_sidecar_path();
        if !path.exists() {
            return Ok(BTreeMap::new());
        }
        let raw = fs::read(&path)
            .map_err(|e| CoreError::Storage(format!("failed to read centroid sidecar: {e}")))?;
        serde_json::from_slice(&raw)
            .map_err(|e| CoreError::Storage(format!("failed to parse centroid sidecar: {e}")))
    }
}

impl GraphRepository for GitTomlGraphRepository {
    fn target(&self) -> StorageTarget {
        StorageTarget::DesktopLocalRepo
    }

    fn list_user_nodes(&self) -> Result<Vec<GraphNode>> {
        let (nodes, _) = self.load_state()?;
        Ok(nodes.into_values().collect())
    }

    fn save_user_node(&mut self, node: &GraphNode) -> Result<()> {
        if node.origin != LayerOrigin::UserDefined {
            return Err(CoreError::InvalidInput(
                "GitTomlGraphRepository persists only LayerOrigin::UserDefined nodes".into(),
            ));
        }
        let (mut nodes, todos) = self.load_state()?;
        nodes.insert(node.id.clone(), node.clone());
        self.save_state(&nodes, &todos)
    }

    fn delete_user_node(&mut self, node_id: &str) -> Result<()> {
        let (mut nodes, todos) = self.load_state()?;
        nodes.remove(node_id);
        self.save_state(&nodes, &todos)
    }

    fn list_todo_notes(&self) -> Result<Vec<TodoNote>> {
        let (_, todos) = self.load_state()?;
        Ok(todos.into_values().collect())
    }

    fn save_todo_note(&mut self, note: &TodoNote) -> Result<()> {
        let (nodes, mut todos) = self.load_state()?;
        todos.insert(note.id.clone(), note.clone());
        self.save_state(&nodes, &todos)
    }

    fn delete_todo_note(&mut self, note_id: &str) -> Result<()> {
        let (nodes, mut todos) = self.load_state()?;
        todos.remove(note_id);
        self.save_state(&nodes, &todos)
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)
        .map_err(|e| CoreError::Storage(format!("failed to write {}: {e}", tmp.display())))?;
    fs::rename(&tmp, path)
        .map_err(|e| CoreError::Storage(format!("failed to rename {}: {e}", path.display())))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use dun_blur_core::{
        GraphNode, GraphRepository, LayerOrigin, LifePillar, LifecycleState, Placement,
        StorageTarget, TodoNote, predefined_starter_nodes,
    };

    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("dun_blur_repo_git_{tag}_{nanos}"))
    }

    #[test]
    fn toml_repo_round_trip_excludes_predefined_and_separates_centroids() {
        let dir = temp_dir("roundtrip");
        let mut repo = GitTomlGraphRepository::open(&dir, "Work").unwrap();
        assert_eq!(repo.target(), StorageTarget::DesktopLocalRepo);

        // Predefined starter nodes must be rejected
        let predef = predefined_starter_nodes().into_iter().next().unwrap();
        assert!(repo.save_user_node(&predef).is_err());

        let node = GraphNode {
            id: "node-1".into(),
            title: "Tokyo Trip 2027".into(),
            note: "Book flights and Shinjuku hotel".into(),
            origin: LayerOrigin::UserDefined,
            pillar: LifePillar::Holidays,
            parent_id: Some("predefined:holidays".into()),
            aliases: vec!["Japan".into(), "Tokyo".into()],
            child_templates: vec!["Flights".into()],
            centroid: Some(vec![0.5, 0.5, 0.5, 0.5]),
            sample_count: 2,
            lifecycle: LifecycleState::Active,
            placement: Placement::Desk,
            created_at_epoch_s: 1_700_000_000,
            approved_at_epoch_s: Some(1_700_000_100),
            expires_at_epoch_s: Some(1_705_184_100),
            deleted_at_epoch_s: None,
            last_touched_epoch_s: 1_700_000_200,
        };
        repo.save_user_node(&node).unwrap();
        repo.save_todo_note(&TodoNote {
            id: "todo-1".into(),
            text: "Research JR Pass".into(),
            created_at_epoch_s: 1_700_000_300,
        })
        .unwrap();

        // Verify mindmap.toml is human-readable and omits dense centroid floats
        let raw_toml = fs::read_to_string(repo.mindmap_path()).unwrap();
        assert!(raw_toml.contains("schema_version = 1"));
        assert!(raw_toml.contains("Tokyo Trip 2027"));
        assert!(!raw_toml.contains("centroid"));
        assert!(repo.centroid_sidecar_path().exists());

        // Re-open from disk and verify lossless round-trip including sidecar centroid
        let reopened = GitTomlGraphRepository::open(&dir, "Work").unwrap();
        let loaded_nodes = reopened.list_user_nodes().unwrap();
        assert_eq!(loaded_nodes.len(), 1);
        assert_eq!(loaded_nodes[0].title, "Tokyo Trip 2027");
        assert_eq!(loaded_nodes[0].centroid, Some(vec![0.5, 0.5, 0.5, 0.5]));
        assert_eq!(reopened.list_todo_notes().unwrap().len(), 1);

        // Delete removes node & cleans up sidecar
        let mut reopened_mut = reopened;
        reopened_mut.delete_user_node("node-1").unwrap();
        assert!(reopened_mut.list_user_nodes().unwrap().is_empty());
        assert!(!reopened_mut.centroid_sidecar_path().exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
