use crate::model::{CoreRegisters, FlashBank, FlashSector};

pub fn parse_hex(s: &str) -> Option<u64> {
    let t = s.trim().trim_end_matches(',');
    let t = t
        .strip_prefix("0x")
        .or_else(|| t.strip_prefix("0X"))
        .unwrap_or(t);
    u64::from_str_radix(t, 16).ok()
}

fn parse_dec_or_hex(s: &str) -> Option<u64> {
    let t = s.trim();
    if t.starts_with("0x") || t.starts_with("0X") {
        parse_hex(t)
    } else {
        t.parse::<u64>().ok()
    }
}

/// 解析 `flash info 0`。
/// OpenOCD 的扇区地址是相对 bank 基址的偏移，这里统一换算成绝对地址。
pub fn parse_flash_info(text: &str) -> Vec<FlashBank> {
    let mut banks: Vec<FlashBank> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') && !trimmed.starts_with("#  ") && !trimmed.starts_with("#   ") {
            // bank 行：#0 : name (driver) at 0x..., size 0x..., buswidth ...
            if let Some(bank) = parse_bank_line(trimmed, banks.len() as u32) {
                banks.push(bank);
            }
            continue;
        }
        if trimmed.starts_with('#') {
            if let Some(bank) = banks.last_mut() {
                if let Some(sec) = parse_sector_line(trimmed, bank) {
                    bank.sectors.push(sec);
                }
            }
        }
    }
    banks
}

fn parse_bank_line(line: &str, index: u32) -> Option<FlashBank> {
    let at = line.find(" at ")?;
    let size_pos = line.find(", size ")?;
    if size_pos <= at {
        return None;
    }
    let base = parse_hex(&line[at + 4..size_pos])?;

    let after_size = &line[size_pos + ", size ".len()..];
    let size_end = after_size.find(',').unwrap_or(after_size.len());
    let size = parse_hex(&after_size[..size_end])?;

    let head = &line[..at];
    let name = head
        .split(':')
        .nth(1)
        .unwrap_or(head)
        .trim()
        .split_whitespace()
        .next()
        .unwrap_or("flash")
        .to_string();

    Some(FlashBank {
        index,
        name,
        base,
        size,
        sectors: Vec::new(),
    })
}

fn parse_sector_line(line: &str, bank: &mut FlashBank) -> Option<FlashSector> {
    let colon = line.find(':')?;
    let idx: u32 = line[1..colon].trim().parse().ok()?;
    let rest = line[colon + 1..].trim();

    let open = rest.find('(')?;
    let closed = rest[open..].find(')')? + open;
    let offset = parse_hex(rest[..open].trim())?;

    let inner = &rest[open + 1..closed];
    let size = inner
        .split_whitespace()
        .find_map(|w| {
            if w.starts_with("0x") || w.starts_with("0X") {
                parse_hex(w)
            } else {
                None
            }
        })
        .or_else(|| parse_size_text(inner))?;

    let tail = &rest[closed + 1..];
    let protected = tail.contains("protected") && !tail.contains("not protected");

    let start = bank.base + offset;
    Some(FlashSector {
        index: idx,
        start,
        end: start + size.saturating_sub(1),
        size,
        protected,
    })
}

fn parse_size_text(s: &str) -> Option<u64> {
    for word in s.split_whitespace() {
        let lower = word.to_ascii_lowercase();
        let (num, mult) = if let Some(v) = lower.strip_suffix("kb") {
            (v, 1024u64)
        } else if let Some(v) = lower.strip_suffix('k') {
            (v, 1024u64)
        } else if let Some(v) = lower.strip_suffix("mb") {
            (v, 1024 * 1024)
        } else if let Some(v) = lower.strip_suffix('m') {
            (v, 1024 * 1024)
        } else {
            continue;
        };
        if let Ok(n) = num.parse::<f64>() {
            return Some((n * mult as f64) as u64);
        }
    }
    None
}

/// 从 `mdw 0xE000ED00 1` 的输出里拿 CPUID
pub fn parse_first_word(text: &str) -> Option<u32> {
    for line in text.lines() {
        if let Some(colon) = line.find(':') {
            let rest = &line[colon + 1..];
            for word in rest.split_whitespace() {
                if word.len() == 8 {
                    if let Ok(v) = u32::from_str_radix(word, 16) {
                        return Some(v);
                    }
                }
            }
        }
    }
    None
}

