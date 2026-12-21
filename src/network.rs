use crate::model::InterfaceInfo;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

pub const MAX_TARGETS: usize = 65536;

pub fn ip_to_u32(ip: &str) -> Option<u32> {
    ip.trim().parse::<Ipv4Addr>().ok().map(u32::from)
}

pub fn u32_to_ip(n: u32) -> String {
    Ipv4Addr::from(n).to_string()
}

pub fn parse_targets(spec: &str, exclude_spec: &str) -> Result<Vec<String>, String> {
    let included = expand_spec(spec)?;
    if included.is_empty() {
        return Err("未指定有效的扫描目标".to_string());
    }
    let mut excluded = std::collections::HashSet::new();
    if !exclude_spec.trim().is_empty() {
        let ex_list = expand_spec(exclude_spec).map_err(|e| format!("排除列表格式错误: {e}"))?;
        for n in ex_list {
            excluded.insert(n);
        }
    }
    let mut seen = std::collections::HashSet::with_capacity(included.len());
    let mut nums = Vec::with_capacity(included.len());
    for n in included {
        if excluded.contains(&n) || !seen.insert(n) {
            continue;
        }
        nums.push(n);
    }
    if nums.is_empty() {
        return Err("排除后没有剩余的扫描目标".to_string());
    }
    nums.sort_unstable();
    Ok(nums.into_iter().map(u32_to_ip).collect())
}

fn expand_spec(spec: &str) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    for tok in spec.split(|c: char| matches!(c, ',' | ';' | ' ' | '\t' | '\n' | '\r')) {
        let tok = tok.trim();
        if tok.is_empty() {
            continue;
        }
        let expanded = expand_token(tok)?;
        if out.len() + expanded.len() > MAX_TARGETS {
            return Err(format!("目标数量超过上限 {MAX_TARGETS}，请缩小网段范围"));
        }
        out.extend(expanded);
    }
    Ok(out)
}

fn expand_token(tok: &str) -> Result<Vec<u32>, String> {
    if let Some((ip_s, mask_s)) = tok.split_once('/') {
        let ip = ip_s
            .trim()
            .parse::<Ipv4Addr>()
            .map_err(|_| format!("无效的 CIDR: {tok}"))?;
        let ones: u32 = mask_s
            .trim()
            .parse()
            .map_err(|_| format!("无效的 CIDR 掩码: {tok}"))?;
        if ones > 32 {
            return Err(format!("无效的 CIDR 掩码: {tok}"));
        }
        if ones < 16 {
            return Err(format!(
                "网段过大 ({tok})，最大支持 /16 ({MAX_TARGETS} 个地址)"
            ));
        }
        let mask = if ones == 0 {
            0
        } else {
            u32::MAX << (32 - ones)
        };
        let base = u32::from(ip) & mask;
        let count = 1u64 << (32 - ones);
        let (start, end) = if count <= 2 {
            (base, base.saturating_add((count - 1) as u32))
        } else {
            (
                base.saturating_add(1),
                base.saturating_add((count - 2) as u32),
            )
        };
        let mut out = Vec::with_capacity((end - start + 1) as usize);
        let mut cur = start;
        loop {
            out.push(cur);
            if cur == end || cur == u32::MAX {
                break;
            }
            cur += 1;
        }
        return Ok(out);
    }

    if let Some((left, right)) = tok.split_once('-') {
        let left = left.trim();
        let right = right.trim();
        let start_num = ip_to_u32(left).ok_or_else(|| format!("无效的起始 IP: {tok}"))?;
        let end_num = if right.contains('.') {
            ip_to_u32(right).ok_or_else(|| format!("无效的结束 IP: {tok}"))?
        } else {
            let oct: u32 = right
                .parse()
                .map_err(|_| format!("无效的末段范围: {tok}"))?;
            if oct > 255 {
                return Err(format!("无效的末段范围: {tok}"));
            }
            (start_num & 0xFFFF_FF00) | oct
        };
        if end_num < start_num {
            return Err(format!("结束 IP 小于起始 IP: {tok}"));
        }
        let count = (end_num - start_num) as usize + 1;
        if count > MAX_TARGETS {
            return Err(format!("IP 范围过大 ({tok})，上限 {MAX_TARGETS}"));
        }
        let mut out = Vec::with_capacity(count);
        for n in start_num..=end_num {
            out.push(n);
        }
        return Ok(out);
    }

    if let Some(n) = ip_to_u32(tok) {
        return Ok(vec![n]);
    }
    Err(format!("无法识别的目标格式: {tok}"))
}

