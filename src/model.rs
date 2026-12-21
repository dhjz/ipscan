use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn now_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Format unix timestamp seconds into local-ish readable string (uses Windows local time on Windows).
pub fn format_timestamp(secs: i64, fmt: &str) -> String {
    let (y, mo, d, h, mi, s) = local_datetime(secs);
    match fmt {
        "short" => format!("{mo:02}-{d:02} {h:02}:{mi:02}"),
        "id" => format!("{y:04}{mo:02}{d:02}_{h:02}{mi:02}{s:02}"),
        _ => format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}"),
    }
}

#[cfg(windows)]
fn local_datetime(secs: i64) -> (i32, u32, u32, u32, u32, u32) {
    // Convert Unix seconds (1970-01-01) to FILETIME (100ns ticks since 1601-01-01)
    let ft_val = (secs.max(0) as u64).saturating_add(11_644_473_600) * 10_000_000;
    let ft = windows_sys::Win32::Foundation::FILETIME {
        dwLowDateTime: (ft_val & 0xFFFF_FFFF) as u32,
        dwHighDateTime: (ft_val >> 32) as u32,
    };
    let mut utc_st = windows_sys::Win32::Foundation::SYSTEMTIME {
        wYear: 1970,
        wMonth: 1,
        wDayOfWeek: 0,
        wDay: 1,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    };
    let mut local_st = utc_st;
    unsafe {
        windows_sys::Win32::System::Time::FileTimeToSystemTime(&ft, &mut utc_st);
        let st = if windows_sys::Win32::System::Time::SystemTimeToTzSpecificLocalTime(
            std::ptr::null(),
            &utc_st,
            &mut local_st,
        ) != 0
        {
            local_st
        } else {
            utc_st
        };
        return (
            st.wYear as i32,
            st.wMonth as u32,
            st.wDay as u32,
            st.wHour as u32,
            st.wMinute as u32,
            st.wSecond as u32,
        );
    }
}

