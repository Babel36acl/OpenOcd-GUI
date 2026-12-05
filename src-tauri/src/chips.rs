use std::fs;
use std::path::Path;

use crate::model::{ChipFamily, ChipsFile};

const BUNDLED: &str = include_str!("../resources/chips.json");

pub fn bundled() -> ChipsFile {
    serde_json::from_str(BUNDLED).expect("内置 chips.json 损坏")
}

pub fn load(path: &Path) -> ChipsFile {
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<ChipsFile>(&text) {
            Ok(c) if !c.families.is_empty() => c,
            _ => bundled(),
        },
        Err(_) => {
            let c = bundled();
            let _ = fs::create_dir_all(path.parent().unwrap_or(Path::new(".")));
            if let Ok(text) = serde_json::to_string_pretty(&c) {
                let _ = fs::write(path, text);
            }
            c
        }
    }
}

pub fn save(path: &Path, chips: &ChipsFile) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(chips).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}

fn partno_of(cpuid: u32) -> u32 {
    (cpuid >> 4) & 0xFFF
}

/// 优先按 DBGMCU IDCODE 匹配，其次按 CPUID partno。
pub fn match_family<'a>(
    chips: &'a ChipsFile,
    cpuid: Option<u32>,
    idcode: Option<u32>,
) -> Option<&'a ChipFamily> {
    if let Some(id) = idcode {
        for f in &chips.families {
            if f.idcode_addr.is_some() {
                if let (Some(mask), Some(m)) = (f.idcode_mask, f.idcode_match) {
                    if id & mask == m {
                        return Some(f);
                    }
                }
            }
        }
    }
    if let Some(cpu) = cpuid {
        let part = partno_of(cpu);
        let mut hits = Vec::new();
        for f in &chips.families {
            if let Some(s) = &f.cpuid_part_no {
                if let Ok(v) =
                    u32::from_str_radix(s.trim_start_matches("0x").trim_start_matches("0X"), 16)
                {
                    if v == part {
                        hits.push(f);
                    }
                }
            }
        }
        // CPUID 只能定位内核，不能区分同一内核的多个家族。
        // 只有唯一候选时才敢给结论。
        if hits.len() == 1 {
            return hits.into_iter().next();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_file_is_valid() {
        let c = bundled();
        assert!(c.families.len() > 10);
        assert!(c.families.iter().any(|f| f.id == "stm32f4"));
    }

    #[test]
    fn match_stm32f1_by_idcode() {
        let c = bundled();
        let f = match_family(&c, None, Some(0x1003_6410)).unwrap();
        assert_eq!(f.id, "stm32f1");
    }

    #[test]
    fn match_rp2040_by_cpuid_when_unique() {
        let c = bundled();
        let f = match_family(&c, Some(0x410F_C601), None).unwrap();
        assert_eq!(f.id, "rp2040");
    }

    #[test]
    fn ambiguous_cpuid_is_not_guessed() {
        let c = bundled();
        // 0xC24 同时对应 F3/F4/G4/L4 —— 不该拍脑袋
        assert!(match_family(&c, Some(0x410F_C241), None).is_none());
    }
}
