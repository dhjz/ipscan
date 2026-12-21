use crate::actions;
use crate::export;
use crate::model::{
    Host, HostNote, InterfaceInfo, PingStats, ScanConfig, ScanDiff, ScanPhase, ScanProfile,
    ScanProgress, ScanSnapshot, format_timestamp, now_unix_secs,
};
use crate::network;
use crate::probe;
use crate::scanner::{Engine, PingMonitor, ScanEvent};
use crate::store::{self, Store};
use crate::theme::Palette;
use crate::views;
use cpui::{App, AppControl, Appearance, Sort, SortDirection, Tone, Ui, Waker, Window};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Scan,
    History,
    Tools,
    Profiles,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    All,
    Online,
    WithPorts,
    Favorite,
    Changed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn from_str(s: &str) -> Self {
        match s {
            "light" => ThemeMode::Light,
            "dark" => ThemeMode::Dark,
            _ => ThemeMode::System,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }
    pub fn to_appearance(self) -> Appearance {
        match self {
            ThemeMode::System => Appearance::System,
            ThemeMode::Light => Appearance::Light,
            ThemeMode::Dark => Appearance::Dark,
        }
    }
}

pub struct IpScanApp {
    pub store: Store,
    pub cfg: ScanConfig,
    pub theme_mode: ThemeMode,
    pub appearance_dirty: bool,

    pub ifaces: Vec<InterfaceInfo>,
    pub profiles: Vec<ScanProfile>,
    pub notes: HashMap<String, HostNote>,
    pub quick_ports: HashMap<String, String>,
    pub history: Vec<ScanSnapshot>,

    pub engine: Engine,
    pub ping_mon: PingMonitor,
    pub scan_tx: Sender<ScanEvent>,
    pub scan_rx: Receiver<ScanEvent>,
    pub ping_tx: Sender<PingStats>,
    pub ping_rx: Receiver<PingStats>,

    // Navigation & Layout
    pub page: Page,
    pub detail_width: f32,
    pub detail_open: bool,
    pub show_exclude: bool,

    // Scan inputs
    pub selected_iface_cidr: String,
    pub target_input: String,
    pub exclude_input: String,
    pub selected_profile_id: String,
    pub custom_ports: String,
    pub search_query: String,
    pub filter_mode: FilterMode,

    // Scan runtime & host lists
    pub progress: ScanProgress,
    pub hosts_by_ip: HashMap<String, Host>,
    pub all_hosts: Vec<Host>,
    pub filtered: Vec<Host>,
    pub selected_row: Option<usize>,
    pub selected_ip: String,
    pub table_sort: Option<Sort>,
    pub table_col_widths: Vec<f32>,
    pub scan_started_secs: i64,
    pub status_msg: String,
    pub rescanning_ip: String,

    // Note editor synced to selected host
    pub note_edit_ip: String,
    pub note_draft: String,
    pub tag_draft: String,
    pub fav_draft: bool,

    // Ping & Tools state
    pub ping_stats: PingStats,
    pub tool_ping_ip: String,
    pub tool_wol_mac: String,
    pub tool_wol_bc: String,
    pub tool_wol_port: String,
    pub tool_msg: String,

    // History & diff state
    pub diff_base_id: String,
    pub diff_curr_id: String,
    pub current_diff: Option<ScanDiff>,

    // Profile editor
    pub new_prof_name: String,
    pub new_prof_ports: String,
    pub new_prof_desc: String,
    pub new_prof_udp: bool,

    // Settings number inputs
    pub set_concurrency: u32,
    pub set_port_timeout: u32,
    pub set_host_timeout: u32,
    pub set_rate_limit: u32,
    pub set_wol_port: String,

    // Quick-action port modal
    pub port_modal_open_req: bool,
    pub port_modal_close_req: bool,
    pub port_modal_kind: String, // "http", "ssh", "telnet"
    pub port_modal_title: String,
    pub port_modal_ip: String,
    pub port_modal_value: String,
    pub port_modal_user: String,
    pub port_modal_default: u16,

    // Delete snapshot confirmation modal
    pub del_snap_open_req: bool,
    pub pending_del_snap_id: Option<String>,
    pub pending_del_snap_label: String,

    // Single-host port scan modal (one-off, not persisted)
    pub port_scan_open_req: bool,
    pub port_scan_close_req: bool,
    pub port_scan_ip: String,
    pub port_scan_profile: String,
    pub port_scan_custom_ports: String,
    pub port_scan_threads: String,
    pub rescan_cancel: Option<Arc<AtomicBool>>,
    pub rescan_canceled: bool,

    // Pending UI actions
    pub pending_toasts: Vec<(String, Tone)>,
    pub pending_copy: Option<String>,

    // Tray & Single-instance lifecycle
    pub allow_quit: bool,
    pub hide_requested: bool,
    #[cfg(windows)]
    pub tray_handle: Option<crate::win::TrayHandle>,
    #[cfg(windows)]
    pub tray_rx: Option<Receiver<crate::win::TrayEvent>>,
}