fn is_private_priority(ip: Ipv4Addr) -> u8 {
    let o = ip.octets();
    if o[0] == 192 && o[1] == 168 {
        0
    } else if o[0] == 10 {
        1
    } else if o[0] == 172 && (16..=31).contains(&o[1]) {
        2
    } else {
        5
    }
}

fn host_count(ones: u8) -> usize {
    if ones >= 32 {
        1
    } else if ones == 31 {
        2
    } else if ones < 16 {
        1 << 16
    } else {
        (1usize << (32 - ones)) - 2
    }
}

pub fn cidr_contains(cidr: &str, ip: Ipv4Addr) -> bool {
    let Some((base_s, ones_s)) = cidr.split_once('/') else {
        return false;
    };
    let (Ok(base), Ok(ones)) = (base_s.parse::<Ipv4Addr>(), ones_s.parse::<u32>()) else {
        return false;
    };
    if ones > 32 {
        return false;
    }
    let mask = if ones == 0 {
        0
    } else {
        u32::MAX << (32 - ones)
    };
    (u32::from(base) & mask) == (u32::from(ip) & mask)
}

pub fn same_subnet(ip_str: &str, ifaces: &[InterfaceInfo]) -> bool {
    let Ok(ip) = ip_str.parse::<Ipv4Addr>() else {
        return false;
    };
    ifaces.iter().any(|info| cidr_contains(&info.cidr, ip))
}

pub fn broadcast_for_ip(ip_str: &str, ifaces: &[InterfaceInfo]) -> String {
    let Ok(ip) = ip_str.parse::<Ipv4Addr>() else {
        return "255.255.255.255".to_string();
    };
    for info in ifaces {
        if cidr_contains(&info.cidr, ip) && !info.broadcast.is_empty() {
            return info.broadcast.clone();
        }
    }
    "255.255.255.255".to_string()
}

/// NetBIOS UDP 137 NBSTAT query for Windows/Samba computer names.
pub fn netbios_name(ip: &str, timeout: Duration) -> String {
    let Ok(addr) = format!("{ip}:137").parse::<SocketAddrV4>() else {
        return String::new();
    };
    let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
        return String::new();
    };
    let t = timeout.max(Duration::from_millis(180));
    let _ = sock.set_read_timeout(Some(t));
    let _ = sock.set_write_timeout(Some(t));
    if sock.connect(addr).is_err() {
        return String::new();
    }
    let mut req = [0u8; 50];
    req[0] = 0x82;
    req[1] = 0x28;
    req[4] = 0x00;
    req[5] = 0x01;
    req[12] = 0x20;
    req[13] = b'C';
    req[14] = b'K';
    for b in &mut req[15..45] {
        *b = b'A';
    }
    req[46] = 0x00;
    req[47] = 0x21;
    req[48] = 0x00;
    req[49] = 0x01;
    if sock.send(&req).is_err() {
        return String::new();
    }
    let mut buf = [0u8; 1024];
    let Ok(n) = sock.recv(&mut buf) else {
        return String::new();
    };
    if n < 57 {
        return String::new();
    }
    let num_names = buf[56] as usize;
    let mut off = 57;
    for _ in 0..num_names {
        if off + 18 > n {
            break;
        }
        let name_raw = &buf[off..off + 15];
        let suffix = buf[off + 15];
        let flags = u16::from_be_bytes([buf[off + 16], buf[off + 17]]);
        let is_group = (flags & 0x8000) != 0;
        if suffix == 0x00 && !is_group {
            let cleaned: String = name_raw
                .iter()
                .copied()
                .filter(|&c| (0x20..=0x7E).contains(&c))
                .map(|c| c as char)
                .collect();
            let trimmed = cleaned.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        off += 18;
    }
    String::new()
}

