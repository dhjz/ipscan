use crate::model::{PortResult, ScanProfile, TlsCertInfo};
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::time::Duration;

pub const DISCOVERY_TCP_PORTS: &[u16] = &[80, 443, 22, 445, 3389, 139, 135, 8080, 53];

pub fn built_in_profiles() -> Vec<ScanProfile> {
    vec![
        ScanProfile {
            id: "host_only".into(),
            name: "仅发现主机".into(),
            ports: String::new(),
            description: "仅执行 ARP / ICMP / 常见端口存活发现与主机名 / MAC 识别".into(),
            enable_udp: false,
            built_in: true,
        },
        ScanProfile {
            id: "top30".into(),
            name: "常用 Top 30".into(),
            ports: "21,22,23,25,53,80,110,111,135,139,143,443,445,515,548,554,993,995,1433,1521,1883,2049,3306,3389,5000,5432,5900,6379,8080,8443".into(),
            description: "覆盖 SSH、HTTP/HTTPS、SMB、RDP、常见数据库、NAS 与摄像头端口".into(),
            enable_udp: false,
            built_in: true,
        },
        ScanProfile {
            id: "ops100".into(),
            name: "运维常用 100".into(),
            ports: "20,21,22,23,25,49,53,67,69,79,80,81,88,110,111,119,123,135,137,139,143,161,179,389,443,445,465,500,512,513,514,515,548,554,587,631,636,873,902,993,995,1025,1080,1194,1433,1521,1701,1723,1883,2049,2082,2083,2181,2222,2375,2376,3000,3128,3268,3306,3389,3690,4443,4848,5000,5001,5060,5353,5432,5555,5601,5672,5900,5901,5985,5986,6000,6379,6443,7001,7070,7474,8000,8008,8080,8081,8088,8090,8161,8200,8443,8888,9000,9042,9090,9092,9100,9200,9300,11211,27017".into(),
            description: "适合机房/研发内网，覆盖常见中间件、K8s、Docker、监控与数据库".into(),
            enable_udp: true,
            built_in: true,
        },
        ScanProfile {
            id: "web".into(),
            name: "Web 与管理后台".into(),
            ports: "80,81,82,88,443,3000,4443,5000,5001,7001,8000,8001,8008,8080,8081,8088,8090,8181,8443,8888,9000,9090,9443,10000".into(),
            description: "快速发现路由器、NAS、中间件、控制台和 Web 服务".into(),
            enable_udp: false,
            built_in: true,
        },
        ScanProfile {
            id: "full".into(),
            name: "全端口 (1-65535)".into(),
            ports: "1-65535".into(),
            description: "全面扫描全部 TCP 端口，建议仅对少数主机或小网段启用".into(),
            enable_udp: false,
            built_in: true,
        },
    ]
}

pub fn parse_ports(spec: &str) -> Result<Vec<u16>, String> {
    let spec = spec.trim();
    if spec.is_empty() {
        return Ok(Vec::new());
    }
    let mut set = BTreeSet::new();
    for tok in spec.split(|c: char| matches!(c, ',' | ';' | ' ' | '\t' | '\n' | '\r')) {
        let tok = tok.trim();
        if tok.is_empty() {
            continue;
        }
        if let Some((s_str, e_str)) = tok.split_once('-') {
            let s: u16 = s_str
                .trim()
                .parse()
                .map_err(|_| format!("无效的端口范围: {tok}"))?;
            let e: u16 = e_str
                .trim()
                .parse()
                .map_err(|_| format!("无效的端口范围: {tok}"))?;
            if s < 1 || s > e {
                return Err(format!("无效的端口范围: {tok}"));
            }
            for p in s..=e {
                set.insert(p);
            }
        } else {
            let p: u16 = tok.parse().map_err(|_| format!("无效的端口号: {tok}"))?;
            if p < 1 {
                return Err(format!("无效的端口号: {tok}"));
            }
            set.insert(p);
        }
    }
    Ok(set.into_iter().collect())
}