impl IpScanApp {
    pub fn new() -> Self {
        let store = Store::new(None);
        let cfg = store.load_config();
        let theme_mode = ThemeMode::from_str(&cfg.theme);
        let profiles = store.load_profiles();
        let notes = store.load_notes();
        let quick_ports = store.load_quick_ports();
        let history = store.list_snapshots();
        let ifaces = network::list_interfaces();
        let (scan_tx, scan_rx) = mpsc::channel();
        let (ping_tx, ping_rx) = mpsc::channel();

        let selected_iface_cidr = ifaces.first().map(|i| i.cidr.clone()).unwrap_or_default();
        let target_input = if !cfg.last_target.is_empty() {
            cfg.last_target.clone()
        } else {
            selected_iface_cidr.clone()
        };
        let tool_wol_bc = ifaces
            .first()
            .map(|i| i.broadcast.clone())
            .unwrap_or_else(|| "255.255.255.255".into());
        let selected_profile_id = if !cfg.last_profile_id.is_empty()
            && profiles.iter().any(|p| p.id == cfg.last_profile_id)
        {
            cfg.last_profile_id.clone()
        } else {
            "top30".into()
        };
        let diff_curr_id = history.first().map(|s| s.id.clone()).unwrap_or_default();
        let diff_base_id = history
            .get(1)
            .or_else(|| history.first())
            .map(|s| s.id.clone())
            .unwrap_or_default();

        let mut app = Self {
            store,
            set_concurrency: cfg.concurrency as u32,
            set_port_timeout: cfg.port_timeout_ms as u32,
            set_host_timeout: cfg.host_timeout_ms as u32,
            set_rate_limit: cfg.rate_limit_pps,
            set_wol_port: cfg.wol_port.to_string(),
            exclude_input: cfg.last_exclude.clone(),
            custom_ports: cfg.last_ports.clone(),
            tool_wol_port: cfg.wol_port.to_string(),
            cfg,
            theme_mode,
            appearance_dirty: false,
            ifaces,
            profiles,
            notes,
            quick_ports,
            history,
            engine: Engine::new(),
            ping_mon: PingMonitor::new(),
            scan_tx,
            scan_rx,
            ping_tx,
            ping_rx,
            page: Page::Scan,
            detail_width: 328.0,
            detail_open: false,
            show_exclude: false,
            selected_iface_cidr,
            target_input,
            selected_profile_id,
            search_query: String::new(),
            filter_mode: FilterMode::All,
            progress: ScanProgress::default(),
            hosts_by_ip: HashMap::new(),
            all_hosts: Vec::new(),
            filtered: Vec::new(),
            selected_row: None,
            selected_ip: String::new(),
            table_sort: Some(Sort::ascending(1)), // IP ascending
            table_col_widths: vec![64.0, 122.0, 108.0, 122.0, 96.0, 62.0, 150.0, 64.0],
            scan_started_secs: 0,
            status_msg: "就绪 · 选择网段后点击「开始扫描」".into(),
            rescanning_ip: String::new(),
            note_edit_ip: String::new(),
            note_draft: String::new(),
            tag_draft: String::new(),
            fav_draft: false,
            ping_stats: PingStats::default(),
            tool_ping_ip: String::new(),
            tool_wol_mac: String::new(),
            tool_wol_bc,
            tool_msg: String::new(),
            diff_base_id,
            diff_curr_id,
            current_diff: None,
            new_prof_name: String::new(),
            new_prof_ports: String::new(),
            new_prof_desc: String::new(),
            new_prof_udp: false,
            port_modal_open_req: false,
            port_modal_close_req: false,
            port_modal_kind: String::new(),
            port_modal_title: String::new(),
            port_modal_ip: String::new(),
            port_modal_value: String::new(),
            port_modal_user: String::new(),
            port_modal_default: 80,
            del_snap_open_req: false,
            pending_del_snap_id: None,
            pending_del_snap_label: String::new(),
            port_scan_open_req: false,
            port_scan_close_req: false,
            port_scan_ip: String::new(),
            port_scan_profile: "top30".into(),
            port_scan_custom_ports: String::new(),
            port_scan_threads: "256".into(),
            rescan_cancel: None,
            rescan_canceled: false,
            pending_toasts: Vec::new(),
            pending_copy: None,
            allow_quit: false,
            hide_requested: false,
            #[cfg(windows)]
            tray_handle: None,
            #[cfg(windows)]
            tray_rx: None,
        };
        app.recompute_filtered();
        app
    }

    pub fn toast(&mut self, msg: impl Into<String>, tone: Tone) {
        self.pending_toasts.push((msg.into(), tone));
    }

    pub fn copy(&mut self, text: impl Into<String>, toast_msg: impl Into<String>) {
        self.pending_copy = Some(text.into());
        self.toast(toast_msg, Tone::Success);
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
        self.cfg.theme = mode.as_str().to_string();
        self.appearance_dirty = true;
        let _ = self.store.save_config(&self.cfg);
    }

    pub fn refresh_interfaces(&mut self) {
        self.ifaces = network::list_interfaces();
        if self.selected_iface_cidr.is_empty() {
            if let Some(first) = self.ifaces.first() {
                self.selected_iface_cidr = first.cidr.clone();
                if self.target_input.is_empty() {
                    self.target_input = first.cidr.clone();
                }
            }
        }
        self.toast("已刷新本机网络接口", Tone::Neutral);
    }

    pub fn select_interface(&mut self, cidr: &str) {
        self.selected_iface_cidr = cidr.to_string();
        self.target_input = cidr.to_string();
        if let Some(inf) = self.ifaces.iter().find(|i| i.cidr == cidr) {
            self.tool_wol_bc = inf.broadcast.clone();
        }
    }

    pub fn effective_ports_spec(&self) -> String {
        let custom = self.custom_ports.trim();
        if !custom.is_empty() {
            return custom.to_string();
        }
        self.profiles
            .iter()
            .find(|p| p.id == self.selected_profile_id)
            .map(|p| p.ports.clone())
            .unwrap_or_default()
    }

    pub fn apply_profile(&mut self, id: &str) {
        self.selected_profile_id = id.to_string();
        self.custom_ports.clear();
        if let Some(p) = self.profiles.iter().find(|p| p.id == id) {
            self.cfg.last_profile_id = p.id.clone();
            self.cfg.enable_udp = p.enable_udp;
        }
        let _ = self.store.save_config(&self.cfg);
    }

    pub fn start_scan(&mut self, waker: Waker) {
        let ips = match network::parse_targets(&self.target_input, &self.exclude_input) {
            Ok(v) => v,
            Err(e) => {
                self.toast(e.clone(), Tone::Danger);
                self.status_msg = e;
                return;
            }
        };
        let ports_spec = self.effective_ports_spec();
        let ports = match probe::parse_ports(&ports_spec) {
            Ok(v) => v,
            Err(e) => {
                self.toast(e.clone(), Tone::Danger);
                self.status_msg = e;
                return;
            }
        };

        self.cfg.last_target = self.target_input.clone();
        self.cfg.last_exclude = self.exclude_input.clone();
        self.cfg.last_profile_id = self.selected_profile_id.clone();
        self.cfg.last_ports = self.custom_ports.clone();
        let _ = self.store.save_config(&self.cfg);

        self.hosts_by_ip.clear();
        self.all_hosts.clear();
        self.filtered.clear();
        self.selected_row = None;
        self.selected_ip.clear();
        self.detail_open = false;
        self.scan_started_secs = now_unix_secs();
        self.progress = ScanProgress {
            phase: ScanPhase::Discovery,
            total_hosts: ips.len(),
            total_ports: 0,
            message: format!("准备扫描 {} 个目标…", ips.len()),
            ..Default::default()
        };
        self.status_msg = self.progress.message.clone();
        self.page = Page::Scan;

        self.engine.start(
            ips,
            ports,
            self.cfg.clone(),
            self.ifaces.clone(),
            self.scan_tx.clone(),
            waker,
        );
    }

    pub fn toggle_pause(&mut self) {
        if !self.engine.is_running() {
            return;
        }
        if self.engine.is_paused() {
            self.engine.resume();
            self.progress.phase = ScanPhase::Ports;
            self.status_msg = "扫描已继续".into();
        } else {
            self.engine.pause();
            self.progress.phase = ScanPhase::Paused;
            self.status_msg = "扫描已暂停".into();
        }
    }

    pub fn stop_scan(&mut self) {
        if self.engine.is_running() {
            self.engine.cancel();
            self.status_msg = "正在停止扫描…".into();
        }
    }

