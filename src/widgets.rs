use crate::model::{Host, PingSample};
use crate::theme::Palette;
use cpui::{
    Color, ColorStop, Container, Font, GradientShape, IconName, LineCap, LineJoin, Path, Rect,
    Sizing, StrokeStyle, Ui,
};

/// Apple-style crisp inset floating card (rounded_lg, hairline border, subtle shadow).
pub fn card<'u, 'a>(ui: &'u mut Ui<'a>, pal: Palette) -> Container<'u, 'a> {
    ui.column()
        .bg(pal.card_bg)
        .rounded_lg()
        .border(1.0, pal.border_soft)
        .shadow_sm()
}

/// Subtle tonal pill badge with translucent Apple background.
pub fn pill(ui: &mut Ui<'_>, text: &str, bg: Color, fg: Color) {
    ui.row()
        .px(7)
        .py(2)
        .rounded_full()
        .bg(bg)
        .items_center()
        .children(|ui| {
            ui.text(text).text_size(11).font_medium().text_color(fg);
        });
}

/// Small glowing status dot (e.g. online green, offline gray, warning amber).
pub fn dot(ui: &mut Ui<'_>, color: Color, size: f32) {
    ui.row().w(size).h(size).rounded_full().bg(color);
}

/// Compact Apple KPI summary tile.
pub fn kpi_tile(ui: &mut Ui<'_>, pal: Palette, label: &str, value: &str, accent: Color) {
    ui.row()
        .px(12)
        .py(7)
        .gap(8)
        .rounded(9)
        .bg(pal.card_bg)
        .border(1.0, pal.border_soft)
        .items_center()
        .children(|ui| {
            dot(ui, accent, 7.0);
            ui.text(label)
                .text_size(11.5)
                .text_color(pal.text_secondary);
            ui.text(value)
                .text_size(13)
                .font_semibold()
                .tabular_nums(true)
                .text_color(pal.text_primary);
        });
}

/// Pick an SF-Symbols-like icon matching a discovered host's category/OS/ports.
pub fn device_icon(host: &Host) -> IconName {
    let cat = host.category.as_str();
    let os = host.os_hint.as_str();
    if host.discovery_via == "LOCAL" {
        return IconName::Laptop;
    }
    if cat.contains("路由器") || cat.contains("网关") {
        return IconName::Wifi;
    }
    if cat.contains("NAS") || cat.contains("存储") {
        return IconName::HardDrive;
    }
    if cat.contains("虚拟机") || cat.contains("容器") || cat.contains("服务器") {
        return IconName::Server;
    }
    if cat.contains("打印机") || os.contains("打印机") {
        return IconName::Printer;
    }
    if cat.contains("摄像头") || os.contains("监控") {
        return IconName::Camera;
    }
    if cat.contains("移动") || cat.contains("Apple") {
        return IconName::Smartphone;
    }
    if cat.contains("IoT") || cat.contains("智能家居") || cat.contains("单板机") {
        return IconName::Cpu;
    }
    if host.ports.iter().any(|p| p.port == 3306 || p.port == 5432 || p.port == 6379 || p.port == 27017) {
        return IconName::Database;
    }
    if os.contains("Windows") || os.contains("macOS") || cat.contains("PC") || cat.contains("终端") {
        return IconName::Monitor;
    }
    if host.ports.iter().any(|p| p.port == 80 || p.port == 443 || p.port == 8080) {
        return IconName::Globe;
    }
    IconName::Server
}

/// Crisp latency color coding matching Apple Network Utility aesthetics.
pub fn latency_color(ms: f64, pal: Palette) -> Color {
    if ms <= 0.0 {
        pal.text_tertiary
    } else if ms < 5.0 {
        pal.online
    } else if ms < 40.0 {
        pal.warn
    } else {
        pal.danger
    }
}