pub fn service_name(port: u16, proto: &str) -> &'static str {
    if proto == "udp" {
        return match port {
            53 => "dns",
            67 | 68 => "dhcp",
            69 => "tftp",
            123 => "ntp",
            137 => "netbios-ns",
            161 => "snmp",
            514 => "syslog",
            1900 => "ssdp",
            5353 => "mdns",
            _ => "unknown",
        };
    }
    match port {
        20 => "ftp-data",
        21 => "ftp",
        22 => "ssh",
        23 => "telnet",
        25 => "smtp",
        49 => "tacacs",
        53 => "dns",
        67 => "dhcp",
        69 => "tftp",
        79 => "finger",
        80 => "http",
        81 | 82 => "http-alt",
        88 => "kerberos",
        110 => "pop3",
        111 => "rpcbind",
        119 => "nntp",
        123 => "ntp",
        135 => "msrpc",
        137 => "netbios-ns",
        139 => "netbios-ssn",
        143 => "imap",
        161 => "snmp",
        179 => "bgp",
        389 => "ldap",
        443 => "https",
        445 => "smb",
        465 => "smtps",
        500 => "isakmp",
        512 => "exec",
        513 => "login",
        514 => "syslog",
        515 => "lpd",
        548 => "afp",
        554 => "rtsp",
        587 => "submission",
        631 => "ipp",
        636 => "ldaps",
        873 => "rsync",
        902 => "vmware-auth",
        993 => "imaps",
        995 => "pop3s",
        1025 => "rpc",
        1080 => "socks",
        1194 => "openvpn",
        1433 => "mssql",
        1521 => "oracle",
        1701 => "l2tp",
        1723 => "pptp",
        1883 => "mqtt",
        2049 => "nfs",
        2082 => "cpanel",
        2083 => "cpanel-ssl",
        2181 => "zookeeper",
        2222 => "ssh-alt",
        2375 => "docker",
        2376 => "docker-tls",
        3000 => "http-dev",
        3128 => "squid-proxy",
        3268 => "ldap-gc",
        3306 => "mysql",
        3389 => "rdp",
        3690 => "svn",
        4443 => "https-alt",
        4848 => "glassfish",
        5000 => "http-app",
        5001 => "https-app",
        5060 => "sip",
        5353 => "mdns",
        5432 => "postgresql",
        5555 => "adb",
        5601 => "kibana",
        5672 => "amqp",
        5900 => "vnc",
        5901 => "vnc-1",
        5985 => "winrm-http",
        5986 => "winrm-https",
        6000 => "x11",
        6379 => "redis",
        6443 => "k8s-api",
        7001 => "weblogic",
        7070 => "anydesk",
        7474 => "neo4j",
        8000 | 8001 | 8008 | 8081 | 8088 | 8090 | 8181 | 8888 => "http-alt",
        8080 => "http-proxy",
        8161 => "activemq",
        8200 => "vault",
        8443 | 9443 => "https-alt",
        9000 => "portainer",
        9042 => "cassandra",
        9090 => "prometheus",
        9092 => "kafka",
        9100 => "node-exporter",
        9200 => "elasticsearch",
        9300 => "es-cluster",
        10000 => "webmin",
        11211 => "memcached",
        27017 => "mongodb",
        _ => "unknown",
    }
}