    pub fn stop_rescan(&mut self) {
        if let Some(flag) = &self.rescan_cancel {
            flag.store(true, Ordering::Relaxed);
            self.rescan_canceled = true;
            self.status_msg = format!("正在停止扫描 {} …", self.rescanning_ip);
        }
    }

    pub fn rescan_host(&mut self, ip: &str, waker: Waker) {
        let spec = self.effective_ports_spec();
        let ports = probe::parse_ports(&spec).unwrap_or_default();
        let threads = self.cfg.concurrency.clamp(1, 1024);
        let cancel = Arc::new(AtomicBool::new(false));
        self.rescan_cancel = Some(Arc::clone(&cancel));
        self.rescan_canceled = false;
        self.rescanning_ip = ip.to_string();
        self.status_msg = format!("正在复扫 {ip} …");
        Engine::rescan_single(
            ip.to_string(),
            ports,
            threads,
            self.cfg.clone(),
            self.ifaces.clone(),
            cancel,
            self.scan_tx.clone(),
            waker,
        );
    }

    pub fn open_port_scan_modal(&mut self, ip: &str) {
        self.port_scan_ip = ip.to_string();
        if self.port_scan_profile.is_empty() {
            self.port_scan_profile = if !self.selected_profile_id.is_empty() {
                self.selected_profile_id.clone()
            } else {
                "top30".into()
            };
        }
        if self.port_scan_threads.trim().is_empty() {
            self.port_scan_threads = "256".into();
        }
        self.port_scan_open_req = true;
    }

    pub fn submit_port_scan_modal(&mut self, waker: Waker) {
        let spec = if self.port_scan_profile == "__custom__" {
            self.port_scan_custom_ports.trim().to_string()
        } else {
            self.profiles
                .iter()
                .find(|p| p.id == self.port_scan_profile)
                .map(|p| p.ports.clone())
                .unwrap_or_default()
        };
        let ports = match probe::parse_ports(&spec) {
            Ok(list) if !list.is_empty() => list,
            Ok(_) => {
                self.toast("请输入有效的端口范围（例如 22,80,8000-8080）", Tone::Warning);
                return;
            }
            Err(e) => {
                self.toast(format!("端口格式错误: {e}"), Tone::Warning);
                return;
            }
        };
        let threads: usize = match self.port_scan_threads.trim().parse::<usize>() {
            Ok(n) if (1..=1024).contains(&n) => n,
            _ => {
                self.toast("线程数请输入 1-1024 之间的整数", Tone::Warning);
                return;
            }
        };
        let ip = self.port_scan_ip.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        self.rescan_cancel = Some(Arc::clone(&cancel));
        self.rescan_canceled = false;
        self.port_scan_close_req = true;
        self.rescanning_ip = ip.clone();
        self.status_msg = format!(
            "正在扫描 {ip} 端口（{} 个端口，{threads} 线程）…",
            ports.len()
        );
        Engine::rescan_single(
            ip,
            ports,
            threads,
            self.cfg.clone(),
            self.ifaces.clone(),
            cancel,
            self.scan_tx.clone(),
            waker,
        );
    }

    fn drain_events(&mut self) {
        let mut hosts_dirty = false;
        while let Ok(ev) = self.scan_rx.try_recv() {
            match ev {
                ScanEvent::Progress(p) => {
                    if !p.message.is_empty() {
                        self.status_msg = p.message.clone();
                    }
                    self.progress = p;
                }
                ScanEvent::Host(mut h) => {
                    self.attach_note(&mut h);
                    self.hosts_by_ip.insert(h.ip.clone(), h);
                    hosts_dirty = true;
                }
                ScanEvent::Done {
                    hosts,
                    canceled,
                    elapsed_ms,
                } => {
                    self.hosts_by_ip.clear();
                    for mut h in hosts {
                        if h.alive || self.cfg.show_offline {
                            self.attach_note(&mut h);
                            self.hosts_by_ip.insert(h.ip.clone(), h);
                        }
                    }
                    hosts_dirty = true;
                    self.recompute_filtered();
                    if !canceled && self.cfg.auto_save_history && !self.all_hosts.is_empty() {
                        self.auto_save_snapshot_and_diff(elapsed_ms);
                    }
                    let alive = self.all_hosts.iter().filter(|h| h.alive).count();
                    let open_p: usize = self.all_hosts.iter().map(|h| h.ports.len()).sum();
                    if canceled {
                        self.status_msg = format!(
                            "扫描已取消 · 已发现 {alive} 台在线 / {open_p} 个端口（{:.1}s）",
                            elapsed_ms as f64 / 1000.0
                        );
                        self.toast("扫描已取消", Tone::Warning);
                    } else {
                        self.status_msg = format!(
                            "扫描完成 · {alive} 台在线 / {open_p} 个开放端口（{:.1}s）",
                            elapsed_ms as f64 / 1000.0
                        );
                        self.toast(
                            format!("扫描完成：{alive} 台在线，{open_p} 个端口"),
                            Tone::Success,
                        );
                    }
                }
                ScanEvent::RescanDone(mut h) => {
                    self.rescanning_ip.clear();
                    self.rescan_cancel = None;
                    let canceled = std::mem::take(&mut self.rescan_canceled);
                    self.attach_note(&mut h);
                    let ip = h.ip.clone();
                    let alive = h.alive;
                    let pc = h.ports.len();
                    self.hosts_by_ip.insert(ip.clone(), h);
                    hosts_dirty = true;
                    if canceled {
                        self.status_msg = format!("已停止扫描 {ip}（已发现 {pc} 个开放端口）");
                        self.toast(self.status_msg.clone(), Tone::Warning);
                    } else {
                        self.status_msg = format!(
                            "复扫完成：{ip}（{}，{pc} 个开放端口）",
                            if alive { "在线" } else { "离线" }
                        );
                        self.toast(self.status_msg.clone(), Tone::Success);
                    }
                }
            }
        }
        if hosts_dirty {
            self.recompute_filtered();
        }
        while let Ok(ps) = self.ping_rx.try_recv() {
            self.ping_stats = ps;
        }
    }

    fn attach_note(&self, h: &mut Host) {
        let key_mac = if !h.mac.is_empty() {
            Some(store::note_key(&h.ip, &h.mac))
        } else {
            None
        };
        let key_ip = store::note_key(&h.ip, "");
        let found = key_mac
            .as_deref()
            .and_then(|k| self.notes.get(k))
            .or_else(|| self.notes.get(&key_ip));
        if let Some(n) = found {
            h.note = n.note.clone();
            h.tag = n.tag.clone();
            h.favorite = n.favorite;
        }
    }