/// Smooth Apple-Health-style gradient area sparkline for continuous Ping monitoring.
pub fn draw_ping_sparkline(ui: &mut Ui<'_>, samples: &[PingSample], pal: Palette, height: f32) {
    let owned: Vec<PingSample> = samples.to_vec();
    ui.canvas(Sizing::FILL, height).paint(move |p| {
        let (w, h) = p.size();
        if w < 10.0 || h < 10.0 {
            return;
        }
        // Subtle rounded chart container
        p.rounded(Rect::new(0.0, 0.0, w, h), 8.0, pal.card_bg);

        let pad_x = 10.0;
        let pad_top = 12.0;
        let pad_bot = 16.0;
        let plot_w = (w - pad_x * 2.0).max(1.0);
        let plot_h = (h - pad_top - pad_bot).max(1.0);

        // Horizontal subtle guide lines
        for i in 0..=2 {
            let y = pad_top + plot_h * (i as f32 / 2.0);
            p.line((pad_x, y), (w - pad_x, y), 1.0, pal.divider.alpha(0.65));
        }

        if owned.is_empty() {
            return;
        }

        let mut max_ms = 2.0f64;
        let mut sum_ms = 0.0f64;
        let mut ok_cnt = 0usize;
        for s in &owned {
            if s.ok {
                max_ms = max_ms.max(s.latency_ms);
                sum_ms += s.latency_ms;
                ok_cnt += 1;
            }
        }
        let scale_max = (max_ms * 1.18).max(1.0);
        let avg_ms = if ok_cnt > 0 {
            sum_ms / ok_cnt as f64
        } else {
            0.0
        };

        // Top scale label
        p.text(
            Font::ui(10.0),
            (pad_x, 2.0),
            format!("{scale_max:.1} ms"),
            pal.text_tertiary,
        );
        p.text(
            Font::ui(10.0),
            (pad_x, h - 13.0),
            "0 ms",
            pal.text_tertiary,
        );

        let step = if owned.len() > 1 {
            plot_w / (owned.len() - 1) as f32
        } else {
            0.0
        };

        // Average reference line
        if ok_cnt > 0 {
            let avg_y = pad_top + plot_h * (1.0 - (avg_ms / scale_max) as f32);
            p.line(
                (pad_x, avg_y),
                (w - pad_x, avg_y),
                1.0,
                pal.accent.alpha(0.32),
            );
            let lbl = format!("均值 {avg_ms:.1} ms");
            let tw = p.measure(Font::ui(10.0), &lbl);
            p.text(
                Font::ui(10.0),
                (w - pad_x - tw, (avg_y - 12.0).max(2.0)),
                lbl,
                pal.accent,
            );
        }

        // Build polyline & gradient area path from contiguous OK segments
        let mut line_path = Path::new();
        let mut area_path = Path::new();
        let mut started = false;
        let mut area_start_x = pad_x;
        let mut last_x = pad_x;
        let base_y = pad_top + plot_h;

        let mut ok_pts: Vec<(f32, f32)> = Vec::with_capacity(owned.len());
        let mut fail_xs: Vec<f32> = Vec::new();

        for (i, s) in owned.iter().enumerate() {
            let x = if owned.len() == 1 {
                pad_x + plot_w * 0.5
            } else {
                pad_x + step * i as f32
            };
            if s.ok {
                let norm = (s.latency_ms / scale_max).clamp(0.0, 1.0) as f32;
                let y = pad_top + plot_h * (1.0 - norm);
                if !started {
                    line_path.move_to(x, y);
                    area_path.move_to(x, base_y);
                    area_path.line_to(x, y);
                    area_start_x = x;
                    started = true;
                } else {
                    line_path.line_to(x, y);
                    area_path.line_to(x, y);
                }
                last_x = x;
                ok_pts.push((x, y));
            } else {
                fail_xs.push(x);
                if started {
                    area_path.line_to(last_x, base_y);
                    area_path.close();
                    started = false;
                }
            }
        }
        if started {
            area_path.line_to(last_x, base_y);
            area_path.line_to(area_start_x, base_y);
            area_path.close();
        }

        if ok_pts.len() >= 2 {
            let stops = [
                ColorStop::new(pal.accent.alpha(0.28), 0.0),
                ColorStop::new(pal.accent.alpha(0.02), 1.0),
            ];
            p.fill_path_gradient(
                &area_path,
                cpui::FillRule::NonZero,
                GradientShape::Linear(90.0),
                &stops,
                Rect::new(pad_x, pad_top, plot_w, plot_h),
            );
            p.stroke_path(
                &line_path,
                StrokeStyle::new(2.0).cap(LineCap::Round).join(LineJoin::Round),
                pal.accent,
            );
        }

        // Latest sample glowing dot
        if let Some(&(lx, ly)) = ok_pts.last() {
            p.rounded(
                Rect::new(lx - 4.5, ly - 4.5, 9.0, 9.0),
                4.5,
                pal.accent.alpha(0.22),
            );
            p.rounded(Rect::new(lx - 2.6, ly - 2.6, 5.2, 5.2), 2.6, pal.accent);
        }

        // Timeout markers in Apple Red
        for fx in fail_xs {
            p.line((fx, pad_top), (fx, base_y), 1.2, pal.danger.alpha(0.55));
            p.rounded(
                Rect::new(fx - 2.5, base_y - 2.5, 5.0, 5.0),
                2.5,
                pal.danger,
            );
        }
    });
}
