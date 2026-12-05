use nusb::MaybeFuture;

use crate::model::UsbProbe;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProbeKind {
    CmsisDap,
    StLink,
    JLink,
    Ftdi,
    Unknown,
}

impl ProbeKind {
    fn as_str(self) -> &'static str {
        match self {
            ProbeKind::CmsisDap => "cmsis-dap",
            ProbeKind::StLink => "stlink",
            ProbeKind::JLink => "jlink",
            ProbeKind::Ftdi => "ftdi",
            ProbeKind::Unknown => "unknown",
        }
    }
}

fn classify(vid: u16, pid: u16, product: Option<&str>) -> ProbeKind {
    match (vid, pid) {
        // ARM / DAPLink
        (0x0D28, _) => ProbeKind::CmsisDap,
        // ST-Link 全家
        (0x0483, 0x3744)
        | (0x0483, 0x3748)
        | (0x0483, 0x374A)
        | (0x0483, 0x374B)
        | (0x0483, 0x374D)
        | (0x0483, 0x374E)
        | (0x0483, 0x374F)
        | (0x0483, 0x3752)
        | (0x0483, 0x3753)
        | (0x0483, 0x3754) => ProbeKind::StLink,
        // SEGGER J-Link
        (0x1366, _) => ProbeKind::JLink,
        // FTDI FT2232 / FT232H
        (0x0403, 0x6010) | (0x0403, 0x6011) | (0x0403, 0x6014) | (0x0403, 0x6001) => {
            ProbeKind::Ftdi
        }
        // Raspberry Pi Debug Probe
        (0x2E8A, 0x000C) | (0x2E8A, 0x000F) => ProbeKind::CmsisDap,
        // 常见社区 DAPLink
        (0x1209, 0x6667) | (0x1FC9, 0x0143) => ProbeKind::CmsisDap,
        _ => {
            let p = product.unwrap_or("").to_ascii_lowercase();
            if p.contains("daplink") || p.contains("cmsis-dap") {
                ProbeKind::CmsisDap
            } else if p.contains("st-link") || p.contains("stlink") {
                ProbeKind::StLink
            } else if p.contains("j-link") || p.contains("jlink") {
                ProbeKind::JLink
            } else {
                ProbeKind::Unknown
            }
        }
    }
}

pub fn scan() -> Result<Vec<UsbProbe>, String> {
    let devices = nusb::list_devices()
        .wait()
        .map_err(|e| format!("枚举 USB 设备失败：{e}"))?;
    let mut out = Vec::new();
    for dev in devices {
        let vid = dev.vendor_id();
        let pid = dev.product_id();
        let product = dev.product_string().map(|s| s.to_string());
        let kind = classify(vid, pid, product.as_deref());
        if kind == ProbeKind::Unknown {
            continue;
        }
        let vendor = dev.manufacturer_string().map(|s| s.to_string());
        let serial = dev.serial_number().map(|s| s.to_string());
        let label = match (&product, &serial) {
            (Some(p), Some(sn)) => format!("{p} · {sn}"),
            (Some(p), None) => p.clone(),
            (None, Some(sn)) => format!("{} · {sn}", kind.as_str()),
            (None, None) => format!("{} {:04X}:{:04X}", kind.as_str(), vid, pid),
        };
        out.push(UsbProbe {
            bus: dev.bus_id().to_string(),
            address: dev.device_address() as u16,
            vid,
            pid,
            vendor,
            product,
            serial,
            kind: kind.as_str().to_string(),
            label,
        });
    }
    out.sort_by(|a, b| a.kind.cmp(&b.kind).then(a.bus.cmp(&b.bus)));
    Ok(out)
}