    pub fn recompute_filtered(&mut self) {
        self.all_hosts = self.hosts_by_ip.values().cloned().collect();
        let q = self.search_query.trim().to_ascii_lowercase();
        let mut out: Vec<Host> = self
            .all_hosts
            .iter()
            .filter(|h| match self.filter_mode {
                FilterMode::All => true,
                FilterMode::Online => h.alive,
                FilterMode::WithPorts => !h.ports.is_empty(),
                FilterMode::Favorite => h.favorite,
                FilterMode::Changed => !h.diff_status.is_empty(),
            })
            .filter(|h| {
                if q.is_empty() {
                    return true;
                }
                if h.ip.to_ascii_lowercase().contains(&q)
                    || h.hostname.to_ascii_lowercase().contains(&q)
                    || h.mac.to_ascii_lowercase().contains(&q)
                    || h.vendor.to_ascii_lowercase().contains(&q)
                    || h.category.to_ascii_lowercase().contains(&q)
                    || h.note.to_ascii_lowercase().contains(&q)
                    || h.tag.to_ascii_lowercase().contains(&q)
                {
                    return true;
                }
                h.ports.iter().any(|p| {
                    p.port.to_string().contains(&q)
                        || p.service.to_ascii_lowercase().contains(&q)
                        || p.banner.to_ascii_lowercase().contains(&q)
                })
            })
            .cloned()
            .collect();

        if let Some(sort) = self.table_sort {
            out.sort_by(|a, b| {
                let ord = match sort.column {
                    0 => a.alive.cmp(&b.alive).then_with(|| a.ip_num.cmp(&b.ip_num)),
                    1 => a.ip_num.cmp(&b.ip_num),
                    2 => a.hostname.to_lowercase().cmp(&b.hostname.to_lowercase()),
                    3 => a.mac.cmp(&b.mac),
                    4 => a.vendor.to_lowercase().cmp(&b.vendor.to_lowercase()),
                    5 => a
                        .latency_ms
                        .partial_cmp(&b.latency_ms)
                        .unwrap_or(std::cmp::Ordering::Equal),
                    6 => a.ports.len().cmp(&b.ports.len()),
                    7 => a.note.cmp(&b.note),
                    _ => a.ip_num.cmp(&b.ip_num),
                };
                match sort.direction {
                    SortDirection::Ascending => ord,
                    SortDirection::Descending => ord.reverse(),
                }
            });
        } else {
            out.sort_by_key(|h| h.ip_num);
        }

        self.filtered = out;
        if !self.selected_ip.is_empty() {
            self.selected_row = self.filtered.iter().position(|h| h.ip == self.selected_ip);
        } else {
            self.selected_row = None;
        }
    }

    pub fn select_host_by_ip(&mut self, ip: &str, open_detail: bool) {
        self.selected_ip = ip.to_string();
        self.selected_row = self.filtered.iter().position(|h| h.ip == ip);
        if open_detail {
            self.detail_open = true;
        }
        if self.note_edit_ip != ip {
            self.note_edit_ip = ip.to_string();
            if let Some(h) = self.hosts_by_ip.get(ip) {
                self.note_draft = h.note.clone();
                self.tag_draft = h.tag.clone();
                self.fav_draft = h.favorite;
                self.tool_ping_ip = h.ip.clone();
                if !h.mac.is_empty() {
                    self.tool_wol_mac = h.mac.clone();
                    self.tool_wol_bc = network::broadcast_for_ip(&h.ip, &self.ifaces);
                }
            }
        }
    }

    pub fn selected_host(&self) -> Option<&Host> {
        if self.selected_ip.is_empty() {
            return None;
        }
        self.hosts_by_ip.get(&self.selected_ip)
    }

    pub fn save_host_note(&mut self) {
        let Some(h) = self.hosts_by_ip.get(&self.selected_ip).cloned() else {
            return;
        };
        let key = store::note_key(&h.ip, &h.mac);
        let entry = HostNote {
            key: key.clone(),
            ip: h.ip.clone(),
            mac: h.mac.clone(),
            note: self.note_draft.trim().to_string(),
            tag: self.tag_draft.trim().to_string(),
            favorite: self.fav_draft,
            updated: now_unix_secs(),
        };
        self.notes.insert(key, entry.clone());
        let _ = self.store.save_notes(&self.notes);
        if let Some(hm) = self.hosts_by_ip.get_mut(&h.ip) {
            hm.note = entry.note;
            hm.tag = entry.tag;
            hm.favorite = entry.favorite;
        }
        self.recompute_filtered();
        self.toast(format!("已保存 {} 的备注与标签", h.ip), Tone::Success);
    }

    pub fn toggle_host_favorite(&mut self, ip: &str) {
        let Some(h) = self.hosts_by_ip.get(ip).cloned() else {
            return;
        };
        let new_fav = !h.favorite;
        let key = store::note_key(&h.ip, &h.mac);
        let entry = HostNote {
            key: key.clone(),
            ip: h.ip.clone(),
            mac: h.mac.clone(),
            note: h.note.clone(),
            tag: h.tag.clone(),
            favorite: new_fav,
            updated: now_unix_secs(),
        };
        self.notes.insert(key, entry);
        let _ = self.store.save_notes(&self.notes);
        if let Some(hm) = self.hosts_by_ip.get_mut(ip) {
            hm.favorite = new_fav;
        }
        if self.note_edit_ip == ip {
            self.fav_draft = new_fav;
        }
        self.recompute_filtered();
        self.toast(
            if new_fav { "已加入收藏" } else { "已取消收藏" },
            Tone::Neutral,
        );
    }

    fn auto_save_snapshot_and_diff(&mut self, elapsed_ms: u64) {
        let prev_meta = self.history.first().cloned();
        let finished = now_unix_secs();
        let alive_hosts = self.all_hosts.iter().filter(|h| h.alive).count();
        let open_ports: usize = self.all_hosts.iter().map(|h| h.ports.len()).sum();
        let snap = ScanSnapshot {
            id: String::new(),
            name: format!("{} · {}", format_timestamp(finished, "short"), self.target_input),
            target: self.target_input.clone(),
            exclude: self.exclude_input.clone(),
            ports_spec: self.effective_ports_spec(),
            started_at: self.scan_started_secs,
            finished_at: finished,
            duration_ms: elapsed_ms,
            total_hosts: self.all_hosts.len(),
            alive_hosts,
            open_ports,
            hosts: self.all_hosts.clone(),
        };
        if let Ok(saved) = self.store.save_snapshot(snap.clone()) {
            // Diff against previous snapshot on same target if available
            if let Some(pm) = prev_meta {
                if pm.target == saved.target {
                    if let Ok(prev_full) = self.store.load_snapshot(&pm.id) {
                        let diff = store::diff_snapshots(&prev_full, &saved);
                        for ch in &diff.changes {
                            if let Some(h) = self.hosts_by_ip.get_mut(&ch.ip) {
                                h.diff_status = ch.kind.clone();
                                h.diff_summary = ch.details.clone();
                            }
                        }
                        self.current_diff = Some(diff);
                        self.diff_base_id = pm.id;
                        self.diff_curr_id = saved.id.clone();
                        self.recompute_filtered();
                    }
                }
            }
            self.history = self.store.list_snapshots();
        }
    }

