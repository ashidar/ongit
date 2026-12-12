//! File tree used by the Explorer activity.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;

use crate::git::Repo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub name: String,
    pub depth: usize,
    pub is_dir: bool,
}

#[derive(Debug, Default)]
struct Node {
    name: String,
    path: String,
    is_dir: bool,
    children: BTreeMap<String, Node>,
}

impl Node {
    fn insert(&mut self, path: &str) {
        let mut node = self;
        let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
        for (index, part) in parts.iter().enumerate() {
            let is_file = index + 1 == parts.len();
            let prefix = {
                let mut prefix = String::new();
                for part in &parts[..=index] {
                    if !prefix.is_empty() {
                        prefix.push('/');
                    }
                    prefix.push_str(part);
                }
                prefix
            };
            node = node
                .children
                .entry((*part).to_string())
                .or_insert_with(|| Node {
                    name: (*part).to_string(),
                    path: prefix.clone(),
                    is_dir: !is_file,
                    children: BTreeMap::new(),
                });
            node.is_dir = !is_file;
        }
    }
}

impl Node {
    fn collect_dirs(&self, expanded: &mut BTreeSet<String>) {
        for child in self.children.values() {
            if child.is_dir {
                expanded.insert(child.path.clone());
                child.collect_dirs(expanded);
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct Explorer {
    root: Node,
    expanded: BTreeSet<String>,
    initialized: bool,
    pub visible: Vec<Entry>,
    pub selected: usize,
    pub offset: usize,
    pub view_height: usize,
}

impl Explorer {
    pub fn load(repo: &Repo) -> Result<Self> {
        let mut explorer = Self::default();
        explorer.reload(repo)?;
        Ok(explorer)
    }

    fn reload(&mut self, repo: &Repo) -> Result<()> {
        let output = repo.read(&["ls-files", "-co", "--exclude-standard", "-z"])?;
        let mut root = Node::default();
        for raw in output.split(|byte| *byte == 0) {
            if raw.is_empty() {
                continue;
            }
            let path = String::from_utf8_lossy(raw);
            if repo.root().join(path.as_ref()).is_file() {
                root.insert(path.as_ref());
            }
        }
        self.root = root;

        if !self.initialized {
            self.root.collect_dirs(&mut self.expanded);
            self.initialized = true;
        }

        let selected = self
            .visible
            .get(self.selected)
            .map(|entry| entry.path.clone());
        self.rebuild_visible(selected.as_deref());
        Ok(())
    }

    pub fn refresh(&mut self, repo: &Repo) -> Result<()> {
        self.reload(repo)
    }

    fn rebuild_visible(&mut self, selected: Option<&str>) {
        self.visible.clear();
        flatten(&self.root, 0, &self.expanded, &mut self.visible);
        if self.visible.is_empty() {
            self.selected = 0;
            self.offset = 0;
            return;
        }
        self.selected = selected
            .and_then(|path| self.visible.iter().position(|entry| entry.path == path))
            .unwrap_or_else(|| self.selected.min(self.visible.len() - 1));
        self.ensure_visible();
    }

    pub fn selected_entry(&self) -> Option<&Entry> {
        self.visible.get(self.selected)
    }

    pub fn set_view_height(&mut self, height: usize) {
        self.view_height = height;
        self.ensure_visible();
    }

    pub fn is_expanded(&self, path: &str) -> bool {
        self.expanded.contains(path)
    }

    pub fn move_selection(&mut self, delta: isize) {
        if self.visible.is_empty() {
            return;
        }
        let max = self.visible.len() - 1;
        self.selected = (self.selected as isize + delta).clamp(0, max as isize) as usize;
        self.ensure_visible();
    }

    pub fn select_first(&mut self) {
        self.selected = 0;
        self.ensure_visible();
    }

    pub fn select_last(&mut self) {
        self.selected = self.visible.len().saturating_sub(1);
        self.ensure_visible();
    }

    pub fn toggle_selected(&mut self) {
        let Some(entry) = self.visible.get(self.selected).cloned() else {
            return;
        };
        if !entry.is_dir {
            return;
        }
        if !self.expanded.remove(&entry.path) {
            self.expanded.insert(entry.path.clone());
        }
        self.rebuild_visible(Some(&entry.path));
    }

    fn ensure_visible(&mut self) {
        if self.view_height == 0 {
            return;
        }
        if self.selected < self.offset {
            self.offset = self.selected;
        } else if self.selected >= self.offset + self.view_height {
            self.offset = self.selected + 1 - self.view_height;
        }
        let max = self.visible.len().saturating_sub(self.view_height);
        self.offset = self.offset.min(max);
    }
}

fn flatten(node: &Node, depth: usize, expanded: &BTreeSet<String>, out: &mut Vec<Entry>) {
    let mut children: Vec<&Node> = node.children.values().collect();
    children.sort_by(|left, right| {
        right
            .is_dir
            .cmp(&left.is_dir)
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            .then_with(|| left.name.cmp(&right.name))
    });
    for child in children {
        out.push(Entry {
            path: child.path.clone(),
            name: child.name.clone(),
            depth,
            is_dir: child.is_dir,
        });
        if child.is_dir && expanded.contains(&child.path) {
            flatten(child, depth + 1, expanded, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn explorer(paths: &[&str]) -> Explorer {
        let mut root = Node::default();
        for path in paths {
            root.insert(path);
        }
        let mut explorer = Explorer {
            root,
            ..Explorer::default()
        };
        explorer.root.collect_dirs(&mut explorer.expanded);
        explorer.initialized = true;
        explorer.rebuild_visible(None);
        explorer
    }

    #[test]
    fn flattens_directories_before_files() {
        let explorer = explorer(&["src/main.rs", "README.md", "src/ui/diff.rs"]);

        let labels: Vec<_> = explorer
            .visible
            .iter()
            .map(|entry| format!("{}{}", "  ".repeat(entry.depth), entry.name))
            .collect();
        assert_eq!(
            labels,
            vec!["src", "  ui", "    diff.rs", "  main.rs", "README.md"]
        );
    }

    #[test]
    fn collapsing_a_directory_hides_its_children() {
        let mut explorer = explorer(&["src/main.rs", "README.md", "src/ui/diff.rs"]);
        explorer.selected = 0;
        explorer.toggle_selected();

        let labels: Vec<_> = explorer
            .visible
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert_eq!(labels, vec!["src", "README.md"]);
    }

    #[test]
    fn selection_moves_and_stays_within_bounds() {
        let mut explorer = explorer(&["src/main.rs", "README.md"]);
        explorer.select_last();
        assert_eq!(explorer.selected_entry().unwrap().name, "README.md");

        explorer.move_selection(10);
        assert_eq!(explorer.selected_entry().unwrap().name, "README.md");

        explorer.select_first();
        assert_eq!(explorer.selected_entry().unwrap().name, "src");
    }
}
