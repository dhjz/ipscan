use crate::oui;
use std::net::UdpSocket;
use std::process::Command;

pub fn send_wol(mac_str: &str, broadcast_ip: &str, port: u16) -> Result<(), String> {
    let norm = oui::normalize_mac(mac_str);
    let hex_str = norm.replace(':', "");
    if hex_str.len() != 12 {
        return Err(format!("无效的 MAC 地址: {mac_str}"));
    }
    let mut mac_bytes = [0u8; 6];
    for i in 0..6 {
        mac_bytes[i] = u8::from_str_radix(&hex_str[i * 2..i * 2 + 2], 16)
            .map_err(|_| format!("解析 MAC 地址失败: {mac_str}"))?;
    }
    let mut packet = [0xFFu8; 102];
    for i in 1..=16 {
        packet[i * 6..(i + 1) * 6].copy_from_slice(&mac_bytes);
    }
    let bc = if broadcast_ip.trim().is_empty() {
        "255.255.255.255"
    } else {
        broadcast_ip.trim()
    };
    let ports: Vec<u16> = if port > 0 { vec![port] } else { vec![9, 7] };
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("创建 UDP 套接字失败: {e}"))?;
    let _ = sock.set_broadcast(true);
    let mut sent = false;
    let mut last_err = String::new();
    for p in ports {
        match sock.send_to(&packet, format!("{bc}:{p}")) {
            Ok(_) => sent = true,
            Err(e) => last_err = e.to_string(),
        }
    }
    if sent {
        Ok(())
    } else {
        Err(format!("发送 WOL 魔术包失败: {last_err}"))
    }
}

pub fn open_url(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        Err("当前平台暂未实现".into())
    }
}

pub fn open_folder(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("当前平台暂未实现".into())
    }
}

pub fn launch_rdp(ip: &str, port: u16) -> Result<(), String> {
    let target = if port > 0 && port != 3389 {
        format!("{ip}:{port}")
    } else {
        ip.to_string()
    };
    #[cfg(windows)]
    {
        Command::new("mstsc")
            .arg(format!("/v:{target}"))
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = target;
        Err("当前平台暂未实现".into())
    }
}

pub fn launch_ssh(ip: &str, port: u16, user: &str, putty_path: &str) -> Result<(), String> {
    let putty = putty_path.trim();
    if !putty.is_empty() {
        let mut cmd = Command::new(putty);
        cmd.arg("-ssh");
        if port > 0 {
            cmd.args(["-P", &port.to_string()]);
        }
        let dest = if !user.is_empty() {
            format!("{user}@{ip}")
        } else {
            ip.to_string()
        };
        cmd.arg(dest);
        cmd.spawn().map_err(|e| e.to_string())?;
        return Ok(());
    }

    let dest = if !user.is_empty() {
        format!("{user}@{ip}")
    } else {
        ip.to_string()
    };
    let ssh_cmd = if port > 0 && port != 22 {
        format!("ssh {dest} -p {port}")
    } else {
        format!("ssh {dest}")
    };
    spawn_terminal(&ssh_cmd)
}

pub fn launch_ping(ip: &str) -> Result<(), String> {
    spawn_terminal(&format!("ping -t {ip}"))
}

pub fn launch_telnet(ip: &str, port: u16) -> Result<(), String> {
    let p = if port > 0 { port } else { 23 };
    spawn_terminal(&format!("telnet {ip} {p}"))
}

pub fn launch_vnc(ip: &str, port: u16) -> Result<(), String> {
    let p = if port > 0 { port } else { 5900 };
    open_url(&format!("vnc://{ip}:{p}"))
}

fn spawn_terminal(command: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        if Command::new("wt")
            .args(["cmd", "/k", command])
            .spawn()
            .is_ok()
        {
            return Ok(());
        }
        Command::new("cmd")
            .args(["/c", "start", "cmd", "/k", command])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = command;
        Err("当前平台暂未实现".into())
    }
}

/// Native Windows Open File dialog for picking PuTTY executable.
#[cfg(windows)]
pub fn pick_putty_exe() -> Option<String> {
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    let filter: Vec<u16> = "可执行文件 (*.exe)\0*.exe\0所有文件 (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title: Vec<u16> = "选择 PuTTY 可执行文件\0".encode_utf16().collect();
    let mut buf = vec![0u16; 512];
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST;
    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok != 0 {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn pick_putty_exe() -> Option<String> {
    None
}

/// Native Windows Save File dialog for exporting CSV/JSON/HTML.
#[cfg(windows)]
pub fn pick_save_path(default_name: &str, filter_label: &str, ext: &str) -> Option<String> {
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    let filter_str = format!("{filter_label} (*.{ext})\0*.{ext}\0所有文件 (*.*)\0*.*\0\0");
    let filter: Vec<u16> = filter_str.encode_utf16().collect();
    let def_ext: Vec<u16> = format!("{ext}\0").encode_utf16().collect();
    let title: Vec<u16> = "导出扫描报告\0".encode_utf16().collect();
    let mut buf = vec![0u16; 512];
    let init: Vec<u16> = default_name.encode_utf16().collect();
    let copy_len = init.len().min(buf.len() - 1);
    buf[..copy_len].copy_from_slice(&init[..copy_len]);

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrDefExt = def_ext.as_ptr();
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST;
    let ok = unsafe { GetSaveFileNameW(&mut ofn) };
    if ok != 0 {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn pick_save_path(_default_name: &str, _filter_label: &str, _ext: &str) -> Option<String> {
    None
}