/// Reverse DNS PTR lookup (Windows uses WinSock getnameinfo with no extra dependencies).
#[cfg(windows)]
pub fn reverse_dns(ip: &str) -> String {
    use windows_sys::Win32::Networking::WinSock::{
        getnameinfo, AF_INET, IN_ADDR, IN_ADDR_0, NI_NAMEREQD, SOCKADDR, SOCKADDR_IN,
    };
    let Ok(v4) = ip.parse::<Ipv4Addr>() else {
        return String::new();
    };
    let octs = v4.octets();
    let s_addr = u32::from_ne_bytes(octs);
    let sa = SOCKADDR_IN {
        sin_family: AF_INET,
        sin_port: 0,
        sin_addr: IN_ADDR {
            S_un: IN_ADDR_0 { S_addr: s_addr },
        },
        sin_zero: [0; 8],
    };
    let mut host = [0u8; 256];
    let rc = unsafe {
        getnameinfo(
            &sa as *const SOCKADDR_IN as *const SOCKADDR,
            std::mem::size_of::<SOCKADDR_IN>() as i32,
            host.as_mut_ptr(),
            host.len() as u32,
            std::ptr::null_mut(),
            0,
            NI_NAMEREQD as i32,
        )
    };
    if rc != 0 {
        return String::new();
    }
    let end = host.iter().position(|&b| b == 0).unwrap_or(host.len());
    let s = String::from_utf8_lossy(&host[..end])
        .trim()
        .trim_end_matches('.')
        .to_string();
    let lower = s.to_ascii_lowercase();
    if s == ip
        || matches!(
            lower.as_str(),
            "" | "bogon" | "localhost" | "localhost.localdomain" | "unknown" | "invalid" | "none" | "null"
        )
    {
        String::new()
    } else {
        s
    }
}

#[cfg(not(windows))]
pub fn reverse_dns(_ip: &str) -> String {
    String::new()
}

#[cfg(windows)]
pub fn list_interfaces() -> Vec<InterfaceInfo> {
    use crate::oui;
    use windows_sys::Win32::Foundation::ERROR_BUFFER_OVERFLOW;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GAA_FLAG_INCLUDE_PREFIX, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER,
        GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH,
    };
    use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows_sys::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};

    const IF_TYPE_SOFTWARE_LOOPBACK: u32 = 24;

    let flags = GAA_FLAG_INCLUDE_PREFIX
        | GAA_FLAG_SKIP_ANYCAST
        | GAA_FLAG_SKIP_MULTICAST
        | GAA_FLAG_SKIP_DNS_SERVER;
    let mut size: u32 = 16 * 1024;
    let mut buf: Vec<u8> = vec![0u8; size as usize];

    for _ in 0..3 {
        let ret = unsafe {
            GetAdaptersAddresses(
                AF_INET as u32,
                flags,
                std::ptr::null_mut(),
                buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH,
                &mut size,
            )
        };
        if ret == 0 {
            break;
        }
        if ret == ERROR_BUFFER_OVERFLOW {
            buf.resize(size as usize, 0);
            continue;
        }
        return Vec::new();
    }

    let mut out = Vec::new();
    let mut ptr = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
    while !ptr.is_null() {
        let adapter = unsafe { &*ptr };
        if adapter.OperStatus == IfOperStatusUp && adapter.IfType != IF_TYPE_SOFTWARE_LOOPBACK {
            let name = unsafe { wide_ptr_to_string(adapter.FriendlyName) };
            let mac = if adapter.PhysicalAddressLength == 6 {
                let a = &adapter.PhysicalAddress;
                oui::normalize_mac(&format!(
                    "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                    a[0], a[1], a[2], a[3], a[4], a[5]
                ))
            } else {
                String::new()
            };

            let mut uaddr = adapter.FirstUnicastAddress;
            while !uaddr.is_null() {
                let ua = unsafe { &*uaddr };
                let sa = ua.Address.lpSockaddr;
                if !sa.is_null() && unsafe { (*sa).sa_family } == AF_INET {
                    let sin = unsafe { &*(sa as *const SOCKADDR_IN) };
                    let bytes = unsafe { sin.sin_addr.S_un.S_addr }.to_ne_bytes();
                    let ip4 = Ipv4Addr::from(bytes);
                    let ones = ua.OnLinkPrefixLength;
                    if !ip4.is_loopback() && !ip4.is_link_local() && ones > 0 && ones <= 32 {
                        let mask_u32 = u32::MAX << (32 - ones);
                        let net_u32 = u32::from(ip4) & mask_u32;
                        let bcast_u32 = net_u32 | !mask_u32;
                        let cidr = format!("{}/{}", Ipv4Addr::from(net_u32), ones);
                        let mask_str = Ipv4Addr::from(mask_u32).to_string();
                        let bcast_str = Ipv4Addr::from(bcast_u32).to_string();
                        out.push(InterfaceInfo {
                            friendly: format!("{name} ({cidr})"),
                            name: name.clone(),
                            ip: ip4.to_string(),
                            cidr,
                            mask: mask_str,
                            mac: mac.clone(),
                            broadcast: bcast_str,
                            is_up: true,
                            host_count: host_count(ones),
                        });
                    }
                }
                uaddr = ua.Next;
            }
        }
        ptr = adapter.Next;
    }

    out.sort_by(|a, b| {
        let pa = a
            .ip
            .parse::<Ipv4Addr>()
            .map(is_private_priority)
            .unwrap_or(9);
        let pb = b
            .ip
            .parse::<Ipv4Addr>()
            .map(is_private_priority)
            .unwrap_or(9);
        pa.cmp(&pb).then_with(|| a.cidr.cmp(&b.cidr))
    });
    out
}

