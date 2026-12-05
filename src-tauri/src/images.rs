use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crc32fast::Hasher;
use sha2::{Digest, Sha256};

use crate::model::{ChecksumInfo, ImageJob};

pub fn checksum(path: &str) -> Result<ChecksumInfo, String> {
    let data = fs::read(path).map_err(|e| format!("读文件失败 {path}: {e}"))?;
    Ok(checksum_bytes(&data))
}

fn checksum_bytes(data: &[u8]) -> ChecksumInfo {
    let mut h = Hasher::new();
    h.update(data);
    let crc = h.finalize();
    let mut sha = Sha256::new();
    sha.update(data);
    ChecksumInfo {
        size: data.len() as u64,
        crc32: format!("0x{crc:08X}"),
        sha256: hex::encode(sha.finalize()),
    }
}

/// Intel HEX 的第一条数据记录地址；用来给 .hex 预填一个合理的基址。
fn hex_base(data: &[u8]) -> Option<u64> {
    let text = String::from_utf8_lossy(data);
    let mut upper: u64 = 0;
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with(':') || line.len() < 11 {
            continue;
        }
        let bytes: Vec<u8> = (1..line.len() - 1)
            .step_by(2)
            .filter_map(|i| u8::from_str_radix(line.get(i..i + 2)?, 16).ok())
            .collect();
        if bytes.len() < 5 {
            continue;
        }
        let kind = bytes[3];
        let addr = ((bytes[1] as u64) << 8) | bytes[2] as u64;
        match kind {
            0x04 if bytes.len() >= 7 => {
                upper = (((bytes[4] as u64) << 8) | bytes[5] as u64) << 16;
            }
            0x00 => return Some(upper + addr),
            _ => {}
        }
    }
    None
}

pub fn inspect(paths: Vec<String>) -> Result<Vec<ImageJob>, String> {
    let mut out = Vec::new();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    for (i, path) in paths.iter().enumerate() {
        let p = Path::new(path);
        let name = p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.clone());
        let data = fs::read(path).map_err(|e| format!("读镜像失败 {path}: {e}"))?;
        let info = checksum_bytes(&data);
        let lower = name.to_ascii_lowercase();
        let base = if lower.ends_with(".bin") {
            None
        } else if lower.ends_with(".hex") || lower.ends_with(".ihex") {
            hex_base(&data)
        } else {
            None
        };
        out.push(ImageJob {
            id: format!("img-{stamp}-{i}"),
            path: path.clone(),
            name,
            base_address: base,
            size: info.size,
            crc32: info.crc32,
            sha256: info.sha256,
            enabled: true,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_is_stable() {
        let c = checksum_bytes(b"hello");
        assert_eq!(c.size, 5);
        assert_eq!(c.crc32, "0x3610A686");
        assert_eq!(
            c.sha256,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn hex_first_data_address() {
        // :020000040800F2 -> upper 0x0800, :0400000001020304F2 -> data at 0x08000000
        let hex = b":020000040800F2\n:0400000001020304F2\n";
        assert_eq!(hex_base(hex), Some(0x0800_0000));
    }
}
