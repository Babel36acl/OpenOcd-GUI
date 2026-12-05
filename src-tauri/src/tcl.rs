use std::io;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::TcpStream;

use crate::model::TclReply;

/// OpenOCD Tcl RPC 的帧分隔符
const FRAME_END: u8 = 0x1A;
/// 返回标记：0x02 status 0x03 body 0x04
const M_START: char = '\u{2}';
const M_MID: char = '\u{3}';
const M_END: char = '\u{4}';

pub struct TclClient {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
    use_capture: bool,
}

impl TclClient {
    pub async fn connect(addr: SocketAddr) -> io::Result<Self> {
        let stream = TcpStream::connect(addr).await?;
        stream.set_nodelay(true).ok();
        let (r, w) = stream.into_split();
        Ok(Self {
            reader: BufReader::new(r),
            writer: w,
            use_capture: true,
        })
    }

    /// 每条命令统一包 `catch`（有 capture 时再套一层 capture），
    /// 这样成功输出与执行异常可以可靠区分。
    pub async fn exec(&mut self, cmd: &str) -> io::Result<TclReply> {
        let started = Instant::now();
        let mut reply = self.exec_once(cmd, self.use_capture).await?;
        if !reply.ok
            && reply
                .error
                .as_deref()
                .map(|e| e.contains("invalid command name \"capture\""))
                .unwrap_or(false)
        {
            // 极老的 OpenOCD 没有 capture：退回只用 catch
            self.use_capture = false;
            reply = self.exec_once(cmd, false).await?;
        }
        Ok(TclReply {
            ok: reply.ok,
            output: reply.output,
            error: reply.error,
            duration_ms: started.elapsed().as_millis() as u64,
        })
    }

    async fn exec_once(&mut self, cmd: &str, capture: bool) -> io::Result<TclReply> {
        let script = if capture {
            format!(
                "set __oc_c [catch {{capture {cmd}}} __oc_o]; return \"{M_START}$__oc_c{M_MID}$__oc_o{M_END}\""
            )
        } else {
            format!(
                "set __oc_c [catch {{{cmd}}} __oc_o]; return \"{M_START}$__oc_c{M_MID}$__oc_o{M_END}\""
            )
        };

        self.writer.write_all(script.as_bytes()).await?;
        self.writer.write_all(&[FRAME_END]).await?;
        self.writer.flush().await?;

        let mut buf = Vec::with_capacity(4096);
        let read = tokio::time::timeout(
            Duration::from_secs(120),
            self.reader.read_until(FRAME_END, &mut buf),
        )
        .await;
        let n = match read {
            Err(_) => {
                return Ok(TclReply {
                    ok: false,
                    output: String::new(),
                    error: Some("Tcl 命令超时（120s）".into()),
                    duration_ms: 120_000,
                })
            }
            Ok(Err(e)) => return Err(e),
            Ok(Ok(n)) => n,
        };
        if n == 0 {
            return Ok(TclReply {
                ok: false,
                output: String::new(),
                error: Some("OpenOCD Tcl 连接已关闭".into()),
                duration_ms: 0,
            });
        }
        if buf.last() == Some(&FRAME_END) {
            buf.pop();
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        Ok(parse_frame(&text))
    }

    pub async fn close(&mut self) {
        let _ = self.writer.shutdown().await;
    }
}

fn parse_frame(text: &str) -> TclReply {
    // 把前后可能存在的回显剪掉，只认自己的标记
    if let (Some(a), Some(b), Some(c)) = (text.find(M_START), text.find(M_MID), text.rfind(M_END)) {
        if a < b && b < c {
            let code = text[a + M_START.len_utf8()..b].trim().to_string();
            let body = text[b + M_MID.len_utf8()..c].to_string();
            if code == "0" {
                return TclReply {
                    ok: true,
                    output: body,
                    error: None,
                    duration_ms: 0,
                };
            }
            return TclReply {
                ok: false,
                output: String::new(),
                error: Some(body),
                duration_ms: 0,
            };
        }
    }
    let trimmed = text.trim().to_string();
    TclReply {
        ok: !trimmed.starts_with("Error:"),
        output: trimmed.clone(),
        error: if trimmed.starts_with("Error:") {
            Some(trimmed)
        } else {
            None
        },
        duration_ms: 0,
    }
}

/// 把任意字符串变成 Tcl 双引号字面量。
/// 路径统一走这里，杜绝含空格/括号的路径被拆词。
pub fn tcl_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '$' => out.push_str("\\$"),
            '[' => out.push_str("\\["),
            ']' => out.push_str("\\]"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// OpenOCD 在 Windows 上更认正斜杠。
/// 另外必须剥掉 Windows verbatim 前缀：Rust 的 canonicalize 会返回
/// `\\?\C:\...`，换成斜杠后就成 `//?/C:/...`，OpenOCD 的 Tcl
/// `source` 打不开这种路径。
pub fn normalize_path(p: &str) -> String {
    let mut s = p.replace('\\', "/");
    if let Some(rest) = s.strip_prefix("//?/UNC/") {
        s = format!("//{rest}");
    } else if let Some(rest) = s.strip_prefix("//?/") {
        s = rest.to_string();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_windows_verbatim_prefix() {
        assert_eq!(
            normalize_path(r"\\?\C:\Program Files\OpenOCD"),
            "C:/Program Files/OpenOCD"
        );
        assert_eq!(normalize_path(r"\\?\UNC\nas\share\x"), "//nas/share/x");
    }

    #[test]
    fn quote_spaces_and_brackets() {
        assert_eq!(
            tcl_quote("C:/Program Files/a b.bin"),
            "\"C:/Program Files/a b.bin\""
        );
        assert_eq!(tcl_quote("a$b[c]"), "\"a\\$b\\[c\\]\"");
    }

    #[test]
    fn frame_ok() {
        let r = parse_frame("\u{2}0\u{3}hello\u{4}");
        assert!(r.ok);
        assert_eq!(r.output, "hello");
    }

    #[test]
    fn frame_err() {
        let r = parse_frame("\u{2}1\u{3}boom\u{4}");
        assert!(!r.ok);
        assert_eq!(r.error.as_deref(), Some("boom"));
    }
}
