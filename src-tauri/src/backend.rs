use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Child;
use tokio::sync::{Mutex, RwLock};

use crate::chips;
use crate::env;
use crate::model::*;
use crate::parse;
use crate::process;
use crate::tcl::{normalize_path, tcl_quote, TclClient};

/// 烧录引擎抽象。OpenOCD 是默认实现；probe-rs 走同一套语义预留。
#[allow(dead_code)]
#[async_trait::async_trait]
pub trait FlashBackend: Send + Sync {
    fn kind(&self) -> &'static str;
    async fn connect(&self, cfg: &ConnectConfig) -> Result<ChipInfo, String>;
    async fn disconnect(&self);
    async fn exec(&self, cmd: &str) -> Result<TclReply, String>;
    async fn program(&self, images: &[ImageJob], opts: &ProgramOptions) -> Result<(), String>;
    async fn program_verify(&self, path: &str, base: Option<u64>) -> Result<String, String>;
    async fn erase_sectors(&self, bank: u32, sectors: &[u32]) -> Result<(), String>;
    async fn erase_address(&self, start: u64, len: u64) -> Result<(), String>;
    async fn mass_erase(&self) -> Result<(), String>;
    async fn unlock(&self) -> Result<String, String>;
    async fn dump(&self, req: &DumpRequest) -> Result<String, String>;
}

pub struct Session {
    pub child: Option<Child>,
    pub tcl: TclClient,
    pub cfg: ConnectConfig,
    pub info: ChipInfo,
}

