#[derive(Debug, Clone, Default)]
pub struct OuiInfo {
    pub vendor: &'static str,
    pub category: &'static str,
}

const DB: &[(&str, &str, &str)] = &[
    // Virtualization & Cloud
    ("00:05:69", "VMware", "虚拟机"),
    ("00:0C:29", "VMware", "虚拟机"),
    ("00:1C:14", "VMware", "虚拟机"),
    ("00:50:56", "VMware", "虚拟机"),
    ("00:15:5D", "Microsoft Hyper-V", "虚拟机"),
    ("08:00:27", "VirtualBox", "虚拟机"),
    ("52:54:00", "QEMU / KVM", "虚拟机"),
    ("00:16:3E", "Xen", "虚拟机"),
    ("02:42:AC", "Docker", "容器"),
    ("00:1C:42", "Parallels", "虚拟机"),
    // Networking / Routers / APs
    ("00:1A:2B", "Cisco", "网络设备"),
    ("00:1B:54", "Cisco", "网络设备"),
    ("00:1E:13", "Cisco", "网络设备"),
    ("00:26:0B", "Cisco", "网络设备"),
    ("34:A8:4E", "Cisco", "网络设备"),
    ("F4:CF:E2", "Cisco", "网络设备"),
    ("18:E8:29", "Ubiquiti", "网络设备"),
    ("24:5A:4C", "Ubiquiti", "网络设备"),
    ("44:D9:E7", "Ubiquiti", "网络设备"),
    ("78:8A:20", "Ubiquiti", "网络设备"),
    ("80:2A:A8", "Ubiquiti", "网络设备"),
    ("B4:FB:E4", "Ubiquiti", "网络设备"),
    ("DC:9F:DB", "Ubiquiti", "网络设备"),
    ("F0:9F:C2", "Ubiquiti", "网络设备"),
    ("48:8F:5A", "MikroTik", "路由器"),
    ("64:D1:54", "MikroTik", "路由器"),
    ("B8:69:F4", "MikroTik", "路由器"),
    ("CC:2D:E0", "MikroTik", "路由器"),
    ("D4:CA:6D", "MikroTik", "路由器"),
    ("E4:8D:8C", "MikroTik", "路由器"),
    ("00:1D:0F", "TP-Link", "路由器"),
    ("14:CC:20", "TP-Link", "路由器"),
    ("18:A6:F7", "TP-Link", "路由器"),
    ("30:B5:C2", "TP-Link", "路由器"),
    ("50:C7:BF", "TP-Link", "路由器"),
    ("60:E3:27", "TP-Link", "路由器"),
    ("6C:5A:B0", "TP-Link", "路由器"),
    ("98:DA:C4", "TP-Link", "路由器"),
    ("A4:2B:B0", "TP-Link", "路由器"),
    ("B0:95:75", "TP-Link", "路由器"),
    ("C0:25:E9", "TP-Link", "路由器"),
    ("D8:07:B6", "TP-Link", "路由器"),
    ("E8:DE:27", "TP-Link", "路由器"),
    ("F4:EC:38", "TP-Link", "路由器"),
    ("D0:37:45", "TP-Link", "路由器"),
    ("5C:E9:31", "TP-Link", "路由器"),
    ("B0:BE:76", "TP-Link", "路由器"),
    ("04:D9:F5", "ASUS", "网络/主板"),
    ("10:C3:7B", "ASUS", "网络/主板"),
    ("2C:FD:A1", "ASUS", "网络/主板"),
    ("38:D5:47", "ASUS", "网络/主板"),
    ("70:8B:CD", "ASUS", "网络/主板"),
    ("AC:22:0B", "ASUS", "网络/主板"),
    ("F0:2F:74", "ASUS", "网络/主板"),
    ("00:1B:2F", "Netgear", "网络设备"),
    ("20:4E:7F", "Netgear", "网络设备"),
    ("2C:30:33", "Netgear", "网络设备"),
    ("A0:63:91", "Netgear", "网络设备"),
    ("C0:3F:0E", "Netgear", "网络设备"),
    ("00:1E:58", "D-Link", "网络设备"),
    ("1C:7E:E5", "D-Link", "网络设备"),
    ("28:10:7B", "D-Link", "网络设备"),
    ("00:18:82", "Huawei", "网络/终端"),
    ("00:25:9E", "Huawei", "网络/终端"),
    ("00:46:4B", "Huawei", "网络/终端"),
    ("04:B0:E7", "Huawei", "网络/终端"),
    ("20:F3:A3", "Huawei", "网络/终端"),
    ("28:6E:D4", "Huawei", "网络/终端"),
    ("48:46:FB", "Huawei", "网络/终端"),
    ("54:89:98", "Huawei", "网络/终端"),
    ("70:72:3C", "Huawei", "网络/终端"),
    ("88:53:D4", "Huawei", "网络/终端"),
    ("AC:CF:85", "Huawei", "网络/终端"),
    ("C4:05:28", "Huawei", "网络/终端"),
    ("E0:24:7F", "Huawei", "网络/终端"),
    ("00:0F:E2", "H3C", "网络设备"),
    ("38:AD:8E", "H3C", "网络设备"),
    ("70:BA:EF", "H3C", "网络设备"),
    ("80:F6:2E", "H3C", "网络设备"),
    ("00:1D:AA", "DrayTek", "路由器"),
    ("C8:3A:35", "Tenda", "路由器"),
    ("04:95:E6", "Tenda", "路由器"),
    ("50:FA:84", "Ruijie", "网络设备"),
    ("00:1A:A9", "Ruijie", "网络设备"),
    ("58:69:6C", "Ruijie", "网络设备"),
    ("00:24:7B", "Juniper", "网络设备"),
    ("00:17:CB", "Juniper", "网络设备"),
    ("00:09:0F", "Fortinet", "安全网关"),
    ("90:6C:AC", "Fortinet", "安全网关"),
    ("70:4C:A5", "Fortinet", "安全网关"),
    ("28:28:5D", "Zyxel", "网络设备"),
    ("00:24:A5", "Buffalo", "网络/NAS"),
    // NAS & Storage
    ("00:11:32", "Synology", "NAS"),
    ("90:09:D0", "Synology", "NAS"),
    ("00:08:9B", "QNAP", "NAS"),
    ("24:5E:BE", "QNAP", "NAS"),
    ("00:90:A9", "Western Digital", "存储/NAS"),
    ("00:14:EE", "Western Digital", "存储/NAS"),
    ("00:10:75", "Seagate", "存储/NAS"),
    ("00:1B:FC", "ASUSTOR", "NAS"),
    // SBC / IoT / Cameras
    ("B8:27:EB", "Raspberry Pi", "单板机"),
    ("DC:A6:32", "Raspberry Pi", "单板机"),
    ("E4:5F:01", "Raspberry Pi", "单板机"),
    ("28:CD:C1", "Raspberry Pi", "单板机"),
    ("D8:3A:DD", "Raspberry Pi", "单板机"),
    ("24:0A:C4", "Espressif (ESP)", "IoT"),
    ("24:62:AB", "Espressif (ESP)", "IoT"),
    ("30:AE:A4", "Espressif (ESP)", "IoT"),
    ("3C:71:BF", "Espressif (ESP)", "IoT"),
    ("40:F5:20", "Espressif (ESP)", "IoT"),
    ("68:C6:3A", "Espressif (ESP)", "IoT"),
    ("7C:9E:BD", "Espressif (ESP)", "IoT"),
    ("84:CC:A8", "Espressif (ESP)", "IoT"),
    ("A4:CF:12", "Espressif (ESP)", "IoT"),
    ("CC:50:E3", "Espressif (ESP)", "IoT"),
    ("EC:FA:BC", "Espressif (ESP)", "IoT"),
    ("18:68:CB", "Hikvision", "监控摄像头"),
    ("28:57:BE", "Hikvision", "监控摄像头"),
    ("44:19:B6", "Hikvision", "监控摄像头"),
    ("4C:BD:8F", "Hikvision", "监控摄像头"),
    ("54:C4:15", "Hikvision", "监控摄像头"),
    ("84:9A:40", "Hikvision", "监控摄像头"),
    ("A4:14:37", "Hikvision", "监控摄像头"),
    ("BC:AD:28", "Hikvision", "监控摄像头"),
    ("C0:56:E3", "Hikvision", "监控摄像头"),
    ("3C:EF:8C", "Dahua", "监控摄像头"),
    ("4C:11:BF", "Dahua", "监控摄像头"),
    ("90:02:A9", "Dahua", "监控摄像头"),
    ("A0:BD:1D", "Dahua", "监控摄像头"),
    ("E0:50:8B", "Dahua", "监控摄像头"),
    ("00:17:88", "Philips Hue", "智能家居"),
    ("18:B4:30", "Google Nest", "智能家居"),
    ("44:65:0D", "Amazon", "智能家居"),
    ("68:37:E9", "Amazon", "智能家居"),
    ("F0:F0:A4", "Amazon", "智能家居"),
    // PC / Server / NIC Vendors
    ("00:1B:21", "Intel", "网卡/PC"),
    ("00:1E:67", "Intel", "网卡/PC"),
    ("00:21:6A", "Intel", "网卡/PC"),
    ("00:24:D7", "Intel", "网卡/PC"),
    ("3C:97:0E", "Intel", "网卡/PC"),
    ("48:51:B7", "Intel", "网卡/PC"),
    ("68:05:CA", "Intel", "网卡/PC"),
    ("7C:7A:91", "Intel", "网卡/PC"),
    ("80:86:F2", "Intel", "网卡/PC"),
    ("98:3B:8F", "Intel", "网卡/PC"),
    ("A0:36:9F", "Intel", "网卡/PC"),
    ("A4:C3:F0", "Intel", "网卡/PC"),
    ("B4:2E:99", "Intel", "网卡/PC"),
    ("D4:3D:7E", "Intel", "网卡/PC"),
    ("E8:B1:FC", "Intel", "网卡/PC"),
    ("F8:63:3F", "Intel", "网卡/PC"),
    ("00:E0:4C", "Realtek", "网卡/PC"),
    ("1C:1B:0D", "Giga-Byte", "主板/PC"),
    ("40:8D:5C", "Giga-Byte", "主板/PC"),
    ("00:24:21", "MSI", "主板/PC"),
    ("4C:CC:6A", "MSI", "主板/PC"),
    ("D8:CB:8A", "MSI", "主板/PC"),
    ("00:25:90", "Supermicro", "服务器"),
    ("0C:C4:7A", "Supermicro", "服务器"),
    ("AC:1F:6B", "Supermicro", "服务器"),
    ("00:14:22", "Dell", "PC/服务器"),
    ("00:18:8B", "Dell", "PC/服务器"),
    ("14:FE:B5", "Dell", "PC/服务器"),
    ("18:03:73", "Dell", "PC/服务器"),
    ("24:6E:96", "Dell", "PC/服务器"),
    ("54:BF:64", "Dell", "PC/服务器"),
    ("B0:83:FE", "Dell", "PC/服务器"),
    ("F8:BC:12", "Dell", "PC/服务器"),
    ("00:1A:4B", "HP", "PC/打印机"),
    ("00:25:B3", "HP", "PC/打印机"),
    ("10:60:4B", "HP", "PC/打印机"),
    ("3C:D9:2B", "HP", "PC/打印机"),
    ("6C:3B:E5", "HP", "PC/打印机"),
    ("94:57:A5", "HP", "PC/打印机"),
    ("00:21:CC", "Lenovo", "PC/服务器"),
    ("28:D2:44", "Lenovo", "PC/服务器"),
    ("54:EE:75", "Lenovo", "PC/服务器"),
    ("60:F6:77", "Lenovo", "PC/服务器"),
    ("C8:5B:76", "Lenovo", "PC/服务器"),
    ("E8:6A:64", "Lenovo", "PC/服务器"),
    ("00:0D:3A", "Microsoft", "终端"),
    ("28:18:78", "Microsoft", "终端"),
    ("7C:1E:52", "Microsoft", "终端"),
    ("DC:B4:C4", "Microsoft", "终端"),
    ("00:1E:8C", "ASRock", "主板/PC"),
    ("70:85:C2", "ASRock", "主板/PC"),
    ("A8:A1:59", "ASRock", "主板/PC"),
    ("00:00:48", "Epson", "打印机"),
    ("00:15:99", "Samsung", "终端/打印机"),
    ("00:1E:8F", "Canon", "打印机"),
    ("00:80:77", "Brother", "打印机"),
    // Apple / Phones / Consumer
    ("00:03:93", "Apple", "Apple 设备"),
    ("00:1C:B3", "Apple", "Apple 设备"),
    ("00:25:00", "Apple", "Apple 设备"),
    ("14:7D:DA", "Apple", "Apple 设备"),
    ("28:CF:E9", "Apple", "Apple 设备"),
    ("3C:07:54", "Apple", "Apple 设备"),
    ("58:55:CA", "Apple", "Apple 设备"),
    ("6C:40:08", "Apple", "Apple 设备"),
    ("70:DE:E2", "Apple", "Apple 设备"),
    ("88:66:5A", "Apple", "Apple 设备"),
    ("A4:5E:60", "Apple", "Apple 设备"),
    ("AC:BC:32", "Apple", "Apple 设备"),
    ("BC:52:B7", "Apple", "Apple 设备"),
    ("D0:03:4B", "Apple", "Apple 设备"),
    ("F0:18:98", "Apple", "Apple 设备"),
    ("F4:5C:89", "Apple", "Apple 设备"),
    ("00:9E:C8", "Xiaomi", "小米/IoT"),
    ("0C:1D:AF", "Xiaomi", "小米/IoT"),
    ("14:F6:5A", "Xiaomi", "小米/IoT"),
    ("28:6C:07", "Xiaomi", "小米/IoT"),
    ("34:CE:00", "Xiaomi", "小米/IoT"),
    ("50:64:2B", "Xiaomi", "小米/IoT"),
    ("64:09:80", "Xiaomi", "小米/IoT"),
    ("64:CC:2E", "Xiaomi", "小米/IoT"),
    ("78:11:DC", "Xiaomi", "小米/IoT"),
    ("7C:49:EB", "Xiaomi", "小米/IoT"),
    ("8C:BE:BE", "Xiaomi", "小米/IoT"),
    ("9C:99:A0", "Xiaomi", "小米/IoT"),
    ("AC:F7:F3", "Xiaomi", "小米/IoT"),
    ("B8:50:D8", "Xiaomi", "小米/IoT"),
    ("D4:97:0B", "Xiaomi", "小米/IoT"),
    ("F0:B4:29", "Xiaomi", "小米/IoT"),
    ("F8:A4:5F", "Xiaomi", "小米/IoT"),
    ("50:EC:50", "Xiaomi", "小米/IoT"),
    ("5C:02:14", "Xiaomi", "小米/IoT"),
    ("A4:50:46", "Xiaomi", "小米/IoT"),
    ("54:48:E6", "Xiaomi", "小米/IoT"),
    ("00:26:5E", "Samsung", "移动/终端"),
    ("1C:62:B8", "Samsung", "移动/终端"),
    ("38:AA:3C", "Samsung", "移动/终端"),
    ("50:CC:F8", "Samsung", "移动/终端"),
    ("84:25:DB", "Samsung", "移动/终端"),
    ("B4:79:A7", "Samsung", "移动/终端"),
    ("D0:22:BE", "Samsung", "移动/终端"),
    ("00:1A:11", "Google", "终端"),
    ("3C:5A:B4", "Google", "终端"),
    ("F4:F5:D8", "Google", "终端"),
    ("2C:26:17", "Oculus / Meta", "终端"),
    ("94:F8:27", "OnePlus", "移动终端"),
    ("1C:91:48", "OPPO", "移动终端"),
    ("8C:0E:E3", "vivo", "移动终端"),
    ("B0:99:D7", "Sony", "终端"),
    ("00:17:C4", "Nintendo", "游戏机"),
    ("7C:BB:8A", "Nintendo", "游戏机"),
    ("98:B6:E9", "Nintendo", "游戏机"),
    ("04:21:44", "Roku", "媒体设备"),
    ("D8:31:34", "Roku", "媒体设备"),
    ("B8:3E:59", "Roku", "媒体设备"),
    ("00:0C:43", "MediaTek / Ralink", "无线芯片"),
    ("00:1F:1F", "Edimax", "网络设备"),
    ("00:0E:C6", "ASIX", "USB 网卡"),
];

