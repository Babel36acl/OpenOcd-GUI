use std::path::Path;

use crate::model::ScriptEntry;

fn walk(dir: &Path, root: &Path, out: &mut Vec<ScriptEntry>, depth: usize) {
    if depth > 4 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, root, out, depth + 1);
        } else if path.extension().map(|e| e == "cfg").unwrap_or(false) {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let name = path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| rel.clone());
            out.push(ScriptEntry { rel, name });
        }
    }
}

pub fn list(root: Option<&str>, kind: &str) -> Vec<ScriptEntry> {
    let Some(root) = root.filter(|r| !r.trim().is_empty()) else {
        return Vec::new();
    };
    let base = Path::new(root).join(kind);
    if !base.is_dir() {
        return Vec::new();
    }
    let mut out = Vec::new();
    walk(&base, Path::new(root), &mut out, 0);
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn lists_nested_cfg_relative_to_root() {
        let base = std::env::temp_dir().join(format!("oos-scripts-{}", std::process::id()));
        let _ = fs::create_dir_all(base.join("interface/ftdi"));
        fs::write(base.join("interface/cmsis-dap.cfg"), "").unwrap();
        fs::write(base.join("interface/ftdi/ft232h.cfg"), "").unwrap();
        let list = list(Some(base.to_str().unwrap()), "interface");
        let rels: Vec<_> = list.iter().map(|e| e.rel.as_str()).collect();
        assert!(rels.contains(&"interface/cmsis-dap.cfg"));
        assert!(rels.contains(&"interface/ftdi/ft232h.cfg"));
        let _ = fs::remove_dir_all(base);
    }
}