    pub fn save_current_snapshot_manual(&mut self) {
        if self.all_hosts.is_empty() {
            self.toast("当前没有可保存的扫描结果", Tone::Warning);
            return;
        }
        let finished = now_unix_secs();
        let alive_hosts = self.all_hosts.iter().filter(|h| h.alive).count();
        let open_ports: usize = self.all_hosts.iter().map(|h| h.ports.len()).sum();
        let snap = ScanSnapshot {
            id: String::new(),
            name: format!("{} · {}", format_timestamp(finished, "short"), self.target_input),
            target: self.target_input.clone(),
            exclude: self.exclude_input.clone(),
            ports_spec: self.effective_ports_spec(),
            started_at: if self.scan_started_secs > 0 {
                self.scan_started_secs
            } else {
                finished
            },
            finished_at: finished,
            duration_ms: self.progress.elapsed_ms,
            total_hosts: self.all_hosts.len(),
            alive_hosts,
            open_ports,
            hosts: self.all_hosts.clone(),
        };
        match self.store.save_snapshot(snap) {
            Ok(s) => {
                self.history = self.store.list_snapshots();
                self.toast(format!("已保存快照: {}", s.name), Tone::Success);
            }
            Err(e) => self.toast(format!("保存快照失败: {e}"), Tone::Danger),
        }
    }

    pub fn load_snapshot(&mut self, id: &str) {
        match self.store.load_snapshot(id) {
            Ok(snap) => {
                self.hosts_by_ip.clear();
                for mut h in snap.hosts {
                    self.attach_note(&mut h);
                    self.hosts_by_ip.insert(h.ip.clone(), h);
                }
                self.target_input = snap.target.clone();
                self.exclude_input = snap.exclude.clone();
                self.selected_row = None;
                self.selected_ip.clear();
                self.detail_open = false;
                self.recompute_filtered();
                self.page = Page::Scan;
                self.status_msg = format!("已加载历史快照：{}", snap.name);
                self.toast(self.status_msg.clone(), Tone::Success);
            }
            Err(e) => self.toast(format!("载入快照失败: {e}"), Tone::Danger),
        }
    }

    pub fn compute_diff(&mut self) {
        if self.diff_base_id.is_empty() || self.diff_curr_id.is_empty() {
            return;
        }
        let Ok(base) = self.store.load_snapshot(&self.diff_base_id) else {
            self.toast("加载基线快照失败", Tone::Danger);
            return;
        };
        let Ok(curr) = self.store.load_snapshot(&self.diff_curr_id) else {
            self.toast("加载对比快照失败", Tone::Danger);
            return;
        };
        self.current_diff = Some(store::diff_snapshots(&base, &curr));
    }

    pub fn add_custom_profile(&mut self) {
        let name = self.new_prof_name.trim().to_string();
        let ports = self.new_prof_ports.trim().to_string();
        if name.is_empty() || ports.is_empty() {
            self.toast("请填写预设名称和端口列表", Tone::Warning);
            return;
        }
        if let Err(e) = probe::parse_ports(&ports) {
            self.toast(e, Tone::Danger);
            return;
        }
        let id = format!("custom_{}", crate::model::now_unix_ms());
        self.profiles.push(ScanProfile {
            id,
            name: name.clone(),
            ports,
            description: self.new_prof_desc.trim().to_string(),
            enable_udp: self.new_prof_udp,
            built_in: false,
        });
        let _ = self.store.save_custom_profiles(&self.profiles);
        self.new_prof_name.clear();
        self.new_prof_ports.clear();
        self.new_prof_desc.clear();
        self.new_prof_udp = false;
        self.toast(format!("已添加端口预设：{name}"), Tone::Success);
    }

    pub fn delete_custom_profile(&mut self, id: &str) {
        self.profiles.retain(|p| p.built_in || p.id != id);
        let _ = self.store.save_custom_profiles(&self.profiles);
        if self.selected_profile_id == id {
            self.selected_profile_id = "top30".into();
        }
        self.toast("已删除自定义端口预设", Tone::Neutral);
    }

    pub fn open_port_modal(&mut self, kind: &str, ip: &str) {
        self.port_modal_kind = kind.to_string();
        self.port_modal_ip = ip.to_string();
        match kind {
            "http" => {
                self.port_modal_title = format!("HTTP 自定义端口 · {ip}");
                self.port_modal_default = 80;
                self.port_modal_value = self
                    .quick_ports
                    .get(&format!("{ip}_http_duankou"))
                    .cloned()
                    .unwrap_or_else(|| "8080".into());
            }
            "ssh" => {
                self.port_modal_title = format!("SSH 自定义端口 · {ip}");
                self.port_modal_default = 22;
                self.port_modal_value = self
                    .quick_ports
                    .get(&format!("{ip}_ssh_duankou"))
                    .cloned()
                    .unwrap_or_else(|| "22".into());
                self.port_modal_user = self
                    .quick_ports
                    .get(&format!("{ip}_ssh_user"))
                    .cloned()
                    .unwrap_or_else(|| self.cfg.ssh_user.clone());
            }
            "wol" => {
                self.port_modal_title = format!("WOL 唤醒端口 · {ip}");
                self.port_modal_default = 9;
                self.port_modal_value = self
                    .quick_ports
                    .get(&format!("{ip}_wol_duankou"))
                    .cloned()
                    .unwrap_or_else(|| "9".into());
            }
            _ => {
                self.port_modal_title = format!("Telnet 自定义端口 · {ip}");
                self.port_modal_default = 23;
                self.port_modal_value = self
                    .quick_ports
                    .get(&format!("{ip}_telnet_duankou"))
                    .cloned()
                    .unwrap_or_else(|| "23".into());
            }
        }
        self.port_modal_open_req = true;
    }