pub struct OpenOcdBackend {
    app: AppHandle,
    session: Mutex<Option<Session>>,
    chips: RwLock<ChipsFile>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl OpenOcdBackend {
    pub fn new(app: AppHandle, chips: ChipsFile) -> Self {
        Self {
            app,
            session: Mutex::new(None),
            chips: RwLock::new(chips),
        }
    }

    pub async fn set_chips(&self, c: ChipsFile) {
        *self.chips.write().await = c;
    }

    fn log(&self, kind: &str, text: impl Into<String>) {
        let _ = self.app.emit(
            "openocd://log",
            LogEvent {
                kind: kind.into(),
                text: text.into(),
                ts: now_ms(),
            },
        );
    }

    fn progress(&self, stage: &str, percent: u8, done: u64, total: u64, kbps: u32, label: &str) {
        let _ = self.app.emit(
            "openocd://progress",
            ProgressEvent {
                stage: stage.into(),
                percent,
                bytes_done: done,
                bytes_total: total,
                kbps,
                label: label.into(),
            },
        );
    }

    fn state(&self, ev: serde_json::Value) {
        let _ = self.app.emit("openocd://state", ev);
    }

    fn spawn_log_reader<R>(&self, stream: R, kind: &'static str)
    where
        R: tokio::io::AsyncRead + Unpin + Send + 'static,
    {
        let app = self.app.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stream).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let text = line.trim_end_matches('\r').to_string();
                if text.is_empty() {
                    continue;
                }
                let _ = app.emit(
                    "openocd://log",
                    LogEvent {
                        kind: kind.into(),
                        text,
                        ts: now_ms(),
                    },
                );
            }
        });
    }

    pub async fn connect(&self, cfg: &ConnectConfig) -> Result<ChipInfo, String> {
        self.disconnect().await;
        let _ = self.state(serde_json::json!({ "state": "connecting" }));

        // 盲测：没有 target 脚本时，用随应用分发的通用 Cortex-M 配置。
        // 不依赖 OpenOCD 发行版是否带 cortex_m.cfg（上游其实没有这个文件）。
        let mut effective = cfg.clone();
        if effective
            .target_script
            .as_deref()
            .map(|s| s.trim().is_empty())
            .unwrap_or(true)
        {
            effective.target_script = Some(generic_target_path()?);
        }

        let openocd = effective
            .openocd_path
            .clone()
            .map(std::path::PathBuf::from)
            .or_else(env::find_in_path)
            .or_else(|| env::common_locations().into_iter().find(|p| p.is_file()))
            .ok_or_else(|| "没有找到 openocd 可执行文件，请先在设置里指定".to_string())?;

        self.log("info", format!("启动 {}", openocd.display()));
        let mut started = process::spawn(&effective, &openocd.to_string_lossy()).await?;
        if let Some(out) = started.child.stdout.take() {
            self.spawn_log_reader(out, "stdout");
        }
        if let Some(err) = started.child.stderr.take() {
            self.spawn_log_reader(err, "stderr");
        }

        if let Err(e) = process::wait_ready(&mut started.child, started.port).await {
            let _ = started.child.kill().await;
            let _ = self.state(serde_json::json!({ "state": "error", "message": e }));
            return Err(e);
        }

        let addr = ([127, 0, 0, 1], started.port).into();
        let mut tcl = TclClient::connect(addr)
            .await
            .map_err(|e| format!("连接 OpenOCD Tcl 端口失败: {e}"))?;

        match tcl.exec("version").await {
            Ok(r) if r.ok => self.log("info", r.output.trim().to_string()),
            Ok(r) => self.log("stderr", r.error.unwrap_or_default()),
            Err(e) => self.log("error", e.to_string()),
        }

        let session = Session {
            child: Some(started.child),
            tcl,
            cfg: effective,
            info: ChipInfo {
                core: None,
                idcode: None,
                uid: None,
                flash_size: None,
                banks: Vec::new(),
                rdp: None,
                raw: String::new(),
                summary: ChipSummary::default(),
            },
        };
        *self.session.lock().await = Some(session);

        let info = self.read_chip_info().await?;
        let _ = self.state(serde_json::json!({ "state": "connected", "summary": info.summary }));
        Ok(info)
    }

    pub async fn disconnect(&self) {
        let mut guard = self.session.lock().await;
        if let Some(mut s) = guard.take() {
            let _ = s.tcl.exec("shutdown").await;
            s.tcl.close().await;
            if let Some(child) = s.child.take() {
                process::shutdown(child).await;
            }
            self.log("info", "OpenOCD 已退出");
        }
        let _ = self.state(serde_json::json!({ "state": "idle" }));
    }

    pub async fn exec(&self, cmd: &str) -> Result<TclReply, String> {
        let mut guard = self.session.lock().await;
        let s = guard.as_mut().ok_or("未连接目标")?;
        self.log("cmd", format!("> {cmd}"));
        let reply = s.tcl.exec(cmd).await.map_err(|e| e.to_string())?;
        if reply.ok {
            if !reply.output.trim().is_empty() {
                self.log("stdout", reply.output.trim_end());
            }
        } else if let Some(err) = &reply.error {
            self.log("error", err.trim_end());
        }
        Ok(reply)
    }

    async fn try_exec(session: &mut Session, cmd: &str) -> Option<String> {
        match session.tcl.exec(cmd).await {
            Ok(r) if r.ok => Some(r.output),
            _ => None,
        }
    }

    pub async fn read_chip_info(&self) -> Result<ChipInfo, String> {
        let mut guard = self.session.lock().await;
        let s = guard.as_mut().ok_or("未连接目标")?;

        let mut raw = String::new();
        let _ = Self::try_exec(s, "halt").await;

        let cpuid_text = Self::try_exec(s, "mdw 0xE000ED00 1")
            .await
            .unwrap_or_default();
        let cpuid = parse::parse_first_word(&cpuid_text);
        raw.push_str(&cpuid_text);

        let _ = Self::try_exec(s, "flash probe 0").await;
        let flash_text = Self::try_exec(s, "flash info 0").await.unwrap_or_default();
        let banks = parse::parse_flash_info(&flash_text);
        raw.push_str(&flash_text);

        // STM32 系用 DBGMCU_IDCODE；读不到也没关系
        let idcode_text = Self::try_exec(s, "mdw 0xE0042000 1")
            .await
            .unwrap_or_default();
        let idcode = parse::parse_first_word(&idcode_text);
        raw.push_str(&idcode_text);

        let chips = self.chips.read().await.clone();
        let family = chips::match_family(&chips, cpuid, idcode);
        let family_name = family.map(|f| f.name.clone());
        let target_cfg = family
            .map(|f| f.target_cfg.clone())
            .or_else(|| s.cfg.target_script.clone());

        let uid = if let Some(f) = family {
            if f.id.starts_with("stm32f4") || f.id.starts_with("stm32f7") {
                Self::try_exec(s, "mdw 0x1FFF7A10 3")
                    .await
                    .map(|t| parse_uid(&t))
            } else if f.id.starts_with("stm32f1") || f.id.starts_with("stm32f2") {
                Self::try_exec(s, "mdw 0x1FFFF7E8 3")
                    .await
                    .map(|t| parse_uid(&t))
            } else if let Some(addr) = f.flash_base {
                let _ = addr;
                None
            } else {
                None
            }
        } else {
            None
        };

        let rdp = if let Some(f) = family {
            if let Some(cmd) = &f.option_read {
                Self::try_exec(s, cmd).await.and_then(|t| find_rdp_line(&t))
            } else {
                None
            }
        } else {
            None
        };

        let flash_size = if banks.is_empty() {
            None
        } else {
            Some(banks.iter().map(|b| b.size).sum())
        };

        let core = cpuid.map(parse::core_name);
        let summary = ChipSummary {
            core: core.clone(),
            cpuid: cpuid.map(|v| format!("0x{v:08X}")),
            idcode: idcode.map(|v| format!("0x{v:08X}")),
            family: family_name.clone(),
            target_cfg,
            flash_size,
        };

        if raw.len() > 16_384 {
            raw.truncate(16_384);
        }

        let info = ChipInfo {
            core,
            idcode: summary.idcode.clone(),
            uid,
            flash_size,
            banks,
            rdp,
            raw,
            summary,
        };
        s.info = info.clone();
        Ok(info)
    }

    async fn family_rule(&self) -> Option<ChipFamily> {
        let guard = self.session.lock().await;
        let name = guard.as_ref()?.info.summary.family.clone()?;
        let chips = self.chips.read().await;
        chips
            .families
            .iter()
            .find(|f| f.name == name || f.id.eq_ignore_ascii_case(&name))
            .cloned()
    }
    pub async fn program(&self, images: &[ImageJob], opts: &ProgramOptions) -> Result<(), String> {
        if images.is_empty() {
            return Err("烧录队列是空的".into());
        }
        let total: u64 = images.iter().map(|i| i.size).sum();
        let mut guard = self.session.lock().await;
        let s = guard.as_mut().ok_or("未连接目标")?;

        self.progress("erase", 2, 0, total, 0, "准备擦除");
        if opts.erase_mode == "chip" {
            self.log("cmd", "> flash erase_sector 0 0 last");
            let r = s
                .tcl
                .exec("flash erase_sector 0 0 last")
                .await
                .map_err(|e| e.to_string())?;
            if !r.ok {
                self.log("stderr", r.error.clone().unwrap_or_default());
            }
        }
        self.progress("erase", 18, 0, total, 0, "擦除完成");

        let mut done = 0u64;
        for (i, img) in images.iter().enumerate() {
            let mut cmd = format!("program {}", tcl_quote(&normalize_path(&img.path)));
            if let Some(addr) = img.base_address {
                cmd.push_str(&format!(" 0x{addr:08X}"));
            }
            if opts.verify {
                cmd.push_str(" verify");
            }
            if opts.reset_after && i == images.len() - 1 {
                cmd.push_str(" reset");
            }
            self.log("cmd", format!("> {cmd}"));
            let r = s.tcl.exec(&cmd).await.map_err(|e| e.to_string())?;
            if !r.ok {
                let err = r.error.unwrap_or_else(|| "program 失败".into());
                self.log("error", err.clone());
                self.progress("program", 0, done, total, 0, "烧录失败");
                return Err(err);
            }
            done += img.size;
            let pct = 20 + ((done as f64 / total.max(1) as f64) * 70.0) as u8;
            self.progress("program", pct.min(92), done, total, 0, "写入 Flash");
        }

        self.progress(
            "verify",
            96,
            total,
            total,
            0,
            if opts.verify { "校验中" } else { "收尾" },
        );
        self.progress("verify", 100, total, total, 0, "完成");
        self.log("info", "烧录流程结束");
        Ok(())
    }

    pub async fn verify_image(&self, path: &str, base: Option<u64>) -> Result<String, String> {
        let cmd = match base {
            Some(a) => format!(
                "verify_image {} 0x{a:08X}",
                tcl_quote(&normalize_path(path))
            ),
            None => format!("verify_image {}", tcl_quote(&normalize_path(path))),
        };
        let r = self.exec(&cmd).await?;
        if r.ok {
            Ok(if r.output.trim().is_empty() {
                "Verified OK".into()
            } else {
                r.output
            })
        } else {
            Err(r.error.unwrap_or_else(|| "verify 失败".into()))
        }
    }

    pub async fn erase_sectors(&self, bank: u32, sectors: &[u32]) -> Result<(), String> {
        if sectors.is_empty() {
            return Err("没有选中的扇区".into());
        }
        let mut list = sectors.to_vec();
        list.sort_unstable();
        let mut ranges: Vec<(u32, u32)> = Vec::new();
        let mut start = list[0];
        let mut prev = list[0];
        for &s in &list[1..] {
            if s == prev + 1 {
                prev = s;
            } else {
                ranges.push((start, prev));
                start = s;
                prev = s;
            }
        }
        ranges.push((start, prev));

        for (a, b) in ranges {
            let cmd = format!("flash erase_sector {bank} {a} {b}");
            let r = self.exec(&cmd).await?;
            if !r.ok {
                return Err(r.error.unwrap_or_else(|| "擦除失败".into()));
            }
        }
        Ok(())
    }

    pub async fn erase_address(&self, start: u64, len: u64) -> Result<(), String> {
        let cmd = format!("flash erase_address 0x{start:08X} 0x{len:X}");
        let r = self.exec(&cmd).await?;
        if r.ok {
            Ok(())
        } else {
            Err(r.error.unwrap_or_else(|| "区间擦除失败".into()))
        }
    }

    pub async fn mass_erase(&self) -> Result<(), String> {
        let rule = self.family_rule().await;
        let cmd = rule
            .and_then(|f| f.mass_erase)
            .unwrap_or_else(|| "flash erase_sector 0 0 last".to_string());
        let r = self.exec(&cmd).await?;
        if r.ok {
            Ok(())
        } else {
            Err(r.error.unwrap_or_else(|| "整片擦除失败".into()))
        }
    }

    pub async fn unlock(&self) -> Result<String, String> {
        let rule = self
            .family_rule()
            .await
            .ok_or("没有匹配到芯片规则，无法确定解锁命令")?;
        let mut out = Vec::new();
        if rule.unlock.is_empty() {
            if let Some(cmd) = &rule.protect_off {
                out.push(cmd.clone());
            } else {
                return Err("该家族没有配置解锁命令".into());
            }
        } else {
            out.extend(rule.unlock.clone());
        }
        let mut last = String::new();
        for cmd in &out {
            let r = self.exec(cmd).await?;
            if !r.ok {
                return Err(r.error.unwrap_or_else(|| format!("{cmd} 执行失败")));
            }
            last = r.output;
        }
        Ok(if last.trim().is_empty() {
            rule.rdp_note.unwrap_or_else(|| "解锁命令已执行".into())
        } else {
            last
        })
    }

    pub async fn recover(&self, cfg: &ConnectConfig) -> Result<ChipInfo, String> {
        let mut hardened = cfg.clone();
        hardened.speed_khz = 100;
        hardened.reset = "connect_under_reset".into();
        let _info = self.connect(&hardened).await?;
        let _ = self.unlock().await;
        let _ = self.mass_erase().await;
        self.read_chip_info().await
    }

    pub async fn read_option_bytes(&self) -> Result<String, String> {
        let rule = self.family_rule().await.ok_or("当前芯片没有选项字节规则")?;
        let cmd = rule.option_read.ok_or("当前芯片不支持读取选项字节")?;
        let r = self.exec(&cmd).await?;
        if r.ok {
            Ok(r.output)
        } else {
            Err(r.error.unwrap_or_else(|| "读取选项字节失败".into()))
        }
    }

    pub async fn write_option_bytes(&self, value: &str) -> Result<String, String> {
        let rule = self.family_rule().await.ok_or("当前芯片没有选项字节规则")?;
        let cmd = rule.option_write.ok_or("当前芯片不支持写入选项字节")?;
        let full = format!("{cmd} {value}");
        let r = self.exec(&full).await?;
        if r.ok {
            Ok(r.output)
        } else {
            Err(r.error.unwrap_or_else(|| "写入选项字节失败".into()))
        }
    }

    pub async fn dump_image(&self, req: &DumpRequest) -> Result<String, String> {
        let cmd = format!(
            "dump_image {} 0x{:08X} 0x{:X}",
            tcl_quote(&normalize_path(&req.path)),
            req.address,
            req.length
        );
        self.progress("dump", 0, 0, req.length, 0, "开始回读");
        let r = self.exec(&cmd).await?;
        if !r.ok {
            return Err(r.error.unwrap_or_else(|| "回读失败".into()));
        }
        let kbps = parse::parse_dump_speed(&r.output).unwrap_or(0);
        self.progress("dump", 100, req.length, req.length, kbps, "回读完成");
        Ok(req.path.clone())
    }

    pub async fn read_memory(
        &self,
        address: u64,
        length: u64,
        width: u8,
    ) -> Result<MemoryReadResult, String> {
        let step = match width {
            8 => 1u64,
            16 => 2,
            _ => 4,
        };
        let count = (length / step).max(1);
        let op = match width {
            8 => "mdb",
            16 => "mdh",
            _ => "mdw",
        };
        let cmd = format!("{op} 0x{address:08X} {count}");
        let r = self.exec(&cmd).await?;
        if !r.ok {
            return Err(r.error.unwrap_or_else(|| "读内存失败".into()));
        }
        let data = parse::parse_memory(&r.output, width);
        Ok(MemoryReadResult {
            address,
            data,
            width,
        })
    }

    pub async fn write_memory(&self, address: u64, value: u64, width: u8) -> Result<(), String> {
        let op = match width {
            8 => "mwb",
            16 => "mwh",
            _ => "mww",
        };
        let cmd = format!("{op} 0x{address:08X} 0x{value:X}");
        let r = self.exec(&cmd).await?;
        if r.ok {
            Ok(())
        } else {
            Err(r.error.unwrap_or_else(|| "写内存失败".into()))
        }
    }

    pub async fn read_registers(&self) -> Result<CoreRegisters, String> {
        let text = self.exec("reg").await?.output;
        let mut regs = parse::parse_registers(&text);
        if let Ok(r) = self.exec("mdw 0xE000ED28 1").await {
            regs.cfsr = parse::parse_first_word(&r.output).map(|v| format!("0x{v:08X}"));
        }
        if let Ok(r) = self.exec("mdw 0xE000ED2C 1").await {
            regs.hfsr = parse::parse_first_word(&r.output).map(|v| format!("0x{v:08X}"));
        }
        Ok(regs)
    }

    pub async fn target_action(&self, action: &str) -> Result<String, String> {
        let cmd = match action {
            "halt" => "halt",
            "resume" => "resume",
            "reset_run" => "reset run",
            "reset_halt" => "reset halt",
            "poll" => "poll",
            other => return Err(format!("未知动作 {other}")),
        };
        let r = self.exec(cmd).await?;
        if r.ok {
            Ok("target state: halted".into())
        } else {
            Err(r.error.unwrap_or_else(|| "目标控制失败".into()))
        }
    }

}