#[cfg(windows)]
unsafe fn wide_ptr_to_string(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    unsafe {
        while *ptr.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
    }
}

#[cfg(not(windows))]
pub fn list_interfaces() -> Vec<InterfaceInfo> {
    Vec::new()
}

/// Zero-privilege Windows SendARP (via iphlpapi.dll).
#[cfg(windows)]
pub fn send_arp(ip_str: &str) -> Option<(String, f64)> {
    use windows_sys::Win32::NetworkManagement::IpHelper::SendARP;
    let ip4: Ipv4Addr = ip_str.parse().ok()?;
    let dest_ip = u32::from_ne_bytes(ip4.octets());
    let mut mac_addr = [0u8; 8];
    let mut addr_len: u32 = 6;
    let start = Instant::now();
    let ret = unsafe { SendARP(dest_ip, 0, mac_addr.as_mut_ptr() as *mut _, &mut addr_len) };
    let rtt_ms = start.elapsed().as_secs_f64() * 1000.0;
    if ret != 0 || addr_len < 6 {
        return None;
    }
    let mac = format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        mac_addr[0], mac_addr[1], mac_addr[2], mac_addr[3], mac_addr[4], mac_addr[5]
    );
    if mac == "00:00:00:00:00:00" {
        return None;
    }
    Some((mac, rtt_ms))
}

#[cfg(not(windows))]
pub fn send_arp(_ip_str: &str) -> Option<(String, f64)> {
    None
}

/// Read OS IPv4 -> MAC neighbor cache using GetIpNetTable.
#[cfg(windows)]
pub fn read_arp_table() -> std::collections::HashMap<String, String> {
    use crate::oui;
    use windows_sys::Win32::NetworkManagement::IpHelper::GetIpNetTable;
    let mut res = std::collections::HashMap::new();
    let mut size: u32 = 0;
    unsafe {
        GetIpNetTable(std::ptr::null_mut(), &mut size, 0);
    }
    if size == 0 {
        return res;
    }
    let mut buf = vec![0u8; size as usize];
    let ret = unsafe { GetIpNetTable(buf.as_mut_ptr() as *mut _, &mut size, 0) };
    if ret != 0 || buf.len() < 4 {
        return res;
    }
    let count = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    const ROW_SIZE: usize = 24;
    for i in 0..count {
        let off = 4 + i * ROW_SIZE;
        if off + ROW_SIZE > buf.len() {
            break;
        }
        let phys_len = u32::from_le_bytes([buf[off + 4], buf[off + 5], buf[off + 6], buf[off + 7]]);
        if phys_len != 6 {
            continue;
        }
        let typ = u32::from_le_bytes([buf[off + 20], buf[off + 21], buf[off + 22], buf[off + 23]]);
        if typ != 3 && typ != 4 {
            continue;
        }
        let ip = Ipv4Addr::new(buf[off + 16], buf[off + 17], buf[off + 18], buf[off + 19]);
        let mac = oui::normalize_mac(&format!(
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            buf[off + 8],
            buf[off + 9],
            buf[off + 10],
            buf[off + 11],
            buf[off + 12],
            buf[off + 13]
        ));
        if mac != "00:00:00:00:00:00" && mac != "FF:FF:FF:FF:FF:FF" {
            res.insert(ip.to_string(), mac);
        }
    }
    res
}

