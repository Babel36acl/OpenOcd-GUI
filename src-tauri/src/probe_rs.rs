//! probe-rs 第二引擎的预留实现。
//!
//! 现在只把接口摆好：所有能力返回「未启用」，不假装能用。
//! 真要接的时候，把 `probe_rs` 作为可选依赖打开，在这里实现同一套语义即可。

use crate::model::*;

#[derive(Debug, Default)]
pub struct ProbeRsBackend;

const MSG: &str = "probe-rs 引擎尚未启用：当前版本只提供 OpenOCD 后端";

impl ProbeRsBackend {
    pub fn kind(&self) -> &'static str {
        "probe-rs"
    }

    pub async fn connect(&self, _cfg: &ConnectConfig) -> Result<ChipInfo, String> {
        Err(MSG.into())
    }

    pub async fn disconnect(&self) {}

    pub async fn exec(&self, _cmd: &str) -> Result<TclReply, String> {
        Err(MSG.into())
    }
}
