use crate::model::{
    Host, HostChange, HostNote, ScanConfig, ScanDiff, ScanProfile, ScanSnapshot, format_timestamp,
};
use crate::probe;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

pub fn get_app_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let s = dir.to_string_lossy();
            if !s.contains("target\\debug") && !s.contains("target/debug") {
                return dir.to_path_buf();
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn get_data_dir() -> PathBuf {
    get_app_dir().join("data")
}

pub fn note_key(ip: &str, mac: &str) -> String {
    if !mac.is_empty() {
        format!("mac:{}", mac.to_ascii_uppercase())
    } else {
        format!("ip:{ip}")
    }
}

pub struct Store {
    base_dir: PathBuf,
    hist_dir: PathBuf,
}

impl Store {
    pub fn new(custom_dir: Option<PathBuf>) -> Self {
        let base_dir = custom_dir.unwrap_or_else(get_data_dir);
        let hist_dir = base_dir.join("history");
        let _ = fs::create_dir_all(&hist_dir);
        Self { base_dir, hist_dir }
    }

    pub fn dir(&self) -> &Path {
        &self.base_dir
    }

    fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
        let bytes = fs::read(path).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    fn write_json<T: Serialize>(path: &Path, val: &T) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let bytes = serde_json::to_vec_pretty(val).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        if path.exists() {
            let _ = fs::remove_file(path);
        }
        fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_config(&self) -> ScanConfig {
        let mut cfg: ScanConfig =
            Self::read_json(&self.base_dir.join("config.json")).unwrap_or_default();
        if cfg.concurrency < 8 {
            cfg.concurrency = 256;
        }
        if cfg.port_timeout_ms == 0 {
            cfg.port_timeout_ms = 450;
        }
        if cfg.host_timeout_ms == 0 {
            cfg.host_timeout_ms = 600;
        }
        if cfg.theme.is_empty() {
            cfg.theme = "system".into();
        }
        if cfg.ssh_user.is_empty() {
            cfg.ssh_user = "root".into();
        }
        if cfg.wol_port == 0 {
            cfg.wol_port = 9;
        }
        cfg
    }

    pub fn save_config(&self, cfg: &ScanConfig) -> Result<(), String> {
        Self::write_json(&self.base_dir.join("config.json"), cfg)
    }

    pub fn load_notes(&self) -> HashMap<String, HostNote> {
        Self::read_json(&self.base_dir.join("notes.json")).unwrap_or_default()
    }

    pub fn save_notes(&self, notes: &HashMap<String, HostNote>) -> Result<(), String> {
        Self::write_json(&self.base_dir.join("notes.json"), notes)
    }

    pub fn load_quick_ports(&self) -> HashMap<String, String> {
        Self::read_json(&self.base_dir.join("quick_ports.json")).unwrap_or_default()
    }

    pub fn save_quick_ports(&self, ports: &HashMap<String, String>) -> Result<(), String> {
        Self::write_json(&self.base_dir.join("quick_ports.json"), ports)
    }

    pub fn load_profiles(&self) -> Vec<ScanProfile> {
        let mut all = probe::built_in_profiles();
        if let Some(mut custom) =
            Self::read_json::<Vec<ScanProfile>>(&self.base_dir.join("profiles.json"))
        {
            for p in &mut custom {
                p.built_in = false;
            }
            all.extend(custom);
        }
        all
    }

    pub fn save_custom_profiles(&self, all: &[ScanProfile]) -> Result<(), String> {
        let custom: Vec<&ScanProfile> = all.iter().filter(|p| !p.built_in).collect();
        Self::write_json(&self.base_dir.join("profiles.json"), &custom)
    }

    pub fn save_snapshot(&self, mut snap: ScanSnapshot) -> Result<ScanSnapshot, String> {
        if snap.id.is_empty() {
            let suffix = (crate::model::now_unix_ms() % 0xFFFFFF) as u32;
            snap.id = format!(
                "{}_{:06x}",
                format_timestamp(snap.finished_at, "id"),
                suffix
            );
        }
        if snap.name.is_empty() {
            snap.name = format!(
                "{} · {}",
                format_timestamp(snap.finished_at, "short"),
                snap.target
            );
        }
        let path = self.hist_dir.join(format!("{}.json", snap.id));
        Self::write_json(&path, &snap)?;
        Ok(snap)
    }

    /// Lists metadata-only snapshots sorted newest-first to keep idle memory low.
    pub fn list_snapshots(&self) -> Vec<ScanSnapshot> {
        let Ok(entries) = fs::read_dir(&self.hist_dir) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            if let Some(mut snap) = Self::read_json::<ScanSnapshot>(&path) {
                if !snap.id.is_empty() {
                    snap.hosts.clear();
                    out.push(snap);
                }
            }
        }
        out.sort_by(|a, b| b.finished_at.cmp(&a.finished_at));
        out
    }

    pub fn load_snapshot(&self, id: &str) -> Result<ScanSnapshot, String> {
        if id.is_empty() || id.contains('/') || id.contains('\\') {
            return Err("无效的快照 ID".into());
        }
        let path = self.hist_dir.join(format!("{id}.json"));
        Self::read_json(&path).ok_or_else(|| "快照文件读取失败".into())
    }

    pub fn delete_snapshot(&self, id: &str) -> Result<(), String> {
        if id.is_empty() || id.contains('/') || id.contains('\\') {
            return Err("无效的快照 ID".into());
        }
        let path = self.hist_dir.join(format!("{id}.json"));
        fs::remove_file(path).map_err(|e| e.to_string())
    }
}