pub fn guess_os_hint(ttl: u8, ports: &[PortResult]) -> String {
    let has = |p: u16| ports.iter().any(|r| r.port == p);
    for p in ports {
        let b = p.banner.to_ascii_lowercase();
        if b.contains("ubuntu") {
            return "Linux (Ubuntu)".into();
        }
        if b.contains("debian") {
            return "Linux (Debian)".into();
        }
        if b.contains("centos") || b.contains("rhel") {
            return "Linux (RHEL/CentOS)".into();
        }
        if b.contains("synology") {
            return "Synology DSM".into();
        }
    }
    if has(3389) || has(5985) || has(5986) || (has(135) && has(445)) {
        return "Windows".into();
    }
    if has(548) && has(22) {
        return "macOS".into();
    }
    if has(5000) && has(5001) {
        return "NAS / Web 设备".into();
    }
    if has(554) {
        return "监控/媒体设备".into();
    }
    if has(9100) && has(631) {
        return "网络打印机".into();
    }
    if ttl > 0 {
        if ttl <= 64 {
            return if has(22) {
                "Linux / Unix".into()
            } else {
                "Linux / 网络设备".into()
            };
        } else if ttl <= 128 {
            return "Windows".into();
        } else {
            return "网络设备 / Solaris".into();
        }
    }
    String::new()
}

pub fn fingerprint_tcp(ip: &str, res: &mut PortResult, timeout: Duration) {
    let timeout = timeout.max(Duration::from_millis(400));
    if res.service.is_empty() || res.service == "unknown" {
        res.service = service_name(res.port, "tcp").to_string();
    }
    match res.port {
        443 | 8443 | 4443 | 9443 | 5001 | 6443 | 2376 | 5986 | 2083 => {
            if probe_tls_and_http(ip, res, timeout) {
                return;
            }
        }
        80 | 81 | 82 | 88 | 3000 | 5000 | 7001 | 8000 | 8001 | 8008 | 8080 | 8081 | 8088
        | 8090 | 8181 | 8888 | 9000 | 9090 | 9200 | 10000 => {
            if probe_http(ip, res, timeout) {
                return;
            }
        }
        6379 => {
            if probe_redis(ip, res, timeout) {
                return;
            }
        }
        3389 => {
            res.service = "rdp".into();
            res.product = "Remote Desktop (RDP)".into();
            return;
        }
        445 => {
            res.service = "smb".into();
            res.product = "Windows/Samba SMB".into();
            return;
        }
        135 => {
            res.service = "msrpc".into();
            res.product = "Microsoft RPC".into();
            return;
        }
        _ => {}
    }

    let banner = read_generic_banner(ip, res.port, timeout);
    if !banner.is_empty() {
        res.banner = banner;
        enrich_from_banner(res);
        return;
    }

    if res.service == "unknown" || res.service.starts_with("http") {
        if probe_http(ip, res, timeout) {
            return;
        }
        let _ = probe_tls_and_http(ip, res, timeout);
    }
}

