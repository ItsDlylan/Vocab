//! The project folders a term can be tried in.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Project {
    pub name: String,
    pub path: String,
    /// Name of the Claude login it uses; None for the default.
    pub login: Option<String>,
}

#[derive(Deserialize)]
struct Canvas {
    workspaces: Vec<Workspace>,
}

#[derive(Deserialize)]
struct Workspace {
    name: String,
    path: Option<String>,
}

/// Folders added by hand plus AgentCanvas workspaces, by name, leaving out any that are gone.
pub fn list(added: &[String], app_support: Option<&Path>) -> Vec<Project> {
    let by_hand = added.iter().map(|path| Project {
        name: Path::new(path).file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned()),
        path: path.clone(),
        login: None,
    });
    let mut all: Vec<Project> = by_hand.chain(app_support.map(canvas).unwrap_or_default()).collect();
    all.retain(|p| Path::new(&p.path).is_dir());
    all.sort_by_key(|p| (p.path.clone(), p.name.clone()));
    all.dedup_by(|a, b| a.path == b.path);
    all.sort_by_key(|p| p.name.to_lowercase());
    all
}

/// AgentCanvas may not be installed, or may change its file. Either way there is just nothing to add.
fn canvas(app_support: &Path) -> Vec<Project> {
    // Development and installed builds keep separate files.
    ["agent-canvas", "AgentCanvas"]
        .iter()
        .filter_map(|app| fs::read_to_string(app_support.join(app).join("agentcanvas/workspaces.json")).ok())
        .filter_map(|json| serde_json::from_str::<Canvas>(&json).ok())
        .flat_map(|c| c.workspaces)
        .filter_map(|w| Some(Project { name: w.name, path: w.path?, login: None }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_canvas_workspaces_and_drops_missing_folders() {
        let root = std::env::temp_dir().join(format!("vocab-projects-{}", std::process::id()));
        for dir in ["Zeta", "alpha", "AgentCanvas/agentcanvas"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        let path = |name: &str| root.join(name).to_string_lossy().into_owned();
        let json = serde_json::json!({ "workspaces": [
            { "id": "default", "name": "AgentCanvas", "path": null },
            { "id": "a", "name": "Alpha app", "path": path("alpha") },
            { "id": "b", "name": "Gone", "path": path("gone") },
            { "id": "c", "name": "Zeta", "path": path("Zeta") },
        ]});
        fs::write(root.join("AgentCanvas/agentcanvas/workspaces.json"), json.to_string()).unwrap();

        let names: Vec<_> = list(&[path("Zeta"), path("gone")], Some(&root)).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["Alpha app", "Zeta"]);
        assert_eq!(list(&[], Some(&root.join("nowhere"))), []);
        fs::remove_dir_all(root).unwrap();
    }
}