#[cfg(not(windows))]
pub fn read_arp_table() -> std::collections::HashMap<String, String> {
    std::collections::HashMap::new()
}

/// Zero-privilege ICMP echo via Windows iphlpapi IcmpSendEcho. Returns (rtt_ms, ttl).
#[cfg(windows)]
pub fn icmp_ping(ip_str: &str, timeout: Duration) -> Option<(f64, u8)> {
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, ICMP_ECHO_REPLY,
    };

    let ip4: Ipv4Addr = ip_str.parse().ok()?;
    let handle = unsafe { IcmpCreateFile() };
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return None;
    }

    let dest_ip = u32::from_ne_bytes(ip4.octets());
    let payload = b"ipscan-ping";
    let timeout_ms = (timeout.as_millis() as u32).max(100);
    let reply_size = std::mem::size_of::<ICMP_ECHO_REPLY>() + payload.len() + 32;
    let mut reply_buf = vec![0u8; reply_size];

    let start = Instant::now();
    let ret = unsafe {
        IcmpSendEcho(
            handle,
            dest_ip,
            payload.as_ptr() as *const _,
            payload.len() as u16,
            std::ptr::null(),
            reply_buf.as_mut_ptr() as *mut _,
            reply_buf.len() as u32,
            timeout_ms,
        )
    };
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    unsafe {
        IcmpCloseHandle(handle);
    }

    if ret == 0 {
        return None;
    }
    let reply = unsafe { &*(reply_buf.as_ptr() as *const ICMP_ECHO_REPLY) };
    if reply.Status != 0 {
        return None;
    }
    let reported_ms = reply.RoundTripTime as f64;
    let rtt_ms = if reported_ms > 0.0 && elapsed_ms > reported_ms + 5.0 {
        reported_ms
    } else {
        elapsed_ms
    };
    Some((rtt_ms, reply.Options.Ttl))
}

#[cfg(not(windows))]
pub fn icmp_ping(_ip_str: &str, _timeout: Duration) -> Option<(f64, u8)> {
    None
}

/// Ask OS to trim idle process working set (mirrors Go's TrimMemory).
#[cfg(windows)]
pub fn trim_memory() {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
    unsafe {
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[cfg(not(windows))]
pub fn trim_memory() {}

/// Quick check whether a TCP connection completes within `timeout`.
pub fn dial_tcp(ip: &str, port: u16, timeout: Duration) -> Option<f64> {
    let addr: std::net::SocketAddr = format!("{ip}:{port}").parse().ok()?;
    let start = Instant::now();
    let stream = std::net::TcpStream::connect_timeout(&addr, timeout).ok()?;
    let rtt = start.elapsed().as_secs_f64() * 1000.0;
    drop(stream);
    Some(rtt)
}

/// Read helper that tolerates WouldBlock / TimedOut when partial data arrived.
pub fn read_some(stream: &mut impl Read, buf: &mut [u8]) -> usize {
    match stream.read(buf) {
        Ok(n) => n,
        Err(_) => 0,
    }
}

#[allow(dead_code)]
pub fn write_all_quiet(stream: &mut impl Write, data: &[u8]) -> bool {
    stream.write_all(data).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_targets() {
        let ips = parse_targets("192.168.1.1-5, 192.168.1.10", "192.168.1.3").unwrap();
        assert_eq!(
            ips,
            vec![
                "192.168.1.1",
                "192.168.1.2",
                "192.168.1.4",
                "192.168.1.5",
                "192.168.1.10"
            ]
        );
        let cidr = parse_targets("10.0.0.0/30", "").unwrap();
        assert_eq!(cidr, vec!["10.0.0.1", "10.0.0.2"]);
    }
}