fn read_generic_banner(ip: &str, port: u16, timeout: Duration) -> String {
    let Ok(addr) = format!("{ip}:{port}").parse::<SocketAddr>() else {
        return String::new();
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return String::new();
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let mut buf = [0u8; 512];
    let n = crate::network::read_some(&mut stream, &mut buf);
    if n == 0 {
        return String::new();
    }
    clean_banner(&buf[..n])
}

fn probe_redis(ip: &str, res: &mut PortResult, timeout: Duration) -> bool {
    let Ok(addr) = format!("{ip}:{}", res.port).parse::<SocketAddr>() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let _ = stream.write_all(b"PING\r\n");
    let mut buf = [0u8; 256];
    let n = crate::network::read_some(&mut stream, &mut buf);
    if n == 0 {
        return false;
    }
    let s = clean_banner(&buf[..n]);
    res.banner = s.clone();
    if s.contains("PONG") || s.contains("NOAUTH") || s.contains("ERR") {
        res.service = "redis".into();
        if s.contains("NOAUTH") {
            res.product = "Redis (需要认证)".into();
        } else if s.contains("PONG") {
            res.product = "Redis (未设密码!)".into();
        } else {
            res.product = "Redis".into();
        }
        return true;
    }
    false
}

fn probe_http(ip: &str, res: &mut PortResult, timeout: Duration) -> bool {
    let Ok(addr) = format!("{ip}:{}", res.port).parse::<SocketAddr>() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return false;
    };
    let io_t = timeout + Duration::from_millis(600);
    let _ = stream.set_read_timeout(Some(io_t));
    let _ = stream.set_write_timeout(Some(io_t));
    let req = format!(
        "GET / HTTP/1.1\r\nHost: {ip}\r\nUser-Agent: IPScan/1.0\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }
    parse_http_response(&mut stream, res, false)
}

fn probe_tls_and_http(ip: &str, res: &mut PortResult, timeout: Duration) -> bool {
    let Ok(addr) = format!("{ip}:{}", res.port).parse::<SocketAddr>() else {
        return false;
    };
    let Ok(tcp) = TcpStream::connect_timeout(&addr, timeout) else {
        return false;
    };
    let io_t = timeout + Duration::from_millis(700);
    let _ = tcp.set_read_timeout(Some(io_t));
    let _ = tcp.set_write_timeout(Some(io_t));

    // Intentional: LAN devices routinely present self-signed certificates.
    let Ok(connector) = native_tls::TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
    else {
        return false;
    };
    let Ok(mut tls) = connector.connect(ip, tcp) else {
        return false;
    };

    if let Ok(Some(cert)) = tls.peer_certificate() {
        if let Ok(der) = cert.to_der() {
            res.tls = parse_x509_summary(&der);
        }
    }

    let req = format!(
        "GET / HTTP/1.1\r\nHost: {ip}\r\nUser-Agent: IPScan/1.0\r\nConnection: close\r\n\r\n"
    );
    if tls.write_all(req.as_bytes()).is_err() {
        return res.tls.is_some();
    }
    parse_http_response(&mut tls, res, true) || res.tls.is_some()
}

fn parse_http_response(r: &mut impl Read, res: &mut PortResult, is_tls: bool) -> bool {
    let mut raw = Vec::with_capacity(8192);
    let mut tmp = [0u8; 2048];
    while raw.len() < 24 * 1024 {
        match r.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => raw.extend_from_slice(&tmp[..n]),
            Err(_) => break,
        }
    }
    if raw.is_empty() {
        return false;
    }
    let text = String::from_utf8_lossy(&raw);
    let Some(first_line) = text.lines().next() else {
        return false;
    };
    if !first_line.starts_with("HTTP/") {
        return false;
    }
    if let Some(code) = first_line.split_whitespace().nth(1) {
        if let Ok(c) = code.parse::<u16>() {
            res.http_code = c;
        }
    }
    if res.service.is_empty() || res.service == "unknown" {
        res.service = if is_tls { "https" } else { "http" }.into();
    }

    let (head, body) = if let Some(idx) = text.find("\r\n\r\n") {
        (&text[..idx], &text[idx + 4..])
    } else if let Some(idx) = text.find("\n\n") {
        (&text[..idx], &text[idx + 2..])
    } else {
        (text.as_ref(), "")
    };

    for line in head.lines().skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if kl == "server" {
                res.server = truncate(val, 80);
            } else if kl == "x-powered-by" && res.product.is_empty() {
                res.product = truncate(val, 60);
            }
        }
    }

    if let Some(title) = extract_html_title(body) {
        if res.http_code == 400 && title.to_ascii_lowercase().contains("sent to https port") {
            res.service = "https".into();
        }
        if res.http_code < 400 {
            res.http_title = truncate(&title, 90);
        }
    }

    let mut sum = Vec::new();
    if res.http_code > 0 {
        sum.push(format!("HTTP {}", res.http_code));
    }
    if !res.server.is_empty() {
        sum.push(res.server.clone());
    }
    if !res.http_title.is_empty() {
        sum.push(format!("「{}」", res.http_title));
    }
    if !sum.is_empty() {
        res.banner = sum.join(" · ");
    }
    true
}

