# IPScan · 原生局域网 IP 与端口扫描器

> A lightweight, pure CPU-rendered Windows native LAN IP & port scanner (<5 MB package, <8 MB idle RAM, no WebView2) built with Rust + CPUI 0.4.3, featuring ARP/ICMP/TCP discovery, service & TLS fingerprinting, snapshot diffing, and one-click ops actions.

**IPScan** 是一款基于 **Rust + CPUI 0.4.3** 构建的纯 CPU 渲染轻量 Windows 原生局域网扫描器（安装包体积 < 5MB、空闲内存占用 < 8MB，无需 WebView2 或浏览器运行时）。集成多网卡自动识别、免提权 ARP/ICMP/TCP 主机发现、反向 DNS 与 NetBIOS 主机名解析、服务 Banner / HTTP 标题 / TLS 证书指纹识别、端口预设管理、快照对比与快捷运维工具箱。

- GitHub 仓库：<https://github.com/dhjz/ipscan>
- Releases 下载：<https://github.com/dhjz/ipscan/releases>
- 介绍页源码：[web/index.html](web/index.html)

## 界面预览

| 扫描工作台与设备详情 | 端口预设管理 | 设置与探测策略 |
| :---: | :---: | :---: |
| <img src="web/imgs/app1.jpg" width="280" alt="扫描工作台与设备详情"> | <img src="web/imgs/app2.jpg" width="280" alt="端口预设管理"> | <img src="web/imgs/app3.jpg" width="280" alt="设置与探测策略"> |

## 功能

- **多网卡与灵活目标输入**：自动枚举本机活动网卡与网段（CIDR），支持一键切换、排除指定 IP/网段、自定义端口范围（如 `22,80,443,8000-8100`）与实时关键字搜索（IP / 主机名 / MAC / 厂商 / 端口 / 备注）。
- **免提权主机发现与识别**：
  - 同网段 **ARP 探测**（Windows `SendARP`，精准获取 MAC 地址与网卡厂商 / 设备类型）；
  - **ICMP Echo 探测**（Windows `IcmpSendEcho`，精准测量延迟与 TTL）；
  - **常见 TCP 端口回退探测**（目标禁 Ping 或跨网段时提升发现率）；
  - **反向 DNS（PTR）** 与 **NetBIOS（UDP 137）** 名称解析，自动流式回填主机名；
  - 支持可选 **UDP 服务探测**（DNS / NTP / SNMP / SSDP）与「保留未响应的离线 IP」。
- **服务指纹与系统推测**：并发 TCP 端口扫描并自动抓取服务 Banner、HTTP/HTTPS 页面标题及 TLS 证书信息，结合 TTL 与开放端口推测操作系统类型。
- **扫描工作台与设备详情**：支持按全部 / 在线 / 有端口 / 收藏 / 变更筛选与列排序；右侧可调整宽度的详情面板集中展示设备信息（主机名、发现方式、延迟、MAC 地址、厂商/类型、系统推测）、开放端口与指纹、实时 Ping 延迟曲线以及设备备注与标签（按 `mac:` 或 `ip:` 持久化）。
- **快捷运维操作**：选中主机后一键触发 `HTTP` / `HTTP:端口` / `HTTPS` / `SSH`（支持系统终端或自定义 PuTTY 路径）/ `SSH:端口` / `RDP` / `VNC` / `Ping` / `Telnet` / `WOL`（网络唤醒），以及一键复制 IP、MAC 与 SSH 命令，并支持单主机快速复扫与端口扫描弹窗。
- **端口预设管理**：内置 5 组常用预设，并支持自定义新增端口组与 UDP 探测开关：
  - **仅发现主机**（仅执行 ARP / ICMP / 常见端口存活发现）
  - **常用 Top 30**（SSH、HTTP/HTTPS、SMB、RDP、常见数据库、NAS 与摄像头端口）
  - **运维常用 100（+UDP）**（适合机房/研发内网，覆盖中间件、K8s、Docker、监控与数据库）
  - **Web 与管理后台**（路由器、NAS、控制台与 Web 服务常用端口）
  - **全端口（1-65535）**（全面扫描全部 TCP 端口）
- **历史快照与差异对比**：一键保存扫描快照，在「历史与对比」页面对比任意两次扫描，清晰标出新增/下线主机、端口变化及属性变更。
- **多格式导出**：支持将当前扫描结果一键导出为 **CSV**、**JSON** 或独立 **HTML** 报告（包含 IP、状态、发现方式、主机名、MAC、厂商、类型、系统推测、延迟、开放端口、服务/Banner、标签与备注）。
- **外观与性能调优**：支持浅色 / 深色 / 跟随系统外观主题，并发线程数（8–1024）、端口超时、主机发现超时及速率限制（PPS）均可实时调整。

## 数据目录

所有运行期配置与历史数据均保存在 exe 同目录的 `data/` 子目录下，复制文件夹即可完整迁移：

```text
data/
├── config.json          # 扫描参数、探测策略、主题、SSH/WOL 设置
├── notes.json           # 设备备注、收藏与标签（按 MAC 或 IP 绑定）
├── profiles.json        # 自定义端口预设
├── quick_ports.json     # 快捷操作记忆端口
└── history/             # 历史扫描快照（JSON）
```

## 自己编译

需要 Rust 1.89+（Windows x64）。

```powershell
# 使用交互式构建脚本（0=调试运行, 1=Release, 2=Release+Zip打包, 3=单元测试）
.\build_ip.bat
.\build_ip.bat 2

# 或直接使用 Cargo
cargo build --release
cargo test
```

打包产物位于 `dist/IPScan.<version>.win_x64.zip`（包含单文件 `ipscan.exe`）以及 `dist/latest.json`。

## 目录

```text
Ipscan/
├── Cargo.toml / build.rs / build_ip.bat
├── icons/                 # 应用与托盘图标资源
├── web/                   # 产品介绍页与界面截图
│   ├── index.html
│   └── imgs/
│       ├── app1.jpg       # 扫描工作台与设备详情
│       ├── app2.jpg       # 端口预设管理
│       └── app3.jpg       # 设置与探测策略
└── src/
    ├── main.rs            # 程序入口
    ├── app.rs             # 应用状态与事件循环
    ├── views.rs           # 工作台 / 历史对比 / 工具箱 / 端口预设 / 设置 UI
    ├── widgets.rs         # 自绘图表（Ping 延迟曲线等）与组件
    ├── theme.rs           # 浅色 / 深色 / 跟随系统配色主题
    ├── scanner.rs         # 并发主机发现与端口扫描引擎
    ├── probe.rs           # Banner / HTTP 标题 / TLS 证书 / UDP 探测
    ├── network.rs         # 本机网卡枚举、CIDR 与 NetBIOS / PTR 解析
    ├── oui.rs             # MAC 地址厂商与设备类型识别
    ├── actions.rs         # HTTP / SSH / RDP / VNC / Telnet / Ping / WOL 快捷动作
    ├── export.rs          # CSV / JSON / HTML 报告导出
    ├── store.rs           # data/ 目录持久化与快照对比
    ├── model.rs           # 核心数据结构
    └── win.rs             # Win32 窗口与系统集成
```

## 致谢

- [CPUI](https://github.com/DEEIX-AI/cpui)：本项目基于 CPUI 纯 CPU 渲染 UI 框架构建。

## 开源协议

本项目基于 [MIT License](https://github.com/dhjz/ipscan) 开源，仅供授权的局域网运维与排查使用。