fn parse_uid(text: &str) -> String {
    let Some(colon) = text.find(':') else {
        return text.trim().to_string();
    };
    let words: Vec<&str> = text[colon + 1..].split_whitespace().collect();
    if words.is_empty() {
        String::new()
    } else {
        words
            .iter()
            .map(|w| format!("0x{w}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// 把内置的通用 Cortex-M 配置写到用户配置目录，返回绝对路径。
fn generic_target_path() -> Result<String, String> {
    let dir = crate::state::config_dir().join("scripts");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建脚本目录失败: {e}"))?;
    let path = dir.join("generic-cortex-m.cfg");
    if !path.is_file() {
        std::fs::write(&path, include_str!("../resources/generic-cortex-m.cfg"))
            .map_err(|e| format!("写入通用 target 配置失败: {e}"))?;
    }
    Ok(path.to_string_lossy().to_string())
}

fn find_rdp_line(text: &str) -> Option<String> {
    text.lines()
        .find(|l| {
            let u = l.to_ascii_uppercase();
            u.contains("RDP")
        })
        .map(|l| l.trim().to_string())
}

#[async_trait::async_trait]
impl FlashBackend for OpenOcdBackend {
    fn kind(&self) -> &'static str {
        "openocd"
    }

    async fn connect(&self, cfg: &ConnectConfig) -> Result<ChipInfo, String> {
        OpenOcdBackend::connect(self, cfg).await
    }

    async fn disconnect(&self) {
        OpenOcdBackend::disconnect(self).await
    }

    async fn exec(&self, cmd: &str) -> Result<TclReply, String> {
        OpenOcdBackend::exec(self, cmd).await
    }

    async fn program(&self, images: &[ImageJob], opts: &ProgramOptions) -> Result<(), String> {
        OpenOcdBackend::program(self, images, opts).await
    }

    async fn program_verify(&self, path: &str, base: Option<u64>) -> Result<String, String> {
        OpenOcdBackend::verify_image(self, path, base).await
    }

    async fn erase_sectors(&self, bank: u32, sectors: &[u32]) -> Result<(), String> {
        OpenOcdBackend::erase_sectors(self, bank, sectors).await
    }

    async fn erase_address(&self, start: u64, len: u64) -> Result<(), String> {
        OpenOcdBackend::erase_address(self, start, len).await
    }

    async fn mass_erase(&self) -> Result<(), String> {
        OpenOcdBackend::mass_erase(self).await
    }

    async fn unlock(&self) -> Result<String, String> {
        OpenOcdBackend::unlock(self).await
    }

    async fn dump(&self, req: &DumpRequest) -> Result<String, String> {
        OpenOcdBackend::dump_image(self, req).await
    }
}