fn extract_html_title(body: &str) -> Option<String> {
    let lower = body.to_ascii_lowercase();
    let start_tag = lower.find("<title")?;
    let after_gt = lower[start_tag..].find('>')? + start_tag + 1;
    let end_tag = lower[after_gt..].find("</title>")? + after_gt;
    let raw = &body[after_gt..end_tag];
    let decoded = raw
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ");
    let collapsed = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        None
    } else {
        Some(collapsed)
    }
}

fn enrich_from_banner(res: &mut PortResult) {
    let b = &res.banner;
    let bl = b.to_ascii_lowercase();
    if b.starts_with("SSH-") {
        res.service = "ssh".into();
        res.product = truncate(b, 64);
    } else if b.starts_with("RFB ") {
        res.service = "vnc".into();
        res.product = format!("VNC {}", truncate(b, 32));
    } else if b.starts_with("220") {
        if res.port == 21 || bl.contains("ftp") {
            res.service = "ftp".into();
        } else if res.port == 25 || res.port == 587 || bl.contains("smtp") || bl.contains("esmtp") {
            res.service = "smtp".into();
        }
        res.product = truncate(b, 64);
    } else if bl.contains("mysql") || bl.contains("mariadb") {
        res.service = "mysql".into();
        res.product = if bl.contains("mariadb") {
            "MariaDB"
        } else {
            "MySQL"
        }
        .into();
    } else if bl.starts_with("+ok") {
        res.service = "pop3".into();
    } else if bl.contains("imap") {
        res.service = "imap".into();
    }
}

pub fn probe_common_udp(ip: &str, timeout: Duration) -> Vec<PortResult> {
    let timeout = timeout.max(Duration::from_millis(250));
    let mut results = Vec::new();
    let mut ntp_payload = [0u8; 48];
    ntp_payload[0] = 0x1B;

    let probes: [(u16, &str, &[u8]); 4] = [
        (
            53,
            "dns",
            &[
                0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x09, b'l',
                b'o', b'c', b'a', b'l', b'h', b'o', b's', b't', 0x00, 0x00, 0x01, 0x00, 0x01,
            ],
        ),
        (123, "ntp", &ntp_payload),
        (
            161,
            "snmp",
            &[
                0x30, 0x26, 0x02, 0x01, 0x00, 0x04, 0x06, b'p', b'u', b'b', b'l', b'i', b'c', 0xa0,
                0x19, 0x02, 0x04, 0x01, 0x02, 0x03, 0x04, 0x02, 0x01, 0x00, 0x02, 0x01, 0x00, 0x30,
                0x0b, 0x30, 0x09, 0x06, 0x05, 0x2b, 0x06, 0x01, 0x02, 0x01, 0x05, 0x00,
            ],
        ),
        (
            1900,
            "ssdp",
            b"M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: ssdp:all\r\n\r\n",
        ),
    ];

    for (port, service, payload) in probes {
        let Ok(addr) = format!("{ip}:{port}").parse::<SocketAddr>() else {
            continue;
        };
        let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
            continue;
        };
        let _ = sock.set_read_timeout(Some(timeout));
        let _ = sock.set_write_timeout(Some(timeout));
        if sock.connect(addr).is_err() {
            continue;
        }
        let start = std::time::Instant::now();
        if sock.send(payload).is_err() {
            continue;
        }
        let mut buf = [0u8; 1024];
        let Ok(n) = sock.recv(&mut buf) else {
            continue;
        };
        let rtt = start.elapsed().as_secs_f64() * 1000.0;
        let data = &buf[..n];
        let banner = match port {
            53 if n >= 12 && (data[2] & 0x80) != 0 => "DNS 响应正常".to_string(),
            123 if n >= 48 => format!("NTP 服务器 (Stratum {})", data[1]),
            161 if n > 10 && data[0] == 0x30 => "SNMP v1/v2c (public)".to_string(),
            1900 => {
                let s = String::from_utf8_lossy(data);
                let mut found = String::new();
                for line in s.lines() {
                    if line.trim_start().to_ascii_lowercase().starts_with("server:") {
                        if let Some((_, v)) = line.split_once(':') {
                            found = truncate(v.trim(), 80);
                            break;
                        }
                    }
                }
                if found.is_empty() && s.to_ascii_uppercase().contains("HTTP/1.1 200") {
                    "UPnP / SSDP 设备".to_string()
                } else {
                    found
                }
            }
            _ => String::new(),
        };
        if !banner.is_empty() {
            results.push(PortResult {
                port,
                protocol: "udp".into(),
                service: service.into(),
                state: "open".into(),
                banner,
                latency_ms: rtt,
                ..Default::default()
            });
        }
    }
    results
}