/// 把 mdw/mdh/mdb 的输出展开成字节数组（小端）
pub fn parse_memory(text: &str, width: u8) -> Vec<u8> {
    let step = match width {
        8 => 1usize,
        16 => 2usize,
        _ => 4usize,
    };
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(colon) = line.find(':') else {
            continue;
        };
        for word in line[colon + 1..].split_whitespace() {
            if let Ok(v) = u64::from_str_radix(word, 16) {
                for i in 0..step {
                    out.push(((v >> (8 * i)) & 0xFF) as u8);
                }
            }
        }
    }
    out
}

pub fn parse_registers(text: &str) -> CoreRegisters {
    let mut r = CoreRegisters::default();
    for line in text.lines() {
        let l = line.trim();
        let value = || l.rsplit(": ").next().map(|s| s.trim().to_string());
        if l.contains(" sp (") {
            r.sp = value();
        } else if l.contains(" pc (") {
            r.pc = value();
        } else if l.contains(" lr (") {
            r.lr = value();
        } else if l.contains(" xpsr (") {
            r.xpsr = value();
        }
    }
    r
}

pub fn core_name(cpuid: u32) -> String {
    let partno = (cpuid >> 4) & 0xFFF;
    let name = match partno {
        0xC20 => "Cortex-M0",
        0xC60 => "Cortex-M0+",
        0xC21 => "Cortex-M1",
        0xC23 => "Cortex-M3",
        0xC24 => "Cortex-M4",
        0xC27 => "Cortex-M7",
        0xC26 => "Cortex-M23",
        0xD20 => "Cortex-M23",
        0xD21 => "Cortex-M33",
        0xD22 => "Cortex-M55",
        0xD23 => "Cortex-M85",
        0xC28 => "Cortex-M35P",
        _ => return format!("Cortex-M? (partno 0x{partno:03X})"),
    };
    format!("{name} r{}p{}", (cpuid >> 20) & 0xF, (cpuid >> 0) & 0xF)
}

#[allow(dead_code)]
pub fn parse_idcode(text: &str) -> Option<u32> {
    parse_first_word(text)
}

pub fn parse_dump_speed(text: &str) -> Option<u32> {
    // dumped 1048576 bytes in 1.234567s (829.9 KiB/s)
    let open = text.find('(')?;
    let rest = &text[open + 1..];
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    num.parse::<f64>().ok().map(|v| v as u32)
}

#[allow(dead_code)]
pub fn parse_number(s: &str) -> Option<u64> {
    parse_dec_or_hex(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const F4: &str = "\
#0 : stm32f4x.flash (stm32f4x) at 0x08000000, size 0x00100000, buswidth 0, chipwidth 0
\t#  0: 0x00000000 (0x4000 16kB) not protected
\t#  1: 0x00004000 (0x4000 16kB) not protected
\t#  2: 0x00008000 (0x4000 16kB) not protected
\t#  3: 0x0000c000 (0x4000 16kB) not protected
\t#  4: 0x00010000 (0x10000 64kB) not protected
";

    #[test]
    fn flash_info_parses_banks_and_offsets() {
        let banks = parse_flash_info(F4);
        assert_eq!(banks.len(), 1);
        assert_eq!(banks[0].base, 0x0800_0000);
        assert_eq!(banks[0].size, 0x10_0000);
        assert_eq!(banks[0].sectors.len(), 5);
        assert_eq!(banks[0].sectors[0].start, 0x0800_0000);
        assert_eq!(banks[0].sectors[0].size, 0x4000);
        assert_eq!(banks[0].sectors[4].start, 0x0801_0000);
        assert_eq!(banks[0].sectors[4].size, 0x10000);
        assert!(!banks[0].sectors[0].protected);
    }

    #[test]
    fn memory_expands_little_endian() {
        let text = "0x20000000: 20003000 08000a41";
        let bytes = parse_memory(text, 32);
        assert_eq!(&bytes[..4], &[0x00, 0x30, 0x00, 0x20]);
        assert_eq!(&bytes[4..8], &[0x41, 0x0a, 0x00, 0x08]);
    }

    #[test]
    fn cpuid_core_name() {
        assert!(core_name(0x410F_C241).starts_with("Cortex-M4"));
        assert!(core_name(0x410F_C231).starts_with("Cortex-M3"));
    }

    #[test]
    fn dump_speed() {
        assert_eq!(
            parse_dump_speed("dumped 1024 bytes in 0.25s (829.9 KiB/s)"),
            Some(829)
        );
    }
}