#[cfg(not(windows))]
fn local_datetime(secs: i64) -> (i32, u32, u32, u32, u32, u32) {
    // Civil date conversion (UTC fallback)
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let h = (rem / 3600) as u32;
    let mi = ((rem % 3600) / 60) as u32;
    let s = (rem % 60) as u32;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m, d, h, mi, s)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InterfaceInfo {
    pub name: String,
    pub friendly: String,
    pub ip: String,
    pub cidr: String,
    pub mask: String,
    pub mac: String,
    pub broadcast: String,
    pub is_up: bool,
    pub host_count: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TlsCertInfo {
    pub subject_cn: String,
    pub issuer: String,
    #[serde(default)]
    pub sans: Vec<String>,
    #[serde(default)]
    pub not_before: String,
    #[serde(default)]
    pub not_after: String,
    pub days_left: i32,
    pub self_signed: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PortResult {
    pub port: u16,
    pub protocol: String,
    pub service: String,
    pub state: String,
    #[serde(default)]
    pub banner: String,
    #[serde(default)]
    pub http_title: String,
    #[serde(default)]
    pub http_code: u16,
    #[serde(default)]
    pub server: String,
    #[serde(default)]
    pub product: String,
    #[serde(default)]
    pub tls: Option<TlsCertInfo>,
    #[serde(default)]
    pub latency_ms: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Host {
    pub ip: String,
    pub ip_num: u32,
    pub alive: bool,
    #[serde(default)]
    pub discovery_via: String,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub netbios_name: String,
    #[serde(default)]
    pub mac: String,
    #[serde(default)]
    pub vendor: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub latency_ms: f64,
    #[serde(default)]
    pub ports: Vec<PortResult>,
    #[serde(default)]
    pub os_hint: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub first_seen: i64,
    #[serde(default)]
    pub last_seen: i64,
    #[serde(default)]
    pub diff_status: String, // "", "new", "offline", "changed"
    #[serde(default)]
    pub diff_summary: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostNote {
    pub key: String,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub mac: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub updated: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScanProfile {
    pub id: String,
    pub name: String,
    pub ports: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub enable_udp: bool,
    #[serde(default)]
    pub built_in: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ScanConfig {
    pub concurrency: usize,
    pub port_timeout_ms: u64,
    pub host_timeout_ms: u64,
    pub rate_limit_pps: u32,
    pub enable_arp: bool,
    pub enable_icmp: bool,
    pub enable_tcp_probe: bool,
    pub enable_rdns: bool,
    pub enable_netbios: bool,
    pub enable_banner: bool,
    pub enable_udp: bool,
    pub show_offline: bool,
    pub auto_save_history: bool,
    pub theme: String, // "system", "light", "dark"
    pub ssh_user: String,
    pub putty_path: String,
    pub wol_port: u16,
    pub last_target: String,
    pub last_exclude: String,
    pub last_profile_id: String,
    pub last_ports: String,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            concurrency: 256,
            port_timeout_ms: 450,
            host_timeout_ms: 600,
            rate_limit_pps: 0,
            enable_arp: true,
            enable_icmp: true,
            enable_tcp_probe: true,
            enable_rdns: true,
            enable_netbios: true,
            enable_banner: true,
            enable_udp: false,
            show_offline: false,
            auto_save_history: true,
            theme: "system".to_string(),
            ssh_user: "root".to_string(),
            putty_path: String::new(),
            wol_port: 9,
            last_target: String::new(),
            last_exclude: String::new(),
            last_profile_id: "top30".to_string(),
            last_ports: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScanPhase {
    #[default]
    Idle,
    Discovery,
    Ports,
    Banner,
    Paused,
    Done,
    Canceled,
}

impl ScanPhase {
    pub fn label(self) -> &'static str {
        match self {
            ScanPhase::Idle => "就绪",
            ScanPhase::Discovery => "正在发现存活主机…",
            ScanPhase::Ports => "正在扫描端口…",
            ScanPhase::Banner => "正在识别服务与证书…",
            ScanPhase::Paused => "已暂停",
            ScanPhase::Done => "扫描完成",
            ScanPhase::Canceled => "已取消",
        }
    }

    #[allow(dead_code)]
    pub fn is_active(self) -> bool {
        matches!(
            self,
            ScanPhase::Discovery | ScanPhase::Ports | ScanPhase::Banner | ScanPhase::Paused
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct ScanProgress {
    pub phase: ScanPhase,
    pub total_hosts: usize,
    pub scanned_hosts: usize,
    pub alive_hosts: usize,
    pub total_ports: usize,
    pub scanned_ports: usize,
    pub open_ports: usize,
    pub elapsed_ms: u64,
    pub message: String,
}

impl ScanProgress {
    pub fn fraction(&self) -> f32 {
        match self.phase {
            ScanPhase::Idle => 0.0,
            ScanPhase::Done => 1.0,
            ScanPhase::Discovery => {
                if self.total_hosts == 0 {
                    0.0
                } else {
                    (self.scanned_hosts as f32 / self.total_hosts as f32).clamp(0.0, 1.0) * 0.45
                }
            }
            ScanPhase::Ports => {
                if self.total_ports == 0 {
                    0.5
                } else {
                    0.45 + (self.scanned_ports as f32 / self.total_ports as f32).clamp(0.0, 1.0)
                        * 0.40
                }
            }
            ScanPhase::Banner => 0.90,
            ScanPhase::Paused | ScanPhase::Canceled => {
                if self.total_ports > 0 {
                    (0.45 + (self.scanned_ports as f32 / self.total_ports as f32) * 0.40)
                        .clamp(0.0, 0.95)
                } else if self.total_hosts > 0 {
                    (self.scanned_hosts as f32 / self.total_hosts as f32 * 0.45).clamp(0.0, 0.95)
                } else {
                    0.0
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScanSnapshot {
    pub id: String,
    pub name: String,
    pub target: String,
    #[serde(default)]
    pub exclude: String,
    #[serde(default)]
    pub ports_spec: String,
    pub started_at: i64,
    pub finished_at: i64,
    pub duration_ms: u64,
    pub total_hosts: usize,
    pub alive_hosts: usize,
    pub open_ports: usize,
    #[serde(default)]
    pub hosts: Vec<Host>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostChange {
    pub ip: String,
    #[serde(default)]
    pub mac: String,
    #[serde(default)]
    pub hostname: String,
    pub kind: String, // "new", "offline", "changed"
    #[serde(default)]
    pub added_ports: Vec<u16>,
    #[serde(default)]
    pub removed_ports: Vec<u16>,
    pub details: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScanDiff {
    pub baseline_id: String,
    pub baseline_name: String,
    pub current_id: String,
    pub current_name: String,
    pub new_count: usize,
    pub offline_count: usize,
    pub changed_count: usize,
    pub changes: Vec<HostChange>,
}

#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct PingSample {
    pub seq: usize,
    pub ok: bool,
    pub latency_ms: f64,
    pub err: String,
}

#[derive(Debug, Clone, Default)]
pub struct PingStats {
    pub target: String,
    pub running: bool,
    pub sent: usize,
    pub received: usize,
    pub loss_pct: f64,
    pub min_ms: f64,
    pub avg_ms: f64,
    pub max_ms: f64,
    pub jitter_ms: f64,
    pub samples: Vec<PingSample>,
}