fn clean_banner(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len());
    for &c in b {
        if c == b'\r' || c == b'\n' || c == b'\t' {
            s.push(' ');
        } else if (0x20..=0x7E).contains(&c) {
            s.push(c as char);
        }
    }
    let collapsed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    truncate(&collapsed, 120)
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

// --- Lightweight zero-dependency ASN.1 DER X.509 summary parser ---

fn read_tlv(data: &[u8], pos: usize) -> Option<(u8, &[u8], usize)> {
    let tag = *data.get(pos)?;
    let len_b = *data.get(pos + 1)?;
    let (len, hdr_end) = if (len_b & 0x80) == 0 {
        (len_b as usize, pos + 2)
    } else {
        let num = (len_b & 0x7F) as usize;
        if num == 0 || num > 4 {
            return None;
        }
        let mut l = 0usize;
        for i in 0..num {
            l = (l << 8) | (*data.get(pos + 2 + i)? as usize);
        }
        (l, pos + 2 + num)
    };
    let end = hdr_end.checked_add(len)?;
    if end > data.len() {
        return None;
    }
    Some((tag, &data[hdr_end..end], end))
}

fn parse_dn_cn(dn: &[u8]) -> String {
    const OID_CN: &[u8] = &[0x55, 0x04, 0x03];
    let mut pos = 0;
    while let Some((tag, val, next)) = read_tlv(dn, pos) {
        pos = next;
        if tag != 0x31 {
            continue;
        }
        if let Some((0x30, attr, _)) = read_tlv(val, 0) {
            if let Some((0x06, oid, after_oid)) = read_tlv(attr, 0) {
                if oid == OID_CN {
                    if let Some((_, sval, _)) = read_tlv(attr, after_oid) {
                        return String::from_utf8_lossy(sval).to_string();
                    }
                }
            }
        }
    }
    String::new()
}