pub fn diff_snapshots(base: &ScanSnapshot, curr: &ScanSnapshot) -> ScanDiff {
    let mut diff = ScanDiff {
        baseline_id: base.id.clone(),
        baseline_name: base.name.clone(),
        current_id: curr.id.clone(),
        current_name: curr.name.clone(),
        ..Default::default()
    };

    let base_map: HashMap<&str, &Host> = base
        .hosts
        .iter()
        .filter(|h| h.alive)
        .map(|h| (h.ip.as_str(), h))
        .collect();
    let curr_map: HashMap<&str, &Host> = curr
        .hosts
        .iter()
        .filter(|h| h.alive)
        .map(|h| (h.ip.as_str(), h))
        .collect();

    for (ip, ch) in &curr_map {
        match base_map.get(ip) {
            None => {
                diff.new_count += 1;
                diff.changes.push(HostChange {
                    ip: (*ip).to_string(),
                    mac: ch.mac.clone(),
                    hostname: ch.hostname.clone(),
                    kind: "new".into(),
                    details: "新增在线设备".into(),
                    ..Default::default()
                });
            }
            Some(bh) => {
                let mut details = Vec::new();
                if !bh.mac.is_empty() && !ch.mac.is_empty() && bh.mac != ch.mac {
                    details.push(format!("MAC 变更: {} → {}", bh.mac, ch.mac));
                }
                if bh.hostname != ch.hostname && !ch.hostname.is_empty() {
                    let from = if bh.hostname.is_empty() {
                        "—"
                    } else {
                        &bh.hostname
                    };
                    details.push(format!("主机名变更: {} → {}", from, ch.hostname));
                }
                let b_ports: BTreeSet<u16> = bh.ports.iter().map(|p| p.port).collect();
                let c_ports: BTreeSet<u16> = ch.ports.iter().map(|p| p.port).collect();
                let added: Vec<u16> = c_ports.difference(&b_ports).copied().collect();
                let removed: Vec<u16> = b_ports.difference(&c_ports).copied().collect();
                if !added.is_empty() {
                    details.push(format!("新增端口: {:?}", added));
                }
                if !removed.is_empty() {
                    details.push(format!("关闭端口: {:?}", removed));
                }
                if !details.is_empty() {
                    diff.changed_count += 1;
                    diff.changes.push(HostChange {
                        ip: (*ip).to_string(),
                        mac: ch.mac.clone(),
                        hostname: ch.hostname.clone(),
                        kind: "changed".into(),
                        added_ports: added,
                        removed_ports: removed,
                        details: details.join("；"),
                    });
                }
            }
        }
    }

    for (ip, bh) in &base_map {
        if !curr_map.contains_key(ip) {
            diff.offline_count += 1;
            diff.changes.push(HostChange {
                ip: (*ip).to_string(),
                mac: bh.mac.clone(),
                hostname: bh.hostname.clone(),
                kind: "offline".into(),
                details: "设备离线".into(),
                ..Default::default()
            });
        }
    }

    diff.changes.sort_by(|a, b| {
        let ord = |k: &str| match k {
            "new" => 0,
            "changed" => 1,
            _ => 2,
        };
        ord(&a.kind).cmp(&ord(&b.kind)).then_with(|| a.ip.cmp(&b.ip))
    });
    diff
}