    pub fn submit_port_modal(&mut self) {
        let port: u16 = match self.port_modal_value.trim().parse() {
            Ok(p) if p >= 1 => p,
            _ => {
                self.toast("请输入有效的端口号 (1–65535)", Tone::Warning);
                return;
            }
        };
        let ip = self.port_modal_ip.clone();
        match self.port_modal_kind.as_str() {
            "http" => {
                self.quick_ports
                    .insert(format!("{ip}_http_duankou"), port.to_string());
                let _ = self.store.save_quick_ports(&self.quick_ports);
                let _ = actions::open_url(&format!("http://{ip}:{port}"));
                self.toast(format!("已打开 http://{ip}:{port}"), Tone::Success);
            }
            "ssh" => {
                let user = if self.port_modal_user.trim().is_empty() {
                    self.cfg.ssh_user.clone()
                } else {
                    self.port_modal_user.trim().to_string()
                };
                self.quick_ports
                    .insert(format!("{ip}_ssh_duankou"), port.to_string());
                self.quick_ports
                    .insert(format!("{ip}_ssh_user"), user.clone());
                let _ = self.store.save_quick_ports(&self.quick_ports);
                if let Err(e) = actions::launch_ssh(&ip, port, &user, &self.cfg.putty_path) {
                    self.toast(format!("启动 SSH 失败: {e}"), Tone::Danger);
                } else {
                    self.toast(format!("已发起 SSH {user}@{ip}:{port}"), Tone::Success);
                }
            }
            "wol" => {
                self.quick_ports
                    .insert(format!("{ip}_wol_duankou"), port.to_string());
                let _ = self.store.save_quick_ports(&self.quick_ports);
                let mac = self
                    .hosts_by_ip
                    .get(&ip)
                    .map(|h| h.mac.clone())
                    .unwrap_or_default();
                if mac.is_empty() {
                    self.toast("该主机没有可用的 MAC 地址", Tone::Warning);
                } else {
                    let bc = network::broadcast_for_ip(&ip, &self.ifaces);
                    match actions::send_wol(&mac, &bc, port) {
                        Ok(()) => {
                            self.toast(format!("已发送 WOL → {mac}（端口 {port}）"), Tone::Success)
                        }
                        Err(e) => self.toast(e, Tone::Danger),
                    }
                }
            }
            _ => {
                self.quick_ports
                    .insert(format!("{ip}_telnet_duankou"), port.to_string());
                let _ = self.store.save_quick_ports(&self.quick_ports);
                if let Err(e) = actions::launch_telnet(&ip, port) {
                    self.toast(format!("启动 Telnet 失败: {e}"), Tone::Danger);
                } else {
                    self.toast(format!("已发起 Telnet {ip}:{port}"), Tone::Success);
                }
            }
        }
        self.port_modal_close_req = true;
    }

    pub fn export_report(&mut self, fmt: &str) {
        if self.filtered.is_empty() {
            self.toast("当前没有可导出的主机记录", Tone::Warning);
            return;
        }
        let stamp = format_timestamp(now_unix_secs(), "id");
        let (default_name, label, ext) = match fmt {
            "csv" => (format!("ipscan_{stamp}.csv"), "CSV 表格", "csv"),
            "json" => (format!("ipscan_{stamp}.json"), "JSON 数据", "json"),
            _ => (format!("ipscan_{stamp}.html"), "HTML 报告", "html"),
        };
        let Some(path_s) = actions::pick_save_path(&default_name, label, ext) else {
            return;
        };
        let path = Path::new(&path_s);
        let res = match fmt {
            "csv" => export::to_csv(path, &self.filtered),
            "json" => export::to_json(
                path,
                &self.target_input,
                &self.effective_ports_spec(),
                &self.filtered,
            ),
            _ => export::to_html(
                path,
                "IPScan 局域网扫描报告",
                &self.target_input,
                &self.effective_ports_spec(),
                &self.filtered,
            ),
        };
        match res {
            Ok(()) => self.toast(format!("已导出至 {path_s}"), Tone::Success),
            Err(e) => self.toast(format!("导出失败: {e}"), Tone::Danger),
        }
    }

    pub fn save_settings(&mut self) {
        self.cfg.concurrency = self.set_concurrency.clamp(8, 1024) as usize;
        self.cfg.port_timeout_ms = self.set_port_timeout.clamp(120, 5000) as u64;
        self.cfg.host_timeout_ms = self.set_host_timeout.clamp(200, 5000) as u64;
        self.cfg.rate_limit_pps = self.set_rate_limit.min(20000);
        if let Ok(p) = self.set_wol_port.trim().parse::<u16>() {
            if p >= 1 {
                self.cfg.wol_port = p;
                self.tool_wol_port = p.to_string();
            }
        }
        if self.cfg.ssh_user.trim().is_empty() {
            self.cfg.ssh_user = "root".into();
        }
        let _ = self.store.save_config(&self.cfg);
        self.toast("设置已保存", Tone::Success);
    }

    pub fn counts(&self) -> (usize, usize, usize, usize, usize, usize) {
        let all = self.all_hosts.len();
        let online = self.all_hosts.iter().filter(|h| h.alive).count();
        let with_ports = self.all_hosts.iter().filter(|h| !h.ports.is_empty()).count();
        let fav = self.all_hosts.iter().filter(|h| h.favorite).count();
        let changed = self
            .all_hosts
            .iter()
            .filter(|h| !h.diff_status.is_empty())
            .count();
        let open_ports: usize = self.all_hosts.iter().map(|h| h.ports.len()).sum();
        (all, online, with_ports, fav, changed, open_ports)
    }

    pub fn avg_latency(&self) -> Option<f64> {
        let mut sum = 0.0;
        let mut cnt = 0usize;
        for h in &self.all_hosts {
            if h.alive && h.latency_ms > 0.0 {
                sum += h.latency_ms;
                cnt += 1;
            }
        }
        if cnt > 0 { Some(sum / cnt as f64) } else { None }
    }
}

