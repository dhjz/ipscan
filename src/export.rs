use crate::model::{Host, format_timestamp, now_unix_secs};
use std::fs;
use std::path::Path;

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn to_csv(path: &Path, hosts: &[Host]) -> Result<(), String> {
    let mut out = String::from("\u{FEFF}");
    out.push_str("IP,状态,发现方式,主机名,MAC,厂商,类型,系统推测,延迟(ms),开放端口,服务/Banner,标签,备注\r\n");
    for h in hosts {
        let status = if h.alive { "在线" } else { "离线" };
        let ports = h
            .ports
            .iter()
            .map(|p| format!("{}/{}({})", p.port, p.protocol, p.service))
            .collect::<Vec<_>>()
            .join("; ");
        let banners = h
            .ports
            .iter()
            .filter(|p| !p.banner.is_empty())
            .map(|p| format!("{}:{}", p.port, p.banner))
            .collect::<Vec<_>>()
            .join(" | ");
        let cols = [
            h.ip.clone(),
            status.into(),
            h.discovery_via.clone(),
            h.hostname.clone(),
            h.mac.clone(),
            h.vendor.clone(),
            h.category.clone(),
            h.os_hint.clone(),
            format!("{:.2}", h.latency_ms),
            ports,
            banners,
            h.tag.clone(),
            h.note.clone(),
        ];
        let line = cols
            .iter()
            .map(|c| csv_escape(c))
            .collect::<Vec<_>>()
            .join(",");
        out.push_str(&line);
        out.push_str("\r\n");
    }
    fs::write(path, out.as_bytes()).map_err(|e| e.to_string())
}

pub fn to_json(path: &Path, target: &str, ports_spec: &str, hosts: &[Host]) -> Result<(), String> {
    let payload = serde_json::json!({
        "exported_at": format_timestamp(now_unix_secs(), "full"),
        "target": target,
        "ports_spec": ports_spec,
        "hosts": hosts,
    });
    let bytes = serde_json::to_vec_pretty(&payload).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn to_html(
    path: &Path,
    title: &str,
    target: &str,
    ports_spec: &str,
    hosts: &[Host],
) -> Result<(), String> {
    let alive = hosts.iter().filter(|h| h.alive).count();
    let total_open: usize = hosts.iter().map(|h| h.ports.len()).sum();
    let ts = format_timestamp(now_unix_secs(), "full");

    let mut html = format!(
        r#"<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8"><title>{title}</title>
<style>
body{{font-family:-apple-system,BlinkMacSystemFont,"SF Pro Text","Segoe UI",sans-serif;background:#f5f5f7;color:#1d1d1f;margin:0;padding:32px}}
.wrap{{max-width:1180px;margin:0 auto}}
h1{{margin:0 0 6px;font-size:26px;letter-spacing:-0.02em}}
.meta{{color:#6e6e73;font-size:13px;margin-bottom:22px}}
.cards{{display:flex;gap:14px;margin-bottom:22px;flex-wrap:wrap}}
.card{{background:#fff;border:1px solid #e5e5ea;border-radius:14px;padding:14px 20px;min-width:140px;box-shadow:0 2px 10px rgba(0,0,0,0.03)}}
.card .v{{font-size:24px;font-weight:700;color:#007aff;font-variant-numeric:tabular-nums}}
.card .k{{font-size:12px;color:#6e6e73;margin-top:2px}}
table{{width:100%;border-collapse:separate;border-spacing:0;background:#fff;border:1px solid #e5e5ea;border-radius:14px;overflow:hidden;font-size:13px;box-shadow:0 2px 10px rgba(0,0,0,0.03)}}
th,td{{padding:11px 14px;border-bottom:1px solid #f2f2f7;text-align:left;vertical-align:top}}
th{{background:#fafafa;color:#6e6e73;font-weight:600;font-size:12px}}
tr:last-child td{{border-bottom:none}}
.badge{{display:inline-block;padding:2px 8px;border-radius:999px;font-size:11px;font-weight:500;margin:2px 4px 2px 0;background:rgba(0,122,255,0.1);color:#007aff}}
.online{{color:#34c759;font-weight:600}}.offline{{color:#8e8e93}}
.sub{{color:#8e8e93;font-size:11px;margin-top:3px}}
.mono{{font-variant-numeric:tabular-nums;font-family:"SF Mono",Consolas,monospace}}
</style></head><body><div class="wrap">
<h1>{title}</h1>
<div class="meta">导出时间：{ts} · 目标：{target} · 端口策略：{ports_spec}</div>
<div class="cards">
  <div class="card"><div class="v">{alive}</div><div class="k">在线主机</div></div>
  <div class="card"><div class="v">{total}</div><div class="k">记录总数</div></div>
  <div class="card"><div class="v">{total_open}</div><div class="k">开放端口总数</div></div>
</div>
<table><thead><tr><th>状态</th><th>IP 地址</th><th>主机名</th><th>MAC / 厂商</th><th>延迟</th><th>开放端口与指纹</th><th>备注</th></tr></thead><tbody>"#,
        title = html_esc(title),
        ts = html_esc(&ts),
        target = html_esc(target),
        ports_spec = html_esc(ports_spec),
        alive = alive,
        total = hosts.len(),
        total_open = total_open
    );

    for h in hosts {
        let (st_cls, st_txt) = if h.alive {
            ("online", "在线")
        } else {
            ("offline", "离线")
        };
        let mut ports_html = String::new();
        for p in &h.ports {
            ports_html.push_str(&format!(
                r#"<span class="badge">{}/{} {}</span>"#,
                p.port,
                html_esc(&p.protocol),
                html_esc(&p.service)
            ));
            if !p.banner.is_empty() {
                ports_html.push_str(&format!(r#"<div class="sub">{}</div>"#, html_esc(&p.banner)));
            }
            if let Some(tls) = &p.tls {
                if !tls.subject_cn.is_empty() {
                    ports_html.push_str(&format!(
                        r#"<div class="sub">TLS CN: {} (剩余 {} 天)</div>"#,
                        html_esc(&tls.subject_cn),
                        tls.days_left
                    ));
                }
            }
        }
        html.push_str(&format!(
            r#"<tr>
<td><span class="{st_cls}">● {st_txt}</span><div class="sub">{via}</div></td>
<td class="mono"><b>{ip}</b><div class="sub">{os}</div></td>
<td>{host}</td>
<td class="mono">{mac}<div class="sub">{vendor} {cat}</div></td>
<td class="mono">{lat:.1} ms</td>
<td>{ports}</td>
<td>{note}</td>
</tr>"#,
            via = html_esc(&h.discovery_via),
            ip = html_esc(&h.ip),
            os = html_esc(&h.os_hint),
            host = html_esc(&h.hostname),
            mac = html_esc(&h.mac),
            vendor = html_esc(&h.vendor),
            cat = html_esc(&h.category),
            lat = h.latency_ms,
            ports = ports_html,
            note = html_esc(&h.note),
        ));
    }
    html.push_str("</tbody></table></div></body></html>");
    fs::write(path, html.as_bytes()).map_err(|e| e.to_string())
}