fn parse_asn1_time_unix(tag: u8, val: &[u8]) -> Option<(i64, String)> {
    let s = std::str::from_utf8(val).ok()?;
    let (y, m, d, hh, mm, ss) = if tag == 0x17 && s.len() >= 12 {
        let yy: i32 = s[0..2].parse().ok()?;
        let y = if yy >= 50 { 1900 + yy } else { 2000 + yy };
        (
            y,
            s[2..4].parse::<u32>().ok()?,
            s[4..6].parse::<u32>().ok()?,
            s[6..8].parse::<i64>().ok()?,
            s[8..10].parse::<i64>().ok()?,
            s[10..12].parse::<i64>().ok()?,
        )
    } else if tag == 0x18 && s.len() >= 14 {
        (
            s[0..4].parse::<i32>().ok()?,
            s[4..6].parse::<u32>().ok()?,
            s[6..8].parse::<u32>().ok()?,
            s[8..10].parse::<i64>().ok()?,
            s[10..12].parse::<i64>().ok()?,
            s[12..14].parse::<i64>().ok()?,
        )
    } else {
        return None;
    };
    let days = days_from_civil(y, m, d);
    let unix = days * 86_400 + hh * 3600 + mm * 60 + ss;
    Some((unix, format!("{y:04}-{m:02}-{d:02}")))
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let d = d as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn parse_x509_summary(der: &[u8]) -> Option<TlsCertInfo> {
    let (0x30, cert, _) = read_tlv(der, 0)? else {
        return None;
    };
    let (0x30, tbs, _) = read_tlv(cert, 0)? else {
        return None;
    };
    let mut pos = 0;
    // Optional version [0]
    if let Some((0xA0, _, next)) = read_tlv(tbs, pos) {
        pos = next;
    }
    // SerialNumber
    let (_, _, next) = read_tlv(tbs, pos)?;
    pos = next;
    // Signature algorithm
    let (_, _, next) = read_tlv(tbs, pos)?;
    pos = next;
    // Issuer
    let (_, issuer_raw, next) = read_tlv(tbs, pos)?;
    pos = next;
    let issuer = parse_dn_cn(issuer_raw);
    // Validity
    let (0x30, validity, next) = read_tlv(tbs, pos)? else {
        return None;
    };
    pos = next;
    let (nb_tag, nb_raw, nb_next) = read_tlv(validity, 0)?;
    let (na_tag, na_raw, _) = read_tlv(validity, nb_next)?;
    let not_before = parse_asn1_time_unix(nb_tag, nb_raw)
        .map(|(_, s)| s)
        .unwrap_or_default();
    let (na_unix, not_after) = parse_asn1_time_unix(na_tag, na_raw).unwrap_or((0, String::new()));
    // Subject
    let (_, subject_raw, next) = read_tlv(tbs, pos)?;
    pos = next;
    let subject_cn = parse_dn_cn(subject_raw);
    let self_signed = subject_raw == issuer_raw;
    // SubjectPublicKeyInfo skip
    let (_, _, next) = read_tlv(tbs, pos)?;
    pos = next;

    // Scan optional extensions [3] for SAN (OID 2.5.29.17 = 55 1D 11)
    let mut sans = Vec::new();
    const OID_SAN: &[u8] = &[0x55, 0x1D, 0x11];
    while let Some((tag, val, next)) = read_tlv(tbs, pos) {
        pos = next;
        if tag == 0xA3 {
            if let Some((0x30, exts, _)) = read_tlv(val, 0) {
                let mut epos = 0;
                while let Some((0x30, ext, enext)) = read_tlv(exts, epos) {
                    epos = enext;
                    if let Some((0x06, oid, mut ipos)) = read_tlv(ext, 0) {
                        if oid == OID_SAN {
                            // optional critical bool
                            if let Some((0x01, _, npos)) = read_tlv(ext, ipos) {
                                ipos = npos;
                            }
                            if let Some((0x04, octets, _)) = read_tlv(ext, ipos) {
                                if let Some((0x30, names, _)) = read_tlv(octets, 0) {
                                    let mut npos = 0;
                                    while let Some((ntag, nval, nnext)) = read_tlv(names, npos) {
                                        npos = nnext;
                                        if sans.len() >= 6 {
                                            break;
                                        }
                                        if ntag == 0x82 {
                                            sans.push(String::from_utf8_lossy(nval).to_string());
                                        } else if ntag == 0x87 && nval.len() == 4 {
                                            sans.push(
                                                std::net::Ipv4Addr::new(
                                                    nval[0], nval[1], nval[2], nval[3],
                                                )
                                                .to_string(),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let days_left = if na_unix > 0 {
        ((na_unix - crate::model::now_unix_secs()) / 86_400) as i32
    } else {
        0
    };
    Some(TlsCertInfo {
        subject_cn,
        issuer,
        sans,
        not_before,
        not_after,
        days_left,
        self_signed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ports() {
        let p = parse_ports("80, 22, 443, 8000-8002").unwrap();
        assert_eq!(p, vec![22, 80, 443, 8000, 8001, 8002]);
    }
}
