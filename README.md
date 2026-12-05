# OpenOCD Studio

轻量、全能、高颜值的 OpenOCD 烧录 / 探测 / 解锁 / 擦除 / 回读桌面工具。
重度源码级单步调试交给专业 IDE，这里只管工程现场和日常高频硬件操作。

Vue 3 + TypeScript + Vite + Pinia + Tauri v2 + Rust。

## 功能

| 模块 | 内容 |
| --- | --- |
| 探针与方案 | `nusb` 枚举 CMSIS-DAP / ST-Link / J-Link / FTDI，按序列号绑定；Interface / Target 脚本搜索选择；SWD/JTAG/DAPDirect；速率分段 + 自定义 kHz；三种复位策略 |
| 盲测探测 | 用 `target/cortex_m.cfg` 最小配置连接，读 CPUID 与 STM32 DBGMCU_IDCODE，按 `chips.json` 推断家族并给出一键切换 target 的建议 |
| 芯片详情 | 解析 `flash probe` / `flash info`，展示内核、IDCODE、UID、RDP、每个 bank 的扇区起止与保护状态 |
| 烧录 | 多镜像队列（elf/hex/bin/srec），基地址、CRC32/SHA256、区间重叠检测；Flash Memory Map 色带；按扇区/整片擦除；烧录后校验与复位 |
| 擦除与救砖 | 扇区多选、地址区间、Mass Erase（优先芯片规则）、RDP/写保护解除、100 kHz + `connect_assert_srst` 救砖向导、选项字节读写 |
| 回读与速查 | `dump_image` 整片/区间备份；Halt/Resume/Reset Run/Reset Halt/Poll；Hex Inspector（mdb/mdh/mdw + 单字改写）；SP/PC/LR/xPSR/CFSR/HFSR |
| 控制台 | 常驻 Tcl 会话、`catch + capture` 封装、命令/输出/错误分色、过滤与搜索、历史回溯、导出 |

## 架构

```
src/                     Vue 3 前端
  theme/                 M3 动态取色（material-color-utilities）
  styles/                tokens / base / Liquid Glass
  stores/                ui · settings · connection · flash · console
  components/            layout · glass · flash · console · common
  views/                 overview · erase · inspect · settings
  api/                   invoke 封装 + 浏览器 mock

src-tauri/src/
  tcl.rs                 Tcl RPC：0x1A 分帧、catch/capture、路径转义
  process.rs             OpenOCD 进程：动态 tcl_port、gdb/telnet disabled、CREATE_NO_WINDOW、退出清理
  parse.rs               flash info / md* / reg 解析
  chips.rs               chips.json 模型与家族匹配
  usb.rs                 nusb 调试器枚举与分类
  images.rs              镜像元数据、CRC32/SHA256、Intel HEX 基址
  env.rs                 openocd / scripts 目录探测
  backend.rs             FlashBackend（OpenOCD 实现 + probe-rs 预留位）
  commands.rs            Tauri 命令面
```

## 开发

```bash
pnpm install
pnpm dev            # 浏览器预览（内置 mock 后端，没有硬件也能看完整 UI）
pnpm tauri dev      # 真机窗口
pnpm build          # vue-tsc + vite build
```

Rust 检查：

```bash
cd src-tauri && cargo check && cargo test
```

Linux 上需要 `libwebkit2gtk-4.1-dev` 等依赖；如果宿主发行版对不上（例如 Debian 12 + fnOS 的 vulkan 版本冲突），用仓库里的 `src-tauri/Dockerfile.check`：

```bash
cd src-tauri
docker build -f Dockerfile.check -t oos-dev .
docker run --rm -v "$PWD/..":/app -w /app/src-tauri oos-dev cargo check --all-targets
```

## chips.json

首次启动会写到用户配置目录：

- Windows：`%APPDATA%\OpenOCD Studio\chips.json`
- Linux：`~/.config/openocd-studio/chips.json`

字段：`targetCfg`、`idcodeAddr/mask/match`、`cpuidPartNo`、`massErase`、`unlock[]`、`protectOff`、`optionRead/Write`、`rdpNote`。
盲测只做「有把握的推断」：IDCODE 命中优先；只有 CPUID 且候选唯一时才给家族结论。

## 说明

- 所有 Tcl 命令都经过 `catch`（有 `capture` 时再套一层），成功输出与异常分开回传。
- 文件路径统一转正斜杠并做 Tcl 双引号转义，空格路径不会拆词。
- 单屏同时开启 `backdrop-filter` 的元素不超过 4 个：探针岛、操作坞、速率药丸、危险确认 Popover。
- 主体内容层（卡片、Flash Map、终端）保持不透明高对比，不做玻璃叠玻璃。
