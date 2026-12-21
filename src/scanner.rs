use crate::model::{
    Host, InterfaceInfo, PingSample, PingStats, PortResult, ScanConfig, ScanPhase, ScanProgress,
    now_unix_secs,
};
use crate::network;
use crate::oui;
use crate::probe;
use cpui::Waker;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub enum ScanEvent {
    Progress(ScanProgress),
    Host(Host),
    Done {
        hosts: Vec<Host>,
        canceled: bool,
        elapsed_ms: u64,
    },
    RescanDone(Host),
}

struct PauseGate {
    paused: AtomicBool,
    cancel: AtomicBool,
    lock: Mutex<bool>,
    cv: Condvar,
}

impl PauseGate {
    fn new() -> Self {
        Self {
            paused: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
            lock: Mutex::new(false),
            cv: Condvar::new(),
        }
    }

    fn is_canceled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    fn pause(&self) {
        self.paused.store(true, Ordering::SeqCst);
        if let Ok(mut g) = self.lock.lock() {
            *g = true;
        }
    }

    fn resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
        if let Ok(mut g) = self.lock.lock() {
            *g = false;
            self.cv.notify_all();
        }
    }

    fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        self.paused.store(false, Ordering::SeqCst);
        if let Ok(mut g) = self.lock.lock() {
            *g = false;
            self.cv.notify_all();
        }
    }

    fn wait_if_paused(&self) -> bool {
        if !self.paused.load(Ordering::Relaxed) {
            return !self.cancel.load(Ordering::Relaxed);
        }
        let Ok(mut g) = self.lock.lock() else {
            return !self.cancel.load(Ordering::Relaxed);
        };
        while *g && !self.cancel.load(Ordering::Relaxed) {
            g = self.cv.wait(g).unwrap_or_else(|e| e.into_inner());
        }
        !self.cancel.load(Ordering::Relaxed)
    }
}

pub struct Engine {
    gate: Option<Arc<PauseGate>>,
    running: Arc<AtomicBool>,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            gate: None,
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn is_paused(&self) -> bool {
        self.gate.as_ref().is_some_and(|g| g.is_paused())
    }

    pub fn pause(&self) {
        if let Some(g) = &self.gate {
            g.pause();
        }
    }

    pub fn resume(&self) {
        if let Some(g) = &self.gate {
            g.resume();
        }
    }

    pub fn cancel(&self) {
        if let Some(g) = &self.gate {
            g.cancel();
        }
    }

    pub fn start(
        &mut self,
        ips: Vec<String>,
        ports: Vec<u16>,
        cfg: ScanConfig,
        ifaces: Vec<InterfaceInfo>,
        tx: mpsc::Sender<ScanEvent>,
        waker: Waker,
    ) {
        self.cancel();
        let gate = Arc::new(PauseGate::new());
        self.gate = Some(gate.clone());
        self.running.store(true, Ordering::SeqCst);
        let running = self.running.clone();

        thread::spawn(move || {
            run_pipeline(gate, ips, ports, cfg, ifaces, tx, waker.clone());
            running.store(false, Ordering::SeqCst);
            thread::sleep(Duration::from_millis(250));
            network::trim_memory();
            waker.wake();
        });
    }