pub fn normalize_mac(mac: &str) -> String {
    let mut s = mac.trim().to_ascii_uppercase().replace('-', ":");
    if s.is_empty() {
        return String::new();
    }
    s = s.replace('.', "");
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 1 && s.len() == 12 {
        return format!(
            "{}:{}:{}:{}:{}:{}",
            &s[0..2],
            &s[2..4],
            &s[4..6],
            &s[6..8],
            &s[8..10],
            &s[10..12]
        );
    }
    if parts.len() == 6 {
        return parts
            .iter()
            .map(|p| {
                if p.len() == 1 {
                    format!("0{p}")
                } else {
                    (*p).to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(":");
    }
    s
}

pub fn is_locally_administered(mac: &str) -> bool {
    let norm = normalize_mac(mac);
    let b = match norm.as_bytes().get(1) {
        Some(c) => *c,
        None => return false,
    };
    let val = match b {
        b'0'..=b'9' => b - b'0',
        b'A'..=b'F' => b - b'A' + 10,
        _ => return false,
    };
    val & 0x02 != 0
}

pub fn lookup(mac: &str) -> OuiInfo {
    let norm = normalize_mac(mac);
    if norm.len() < 8 {
        return OuiInfo::default();
    }
    let prefix = &norm[..8];
    for &(k, vendor, category) in DB {
        if k == prefix {
            return OuiInfo { vendor, category };
        }
    }
    if is_locally_administered(&norm) {
        return OuiInfo {
            vendor: "随机/本地 MAC",
            category: "隐私随机地址",
        };
    }
    OuiInfo::default()
}
