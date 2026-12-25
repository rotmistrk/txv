// Marker for mcp-lint: #[cfg(test)]
use std::fs;
use std::path::Path;

use txv_core::palette::{palette, StyleId};

use super::*;
use crate::file_tree::FileTreeData;
use crate::tree_view::TreeData;

/// Skips `junk`, hides `*.swp`, loads at most `depth` levels when filtering.
struct Junk {
    depth: Option<usize>,
}

impl EntryPolicy for Junk {
    fn kind(&self, root: &Path, path: &Path) -> EntryKind {
        let rel = path.strip_prefix(root).map(|r| r.to_string_lossy().into_owned());
        match rel {
            Ok(r) if r.split('/').any(|part| part == "junk") => EntryKind::Skipped,
            Ok(r) if r.ends_with(".swp") => EntryKind::Hidden,
            _ => EntryKind::Shown,
        }
    }

    fn load_depth(&self, _root: &Path) -> Option<usize> {
        self.depth
    }
}

fn tree(dir: &Path, depth: Option<usize>) -> FileTreeData {
    let mut data = FileTreeData::new(dir);
    data.set_entry_policy(Some(Box::new(Junk { depth })));
    data
}

fn visible(data: &FileTreeData) -> Vec<String> {
    (0..data.visible_count())
        .map(|i| data.label(data.visible_id(i)).to_string())
        .collect()
}

fn id_of(data: &FileTreeData, label: &str) -> usize {
    (0..data.visible_count())
        .map(|i| data.visible_id(i))
        .find(|id| data.label(*id) == label)
        .unwrap()
}

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("junk/inner")).unwrap();
    fs::create_dir_all(dir.path().join("src/a/b")).unwrap();
    fs::write(dir.path().join("junk/inner/needle.rs"), "").unwrap();
    fs::write(dir.path().join("src/a/b/needle.rs"), "").unwrap();
    fs::write(dir.path().join("main.rs"), "").unwrap();
    fs::write(dir.path().join("main.rs.swp"), "").unwrap();
    dir
}

#[test]
fn hidden_entries_are_not_listed_and_skipped_ones_are_drawn_apart() {
    let dir = project();
    let data = tree(dir.path(), None);
    assert_eq!(visible(&data), ["junk", "src", "main.rs"]);
    let style = data.style(id_of(&data, "junk"));
    assert!(style.attrs().italic_val());
    assert_eq!(style.fg(), palette().style(StyleId::Dim).fg());
    assert!(!data.style(id_of(&data, "src")).attrs().italic_val());
}

#[test]
fn filtering_does_not_descend_into_skipped_entries() {
    let dir = project();
    let mut data = tree(dir.path(), None);
    data.ensure_all_loaded();
    let loaded = |label: &str| data.nodes.iter().any(|n| n.label == label);
    assert!(loaded("b") && !loaded("inner"));
    data.set_filter("needle");
    assert_eq!(visible(&data), ["src"]);
}

#[test]
fn load_depth_bounds_filtering() {
    let dir = project();
    let mut data = tree(dir.path(), Some(1));
    data.ensure_all_loaded();
    let loaded = |label: &str| data.nodes.iter().any(|n| n.label == label);
    assert!(loaded("a") && !loaded("b"));
    data.set_filter("needle");
    assert!(visible(&data).is_empty(), "{:?}", visible(&data));
}

#[test]
fn a_skipped_directory_opens_by_hand() {
    let dir = project();
    let mut data = tree(dir.path(), None);
    let junk = id_of(&data, "junk");
    data.toggle(junk);
    assert_eq!(visible(&data), ["junk", "inner", "src", "main.rs"]);
    assert!(data.style(id_of(&data, "inner")).attrs().italic_val());
}

#[test]
fn without_a_policy_everything_is_shown() {
    let dir = project();
    let mut data = tree(dir.path(), None);
    data.set_entry_policy(None);
    assert_eq!(visible(&data), ["junk", "src", "main.rs", "main.rs.swp"]);
}