    pub fn rescan_single(
        ip: String,
        ports: Vec<u16>,
        concurrency: usize,
        cfg: ScanConfig,
        ifaces: Vec<InterfaceInfo>,
        cancel: Arc<AtomicBool>,
        tx: mpsc::Sender<ScanEvent>,
        waker: Waker,
    ) {
        thread::spawn(move || {
            let started = Instant::now();
            let total_ports = ports.len();
            let emit_progress = |phase: ScanPhase, scanned: usize, open: usize, msg: String| {
                let _ = tx.send(ScanEvent::Progress(ScanProgress {
                    phase,
                    total_hosts: 1,
                    scanned_hosts: 1,
                    alive_hosts: 1,
                    total_ports,
                    scanned_ports: scanned,
                    open_ports: open,
                    elapsed_ms: started.elapsed().as_millis() as u64,
                    message: msg,
                }));
                waker.wake();
            };

            let arp = network::read_arp_table();
            let (mut host, ttl) = discover_one(&ip, &cfg, &ifaces, &arp, None);
            if host.alive {
                enrich_hostname(&mut host, &cfg);
                if !ports.is_empty() {
                    let pt = Duration::from_millis(cfg.port_timeout_ms.max(120));
                    let workers = concurrency.clamp(1, 1024).min(total_ports);
                    let step = (total_ports / 100).clamp(1, 64);
                    emit_progress(
                        ScanPhase::Ports,
                        0,
                        0,
                        format!("扫描 {ip} 端口：0/{total_ports}（0%）· {workers} 线程"),
                    );
                    let open_ports = if workers <= 1 {
                        let mut list = Vec::new();
                        for (i, &p) in ports.iter().enumerate() {
                            if cancel.load(Ordering::Relaxed) {
                                break;
                            }
                            if let Some(rtt) = network::dial_tcp(&ip, p, pt) {
                                list.push(PortResult {
                                    port: p,
                                    protocol: "tcp".into(),
                                    service: probe::service_name(p, "tcp").into(),
                                    state: "open".into(),
                                    latency_ms: rtt,
                                    ..Default::default()
                                });
                            }
                            let cur = i + 1;
                            if cur == total_ports || cur % step == 0 {
                                let op = list.len();
                                let pct = (cur * 100) / total_ports;
                                emit_progress(
                                    ScanPhase::Ports,
                                    cur,
                                    op,
                                    format!("扫描 {ip} 端口：{cur}/{total_ports}（{pct}%）· 发现 {op} 个开放端口"),
                                );
                            }
                        }
                        list
                    } else {
                        let ports_arc = Arc::new(ports);
                        let idx = Arc::new(AtomicUsize::new(0));
                        let done = Arc::new(AtomicUsize::new(0));
                        let open_cnt = Arc::new(AtomicUsize::new(0));
                        let found = Arc::new(Mutex::new(Vec::<PortResult>::new()));
                        let mut handles = Vec::with_capacity(workers);
                        for _ in 0..workers {
                            let ports_c = Arc::clone(&ports_arc);
                            let idx_c = Arc::clone(&idx);
                            let done_c = Arc::clone(&done);
                            let open_c = Arc::clone(&open_cnt);
                            let found_c = Arc::clone(&found);
                            let ip_c = ip.clone();
                            let cancel_c = Arc::clone(&cancel);
                            let tx_c = tx.clone();
                            let waker_c = waker.clone();
                            handles.push(thread::spawn(move || loop {
                                if cancel_c.load(Ordering::Relaxed) {
                                    break;
                                }
                                let i = idx_c.fetch_add(1, Ordering::Relaxed);
                                if i >= ports_c.len() {
                                    break;
                                }
                                let p = ports_c[i];
                                if let Some(rtt) = network::dial_tcp(&ip_c, p, pt) {
                                    if let Ok(mut g) = found_c.lock() {
                                        g.push(PortResult {
                                            port: p,
                                            protocol: "tcp".into(),
                                            service: probe::service_name(p, "tcp").into(),
                                            state: "open".into(),
                                            latency_ms: rtt,
                                            ..Default::default()
                                        });
                                    }
                                    open_c.fetch_add(1, Ordering::Relaxed);
                                }
                                let cur = done_c.fetch_add(1, Ordering::Relaxed) + 1;
                                if cur == total_ports || cur % step == 0 {
                                    let op = open_c.load(Ordering::Relaxed);
                                    let pct = (cur * 100) / total_ports;
                                    let _ = tx_c.send(ScanEvent::Progress(ScanProgress {
                                        phase: ScanPhase::Ports,
                                        total_hosts: 1,
                                        scanned_hosts: 1,
                                        alive_hosts: 1,
                                        total_ports,
                                        scanned_ports: cur,
                                        open_ports: op,
                                        elapsed_ms: started.elapsed().as_millis() as u64,
                                        message: format!(
                                            "扫描 {ip_c} 端口：{cur}/{total_ports}（{pct}%）· 发现 {op} 个开放端口"
                                        ),
                                    }));
                                    waker_c.wake();
                                }
                            }));
                        }
                        for h in handles {
                            let _ = h.join();
                        }
                        found.lock().map(|g| g.clone()).unwrap_or_default()
                    };
                    let mut open_ports = open_ports;
                    open_ports.sort_by_key(|r| (r.port, r.protocol.clone()));
                    host.ports = open_ports;
                }
                if cfg.enable_udp && !cancel.load(Ordering::Relaxed) {
                    let udp = probe::probe_common_udp(
                        &ip,
                        Duration::from_millis(cfg.port_timeout_ms.max(250)),
                    );
                    merge_ports(&mut host.ports, udp);
                }
                if cfg.enable_banner && !host.ports.is_empty() && !cancel.load(Ordering::Relaxed) {
                    emit_progress(
                        ScanPhase::Banner,
                        total_ports,
                        host.ports.len(),
                        format!("正在识别 {ip} 服务指纹（{} 个开放端口）…", host.ports.len()),
                    );
                    let fp_t = Duration::from_millis(cfg.port_timeout_ms + 300);
                    for pr in &mut host.ports {
                        if cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        if pr.protocol == "tcp" {
                            probe::fingerprint_tcp(&ip, pr, fp_t);
                        }
                    }
                }
                host.os_hint = probe::guess_os_hint(ttl, &host.ports);
            }
            let _ = tx.send(ScanEvent::RescanDone(host));
            waker.wake();
        });
    }
}

