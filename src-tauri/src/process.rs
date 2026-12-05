use std::io;
use std::net::{SocketAddr, TcpListener};
use std::process::Stdio;
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::process::{Child, Command};

use crate::model::ConnectConfig;
use crate::tcl::{normalize_path, tcl_quote};

pub struct StartedProcess {
    pub child: Child,
    pub port: u16,
}

fn free_port() -> io::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    drop(listener);
    Ok(port)
}

/// 把连接配置翻译成 OpenOCD 命令行。
/// 端口全部显式指定：gdb/telnet 关掉，tcl 用系统分配的空闲端口，
/// 这样不会和 IDE 或第二个实例打架。
pub fn build_args(cfg: &ConnectConfig, tcl_port: u16) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    let push_c = |args: &mut Vec<String>, script: String| {
        args.push("-c".into());
        args.push(script);
    };

    if let Some(root) = cfg.scripts_root.as_deref().filter(|s| !s.trim().is_empty()) {
        args.push("-s".into());
        args.push(normalize_path(root));
    }

    push_c(&mut args, "gdb_port disabled".into());
    push_c(&mut args, "telnet_port disabled".into());
    push_c(&mut args, format!("tcl_port {tcl_port}"));

    args.push("-f".into());
    args.push(normalize_path(&cfg.interface_script));

    if let Some(sn) = cfg.serial.as_deref().filter(|s| !s.trim().is_empty()) {
        push_c(&mut args, format!("adapter serial {}", tcl_quote(sn)));
    }
    if !cfg.transport.trim().is_empty() {
        push_c(&mut args, format!("transport select {}", cfg.transport));
    }
    push_c(&mut args, format!("adapter speed {}", cfg.speed_khz.max(1)));
    if cfg.interface_script.contains("cmsis-dap")
        && cfg.dap_backend != "auto"
        && !cfg.dap_backend.is_empty()
    {
        push_c(&mut args, format!("cmsis-dap backend {}", cfg.dap_backend));
    }

    let target = cfg
        .target_script
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("target/cortex_m.cfg");
    args.push("-f".into());
    args.push(normalize_path(target));

    match cfg.reset.as_str() {
        "connect_under_reset" => {
            push_c(
                &mut args,
                "reset_config srst_only srst_nogate connect_assert_srst".into(),
            );
        }
        "sysresetreq" => {
            push_c(&mut args, "reset_config none".into());
            push_c(&mut args, "cortex_m reset_config sysresetreq".into());
        }
        "none" => {
            push_c(&mut args, "reset_config none".into());
        }
        _ => {}
    }

    for extra in &cfg.extra_config {
        if !extra.trim().is_empty() {
            push_c(&mut args, extra.clone());
        }
    }

    push_c(&mut args, "init".into());
    args
}

pub async fn spawn(cfg: &ConnectConfig, openocd: &str) -> Result<StartedProcess, String> {
    let port = free_port().map_err(|e| format!("找不到空闲 Tcl 端口: {e}"))?;
    let args = build_args(cfg, port);

    let mut cmd = Command::new(openocd);
    cmd.args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW：不弹黑框
        cmd.as_std_mut().creation_flags(0x0800_0000);
    }

    let child = cmd
        .spawn()
        .map_err(|e| format!("启动 OpenOCD 失败（{openocd}）: {e}"))?;

    Ok(StartedProcess { child, port })
}

/// 等 Tcl 端口就绪；期间如果 OpenOCD 先退出，立刻把错误抛回去。
pub async fn wait_ready(child: &mut Child, port: u16) -> Result<(), String> {
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    for _ in 0..100 {
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!("OpenOCD 提前退出：{status}"));
        }
        if let Ok(Ok(_)) =
            tokio::time::timeout(Duration::from_millis(120), TcpStream::connect(addr)).await
        {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err("等待 OpenOCD Tcl 端口超时（10s）".into())
}

pub async fn shutdown(mut child: Child) {
    let _ = tokio::time::timeout(Duration::from_secs(3), child.wait()).await;
    if let Ok(None) = child.try_wait() {
        let _ = child.kill().await;
        let _ = child.wait().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ConnectConfig;

    fn sample() -> ConnectConfig {
        ConnectConfig {
            interface_script: "interface/cmsis-dap.cfg".into(),
            target_script: Some("target/stm32f4x.cfg".into()),
            transport: "swd".into(),
            serial: Some("ABC 123".into()),
            dap_backend: "auto".into(),
            speed_khz: 4000,
            reset: "normal".into(),
            extra_config: vec![],
            scripts_root: Some("C:/Program Files/openocd/scripts".into()),
            openocd_path: Some("openocd".into()),
        }
    }

    #[test]
    fn ports_are_disabled_except_tcl() {
        let args = build_args(&sample(), 7777);
        assert!(args.iter().any(|a| a == "gdb_port disabled"));
        assert!(args.iter().any(|a| a == "telnet_port disabled"));
        assert!(args.iter().any(|a| a == "tcl_port 7777"));
        assert_eq!(args.last().unwrap(), "init");
    }

    #[test]
    fn serial_is_quoted() {
        let args = build_args(&sample(), 7777);
        assert!(args.iter().any(|a| a == "adapter serial \"ABC 123\""));
    }

    #[test]
    fn blind_probe_uses_generic_cortex_m() {
        let mut cfg = sample();
        cfg.target_script = None;
        let args = build_args(&cfg, 7777);
        assert!(args.iter().any(|a| a == "target/cortex_m.cfg"));
    }
}
