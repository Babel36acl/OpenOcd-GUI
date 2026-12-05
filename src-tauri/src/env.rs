use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::model::EnvInfo;

fn exe_name() -> &'static str {
    if cfg!(windows) {
        "openocd.exe"
    } else {
        "openocd"
    }
}

fn is_executable(p: &Path) -> bool {
    p.is_file()
}

pub fn find_in_path() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let cand = dir.join(exe_name());
        if is_executable(&cand) {
            return Some(cand);
        }
    }
    None
}

/// 常见安装位置：xPack、chocolatey、官方解压包、程序自带
pub fn common_locations() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if cfg!(windows) {
        if let Some(pf) = std::env::var_os("ProgramFiles") {
            out.push(PathBuf::from(&pf).join("OpenOCD/bin/openocd.exe"));
        }
        if let Some(pf) = std::env::var_os("ProgramFiles(x86)") {
            out.push(PathBuf::from(&pf).join("OpenOCD/bin/openocd.exe"));
        }
        if let Some(appdata) = std::env::var_os("APPDATA") {
            out.push(PathBuf::from(&appdata).join("xPacks/openocd/bin/openocd.exe"));
        }
        out.push(PathBuf::from("C:/OpenOCD/bin/openocd.exe"));
        out.push(PathBuf::from("C:/tools/openocd/bin/openocd.exe"));
    } else {
        out.push(PathBuf::from("/usr/bin/openocd"));
        out.push(PathBuf::from("/usr/local/bin/openocd"));
        out.push(PathBuf::from("/opt/homebrew/bin/openocd"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push(dir.join("openocd").join(exe_name()));
            out.push(dir.join("resources/openocd/bin").join(exe_name()));
        }
    }
    out
}

fn scripts_candidates(openocd: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(dir) = openocd.parent() {
        out.push(dir.join("../share/openocd/scripts"));
        out.push(dir.join("../scripts"));
        out.push(dir.join("scripts"));
    }
    if cfg!(windows) {
        out.push(PathBuf::from("C:/OpenOCD/share/openocd/scripts"));
        if let Some(pf) = std::env::var_os("ProgramFiles") {
            out.push(PathBuf::from(pf).join("OpenOCD/share/openocd/scripts"));
        }
    } else {
        out.push(PathBuf::from("/usr/share/openocd/scripts"));
        out.push(PathBuf::from("/usr/local/share/openocd/scripts"));
        out.push(PathBuf::from("/opt/homebrew/share/openocd/scripts"));
    }
    out
}

fn strip_verbatim(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        p
    }
}

pub fn find_scripts_root(openocd: &Path) -> Option<PathBuf> {
    scripts_candidates(openocd)
        .into_iter()
        .map(|p| strip_verbatim(p.canonicalize().unwrap_or(p)))
        .find(|p| p.join("interface").is_dir() && p.join("target").is_dir())
}

pub async fn version_of(openocd: &Path) -> Option<String> {
    let mut cmd = tokio::process::Command::new(openocd);
    cmd.arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.as_std_mut().creation_flags(0x0800_0000);
    }
    let out = tokio::time::timeout(std::time::Duration::from_secs(5), cmd.output())
        .await
        .ok()?
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines().next().map(|s| s.trim().to_string())
}

pub async fn detect(hint: Option<&str>) -> EnvInfo {
    let explicit = hint
        .map(|h| h.trim())
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_file());
    let manual = explicit.is_some();

    let found = explicit
        .or_else(find_in_path)
        .or_else(|| common_locations().into_iter().find(|p| p.is_file()));

    let Some(path) = found else {
        return EnvInfo {
            openocd_path: None,
            openocd_version: None,
            scripts_root: None,
            config_source: "not-found".into(),
        };
    };

    let version = version_of(&path).await;
    let scripts = find_scripts_root(&path);
    EnvInfo {
        openocd_path: Some(path.to_string_lossy().to_string()),
        openocd_version: version,
        scripts_root: scripts.map(|s| s.to_string_lossy().to_string()),
        config_source: if manual { "manual" } else { "auto" }.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_verbatim_prefix() {
        let p = strip_verbatim(PathBuf::from(r"\\?\C:\Program Files\OpenOCD"));
        assert_eq!(p.to_string_lossy(), r"C:\Program Files\OpenOCD");
        let u = strip_verbatim(PathBuf::from(r"\\?\UNC\nas\share"));
        assert_eq!(u.to_string_lossy(), r"\\nas\share");
    }
}