fn run_pipeline(
    gate: Arc<PauseGate>,
    ips: Vec<String>,
    ports: Vec<u16>,
    cfg: ScanConfig,
    ifaces: Vec<InterfaceInfo>,
    tx: mpsc::Sender<ScanEvent>,
    waker: Waker,
) {
    let start = Instant::now();
    let total_hosts = ips.len();
    let concurrency = cfg.concurrency.clamp(8, 512);

    let scanned_hosts = Arc::new(AtomicUsize::new(0));
    let alive_hosts = Arc::new(AtomicUsize::new(0));
    let scanned_ports = Arc::new(AtomicUsize::new(0));
    let open_ports = Arc::new(AtomicUsize::new(0));

    let emit_progress = |phase: ScanPhase, total_ports: usize, msg: &str| {
        let ph = if gate.is_paused() && !matches!(phase, ScanPhase::Done | ScanPhase::Canceled) {
            ScanPhase::Paused
        } else {
            phase
        };
        let _ = tx.send(ScanEvent::Progress(ScanProgress {
            phase: ph,
            total_hosts,
            scanned_hosts: scanned_hosts.load(Ordering::Relaxed),
            alive_hosts: alive_hosts.load(Ordering::Relaxed),
            total_ports,
            scanned_ports: scanned_ports.load(Ordering::Relaxed),
            open_ports: open_ports.load(Ordering::Relaxed),
            elapsed_ms: start.elapsed().as_millis() as u64,
            message: msg.to_string(),
        }));
        waker.wake();
    };

    emit_progress(ScanPhase::Discovery, 0, "正在读取本机 ARP 缓存并发现存活主机…");
    let arp_table = Arc::new(network::read_arp_table());
    let hosts_map: Arc<Mutex<HashMap<String, Host>>> =
        Arc::new(Mutex::new(HashMap::with_capacity(total_hosts)));
    let ttls: Arc<Mutex<HashMap<String, u8>>> = Arc::new(Mutex::new(HashMap::new()));
    let alive_list: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    // Streaming hostname resolver pool started BEFORE Stage 1
    let want_names = cfg.enable_netbios || cfg.enable_rdns;
    let (name_tx, name_rx) = mpsc::channel::<String>();
    let name_rx = Arc::new(Mutex::new(name_rx));
    let mut name_handles = Vec::new();
    if want_names {
        for _ in 0..16 {
            let rx = name_rx.clone();
            let gate = gate.clone();
            let cfg = cfg.clone();
            let map = hosts_map.clone();
            let tx = tx.clone();
            let waker = waker.clone();
            name_handles.push(thread::spawn(move || loop {
                if !gate.wait_if_paused() {
                    break;
                }
                let target = match rx.lock().ok().and_then(|g| g.recv().ok()) {
                    Some(ip) => ip,
                    None => break,
                };
                let mut tmp = Host {
                    ip: target.clone(),
                    ..Default::default()
                };
                enrich_hostname(&mut tmp, &cfg);
                if tmp.hostname.is_empty() && tmp.netbios_name.is_empty() {
                    continue;
                }
                let updated = {
                    let Ok(mut g) = map.lock() else { continue };
                    if let Some(cur) = g.get_mut(&target) {
                        if !tmp.netbios_name.is_empty() {
                            cur.netbios_name = tmp.netbios_name;
                        }
                        if !tmp.hostname.is_empty() && cur.hostname.is_empty() {
                            cur.hostname = tmp.hostname;
                        }
                        Some(cur.clone())
                    } else {
                        None
                    }
                };
                if let Some(h) = updated {
                    let _ = tx.send(ScanEvent::Host(h));
                    waker.wake();
                }
            }));
        }
    }

    // --- Stage 1: Host Discovery ---
    let host_workers = concurrency.min(128).min(total_hosts.max(1));
    let ips_arc = Arc::new(ips);
    let next_idx = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::with_capacity(host_workers);
    for _ in 0..host_workers {
        let ips = ips_arc.clone();
        let next = next_idx.clone();
        let gate = gate.clone();
        let cfg = cfg.clone();
        let ifaces = ifaces.clone();
        let arp = arp_table.clone();
        let map = hosts_map.clone();
        let ttls = ttls.clone();
        let alive_list = alive_list.clone();
        let name_tx = name_tx.clone();
        let scanned_hosts = scanned_hosts.clone();
        let alive_hosts = alive_hosts.clone();
        let scanned_ports = scanned_ports.clone();
        let open_ports = open_ports.clone();
        let tx = tx.clone();
        let waker = waker.clone();

        handles.push(thread::spawn(move || loop {
            if !gate.wait_if_paused() {
                break;
            }
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= ips.len() {
                break;
            }
            let ip = &ips[i];
            let (host, ttl) = discover_one(ip, &cfg, &ifaces, &arp, Some(&gate));
            let done_cnt = scanned_hosts.fetch_add(1, Ordering::Relaxed) + 1;
            if host.alive {
                alive_hosts.fetch_add(1, Ordering::Relaxed);
                if let Ok(mut al) = alive_list.lock() {
                    al.push(ip.clone());
                }
                if let Ok(mut tm) = ttls.lock() {
                    tm.insert(ip.clone(), ttl);
                }
                if want_names {
                    let _ = name_tx.send(ip.clone());
                }
            }
            if let Ok(mut m) = map.lock() {
                m.insert(ip.clone(), host.clone());
            }
            if host.alive || cfg.show_offline {
                let _ = tx.send(ScanEvent::Host(host));
            }
            if done_cnt % 4 == 0 || done_cnt == total_hosts {
                let _ = tx.send(ScanEvent::Progress(ScanProgress {
                    phase: if gate.is_paused() {
                        ScanPhase::Paused
                    } else {
                        ScanPhase::Discovery
                    },
                    total_hosts,
                    scanned_hosts: done_cnt,
                    alive_hosts: alive_hosts.load(Ordering::Relaxed),
                    total_ports: 0,
                    scanned_ports: scanned_ports.load(Ordering::Relaxed),
                    open_ports: open_ports.load(Ordering::Relaxed),
                    elapsed_ms: start.elapsed().as_millis() as u64,
                    message: String::new(),
                }));
                waker.wake();
            }
        }));
    }
    drop(name_tx);
    for h in handles {
        let _ = h.join();
    }

    let alive_snapshot: Vec<String> = alive_list.lock().map(|v| v.clone()).unwrap_or_default();

    // --- Stage 2: Port Scanning ---
    let mut total_ports = 0usize;
    if !gate.is_canceled() && !alive_snapshot.is_empty() && !ports.is_empty() {
        total_ports = alive_snapshot.len() * ports.len();
        emit_progress(ScanPhase::Ports, total_ports, "正在扫描开放端口…");

        let mut jobs = Vec::with_capacity(total_ports.min(65536 * 2));
        for ip in &alive_snapshot {
            for &p in &ports {
                jobs.push((ip.clone(), p));
            }
        }
        let jobs = Arc::new(jobs);
        let j_idx = Arc::new(AtomicUsize::new(0));
        let port_workers = concurrency.min(jobs.len().max(1)).min(256);
        let port_timeout = Duration::from_millis(cfg.port_timeout_ms.max(120));
        let pps_sleep = if cfg.rate_limit_pps > 0 {
            let ns = (1_000_000_000u64 / cfg.rate_limit_pps as u64).max(200_000);
            Some(Duration::from_nanos(ns * port_workers as u64))
        } else {
            None
        };
        let last_emit = Arc::new(Mutex::new(Instant::now()));

        let mut p_handles = Vec::with_capacity(port_workers);
        for _ in 0..port_workers {
            let jobs = jobs.clone();
            let j_idx = j_idx.clone();
            let gate = gate.clone();
            let map = hosts_map.clone();
            let ttls = ttls.clone();
            let scanned_hosts = scanned_hosts.clone();
            let alive_hosts = alive_hosts.clone();
            let scanned_ports = scanned_ports.clone();
            let open_ports = open_ports.clone();
            let last_emit = last_emit.clone();
            let tx = tx.clone();
            let waker = waker.clone();

            p_handles.push(thread::spawn(move || loop {
                if !gate.wait_if_paused() {
                    break;
                }
                let idx = j_idx.fetch_add(1, Ordering::Relaxed);
                if idx >= jobs.len() {
                    break;
                }
                if let Some(d) = pps_sleep {
                    thread::sleep(d);
                }
                let (ref ip, port) = jobs[idx];
                let res = network::dial_tcp(ip, port, port_timeout);
                let sp = scanned_ports.fetch_add(1, Ordering::Relaxed) + 1;
                if let Some(rtt) = res {
                    open_ports.fetch_add(1, Ordering::Relaxed);
                    let pr = PortResult {
                        port,
                        protocol: "tcp".into(),
                        service: probe::service_name(port, "tcp").into(),
                        state: "open".into(),
                        latency_ms: rtt,
                        ..Default::default()
                    };
                    let updated = {
                        let Ok(mut m) = map.lock() else { continue };
                        if let Some(h) = m.get_mut(ip) {
                            insert_sorted_port(&mut h.ports, pr);
                            let ttl = ttls.lock().ok().and_then(|t| t.get(ip).copied()).unwrap_or(0);
                            h.os_hint = probe::guess_os_hint(ttl, &h.ports);
                            Some(h.clone())
                        } else {
                            None
                        }
                    };
                    if let Some(h) = updated {
                        let _ = tx.send(ScanEvent::Host(h));
                    }
                }
                let should_emit = sp == total_ports
                    || last_emit
                        .try_lock()
                        .map(|mut t| {
                            if t.elapsed() >= Duration::from_millis(80) {
                                *t = Instant::now();
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false);
                if should_emit {
                    let _ = tx.send(ScanEvent::Progress(ScanProgress {
                        phase: if gate.is_paused() {
                            ScanPhase::Paused
                        } else {
                            ScanPhase::Ports
                        },
                        total_hosts,
                        scanned_hosts: scanned_hosts.load(Ordering::Relaxed),
                        alive_hosts: alive_hosts.load(Ordering::Relaxed),
                        total_ports,
                        scanned_ports: sp,
                        open_ports: open_ports.load(Ordering::Relaxed),
                        elapsed_ms: start.elapsed().as_millis() as u64,
                        message: String::new(),
                    }));
                    waker.wake();
                }
            }));
        }
        for h in p_handles {
            let _ = h.join();
        }
    }

    // Optional common UDP probes
    if cfg.enable_udp && !alive_snapshot.is_empty() && !gate.is_canceled() {
        emit_progress(ScanPhase::Ports, total_ports, "正在执行常用 UDP 服务探测…");
        let t = Duration::from_millis(cfg.port_timeout_ms.max(250));
        for ip in &alive_snapshot {
            if !gate.wait_if_paused() {
                break;
            }
            let udp_res = probe::probe_common_udp(ip, t);
            if !udp_res.is_empty() {
                open_ports.fetch_add(udp_res.len(), Ordering::Relaxed);
                let updated = {
                    let Ok(mut m) = hosts_map.lock() else { continue };
                    if let Some(h) = m.get_mut(ip) {
                        merge_ports(&mut h.ports, udp_res);
                        Some(h.clone())
                    } else {
                        None
                    }
                };
                if let Some(h) = updated {
                    let _ = tx.send(ScanEvent::Host(h));
                    waker.wake();
                }
            }
        }
    }

    // --- Stage 3: Banner / HTTP Title / TLS Certificate Fingerprinting ---
    if cfg.enable_banner && !gate.is_canceled() {
        let mut fp_jobs: Vec<(String, PortResult)> = Vec::new();
        if let Ok(m) = hosts_map.lock() {
            for ip in &alive_snapshot {
                if let Some(h) = m.get(ip) {
                    for p in &h.ports {
                        if p.protocol == "tcp" {
                            fp_jobs.push((ip.clone(), p.clone()));
                        }
                    }
                }
            }
        }
        if !fp_jobs.is_empty() {
            emit_progress(
                ScanPhase::Banner,
                total_ports,
                "正在抓取 Banner、HTTP 标题与 TLS 证书…",
            );
            let fp_workers = fp_jobs.len().min(32);
            let fp_jobs = Arc::new(fp_jobs);
            let f_idx = Arc::new(AtomicUsize::new(0));
            let fp_timeout = Duration::from_millis(cfg.port_timeout_ms + 350);
            let mut f_handles = Vec::with_capacity(fp_workers);
            for _ in 0..fp_workers {
                let jobs = fp_jobs.clone();
                let f_idx = f_idx.clone();
                let gate = gate.clone();
                let map = hosts_map.clone();
                let ttls = ttls.clone();
                let tx = tx.clone();
                let waker = waker.clone();
                f_handles.push(thread::spawn(move || loop {
                    if !gate.wait_if_paused() {
                        break;
                    }
                    let i = f_idx.fetch_add(1, Ordering::Relaxed);
                    if i >= jobs.len() {
                        break;
                    }
                    let (ref ip, ref orig) = jobs[i];
                    let mut pr = orig.clone();
                    probe::fingerprint_tcp(ip, &mut pr, fp_timeout);
                    let updated = {
                        let Ok(mut m) = map.lock() else { continue };
                        if let Some(h) = m.get_mut(ip) {
                            insert_sorted_port(&mut h.ports, pr);
                            let ttl =
                                ttls.lock().ok().and_then(|t| t.get(ip).copied()).unwrap_or(0);
                            h.os_hint = probe::guess_os_hint(ttl, &h.ports);
                            Some(h.clone())
                        } else {
                            None
                        }
                    };
                    if let Some(h) = updated {
                        let _ = tx.send(ScanEvent::Host(h));
                        waker.wake();
                    }
                }));
            }
            for h in f_handles {
                let _ = h.join();
            }
        }
    }

    if want_names && !gate.is_canceled() {
        emit_progress(ScanPhase::Banner, total_ports, "正在收尾主机名解析…");
    }
    for h in name_handles {
        let _ = h.join();
    }

    let canceled = gate.is_canceled();
    let elapsed_ms = start.elapsed().as_millis() as u64;
    if canceled {
        emit_progress(ScanPhase::Canceled, total_ports, "扫描已取消");
    } else {
        emit_progress(ScanPhase::Done, total_ports, "扫描完成");
    }

    let mut final_hosts: Vec<Host> = hosts_map
        .lock()
        .map(|m| m.values().cloned().collect())
        .unwrap_or_default();
    final_hosts.sort_by_key(|h| h.ip_num);

    let _ = tx.send(ScanEvent::Done {
        hosts: final_hosts,
        canceled,
        elapsed_ms,
    });
    waker.wake();
}

fn discover_one(
    ip: &str,
    cfg: &ScanConfig,
    ifaces: &[InterfaceInfo],
    arp_table: &HashMap<String, String>,
    gate: Option<&PauseGate>,
) -> (Host, u8) {
    let now = now_unix_secs();
    let mut host = Host {
        ip: ip.to_string(),
        ip_num: network::ip_to_u32(ip).unwrap_or(0),
        first_seen: now,
        last_seen: now,
        ..Default::default()
    };

    // Check if local machine itself
    for inf in ifaces {
        if inf.ip == ip {
            host.alive = true;
            host.discovery_via = "LOCAL".into();
            host.mac = inf.mac.clone();
            host.latency_ms = 0.05;
            if !inf.mac.is_empty() {
                let info = oui::lookup(&inf.mac);
                host.vendor = info.vendor.into();
                host.category = info.category.into();
            }
            return (host, 128);
        }
    }

    if let Some(cached) = arp_table.get(ip) {
        host.mac = cached.clone();
    }

    let host_timeout = Duration::from_millis(cfg.host_timeout_ms.max(200));
    let mut vias = Vec::new();
    let mut ttl = 0u8;

    if cfg.enable_arp && network::same_subnet(ip, ifaces) {
        if let Some((mac, rtt)) = network::send_arp(ip) {
            host.alive = true;
            host.mac = oui::normalize_mac(&mac);
            if host.latency_ms == 0.0 || rtt < host.latency_ms {
                host.latency_ms = rtt;
            }
            vias.push("ARP");
        }
    }

    if cfg.enable_icmp && gate.is_none_or(|g| !g.is_canceled()) {
        if let Some((rtt, got_ttl)) = network::icmp_ping(ip, host_timeout) {
            host.alive = true;
            ttl = got_ttl;
            if host.latency_ms == 0.0 || rtt < host.latency_ms {
                host.latency_ms = rtt;
            }
            vias.push("ICMP");
        }
    }

    if !host.alive && cfg.enable_tcp_probe && gate.is_none_or(|g| !g.is_canceled()) {
        let pt = Duration::from_millis((cfg.host_timeout_ms / 2).max(150));
        for &p in probe::DISCOVERY_TCP_PORTS {
            if gate.is_some_and(|g| g.is_canceled()) {
                break;
            }
            if let Some(rtt) = network::dial_tcp(ip, p, pt) {
                host.alive = true;
                host.latency_ms = rtt;
                vias.push("TCP");
                break;
            }
        }
    }

    if host.alive && host.mac.is_empty() && cfg.enable_arp && network::same_subnet(ip, ifaces) {
        if let Some((mac, _)) = network::send_arp(ip) {
            host.mac = oui::normalize_mac(&mac);
        }
    }
    if !host.mac.is_empty() {
        let info = oui::lookup(&host.mac);
        host.vendor = info.vendor.into();
        host.category = info.category.into();
    }
    if !vias.is_empty() {
        host.discovery_via = vias.join("+");
    }
    (host, ttl)
}

fn enrich_hostname(host: &mut Host, cfg: &ScanConfig) {
    if cfg.enable_netbios {
        let nb = network::netbios_name(&host.ip, Duration::from_millis(350));
        if !nb.is_empty() {
            host.netbios_name = nb.clone();
            if host.hostname.is_empty() {
                host.hostname = nb;
            }
        }
    }
    if cfg.enable_rdns && host.hostname.is_empty() {
        let name = network::reverse_dns(&host.ip);
        if !name.is_empty() {
            host.hostname = name;
        }
    }
}

fn insert_sorted_port(list: &mut Vec<PortResult>, pr: PortResult) {
    if let Some(existing) = list
        .iter_mut()
        .find(|p| p.port == pr.port && p.protocol == pr.protocol)
    {
        *existing = pr;
    } else {
        list.push(pr);
        list.sort_by(|a, b| a.port.cmp(&b.port).then_with(|| a.protocol.cmp(&b.protocol)));
    }
}

fn merge_ports(list: &mut Vec<PortResult>, extra: Vec<PortResult>) {
    for p in extra {
        insert_sorted_port(list, p);
    }
}

// --- Continuous Ping Monitor ---

pub struct PingMonitor {
    stop_flag: Option<Arc<AtomicBool>>,
}

impl PingMonitor {
    pub fn new() -> Self {
        Self { stop_flag: None }
    }

    pub fn stop(&mut self) {
        if let Some(flag) = self.stop_flag.take() {
            flag.store(true, Ordering::SeqCst);
        }
    }

    pub fn start(
        &mut self,
        target: String,
        tx: mpsc::Sender<PingStats>,
        waker: Waker,
    ) {
        self.stop();
        let target = target.trim().to_string();
        if target.is_empty() {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        self.stop_flag = Some(stop.clone());

        thread::spawn(move || {
            let mut stats = PingStats {
                target: target.clone(),
                running: true,
                ..Default::default()
            };
            let _ = tx.send(stats.clone());
            waker.wake();

            let mut seq = 0usize;
            while !stop.load(Ordering::Relaxed) {
                seq += 1;
                let res = network::icmp_ping(&target, Duration::from_millis(900));
                let sample = match res {
                    Some((rtt, _)) => PingSample {
                        seq,
                        ok: true,
                        latency_ms: rtt,
                        err: String::new(),
                    },
                    None => PingSample {
                        seq,
                        ok: false,
                        latency_ms: 0.0,
                        err: "超时".into(),
                    },
                };
                stats.sent += 1;
                if sample.ok {
                    stats.received += 1;
                }
                stats.samples.push(sample);
                if stats.samples.len() > 60 {
                    let drop_n = stats.samples.len() - 60;
                    stats.samples.drain(0..drop_n);
                }
                if stats.sent > 0 {
                    stats.loss_pct = (stats.sent - stats.received) as f64 * 100.0 / stats.sent as f64;
                }
                let mut sum = 0.0f64;
                let mut min_v = f64::MAX;
                let mut max_v = 0.0f64;
                let mut jitter_sum = 0.0f64;
                let mut prev: Option<f64> = None;
                let mut count = 0usize;
                let mut j_count = 0usize;
                for s in &stats.samples {
                    if !s.ok {
                        continue;
                    }
                    let v = s.latency_ms;
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                    sum += v;
                    count += 1;
                    if let Some(p) = prev {
                        jitter_sum += (v - p).abs();
                        j_count += 1;
                    }
                    prev = Some(v);
                }
                if count > 0 {
                    stats.min_ms = min_v;
                    stats.max_ms = max_v;
                    stats.avg_ms = sum / count as f64;
                }
                if j_count > 0 {
                    stats.jitter_ms = jitter_sum / j_count as f64;
                }
                let _ = tx.send(stats.clone());
                waker.wake();

                for _ in 0..10 {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }
            stats.running = false;
            let _ = tx.send(stats);
            waker.wake();
        });
    }
}