impl App for IpScanApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.hide_requested {
            self.hide_requested = false;
            ui.hide_window();
            network::trim_memory();
            return;
        }

        self.drain_events();

        if self.appearance_dirty {
            self.appearance_dirty = false;
            ui.set_appearance(self.theme_mode.to_appearance());
        }
        if let Some(txt) = self.pending_copy.take() {
            ui.copy_text(txt);
        }
        if !self.pending_toasts.is_empty() {
            let drained: Vec<_> = self.pending_toasts.drain(..).collect();
            for (msg, tone) in drained {
                ui.toast(msg).tone(tone);
            }
        }
        if self.port_modal_open_req {
            self.port_modal_open_req = false;
            ui.open_dialog("port_modal");
        }
        if self.port_modal_close_req {
            self.port_modal_close_req = false;
            ui.close_dialog("port_modal");
        }
        if self.del_snap_open_req {
            self.del_snap_open_req = false;
            ui.open_dialog("del_snapshot_confirm");
        }
        if self.port_scan_open_req {
            self.port_scan_open_req = false;
            ui.open_dialog("port_scan_modal");
        }
        if self.port_scan_close_req {
            self.port_scan_close_req = false;
            ui.close_dialog("port_scan_modal");
        }

        let pal = Palette::from_theme(&ui.theme());
        let insets = ui.title_bar_insets();

        ui.row()
            .fill()
            .bg(pal.canvas_bg)
            .children(|ui| {
                views::build_sidebar(self, ui, pal, insets.height);
                ui.column().w_fill().h_fill().min_w(0).children(|ui| {
                    views::build_topbar(self, ui, pal, insets.height);
                    match self.page {
                        Page::Scan => views::build_workbench(self, ui, pal),
                        Page::History => views::build_history_page(self, ui, pal),
                        Page::Tools => views::build_tools_page(self, ui, pal),
                        Page::Profiles => views::build_profiles_page(self, ui, pal),
                        Page::Settings => views::build_settings_page(self, ui, pal),
                    }
                    views::build_statusbar(self, ui, pal);
                });
            });

        views::build_port_modal(self, ui, pal);
        views::build_delete_snapshot_dialog(self, ui);
        views::build_port_scan_modal(self, ui, pal);
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        #[cfg(windows)]
        if self.tray_handle.is_none() {
            let (tx, rx) = mpsc::channel();
            self.tray_handle = Some(crate::win::init_tray_and_wake(tx, app.waker()));
            self.tray_rx = Some(rx);
        }

        #[cfg(windows)]
        {
            let mut events = Vec::new();
            if let Some(rx) = &self.tray_rx {
                while let Ok(ev) = rx.try_recv() {
                    events.push(ev);
                }
            }
            for ev in events {
                match ev {
                    crate::win::TrayEvent::Show => {
                        app.focus_window(Window::MAIN);
                    }
                    crate::win::TrayEvent::Toggle => {
                        if app.is_window_visible(Window::MAIN) && !app.is_window_minimized(Window::MAIN) {
                            app.hide_window(Window::MAIN);
                            network::trim_memory();
                        } else {
                            app.focus_window(Window::MAIN);
                        }
                    }
                    crate::win::TrayEvent::OpenSettings => {
                        self.page = Page::Settings;
                        app.focus_window(Window::MAIN);
                    }
                    crate::win::TrayEvent::Quit => {
                        self.engine.cancel();
                        self.ping_mon.stop();
                        let _ = self.store.save_config(&self.cfg);
                        self.allow_quit = true;
                        self.tray_handle.take();
                        app.quit();
                        return;
                    }
                }
            }
        }
    }

    fn close_requested(&mut self, _window: cpui::Window) -> bool {
        if self.allow_quit {
            self.engine.cancel();
            self.ping_mon.stop();
            let _ = self.store.save_config(&self.cfg);
            #[cfg(windows)]
            self.tray_handle.take();
            true
        } else {
            // Close button hides to system tray instead of exiting.
            self.hide_requested = true;
            false
        }
    }
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    use crate::model::{PingSample, PortResult, TlsCertInfo};
    use cpui::{Context, Offscreen};

    fn write_bmp(path: &str, snap: &cpui::Snapshot) {
        let w = snap.width;
        let h = snap.height;
        let row_bytes = w * 4;
        let img_bytes = row_bytes * h;
        let file_size = 54 + img_bytes;
        let mut buf = Vec::with_capacity(file_size as usize);
        buf.extend_from_slice(b"BM");
        buf.extend_from_slice(&file_size.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&54u32.to_le_bytes());
        buf.extend_from_slice(&40u32.to_le_bytes());
        buf.extend_from_slice(&(w as i32).to_le_bytes());
        buf.extend_from_slice(&(-(h as i32)).to_le_bytes()); // top-down
        buf.extend_from_slice(&1u16.to_le_bytes());
        buf.extend_from_slice(&32u16.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&img_bytes.to_le_bytes());
        buf.extend_from_slice(&2835u32.to_le_bytes());
        buf.extend_from_slice(&2835u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        for &px in &snap.pixels {
            buf.extend_from_slice(&px.to_le_bytes());
        }
        std::fs::write(path, buf).unwrap();
    }

    fn seeded_app() -> IpScanApp {
        let mut app = IpScanApp::new();
        app.ifaces = vec![
            InterfaceInfo {
                name: "Ethernet".into(),
                friendly: "Ethernet (192.168.10.0/24)".into(),
                ip: "192.168.10.12".into(),
                cidr: "192.168.10.0/24".into(),
                mask: "255.255.255.0".into(),
                mac: "A4:C3:F0:11:22:33".into(),
                broadcast: "192.168.10.255".into(),
                is_up: true,
                host_count: 254,
            },
            InterfaceInfo {
                name: "Wi-Fi".into(),
                friendly: "Wi-Fi (10.9.9.0/24)".into(),
                ip: "10.9.9.3".into(),
                cidr: "10.9.9.0/24".into(),
                mask: "255.255.255.0".into(),
                mac: "F0:18:98:AA:BB:CC".into(),
                broadcast: "10.9.9.255".into(),
                is_up: true,
                host_count: 254,
            },
        ];
        app.selected_iface_cidr = "192.168.10.0/24".into();
        app.target_input = "192.168.10.0/24".into();

        let hosts = vec![
            Host {
                ip: "192.168.10.1".into(),
                ip_num: network::ip_to_u32("192.168.10.1").unwrap(),
                alive: true,
                discovery_via: "ARP+ICMP".into(),
                hostname: "router.lan".into(),
                mac: "18:E8:29:44:55:66".into(),
                vendor: "Ubiquiti".into(),
                category: "网络设备".into(),
                latency_ms: 0.62,
                os_hint: "Linux / 网络设备".into(),
                tag: "网关".into(),
                note: "主路由 UniFi Dream Machine".into(),
                favorite: true,
                diff_status: "changed".into(),
                diff_summary: "新增端口: [8443]".into(),
                ports: vec![
                    PortResult {
                        port: 22,
                        protocol: "tcp".into(),
                        service: "ssh".into(),
                        state: "open".into(),
                        product: "OpenSSH_9.6p1".into(),
                        banner: "SSH-2.0-OpenSSH_9.6p1 Ubuntu".into(),
                        latency_ms: 0.8,
                        ..Default::default()
                    },
                    PortResult {
                        port: 53,
                        protocol: "udp".into(),
                        service: "dns".into(),
                        state: "open".into(),
                        banner: "DNS 响应正常".into(),
                        latency_ms: 0.5,
                        ..Default::default()
                    },
                    PortResult {
                        port: 80,
                        protocol: "tcp".into(),
                        service: "http".into(),
                        state: "open".into(),
                        http_code: 301,
                        server: "nginx".into(),
                        banner: "HTTP 301 · nginx".into(),
                        latency_ms: 0.9,
                        ..Default::default()
                    },
                    PortResult {
                        port: 443,
                        protocol: "tcp".into(),
                        service: "https".into(),
                        state: "open".into(),
                        http_code: 200,
                        server: "nginx".into(),
                        http_title: "UniFi OS".into(),
                        banner: "HTTP 200 · nginx · 「UniFi OS」".into(),
                        latency_ms: 1.2,
                        tls: Some(TlsCertInfo {
                            subject_cn: "router.lan".into(),
                            issuer: "Let's Encrypt R11".into(),
                            sans: vec!["router.lan".into(), "192.168.10.1".into()],
                            days_left: 64,
                            self_signed: false,
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
            Host {
                ip: "192.168.10.12".into(),
                ip_num: network::ip_to_u32("192.168.10.12").unwrap(),
                alive: true,
                discovery_via: "LOCAL".into(),
                hostname: "MacBook-Studio".into(),
                mac: "A4:C3:F0:11:22:33".into(),
                vendor: "Intel".into(),
                category: "网卡/PC".into(),
                latency_ms: 0.05,
                os_hint: "Windows".into(),
                favorite: true,
                ..Default::default()
            },
            Host {
                ip: "192.168.10.20".into(),
                ip_num: network::ip_to_u32("192.168.10.20").unwrap(),
                alive: true,
                discovery_via: "ARP+ICMP".into(),
                hostname: "NAS-DS923".into(),
                mac: "90:09:D0:77:88:99".into(),
                vendor: "Synology".into(),
                category: "NAS".into(),
                latency_ms: 1.35,
                os_hint: "Synology DSM".into(),
                tag: "存储".into(),
                diff_status: "new".into(),
                diff_summary: "新增在线设备".into(),
                ports: vec![
                    PortResult { port: 22, protocol: "tcp".into(), service: "ssh".into(), ..Default::default() },
                    PortResult { port: 445, protocol: "tcp".into(), service: "smb".into(), ..Default::default() },
                    PortResult { port: 5000, protocol: "tcp".into(), service: "http-app".into(), ..Default::default() },
                    PortResult { port: 5001, protocol: "tcp".into(), service: "https-app".into(), ..Default::default() },
                    PortResult { port: 2049, protocol: "tcp".into(), service: "nfs".into(), ..Default::default() },
                ],
                ..Default::default()
            },
            Host {
                ip: "192.168.10.45".into(),
                ip_num: network::ip_to_u32("192.168.10.45").unwrap(),
                alive: true,
                discovery_via: "ARP+ICMP".into(),
                hostname: "db-prod-01".into(),
                mac: "00:0C:29:AB:CD:EF".into(),
                vendor: "VMware".into(),
                category: "虚拟机".into(),
                latency_ms: 18.4,
                os_hint: "Linux (Ubuntu)".into(),
                ports: vec![
                    PortResult { port: 22, protocol: "tcp".into(), service: "ssh".into(), ..Default::default() },
                    PortResult { port: 5432, protocol: "tcp".into(), service: "postgresql".into(), ..Default::default() },
                    PortResult { port: 6379, protocol: "tcp".into(), service: "redis".into(), ..Default::default() },
                ],
                ..Default::default()
            },
            Host {
                ip: "192.168.10.88".into(),
                ip_num: network::ip_to_u32("192.168.10.88").unwrap(),
                alive: true,
                discovery_via: "ICMP".into(),
                hostname: "HP-LaserJet".into(),
                mac: "10:60:4B:12:34:56".into(),
                vendor: "HP".into(),
                category: "PC/打印机".into(),
                latency_ms: 48.2,
                os_hint: "网络打印机".into(),
                ports: vec![
                    PortResult { port: 80, protocol: "tcp".into(), service: "http".into(), ..Default::default() },
                    PortResult { port: 631, protocol: "tcp".into(), service: "ipp".into(), ..Default::default() },
                    PortResult { port: 9100, protocol: "tcp".into(), service: "node-exporter".into(), ..Default::default() },
                ],
                ..Default::default()
            },
        ];

        for h in hosts {
            app.hosts_by_ip.insert(h.ip.clone(), h);
        }
        app.recompute_filtered();
        app.select_host_by_ip("192.168.10.1", true);
        app.history = vec![
            ScanSnapshot {
                id: "s1".into(),
                name: "12-21 15:05 · 192.168.10.0/24".into(),
                target: "192.168.10.0/24".into(),
                finished_at: now_unix_secs() - 3600,
                duration_ms: 2800,
                alive_hosts: 5,
                open_ports: 17,
                ..Default::default()
            },
            ScanSnapshot {
                id: "s2".into(),
                name: "12-21 14:44 · 10.9.9.0/24".into(),
                target: "10.9.9.0/24".into(),
                finished_at: now_unix_secs() - 7200,
                duration_ms: 1900,
                alive_hosts: 3,
                open_ports: 6,
                ..Default::default()
            },
        ];
        app.ping_stats = PingStats {
            target: "192.168.10.1".into(),
            running: true,
            sent: 18,
            received: 17,
            loss_pct: 5.6,
            min_ms: 0.4,
            avg_ms: 1.8,
            max_ms: 5.2,
            jitter_ms: 0.9,
            samples: [
                0.7f64, 0.9, 1.4, 0.6, 2.8, 1.2, 0.8, 4.9, 1.6, 0.7, -1.0, 1.1, 2.3, 0.8, 1.9, 3.1,
                1.0, 0.6,
            ]
            .iter()
            .enumerate()
            .map(|(i, &v)| PingSample {
                seq: i + 1,
                ok: v >= 0.0,
                latency_ms: v.max(0.0),
                err: if v < 0.0 { "超时".into() } else { String::new() },
            })
            .collect(),
        };
        app.status_msg = "扫描完成 · 5 台在线 / 17 个开放端口（2.8s）".into();
        app
    }

    #[test]
    #[ignore]
    fn render_previews() {
        let out_dir = r"C:\Users\Administrator\.gemini\antigravity\brain\69aeae5a-6295-4b3e-ac9b-69da27a26041\scratch";
        let _ = std::fs::create_dir_all(out_dir);

        let mut target = Offscreen::new(1380.0, 860.0, 1.0).unwrap();

        // 1. Workbench Light
        let mut app = seeded_app();
        let mut ctx = Context::new(crate::theme::apple_light_theme());
        ctx.frame(&mut target, &mut app);
        ctx.frame(&mut target, &mut app); // settle canvas sizes
        write_bmp(&format!(r"{out_dir}\workbench_light.bmp"), &target.snapshot());

        // 2. Workbench Dark
        let mut ctx_d = Context::new(crate::theme::apple_dark_theme());
        ctx_d.frame(&mut target, &mut app);
        ctx_d.frame(&mut target, &mut app);
        write_bmp(&format!(r"{out_dir}\workbench_dark.bmp"), &target.snapshot());

        // 3. Profiles Light
        app.page = Page::Profiles;
        ctx.frame(&mut target, &mut app);
        ctx.frame(&mut target, &mut app);
        write_bmp(&format!(r"{out_dir}\profiles_light.bmp"), &target.snapshot());

        // 4. Settings Light
        app.page = Page::Settings;
        ctx.frame(&mut target, &mut app);
        ctx.frame(&mut target, &mut app);
        write_bmp(&format!(r"{out_dir}\settings_light.bmp"), &target.snapshot());
    }
}
