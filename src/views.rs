use crate::actions;
use crate::app::{FilterMode, IpScanApp, Page, ThemeMode};
use crate::model::format_timestamp;
use crate::theme::Palette;
use crate::widgets;
use cpui::{Align, Color, IconName, TableColumn, Tone, Ui};

pub fn build_sidebar(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette, top_inset: f32) {
    let (_, online_cnt, _, _, _, _) = app.counts();
    let hist_cnt = app.history.len();

    ui.row().h_fill().children(|ui| {
    ui.column()
        .w(232)
        .h_fill()
        .bg(pal.sidebar_bg)
        .children(|ui| {
            // Minimal top spacing & drag region for integrated title bar
            ui.row().w_fill().h(10.0 + top_inset).drag_window();

            // Scrollable sidebar body
            ui.scroll()
                .fill()
                .px(10)
                .children(|ui| {
                    ui.column().w_fill().gap(2).children(|ui| {
                        ui.sidebar_label("导航");
                        {
                            let mut item = ui
                                .sidebar_item(&mut app.page, Page::Scan, "扫描工作台")
                                .icon(IconName::Compass);
                            if online_cnt > 0 {
                                item = item.badge(online_cnt);
                            }
                            let _ = item;
                        }
                        {
                            let mut item = ui
                                .sidebar_item(&mut app.page, Page::History, "历史与对比")
                                .icon(IconName::History);
                            if hist_cnt > 0 {
                                item = item.badge(hist_cnt);
                            }
                            let _ = item;
                        }
                        ui.sidebar_item(&mut app.page, Page::Tools, "运维工具箱")
                            .icon(IconName::Wrench);
                        ui.sidebar_item(&mut app.page, Page::Profiles, "端口预设")
                            .icon(IconName::Layers);
                        ui.sidebar_item(&mut app.page, Page::Settings, "设置")
                            .icon(IconName::Gear);

                        // Local interfaces
                        ui.row().h(10);
                        ui.sidebar_label("本机网卡");
                        if app.ifaces.is_empty() {
                            ui.row().px(10).py(6).children(|ui| {
                                ui.text("未检测到活跃 IPv4 网卡")
                                    .text_size(11.5)
                                    .text_color(pal.text_tertiary);
                            });
                        } else {
                            let ifaces_clone = app.ifaces.clone();
                            let selected_cidr = app.selected_iface_cidr.clone();
                            let mut picked_cidr: Option<String> = None;
                            for inf in &ifaces_clone {
                                let active = inf.cidr == selected_cidr;
                                let bg = if active {
                                    pal.accent_soft
                                } else {
                                    Color::hex(0).alpha(0.0)
                                };
                                let border = if active {
                                    pal.accent.alpha(0.28)
                                } else {
                                    Color::hex(0).alpha(0.0)
                                };
                                let r = ui
                                    .column()
                                    .w_fill()
                                    .px(9)
                                    .py(6)
                                    .gap(2)
                                    .rounded(8)
                                    .bg(bg)
                                    .border(1.0, border)
                                    .hover(|s| s.bg(if active { pal.accent_soft } else { pal.subtle_bg }))
                                    .children_with_response(|ui| {
                                        ui.row().gap(6).items_center().children(|ui| {
                                            widgets::dot(ui, pal.online, 6.5);
                                            ui.text(&inf.cidr)
                                                .text_size(12)
                                                .font_semibold()
                                                .tabular_nums(true)
                                                .text_color(if active {
                                                    pal.accent
                                                } else {
                                                    pal.text_primary
                                                })
                                                .truncate();
                                        });
                                        ui.text(format_args!("{} · {}", inf.name, inf.ip))
                                            .text_size(10.5)
                                            .tabular_nums(true)
                                            .text_color(pal.text_secondary)
                                            .truncate();
                                    });
                                if r.1.clicked() {
                                    picked_cidr = Some(inf.cidr.clone());
                                }
                            }
                            if let Some(c) = picked_cidr {
                                app.select_interface(&c);
                                app.page = Page::Scan;
                            }
                        }

                        // Recent snapshots
                        ui.row().h(10);
                        ui.sidebar_label("最近快照");
                        if app.history.is_empty() {
                            ui.row().px(10).py(6).children(|ui| {
                                ui.text("完成扫描后自动记录")
                                    .text_size(11.5)
                                    .text_color(pal.text_tertiary);
                            });
                        } else {
                            let recent: Vec<_> = app.history.iter().take(4).cloned().collect();
                            let mut load_id: Option<String> = None;
                            let mut del_snap: Option<(String, String)> = None;
                            for snap in &recent {
                                ui.row()
                                    .w_fill()
                                    .items_center()
                                    .gap(2)
                                    .rounded(8)
                                    .hover(|s| s.bg(pal.subtle_bg))
                                    .children(|ui| {
                                        let r = ui
                                            .column()
                                            .w_fill()
                                            .min_w(0)
                                            .px(9)
                                            .py(6)
                                            .gap(2)
                                            .children_with_response(|ui| {
                                                ui.text(&snap.target)
                                                    .text_size(12)
                                                    .font_medium()
                                                    .tabular_nums(true)
                                                    .text_color(pal.text_primary)
                                                    .truncate();
                                                ui.text(format_args!(
                                                    "{} · {} 在线 / {} 端口",
                                                    format_timestamp(snap.finished_at, "short"),
                                                    snap.alive_hosts,
                                                    snap.open_ports
                                                ))
                                                .text_size(10.5)
                                                .tabular_nums(true)
                                                .text_color(pal.text_tertiary)
                                                .truncate();
                                            });
                                        if r.1.clicked() {
                                            load_id = Some(snap.id.clone());
                                        }
                                        if ui
                                            .button("")
                                            .icon(IconName::Trash)
                                            .icon_only()
                                            .ghost()
                                            .small()
                                            .tooltip("删除快照")
                                            .clicked()
                                        {
                                            del_snap = Some((snap.id.clone(), snap.target.clone()));
                                        }
                                    });
                            }
                            if let Some(id) = load_id {
                                app.load_snapshot(&id);
                            }
                            if let Some((id, label)) = del_snap {
                                app.pending_del_snap_id = Some(id);
                                app.pending_del_snap_label = label;
                                app.del_snap_open_req = true;
                            }
                        }
                    });
                });

            // Bottom pinned actions
            ui.row().w_fill().h(1).bg(pal.divider);
            ui.row()
                .w_fill()
                .px(10)
                .py(10)
                .gap(6)
                .children(|ui| {
                    if ui
                        .button("刷新网卡")
                        .icon(IconName::Refresh)
                        .small()
                        .w_fill()
                        .clicked()
                    {
                        app.refresh_interfaces();
                    }
                    if ui
                        .button("存快照")
                        .icon(IconName::Save)
                        .small()
                        .w_fill()
                        .clicked()
                    {
                        app.save_current_snapshot_manual();
                    }
                });
        });
        ui.column().w(1).h_fill().bg(pal.divider);
    });
}

pub fn build_topbar(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette, top_inset: f32) {
    let title = match app.page {
        Page::Scan => "扫描工作台",
        Page::History => "历史与对比",
        Page::Tools => "运维工具箱",
        Page::Profiles => "端口预设",
        Page::Settings => "设置",
    };
    let is_running = app.engine.is_running();

    ui.row()
        .w_fill()
        .pt(10.0 + top_inset)
        .pb(8)
        .px(18)
        .gap(10)
        .items_center()
        .drag_window()
        .children(|ui| {
            ui.text(title)
                .text_size(17)
                .font_semibold()
                .text_color(pal.text_primary);

            if app.page == Page::Scan && !app.target_input.trim().is_empty() {
                widgets::pill(
                    ui,
                    app.target_input.trim(),
                    pal.card_bg,
                    pal.text_secondary,
                );
            }

            if is_running {
                ui.row()
                    .px(9)
                    .py(3)
                    .gap(6)
                    .rounded_full()
                    .bg(pal.accent_soft)
                    .items_center()
                    .children(|ui| {
                        ui.spinner().size(12);
                        ui.text(app.progress.phase.label())
                            .text_size(11.5)
                            .font_medium()
                            .text_color(pal.accent);
                    });
            }

            ui.spacer();

            // Compact Apple-style theme mode toggle button
            let (t_icon, t_label, next_mode) = match app.theme_mode {
                ThemeMode::System => (IconName::Contrast, "自动", ThemeMode::Light),
                ThemeMode::Light => (IconName::Sun, "浅色", ThemeMode::Dark),
                ThemeMode::Dark => (IconName::Moon, "深色", ThemeMode::System),
            };
            if ui
                .button(t_label)
                .icon(t_icon)
                .ghost()
                .small()
                .tooltip("切换外观（跟随系统 / 浅色 / 深色）")
                .clicked()
            {
                app.set_theme_mode(next_mode);
            }

            if app.page == Page::Scan {
                let icon = if app.detail_open {
                    IconName::PanelRight
                } else {
                    IconName::PanelRightCollapsed
                };
                if ui
                    .button(if app.detail_open { "隐藏详情" } else { "详情" })
                    .icon(icon)
                    .ghost()
                    .small()
                    .clicked()
                {
                    app.detail_open = !app.detail_open;
                }
            }
        });
}

pub fn build_workbench(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette) {
    let waker = ui.waker();
    let is_running = app.engine.is_running();
    let is_paused = app.engine.is_paused();

    ui.column()
        .fill()
        .px(16)
        .pb(10)
        .gap(12)
        .children(|ui| {
            // 1. Floating Command Card
            widgets::card(ui, pal)
                .w_fill()
                .p(12)
                .gap(10)
                .children(|ui| {
                    // Primary scan row
                    ui.row().w_fill().gap(8).items_center().children(|ui| {
                        let iface_opts: Vec<(String, String)> = app
                            .ifaces
                            .iter()
                            .map(|i| (i.cidr.clone(), i.friendly.clone()))
                            .collect();
                        if !iface_opts.is_empty() {
                            let prev = app.selected_iface_cidr.clone();
                            let sel = ui
                                .select(&mut app.selected_iface_cidr, &iface_opts)
                                .w(240);
                            if sel.changed() && app.selected_iface_cidr != prev {
                                let c = app.selected_iface_cidr.clone();
                                app.select_interface(&c);
                            }
                        }

                        let target_submitted = ui
                            .text_input(&mut app.target_input)
                            .placeholder("目标：CIDR / 192.168.1.1-254 / 逗号分隔")
                            .clearable()
                            .w_fill()
                            .submitted();

                        if ui
                            .button("排除")
                            .icon(IconName::Filter)
                            .variant(if app.show_exclude {
                                cpui::ButtonVariant::Outline
                            } else {
                                cpui::ButtonVariant::Secondary
                            })
                            .clicked()
                        {
                            app.show_exclude = !app.show_exclude;
                        }

                        let prof_opts: Vec<(String, String)> = app
                            .profiles
                            .iter()
                            .map(|p| (p.id.clone(), p.name.clone()))
                            .collect();
                        let prev_prof = app.selected_profile_id.clone();
                        let psel = ui
                            .select(&mut app.selected_profile_id, &prof_opts)
                            .w(156);
                        if psel.changed() && app.selected_profile_id != prev_prof {
                            let pid = app.selected_profile_id.clone();
                            app.apply_profile(&pid);
                        }

                        if is_running {
                            if ui
                                .button(if is_paused { "继续" } else { "暂停" })
                                .icon(if is_paused {
                                    IconName::Play
                                } else {
                                    IconName::Pause
                                })
                                .clicked()
                            {
                                app.toggle_pause();
                            }
                            if ui
                                .button("停止")
                                .icon(IconName::Stop)
                                .danger()
                                .clicked()
                            {
                                app.stop_scan();
                            }
                        } else if ui
                            .button("开始扫描")
                            .icon(IconName::Play)
                            .primary()
                            .clicked()
                            || target_submitted
                        {
                            app.start_scan(waker.clone());
                        }
                    });

                    // Optional exclude row
                    if app.show_exclude {
                        ui.row().w_fill().gap(8).items_center().children(|ui| {
                            ui.text("排除列表:")
                                .text_size(12)
                                .text_color(pal.text_secondary)
                                .w(60);
                            ui.text_input(&mut app.exclude_input)
                                .placeholder("例如 192.168.1.1, 192.168.1.250-254")
                                .clearable()
                                .w_fill();
                        });
                    }

                    // Secondary filter / export row
                    ui.row().w_fill().gap(8).items_center().children(|ui| {
                        ui.text_input(&mut app.custom_ports)
                            .placeholder("自定义端口，如 22,80,443,8000-8100")
                            .icon(IconName::Hash)
                            .clearable()
                            .w(280);

                        let search_changed = ui
                            .text_input(&mut app.search_query)
                            .placeholder("搜索 IP / 主机名 / MAC / 厂商 / 端口 / 备注…")
                            .icon(IconName::Search)
                            .clearable()
                            .w_fill()
                            .changed();
                        if search_changed {
                            app.recompute_filtered();
                        }

                        ui.row().gap(4).children(|ui| {
                            if ui.button("CSV").icon(IconName::DownloadLine).small().outline().clicked() {
                                app.export_report("csv");
                            }
                            if ui.button("JSON").small().outline().clicked() {
                                app.export_report("json");
                            }
                            if ui.button("HTML").small().outline().clicked() {
                                app.export_report("html");
                            }
                        });
                    });

                    // Live scan progress bar
                    if is_running || app.progress.phase == crate::model::ScanPhase::Paused {
                        let frac = app.progress.fraction() as f64;
                        let pct = (frac * 100.0).round() as u32;
                        ui.column().w_fill().gap(4).children(|ui| {
                            ui.progress(frac).w_fill();
                            ui.row().w_fill().items_center().children(|ui| {
                                ui.text(format_args!(
                                    "{} · 主机 {}/{} · 在线 {} · 端口 {}/{} · 开放 {}",
                                    app.progress.phase.label(),
                                    app.progress.scanned_hosts,
                                    app.progress.total_hosts,
                                    app.progress.alive_hosts,
                                    app.progress.scanned_ports,
                                    app.progress.total_ports,
                                    app.progress.open_ports
                                ))
                                .text_size(11)
                                .tabular_nums(true)
                                .text_color(pal.text_secondary);
                                ui.spacer();
                                ui.text(format_args!(
                                    "{pct}% · {:.1}s",
                                    app.progress.elapsed_ms as f64 / 1000.0
                                ))
                                .text_size(11)
                                .font_semibold()
                                .tabular_nums(true)
                                .text_color(pal.accent);
                            });
                        });
                    }
                });

            // 2. Subtle KPI Summary Strip (shown once we have data)
            let (cnt_all, cnt_online, cnt_ports, cnt_fav, cnt_chg, total_open_ports) = app.counts();
            if cnt_all > 0 {
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    widgets::kpi_tile(ui, pal, "在线主机", &cnt_online.to_string(), pal.online);
                    widgets::kpi_tile(ui, pal, "开放端口", &total_open_ports.to_string(), pal.accent);
                    if let Some(avg) = app.avg_latency() {
                        widgets::kpi_tile(
                            ui,
                            pal,
                            "平均延迟",
                            &format!("{avg:.1} ms"),
                            widgets::latency_color(avg, pal),
                        );
                    }
                    if cnt_chg > 0 {
                        widgets::kpi_tile(ui, pal, "差异变更", &cnt_chg.to_string(), pal.warn);
                    }
                    if cnt_fav > 0 {
                        widgets::kpi_tile(ui, pal, "已收藏", &cnt_fav.to_string(), pal.star);
                    }
                    ui.spacer();
                    ui.text(format_args!("当前显示 {} / {} 条", app.filtered.len(), cnt_all))
                        .text_size(11.5)
                        .tabular_nums(true)
                        .text_color(pal.text_tertiary);
                });
            }

            // 3. Split View: Table + Resizable Collapsible Inspector
            if app.detail_open && app.selected_host().is_some() {
                let mut dw = app.detail_width;
                ui.resizable(&mut dw)
                    .size_second()
                    .min(310)
                    .max(520)
                    .min_rest(420)
                    .first(|ui| {
                        build_host_table_card(
                            app, ui, pal, cnt_all, cnt_online, cnt_ports, cnt_fav, cnt_chg,
                            total_open_ports,
                        );
                    })
                    .second(|ui| {
                        build_inspector_card(app, ui, pal);
                    });
                app.detail_width = dw;
            } else {
                build_host_table_card(
                    app, ui, pal, cnt_all, cnt_online, cnt_ports, cnt_fav, cnt_chg,
                    total_open_ports,
                );
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn build_host_table_card(
    app: &mut IpScanApp,
    ui: &mut Ui<'_>,
    pal: Palette,
    cnt_all: usize,
    cnt_online: usize,
    cnt_ports: usize,
    cnt_fav: usize,
    cnt_chg: usize,
    total_open_ports: usize,
) {
    let waker = ui.waker();
    widgets::card(ui, pal)
        .fill()
        .mr(if app.detail_open { 8.0 } else { 0.0 })
        .children(|ui| {
            // Segmented filter header bar
            ui.row()
                .w_fill()
                .px(12)
                .py(9)
                .gap(8)
                .items_center()
                .children(|ui| {
                    let prev_filter = app.filter_mode;
                    ui.segmented(&mut app.filter_mode).small().children(|g| {
                        g.item(FilterMode::All, format!("全部 ({cnt_all})"));
                        g.item(FilterMode::Online, format!("在线 ({cnt_online})"));
                        g.item(FilterMode::WithPorts, format!("有端口 ({cnt_ports})"));
                        g.item(FilterMode::Favorite, format!("收藏 ({cnt_fav})"));
                        g.item(FilterMode::Changed, format!("变更 ({cnt_chg})"));
                    });
                    if app.filter_mode != prev_filter {
                        app.recompute_filtered();
                    }

                    ui.spacer();
                    widgets::pill(
                        ui,
                        &format!("开放端口 {total_open_ports}"),
                        pal.accent_soft,
                        pal.accent,
                    );
                });
            ui.row().w_fill().h(1).bg(pal.divider);

            if app.filtered.is_empty() {
                ui.column()
                    .fill()
                    .items_center()
                    .justify_center()
                    .gap(10)
                    .children(|ui| {
                        ui.empty(if cnt_all == 0 {
                            "尚未发现主机"
                        } else {
                            "没有匹配当前筛选条件的主机"
                        })
                        .icon(if cnt_all == 0 {
                            IconName::Wifi
                        } else {
                            IconName::Search
                        })
                        .description(if cnt_all == 0 {
                            "选择本机网段或输入 CIDR，点击右上角「开始扫描」探测局域网设备"
                        } else {
                            "尝试清空搜索关键词或切换到「全部」标签"
                        });
                    });
                return;
            }

            let columns = [
                TableColumn::new("状态").w(64).sortable().resizable(),
                TableColumn::new("IP 地址").w(122).sortable().resizable(),
                TableColumn::new("主机名").w(108).sortable().resizable(),
                TableColumn::new("MAC 地址").w(122).sortable().resizable(),
                TableColumn::new("厂商 / 类型").w(96).sortable().resizable(),
                TableColumn::new("延迟")
                    .w(62)
                    .align(Align::End)
                    .sortable()
                    .resizable(),
                TableColumn::new("开放端口").w_fill().sortable(),
                TableColumn::new("备注").w(64).sortable().resizable(),
            ];

            let rows = app.filtered.clone();
            let table_resp = ui
                .table(&columns, rows.len())
                .h_fill()
                .row_height(36)
                .selected(&mut app.selected_row)
                .sort(&mut app.table_sort)
                .column_widths(&mut app.table_col_widths)
                .show(|row, idx| {
                    let h = &rows[idx];
                    // Status cell
                    row.cell(|ui| {
                        ui.row().gap(6).items_center().children(|ui| {
                            widgets::dot(
                                ui,
                                if h.alive { pal.online } else { pal.offline },
                                7.5,
                            );
                            ui.text(if h.alive { "在线" } else { "离线" })
                                .text_size(12)
                                .text_color(if h.alive {
                                    pal.text_primary
                                } else {
                                    pal.text_tertiary
                                });
                            if h.favorite {
                                ui.icon(IconName::Star).size(11).text_color(pal.star);
                            }
                        });
                    });

                    // IP cell
                    row.cell(|ui| {
                        ui.row().gap(5).items_center().children(|ui| {
                            ui.text(&h.ip)
                                .text_size(12.5)
                                .font_semibold()
                                .tabular_nums(true)
                                .text_color(pal.text_primary);
                            if h.discovery_via == "LOCAL" {
                                widgets::pill(ui, "本机", pal.accent_soft, pal.accent);
                            }
                            match h.diff_status.as_str() {
                                "new" => widgets::pill(ui, "新", pal.online_soft, pal.online),
                                "changed" => widgets::pill(ui, "变", pal.warn_soft, pal.warn),
                                "offline" => widgets::pill(ui, "离", pal.danger_soft, pal.danger),
                                _ => {}
                            }
                        });
                    });

                    // Hostname cell
                    row.text(if h.hostname.is_empty() {
                        "—"
                    } else {
                        &h.hostname
                    })
                    .text_size(12)
                    .text_color(if h.hostname.is_empty() {
                        pal.text_tertiary
                    } else {
                        pal.text_primary
                    })
                    .truncate();

                    // MAC cell
                    row.text(if h.mac.is_empty() { "—" } else { &h.mac })
                        .text_size(11.5)
                        .tabular_nums(true)
                        .text_color(pal.text_secondary)
                        .truncate();

                    // Vendor / Category cell
                    let vendor_text = match (h.vendor.is_empty(), h.category.is_empty()) {
                        (true, true) => "—".to_string(),
                        (false, true) => h.vendor.clone(),
                        (true, false) => h.category.clone(),
                        (false, false) => format!("{} · {}", h.vendor, h.category),
                    };
                    row.text(vendor_text)
                        .text_size(11.5)
                        .text_color(pal.text_secondary)
                        .truncate();

                    // Latency cell
                    row.text(if h.latency_ms > 0.0 {
                        format!("{:.1} ms", h.latency_ms)
                    } else {
                        "—".into()
                    })
                    .text_size(11.5)
                    .tabular_nums(true)
                    .text_color(widgets::latency_color(h.latency_ms, pal));

                    // Ports cell
                    row.cell(|ui| {
                        if h.ports.is_empty() {
                            ui.text("—").text_size(11.5).text_color(pal.text_tertiary);
                        } else {
                            let summary = {
                                let mut s: Vec<String> =
                                    h.ports.iter().take(4).map(|p| p.port.to_string()).collect();
                                if h.ports.len() > 4 {
                                    s.push(format!("+{}", h.ports.len() - 4));
                                }
                                s.join(", ")
                            };
                            ui.text(summary)
                                .text_size(11.5)
                                .font_medium()
                                .tabular_nums(true)
                                .text_color(pal.accent)
                                .truncate();
                        }
                    });

                    // Note cell
                    let note_disp = match (h.tag.is_empty(), h.note.is_empty()) {
                        (true, true) => "—".to_string(),
                        (false, true) => format!("[{}]", h.tag),
                        (true, false) => h.note.clone(),
                        (false, false) => format!("[{}] {}", h.tag, h.note),
                    };
                    row.text(note_disp)
                        .text_size(11.5)
                        .text_color(pal.text_secondary)
                        .truncate();
                });

            if table_resp.sort_changed() {
                app.recompute_filtered();
            }
            if table_resp.changed() || table_resp.activated().is_some() {
                if let Some(i) = table_resp.activated().or(app.selected_row) {
                    if let Some(h) = rows.get(i) {
                        app.select_host_by_ip(&h.ip, true);
                    }
                }
            }

            // Right-click context menu on selected host
            if let Some(sel_idx) = app.selected_row {
                if let Some(h) = rows.get(sel_idx).cloned() {
                    ui.context_menu(&table_resp.response()).children(|ui| {
                        if ui.menu_item("查看详情").icon(IconName::Info).clicked() {
                            app.select_host_by_ip(&h.ip, true);
                        }
                        if ui.menu_item("复扫此主机").icon(IconName::Refresh).clicked() {
                            app.rescan_host(&h.ip, waker.clone());
                        }
                        ui.separator();
                        if ui.menu_item("打开 HTTP").icon(IconName::Globe).clicked() {
                            let _ = actions::open_url(&format!("http://{}", h.ip));
                        }
                        if ui.menu_item("打开 HTTPS").icon(IconName::Lock).clicked() {
                            let _ = actions::open_url(&format!("https://{}", h.ip));
                        }
                        if ui.menu_item("SSH 连接").icon(IconName::Terminal).clicked() {
                            let _ = actions::launch_ssh(&h.ip, 22, &app.cfg.ssh_user, &app.cfg.putty_path);
                        }
                        if ui.menu_item("RDP 远程桌面").icon(IconName::Monitor).clicked() {
                            let _ = actions::launch_rdp(&h.ip, 3389);
                        }
                        if !h.mac.is_empty() && ui.menu_item("WOL 网络唤醒").icon(IconName::Power).clicked() {
                            let bc = crate::network::broadcast_for_ip(&h.ip, &app.ifaces);
                            match actions::send_wol(&h.mac, &bc, app.cfg.wol_port) {
                                Ok(()) => app.toast(format!("已发送 WOL 唤醒包 → {}", h.mac), Tone::Success),
                                Err(e) => app.toast(e, Tone::Danger),
                            }
                        }
                        ui.separator();
                        if ui.menu_item("复制 IP").icon(IconName::Copy).clicked() {
                            app.copy(h.ip.clone(), format!("已复制 {}", h.ip));
                        }
                        if !h.mac.is_empty() && ui.menu_item("复制 MAC").icon(IconName::Copy).clicked() {
                            app.copy(h.mac.clone(), format!("已复制 {}", h.mac));
                        }
                        if ui
                            .menu_item(if h.favorite { "取消收藏" } else { "加入收藏" })
                            .icon(IconName::Star)
                            .clicked()
                        {
                            app.toggle_host_favorite(&h.ip);
                        }
                    });
                }
            }
        });
}

fn build_inspector_card(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette) {
    let Some(host) = app.selected_host().cloned() else {
        return;
    };
    let waker = ui.waker();
    let is_rescanning = app.rescanning_ip == host.ip;
    let is_pinging_this = app.ping_stats.running && app.ping_stats.target == host.ip;

    widgets::card(ui, pal).fill().children(|ui| {
        // Sticky inspector hero header
        ui.row()
            .w_fill()
            .px(14)
            .py(12)
            .gap(8)
            .items_center()
            .children(|ui| {
                ui.row()
                    .w(32)
                    .h(32)
                    .rounded(8)
                    .bg(if host.alive {
                        pal.online_soft
                    } else {
                        pal.subtle_bg
                    })
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        ui.icon(widgets::device_icon(&host)).size(16).text_color(
                            if host.alive {
                                pal.online
                            } else {
                                pal.text_tertiary
                            },
                        );
                    });

                ui.column().gap(1).w_fill().children(|ui| {
                    ui.row().gap(6).items_center().children(|ui| {
                        ui.text(&host.ip)
                            .text_size(15)
                            .font_semibold()
                            .tabular_nums(true)
                            .text_color(pal.text_primary);
                        if host.discovery_via == "LOCAL" {
                            widgets::pill(ui, "本机", pal.accent_soft, pal.accent);
                        }
                        widgets::dot(ui, if host.alive { pal.online } else { pal.offline }, 7.0);
                    });
                    let sub = if !host.hostname.is_empty() {
                        host.hostname.clone()
                    } else if !host.vendor.is_empty() {
                        host.vendor.clone()
                    } else if host.alive {
                        "在线设备".into()
                    } else {
                        "离线".into()
                    };
                    ui.text(sub)
                        .text_size(11.5)
                        .text_color(pal.text_secondary)
                        .truncate();
                });

                if ui
                    .button("")
                    .icon(IconName::Star)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip(if host.favorite { "取消收藏" } else { "收藏该设备" })
                    .clicked()
                {
                    app.toggle_host_favorite(&host.ip);
                }

                if ui
                    .button(if is_rescanning { "复扫中" } else { "复扫" })
                    .icon(IconName::Refresh)
                    .small()
                    .loading(is_rescanning)
                    .clicked()
                {
                    app.rescan_host(&host.ip, waker.clone());
                }

                if ui
                    .button("")
                    .icon(IconName::Close)
                    .icon_only()
                    .ghost()
                    .small()
                    .tooltip("关闭详情")
                    .clicked()
                {
                    app.detail_open = false;
                }
            });
        ui.row().w_fill().h(1).bg(pal.divider);

        // Scrollable inspector body
        ui.scroll().fill().px(12).py(10).children(|ui| {
            ui.column().w_fill().gap(10).children(|ui| {
                // Diff banner if present
                if !host.diff_summary.is_empty() {
                    let (bg, fg) = match host.diff_status.as_str() {
                        "new" => (pal.online_soft, pal.online),
                        "offline" => (pal.danger_soft, pal.danger),
                        _ => (pal.warn_soft, pal.warn),
                    };
                    ui.row()
                        .w_fill()
                        .px(10)
                        .py(6)
                        .gap(6)
                        .rounded(8)
                        .bg(bg)
                        .items_center()
                        .children(|ui| {
                            ui.icon(IconName::Warning).size(13).text_color(fg);
                            ui.text(&host.diff_summary)
                                .text_size(11.5)
                                .font_medium()
                                .text_color(fg);
                        });
                }

                // Grouped metadata section
                inspector_section(ui, pal, "设备信息", |ui| {
                    let hostname = if host.hostname.is_empty() { "—" } else { &host.hostname };
                    let latency = if host.latency_ms > 0.0 {
                        format!("{:.2} ms", host.latency_ms)
                    } else {
                        "—".into()
                    };
                    let discovery = if host.discovery_via == "LOCAL" {
                        "LOCAL (本机)"
                    } else if host.discovery_via.is_empty() {
                        "—"
                    } else {
                        &host.discovery_via
                    };
                    let mac = if host.mac.is_empty() { "—" } else { &host.mac };

                    meta_row(ui, pal, "主机名", hostname);
                    meta_pair_row(ui, pal, ("发现方式", discovery), Some(("延迟", &latency)));
                    meta_row(ui, pal, "MAC 地址", mac);
                    if !host.vendor.is_empty() || !host.category.is_empty() {
                        meta_row(
                            ui,
                            pal,
                            "厂商 / 类型",
                            &format!("{} {}", host.vendor, host.category).trim().to_string(),
                        );
                    }
                    if !host.os_hint.is_empty() {
                        meta_row(ui, pal, "系统推测", &host.os_hint);
                    }
                });

                // Quick Ops Grid
                inspector_section(ui, pal, "快捷运维操作", |ui| {
                    ui.flow().w_fill().gap(5).children(|ui| {
                        if ui.button("HTTP").small().outline().clicked() {
                            let _ = actions::open_url(&format!("http://{}", host.ip));
                        }
                        if ui.button("HTTP:端口").small().outline().clicked() {
                            app.open_port_modal("http", &host.ip);
                        }
                        if ui.button("HTTPS").small().outline().clicked() {
                            let _ = actions::open_url(&format!("https://{}", host.ip));
                        }
                        if ui.button("SSH").small().outline().clicked() {
                            let _ = actions::launch_ssh(&host.ip, 22, &app.cfg.ssh_user, &app.cfg.putty_path);
                        }
                        if ui.button("SSH:端口").small().outline().clicked() {
                            app.open_port_modal("ssh", &host.ip);
                        }
                        if ui.button("RDP").small().outline().clicked() {
                            let _ = actions::launch_rdp(&host.ip, 3389);
                        }
                        if ui.button("VNC").small().outline().clicked() {
                            let _ = actions::launch_vnc(&host.ip, 5900);
                        }
                        if ui.button("Ping").small().outline().clicked() {
                            let _ = actions::launch_ping(&host.ip);
                        }
                        if ui.button("Telnet").small().outline().clicked() {
                            app.open_port_modal("telnet", &host.ip);
                        }
                        if ui
                            .button("WOL")
                            .small()
                            .outline()
                            .disabled(host.mac.is_empty())
                            .clicked()
                        {
                            app.open_port_modal("wol", &host.ip);
                        }
                        if ui.button("复制 IP").small().clicked() {
                            app.copy(host.ip.clone(), format!("已复制 {}", host.ip));
                        }
                        if ui
                            .button("复制 MAC")
                            .small()
                            .disabled(host.mac.is_empty())
                            .clicked()
                        {
                            app.copy(host.mac.clone(), format!("已复制 {}", host.mac));
                        }
                        if ui.button("复制 SSH").small().clicked() {
                            let cmd = format!("ssh {}@{}", app.cfg.ssh_user, host.ip);
                            app.copy(cmd.clone(), format!("已复制 {cmd}"));
                        }
                    });
                });

                // Real-time Ping Monitor
                inspector_section_with_action(
                    ui,
                    pal,
                    "实时 Ping 监控",
                    if is_pinging_this { "停止监控" } else { "开始监控" },
                    is_pinging_this,
                    |app, waker| {
                        if is_pinging_this {
                            app.ping_mon.stop();
                        } else {
                            app.ping_mon.start(host.ip.clone(), app.ping_tx.clone(), waker);
                        }
                    },
                    app,
                    waker.clone(),
                    |ui, app| {
                        if app.ping_stats.target == host.ip && app.ping_stats.sent > 0 {
                            ui.row().w_fill().gap(6).children(|ui| {
                                mini_stat(ui, pal, "丢包", &format!("{:.0}%", app.ping_stats.loss_pct));
                                mini_stat(ui, pal, "均值", &format!("{:.1}ms", app.ping_stats.avg_ms));
                                mini_stat(ui, pal, "抖动", &format!("{:.1}ms", app.ping_stats.jitter_ms));
                            });
                            widgets::draw_ping_sparkline(ui, &app.ping_stats.samples, pal, 96.0);
                        } else {
                            ui.text("点击「开始监控」持续采样延迟与抖动曲线")
                                .text_size(11.5)
                                .text_color(pal.text_tertiary);
                        }
                    },
                );

                // Open Ports & Fingerprints
                inspector_section_with_action(
                    ui,
                    pal,
                    &format!("开放端口与指纹 ({})", host.ports.len()),
                    if is_rescanning { "停止扫描" } else { "扫描端口" },
                    is_rescanning,
                    |app, _waker| {
                        if is_rescanning {
                            app.stop_rescan();
                        } else {
                            app.open_port_scan_modal(&host.ip);
                        }
                    },
                    app,
                    waker.clone(),
                    |ui, _app| {
                        if host.ports.is_empty() {
                            ui.text("未发现开放端口")
                                .text_size(12)
                                .text_color(pal.text_tertiary);
                        } else {
                            for p in &host.ports {
                                ui.column()
                                    .w_fill()
                                    .p(8)
                                    .gap(3)
                                    .rounded(8)
                                    .bg(pal.subtle_bg)
                                    .children(|ui| {
                                        ui.row().w_fill().gap(6).items_center().children(|ui| {
                                            widgets::pill(
                                                ui,
                                                &format!("{}/{}", p.port, p.protocol.to_ascii_uppercase()),
                                                pal.accent_soft,
                                                pal.accent,
                                            );
                                            ui.text(&p.service)
                                                .text_size(12)
                                                .font_semibold()
                                                .text_color(pal.text_primary);
                                            ui.spacer();
                                            if p.latency_ms > 0.0 {
                                                ui.text(format_args!("{:.1} ms", p.latency_ms))
                                                    .text_size(10.5)
                                                    .tabular_nums(true)
                                                    .text_color(pal.text_tertiary);
                                            }
                                            let svc_lower = p.service.to_ascii_lowercase();
                                            let is_https = svc_lower.contains("https") || p.tls.is_some();
                                            let is_http = is_https || svc_lower.contains("http") || p.http_code > 0;
                                            if is_http {
                                                let scheme = if is_https { "https" } else { "http" };
                                                let url = format!("{scheme}://{}:{}", host.ip, p.port);
                                                if ui
                                                    .button("打开")
                                                    .icon(IconName::Globe)
                                                    .small()
                                                    .ghost()
                                                    .tooltip(format!("在浏览器中打开 {url}"))
                                                    .clicked()
                                                {
                                                    let _ = actions::open_url(&url);
                                                }
                                            }
                                        });
                                        if !p.product.is_empty() {
                                            let is_unauth = p.product.contains("未设密码");
                                            ui.text(&p.product)
                                                .text_size(11.5)
                                                .text_color(if is_unauth {
                                                    pal.danger
                                                } else {
                                                    pal.text_secondary
                                                });
                                        }
                                        if !p.banner.is_empty() {
                                            ui.text(&p.banner)
                                                .text_size(11)
                                                .text_color(pal.text_tertiary);
                                        }
                                        if let Some(tls) = &p.tls {
                                            let (tbg, tfg) = if tls.days_left < 0 {
                                                (pal.danger_soft, pal.danger)
                                            } else if tls.days_left < 30 {
                                                (pal.warn_soft, pal.warn)
                                            } else {
                                                (pal.online_soft, pal.online)
                                            };
                                            ui.column()
                                                .w_fill()
                                                .mt(3)
                                                .p(7)
                                                .gap(2)
                                                .rounded(6)
                                                .bg(pal.card_bg)
                                                .border(1.0, pal.border_soft)
                                                .children(|ui| {
                                                    ui.row().gap(6).items_center().children(|ui| {
                                                        ui.icon(IconName::ShieldCheck)
                                                            .size(12)
                                                            .text_color(tfg);
                                                        ui.text(if tls.subject_cn.is_empty() {
                                                            "TLS 证书"
                                                        } else {
                                                            &tls.subject_cn
                                                        })
                                                        .text_size(11)
                                                        .font_semibold()
                                                        .truncate();
                                                        ui.spacer();
                                                        widgets::pill(
                                                            ui,
                                                            &format!("{} 天", tls.days_left),
                                                            tbg,
                                                            tfg,
                                                        );
                                                    });
                                                    if !tls.issuer.is_empty() {
                                                        ui.text(format_args!("签发者: {}", tls.issuer))
                                                            .text_size(10.5)
                                                            .text_color(pal.text_tertiary)
                                                            .truncate();
                                                    }
                                                    if !tls.sans.is_empty() {
                                                        ui.text(format_args!("SAN: {}", tls.sans.join(", ")))
                                                            .text_size(10.5)
                                                            .text_color(pal.text_tertiary)
                                                            .truncate();
                                                    }
                                                });
                                        }
                                    });
                            }
                        }
                    },
                );

                // Device notes & tags
                inspector_section(ui, pal, "设备备注与标签", |ui| {
                    ui.text_input(&mut app.tag_draft)
                        .placeholder("标签（如 网关 / NAS / 测试机）")
                        .w_fill();
                    ui.text_input(&mut app.note_draft)
                        .placeholder("输入备注信息…")
                        .w_fill();
                    ui.row().w_fill().items_center().children(|ui| {
                        ui.checkbox(&mut app.fav_draft, "收藏该设备");
                        ui.spacer();
                        if ui.button("保存备注").primary().small().clicked() {
                            app.save_host_note();
                        }
                    });
                });
            });
        });
    });
}

fn inspector_section(ui: &mut Ui<'_>, pal: Palette, title: &str, f: impl FnOnce(&mut Ui<'_>)) {
    ui.column()
        .w_fill()
        .p(10)
        .gap(6)
        .rounded(9)
        .bg(pal.subtle_bg)
        .children(|ui| {
            ui.text(title)
                .text_size(11.5)
                .font_semibold()
                .text_color(pal.text_secondary);
            f(ui);
        });
}

#[allow(clippy::too_many_arguments)]
fn inspector_section_with_action(
    ui: &mut Ui<'_>,
    pal: Palette,
    title: &str,
    action_label: &str,
    is_danger: bool,
    on_action: impl FnOnce(&mut IpScanApp, cpui::Waker),
    app: &mut IpScanApp,
    waker: cpui::Waker,
    body: impl FnOnce(&mut Ui<'_>, &mut IpScanApp),
) {
    ui.column()
        .w_fill()
        .p(10)
        .gap(6)
        .rounded(9)
        .bg(pal.subtle_bg)
        .children(|ui| {
            ui.row().w_fill().items_center().children(|ui| {
                ui.text(title)
                    .text_size(11.5)
                    .font_semibold()
                    .text_color(pal.text_secondary);
                ui.spacer();
                let btn = if is_danger {
                    ui.button(action_label).small().danger()
                } else {
                    ui.button(action_label).small().outline()
                };
                if btn.clicked() {
                    on_action(app, waker);
                }
            });
            body(ui, app);
        });
}

fn meta_row(ui: &mut Ui<'_>, pal: Palette, k: &str, v: &str) {
    ui.row().w_fill().gap(6).items_center().children(|ui| {
        ui.text(k)
            .text_size(11.5)
            .text_color(pal.text_tertiary);
        ui.text(v)
            .text_size(12)
            .tabular_nums(true)
            .text_color(pal.text_primary)
            .truncate();
    });
}

fn meta_pair_row(
    ui: &mut Ui<'_>,
    pal: Palette,
    left: (&str, &str),
    right: Option<(&str, &str)>,
) {
    ui.row().w_fill().gap(10).items_center().children(|ui| {
        meta_row(ui, pal, left.0, left.1);
        if let Some((rk, rv)) = right {
            meta_row(ui, pal, rk, rv);
        } else {
            ui.row().w_fill().children(|_| {});
        }
    });
}

fn mini_stat(ui: &mut Ui<'_>, pal: Palette, k: &str, v: &str) {
    ui.column()
        .w_fill()
        .px(8)
        .py(4)
        .gap(1)
        .rounded(7)
        .bg(pal.card_bg)
        .children(|ui| {
            ui.text(k).text_size(10).text_color(pal.text_tertiary);
            ui.text(v)
                .text_size(12)
                .font_semibold()
                .tabular_nums(true)
                .text_color(pal.text_primary);
        });
}

pub fn build_history_page(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette) {
    ui.scroll().fill().px(20).pb(20).children(|ui| {
        ui.column().w_fill().gap(14).children(|ui| {
            ui.row().w_fill().items_center().children(|ui| {
                ui.column().gap(2).children(|ui| {
                    ui.text("历史快照与差异对比")
                        .text_size(16)
                        .font_semibold()
                        .text_color(pal.text_primary);
                    ui.text("每次扫描自动归档为本地 JSON 快照，支持一键回看与对比新增/离线/端口变更")
                        .text_size(12)
                        .text_color(pal.text_secondary);
                });
                ui.spacer();
                if ui.button("保存当前结果为快照").icon(IconName::Save).primary().clicked() {
                    app.save_current_snapshot_manual();
                }
            });

            if app.history.is_empty() {
                widgets::card(ui, pal).w_fill().py(48).items_center().children(|ui| {
                    ui.empty("暂无历史快照")
                        .icon(IconName::History)
                        .description("完成一次扫描或点击「保存当前结果为快照」后即可在此查看与对比");
                });
                return;
            }

            if app.history.len() >= 2 {
                let opts: Vec<(String, String)> = app
                    .history
                    .iter()
                    .map(|s| (s.id.clone(), s.name.clone()))
                    .collect();
                widgets::card(ui, pal).w_fill().p(16).gap(12).children(|ui| {
                    ui.text("快照差异对比")
                        .text_size(13.5)
                        .font_semibold()
                        .text_color(pal.text_primary);
                    ui.row().w_fill().gap(8).items_center().children(|ui| {
                        ui.text("基线").text_size(12).text_color(pal.text_secondary);
                        ui.select(&mut app.diff_base_id, &opts).w(240);
                        ui.text("目标").text_size(12).text_color(pal.text_secondary);
                        ui.select(&mut app.diff_curr_id, &opts).w(240);
                        if ui.button("开始对比").icon(IconName::Compare).primary().clicked() {
                            app.compute_diff();
                        }
                    });
                    if let Some(d) = &app.current_diff {
                        ui.row().gap(8).children(|ui| {
                            widgets::pill(ui, &format!("新增 {}", d.new_count), pal.online_soft, pal.online);
                            widgets::pill(ui, &format!("变更 {}", d.changed_count), pal.warn_soft, pal.warn);
                            widgets::pill(ui, &format!("离线 {}", d.offline_count), pal.danger_soft, pal.danger);
                        });
                        if d.changes.is_empty() {
                            ui.text("两次快照之间未检测到设备或端口变化。")
                                .text_size(12)
                                .text_color(pal.text_secondary);
                        } else {
                            for ch in &d.changes {
                                let (bg, fg, lbl) = match ch.kind.as_str() {
                                    "new" => (pal.online_soft, pal.online, "新增"),
                                    "offline" => (pal.danger_soft, pal.danger, "离线"),
                                    _ => (pal.warn_soft, pal.warn, "变更"),
                                };
                                ui.row()
                                    .w_fill()
                                    .px(10)
                                    .py(7)
                                    .gap(10)
                                    .rounded(8)
                                    .bg(pal.subtle_bg)
                                    .items_center()
                                    .children(|ui| {
                                        widgets::pill(ui, lbl, bg, fg);
                                        ui.text(&ch.ip)
                                            .text_size(12)
                                            .font_semibold()
                                            .tabular_nums(true)
                                            .w(125);
                                        ui.text(if ch.hostname.is_empty() { "—" } else { &ch.hostname })
                                            .text_size(12)
                                            .text_color(pal.text_secondary)
                                            .w(140)
                                            .truncate();
                                        ui.text(&ch.details)
                                            .text_size(12)
                                            .text_color(pal.text_primary)
                                            .truncate();
                                    });
                            }
                        }
                    }
                });
            }

            let list = app.history.clone();
            let mut to_load = None;
            let mut to_diff = None;
            let mut to_del = None;
            for (idx, snap) in list.iter().enumerate() {
                widgets::card(ui, pal).w_fill().p(14).children(|ui| {
                    ui.row().w_fill().gap(12).items_center().children(|ui| {
                        ui.column().gap(3).w_fill().children(|ui| {
                            ui.text(&snap.name)
                                .text_size(13.5)
                                .font_semibold()
                                .text_color(pal.text_primary);
                            ui.text(format_args!(
                                "目标: {} · {} 在线 / {} 开放端口 · 耗时 {:.1}s · {}",
                                snap.target,
                                snap.alive_hosts,
                                snap.open_ports,
                                snap.duration_ms as f64 / 1000.0,
                                format_timestamp(snap.finished_at, "full")
                            ))
                            .text_size(11.5)
                            .tabular_nums(true)
                            .text_color(pal.text_secondary);
                        });
                        if ui.button("载入工作台").small().clicked() {
                            to_load = Some(snap.id.clone());
                        }
                        if idx > 0 && ui.button("与最新对比").small().outline().clicked() {
                            to_diff = Some((snap.id.clone(), list[0].id.clone()));
                        }
                        if ui.button("删除").icon(IconName::Trash).ghost().small().clicked() {
                            to_del = Some(snap.id.clone());
                        }
                    });
                });
            }
            if let Some(id) = to_load {
                app.load_snapshot(&id);
            }
            if let Some((b, c)) = to_diff {
                app.diff_base_id = b;
                app.diff_curr_id = c;
                app.compute_diff();
            }
            if let Some(id) = to_del {
                let _ = app.store.delete_snapshot(&id);
                app.history = app.store.list_snapshots();
                app.current_diff = None;
                app.toast("已删除快照", Tone::Neutral);
            }
        });
    });
}

pub fn build_tools_page(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette) {
    let waker = ui.waker();
    ui.scroll().fill().px(20).pb(20).children(|ui| {
        ui.column().w_fill().gap(14).children(|ui| {
            // WOL card
            widgets::card(ui, pal).w_fill().p(16).gap(10).children(|ui| {
                ui.row().gap(8).items_center().children(|ui| {
                    ui.icon(IconName::Power).size(16).text_color(pal.accent);
                    ui.text("Wake-on-LAN 网络唤醒")
                        .text_size(14)
                        .font_semibold()
                        .text_color(pal.text_primary);
                });
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.text_input(&mut app.tool_wol_mac)
                        .placeholder("目标 MAC，如 AA:BB:CC:DD:EE:FF")
                        .w(230);
                    ui.text_input(&mut app.tool_wol_bc)
                        .placeholder("广播地址，如 192.168.1.255")
                        .w(180);
                    ui.text_input(&mut app.tool_wol_port)
                        .placeholder("端口 9")
                        .w(82);
                    if ui.button("发送唤醒魔术包").icon(IconName::Send).primary().clicked() {
                        let port: u16 = app.tool_wol_port.trim().parse().unwrap_or(9);
                        app.cfg.wol_port = port;
                        let _ = app.store.save_config(&app.cfg);
                        match actions::send_wol(&app.tool_wol_mac, &app.tool_wol_bc, port) {
                            Ok(()) => {
                                app.tool_msg = format!(
                                    "已向 {}:{} 发送唤醒包 → {}",
                                    app.tool_wol_bc, port, app.tool_wol_mac
                                );
                                app.toast(app.tool_msg.clone(), Tone::Success);
                            }
                            Err(e) => {
                                app.tool_msg = format!("失败: {e}");
                                app.toast(app.tool_msg.clone(), Tone::Danger);
                            }
                        }
                    }
                });
                if !app.tool_msg.is_empty() {
                    ui.text(&app.tool_msg)
                        .text_size(12)
                        .text_color(pal.accent);
                }
            });

            // Continuous Ping card
            widgets::card(ui, pal).w_fill().p(16).gap(12).children(|ui| {
                ui.row().gap(8).items_center().children(|ui| {
                    ui.icon(IconName::Zap).size(16).text_color(pal.online);
                    ui.text("持续 Ping 与抖动监控")
                        .text_size(14)
                        .font_semibold()
                        .text_color(pal.text_primary);
                });
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    let sub = ui
                        .text_input(&mut app.tool_ping_ip)
                        .placeholder("输入目标 IP，例如 192.168.1.1")
                        .clearable()
                        .w(260)
                        .submitted();
                    if !app.ping_stats.running {
                        if ui.button("开始持续 Ping").icon(IconName::Play).primary().clicked() || sub {
                            let target = app.tool_ping_ip.clone();
                            app.ping_mon.start(target, app.ping_tx.clone(), waker.clone());
                        }
                    } else if ui.button("停止监控").icon(IconName::Stop).danger().clicked() {
                        app.ping_mon.stop();
                    }
                });
                if app.ping_stats.sent > 0 {
                    ui.row().w_fill().gap(8).children(|ui| {
                        mini_stat(ui, pal, "已发送", &app.ping_stats.sent.to_string());
                        mini_stat(ui, pal, "丢包率", &format!("{:.1}%", app.ping_stats.loss_pct));
                        mini_stat(ui, pal, "最小", &format!("{:.1} ms", app.ping_stats.min_ms));
                        mini_stat(ui, pal, "均值", &format!("{:.1} ms", app.ping_stats.avg_ms));
                        mini_stat(ui, pal, "最大", &format!("{:.1} ms", app.ping_stats.max_ms));
                        mini_stat(ui, pal, "抖动", &format!("{:.1} ms", app.ping_stats.jitter_ms));
                    });
                    widgets::draw_ping_sparkline(ui, &app.ping_stats.samples, pal, 160.0);
                }
            });

            // Local active interfaces
            widgets::card(ui, pal).w_fill().p(16).gap(10).children(|ui| {
                ui.row().w_fill().items_center().children(|ui| {
                    ui.text("本机活跃网络接口")
                        .text_size(14)
                        .font_semibold()
                        .text_color(pal.text_primary);
                    ui.spacer();
                    if ui.button("刷新").icon(IconName::Refresh).small().outline().clicked() {
                        app.refresh_interfaces();
                    }
                });
                let ifaces = app.ifaces.clone();
                let mut scan_cidr = None;
                for inf in &ifaces {
                    ui.row()
                        .w_fill()
                        .px(12)
                        .py(9)
                        .gap(12)
                        .rounded(9)
                        .bg(pal.subtle_bg)
                        .items_center()
                        .children(|ui| {
                            widgets::dot(ui, pal.online, 7.0);
                            ui.text(&inf.name).text_size(12.5).font_semibold().w(140).truncate();
                            ui.text(&inf.ip).text_size(12).tabular_nums(true).w(120);
                            ui.text(&inf.cidr).text_size(12).tabular_nums(true).w(140);
                            ui.text(&inf.mac)
                                .text_size(11.5)
                                .tabular_nums(true)
                                .text_color(pal.text_secondary)
                                .w(140);
                            ui.text(format_args!("广播 {}", inf.broadcast))
                                .text_size(11.5)
                                .tabular_nums(true)
                                .text_color(pal.text_tertiary)
                                .w_fill();
                            if ui.button("扫描此网段").small().clicked() {
                                scan_cidr = Some(inf.cidr.clone());
                            }
                        });
                }
                if let Some(c) = scan_cidr {
                    app.select_interface(&c);
                    app.start_scan(waker);
                }
            });
        });
    });
}

pub fn build_profiles_page(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette) {
    ui.scroll().fill().px(20).pb(20).children(|ui| {
        ui.column().w_fill().min_w(0).gap(12).children(|ui| {
            ui.text("管理内置与自定义端口组，在工具栏一键切换使用")
                .text_size(12.5)
                .text_color(pal.text_secondary);

            // Add custom preset card
            widgets::card(ui, pal).w_fill().p(16).gap(10).children(|ui| {
                ui.text("新增自定义端口组")
                    .text_size(14)
                    .font_semibold()
                    .text_color(pal.text_primary);
                ui.row().w_fill().gap(8).children(|ui| {
                    ui.text_input(&mut app.new_prof_name)
                        .placeholder("预设名称，如 数据库组")
                        .w(170);
                    ui.text_input(&mut app.new_prof_ports)
                        .placeholder("端口，如 1433,3306,5432,6379,27017")
                        .w(290);
                    ui.text_input(&mut app.new_prof_desc)
                        .placeholder("说明（可选）")
                        .w_fill();
                });
                ui.row().w_fill().items_center().children(|ui| {
                    ui.checkbox(&mut app.new_prof_udp, "同时启用常用 UDP 探测 (DNS/NTP/SNMP/SSDP)");
                    ui.spacer();
                    if ui.button("添加预设").icon(IconName::Plus).primary().clicked() {
                        app.add_custom_profile();
                    }
                });
            });

            // Existing presets
            let profs = app.profiles.clone();
            let mut use_id = None;
            let mut del_id = None;
            for p in &profs {
                let is_active = p.id == app.selected_profile_id;
                widgets::card(ui, pal).w_fill().min_w(0).p(14).gap(6).children(|ui| {
                    ui.row().w_fill().gap(8).items_center().children(|ui| {
                        ui.text(&p.name)
                            .text_size(14)
                            .font_semibold()
                            .text_color(pal.text_primary);
                        if p.built_in {
                            widgets::pill(ui, "内置", pal.subtle_bg, pal.text_secondary);
                        } else {
                            widgets::pill(ui, "自定义", pal.indigo_soft, pal.indigo);
                        }
                        if p.enable_udp {
                            widgets::pill(ui, "+UDP", pal.teal_soft, pal.teal);
                        }
                        if is_active {
                            widgets::pill(ui, "当前使用", pal.accent_soft, pal.accent);
                        }
                        ui.spacer();
                        if ui
                            .button("立即使用")
                            .small()
                            .variant(if is_active {
                                cpui::ButtonVariant::Primary
                            } else {
                                cpui::ButtonVariant::Secondary
                            })
                            .clicked()
                        {
                            use_id = Some((p.id.clone(), p.name.clone()));
                        }
                        if !p.built_in && ui.button("删除").ghost().small().clicked() {
                            del_id = Some(p.id.clone());
                        }
                    });
                    if !p.description.is_empty() {
                        ui.text(&p.description)
                            .text_size(12)
                            .text_color(pal.text_secondary);
                    }
                    ui.text(if p.ports.is_empty() {
                        "（不扫描 TCP 端口，仅发现存活主机）".to_string()
                    } else {
                        p.ports.replace(',', ", ")
                    })
                    .w_fill()
                    .text_size(11.5)
                    .tabular_nums(true)
                    .text_color(pal.text_tertiary);
                });
            }
            if let Some((id, name)) = use_id {
                app.apply_profile(&id);
                app.page = Page::Scan;
                app.toast(format!("已切换端口预设：{name}"), Tone::Success);
            }
            if let Some(id) = del_id {
                app.delete_custom_profile(&id);
            }
        });
    });
}

pub fn build_settings_page(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette) {
    ui.scroll().fill().px(20).pb(20).children(|ui| {
        ui.column().w_fill().gap(14).children(|ui| {
            ui.text("调节扫描并发、超时、限速、发现策略与外观偏好")
                .text_size(12.5)
                .text_color(pal.text_secondary);

            // macOS System Settings style group 1: Appearance & External tools
            widgets::card(ui, pal).w_fill().p(16).gap(12).children(|ui| {
                ui.text("外观与外部工具")
                    .text_size(13.5)
                    .font_semibold()
                    .text_color(pal.text_primary);

                setting_row(ui, pal, "外观主题", "跟随系统或手动固定浅色 / 深色", |ui| {
                    let prev = app.theme_mode;
                    ui.segmented(&mut app.theme_mode).small().children(|g| {
                        g.item(ThemeMode::System, "跟随系统");
                        g.item(ThemeMode::Light, "浅色");
                        g.item(ThemeMode::Dark, "深色");
                    });
                    if app.theme_mode != prev {
                        app.set_theme_mode(app.theme_mode);
                    }
                });

                ui.separator();

                ui.row().w_fill().gap(16).items_center().children(|ui| {
                    ui.row().gap(8).items_center().children(|ui| {
                        ui.text("默认 SSH 用户名")
                            .text_size(12.5)
                            .text_color(pal.text_secondary)
                            .w(108);
                        ui.text_input(&mut app.cfg.ssh_user).w(160);
                    });
                    ui.row().gap(8).items_center().children(|ui| {
                        ui.text("默认 WOL 端口")
                            .text_size(12.5)
                            .text_color(pal.text_secondary);
                        ui.text_input(&mut app.set_wol_port)
                            .placeholder("9")
                            .w(80);
                    });
                });

                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.text("PuTTY 路径")
                        .text_size(12.5)
                        .text_color(pal.text_secondary)
                        .w(108);
                    ui.text_input(&mut app.cfg.putty_path)
                        .placeholder("留空则使用系统终端 ssh，指定后 SSH 将自动调用 PuTTY")
                        .w_fill();
                    if ui.button("浏览…").outline().clicked() {
                        if let Some(p) = actions::pick_putty_exe() {
                            app.cfg.putty_path = p;
                            let _ = app.store.save_config(&app.cfg);
                        }
                    }
                    if !app.cfg.putty_path.is_empty() && ui.button("清空").ghost().clicked() {
                        app.cfg.putty_path.clear();
                        let _ = app.store.save_config(&app.cfg);
                    }
                });
            });

            // Group 2: Performance
            widgets::card(ui, pal).w_fill().p(16).gap(12).children(|ui| {
                ui.text("扫描性能与限速")
                    .text_size(13.5)
                    .font_semibold()
                    .text_color(pal.text_primary);
                ui.row().w_fill().gap(16).children(|ui| {
                    num_setting(ui, pal, "并发线程数 (8–1024)", &mut app.set_concurrency, 8..=1024, 16);
                    num_setting(ui, pal, "端口超时 (ms)", &mut app.set_port_timeout, 120..=5000, 50);
                    num_setting(ui, pal, "主机发现超时 (ms)", &mut app.set_host_timeout, 200..=5000, 50);
                    num_setting(ui, pal, "速率限制 PPS (0 不限)", &mut app.set_rate_limit, 0..=20000, 100);
                });
            });

            // Group 3: Discovery & Identification Switches (macOS System Settings style)
            widgets::card(ui, pal).w_fill().p(16).gap(6).children(|ui| {
                ui.text("发现与识别策略")
                    .text_size(13.5)
                    .font_semibold()
                    .text_color(pal.text_primary);

                toggle_row(ui, pal, &mut app.cfg.enable_arp, "启用同网段 ARP 探测", "Windows 免提权 SendARP，精准获取 MAC");
                ui.separator();
                toggle_row(ui, pal, &mut app.cfg.enable_icmp, "启用 ICMP Echo 探测", "Windows 免提权 IcmpSendEcho，精准测延迟与 TTL");
                ui.separator();
                toggle_row(ui, pal, &mut app.cfg.enable_tcp_probe, "启用常见 TCP 端口回退探测", "当目标禁 Ping 且跨网段时提升发现率");
                ui.separator();
                toggle_row(ui, pal, &mut app.cfg.enable_rdns, "启用反向 DNS 主机名解析", "自动流式回填 PTR 记录");
                ui.separator();
                toggle_row(ui, pal, &mut app.cfg.enable_netbios, "启用 NetBIOS (UDP 137) 名称解析", "识别局域网 Windows / Samba 主机名");
                ui.separator();
                toggle_row(ui, pal, &mut app.cfg.enable_banner, "抓取服务 Banner、HTTP 标题与 TLS 证书", "自动识别 Web 标题、Redis 认证与证书过期天数");
                ui.separator();
                toggle_row(ui, pal, &mut app.cfg.enable_udp, "启用常用 UDP 服务探测", "探测 DNS / NTP / SNMP / SSDP 服务");
                ui.separator();
                toggle_row(ui, pal, &mut app.cfg.show_offline, "在结果表中保留未响应的离线 IP", "适合排查整个网段地址分配情况");
                ui.separator();
                toggle_row(ui, pal, &mut app.cfg.auto_save_history, "扫描完成后自动保存快照并标注变化", "自动对比上一次同网段快照");

                ui.row().w_fill().pt(12).gap(10).items_center().children(|ui| {
                    if ui.button("保存设置").icon(IconName::Save).primary().clicked() {
                        app.save_settings();
                    }
                    ui.spacer();
                    let dir = app.store.dir().to_string_lossy().to_string();
                    ui.text(format_args!("数据目录: {dir}"))
                        .text_size(11.5)
                        .text_color(pal.text_tertiary);
                    if ui.button("打开目录").icon(IconName::FolderOpen).small().outline().clicked() {
                        let _ = actions::open_folder(&dir);
                    }
                });
            });
        });
    });
}

fn setting_row(
    ui: &mut Ui<'_>,
    pal: Palette,
    title: &str,
    desc: &str,
    control: impl FnOnce(&mut Ui<'_>),
) {
    ui.row().w_fill().items_center().children(|ui| {
        ui.column().gap(1).children(|ui| {
            ui.text(title).text_size(13).text_color(pal.text_primary);
            ui.text(desc).text_size(11).text_color(pal.text_tertiary);
        });
        ui.spacer();
        control(ui);
    });
}

fn num_setting(
    ui: &mut Ui<'_>,
    pal: Palette,
    label: &str,
    val: &mut u32,
    range: std::ops::RangeInclusive<u32>,
    step: u32,
) {
    ui.column().w_fill().gap(5).children(|ui| {
        ui.text(label)
            .text_size(12)
            .text_color(pal.text_secondary);
        ui.number_input(val, range)
            .step(step)
            .steppers_around()
            .w_fill();
    });
}

fn toggle_row(ui: &mut Ui<'_>, pal: Palette, val: &mut bool, title: &str, desc: &str) {
    ui.row().w_fill().py(5).items_center().children(|ui| {
        ui.column().gap(1).children(|ui| {
            ui.text(title).text_size(13).text_color(pal.text_primary);
            ui.text(desc).text_size(11).text_color(pal.text_tertiary);
        });
        ui.spacer();
        ui.switch(val, "");
    });
}

pub fn build_port_modal(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette) {
    let title = app.port_modal_title.clone();
    let is_ssh = app.port_modal_kind == "ssh";
    let def_port = app.port_modal_default;

    ui.dialog("port_modal")
        .title(title)
        .children(|ui| {
            ui.column().w(340).gap(12).children(|ui| {
                ui.text("端口与账号将按主机自动记忆到 data/quick_ports.json")
                    .text_size(11.5)
                    .text_color(pal.text_secondary);

                ui.column().gap(5).children(|ui| {
                    ui.text(format_args!("端口号（默认 {def_port}）"))
                        .text_size(12)
                        .font_medium()
                        .text_color(pal.text_primary);
                    let submitted = ui
                        .text_input(&mut app.port_modal_value)
                        .placeholder(format!("{def_port}"))
                        .autofocus()
                        .w_fill()
                        .submitted();
                    if submitted && !is_ssh {
                        app.submit_port_modal();
                    }
                });

                if is_ssh {
                    ui.column().gap(5).children(|ui| {
                        ui.text("SSH 用户名")
                            .text_size(12)
                            .font_medium()
                            .text_color(pal.text_primary);
                        let submitted = ui
                            .text_input(&mut app.port_modal_user)
                            .placeholder(&app.cfg.ssh_user)
                            .w_fill()
                            .submitted();
                        if submitted {
                            app.submit_port_modal();
                        }
                    });
                }

                ui.row().w_fill().pt(6).gap(8).justify_end().children(|ui| {
                    if ui.button("取消").outline().clicked() {
                        ui.close_dialog("port_modal");
                    }
                    if ui
                        .button(if app.port_modal_kind == "wol" {
                            "发送唤醒"
                        } else {
                            "立即连接"
                        })
                        .primary()
                        .clicked()
                    {
                        app.submit_port_modal();
                    }
                });
            });
        });
}

pub fn build_delete_snapshot_dialog(app: &mut IpScanApp, ui: &mut Ui<'_>) {
    let label = app.pending_del_snap_label.clone();
    let desc = if label.is_empty() {
        "删除后无法恢复该扫描快照。".to_string()
    } else {
        format!("确定要删除「{label}」的快照记录吗？删除后无法恢复。")
    };
    let confirmed = ui
        .alert_dialog("del_snapshot_confirm", "确认删除快照？")
        .description(desc)
        .confirm("删除")
        .danger()
        .confirmed();
    if confirmed {
        if let Some(id) = app.pending_del_snap_id.take() {
            let _ = app.store.delete_snapshot(&id);
            app.history = app.store.list_snapshots();
            app.current_diff = None;
            app.toast("已删除快照", Tone::Neutral);
        }
    }
}

pub fn build_port_scan_modal(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette) {
    let ip = app.port_scan_ip.clone();
    let mut opts: Vec<(String, String)> = app
        .profiles
        .iter()
        .map(|p| (p.id.clone(), p.name.clone()))
        .collect();
    opts.push(("__custom__".into(), "自定义范围".into()));
    let is_custom = app.port_scan_profile == "__custom__";
    let waker = ui.waker();

    ui.dialog("port_scan_modal")
        .title(format!("扫描端口 — {ip}"))
        .children(|ui| {
            ui.column().w(360).gap(12).children(|ui| {
                ui.text("仅对当前设备执行一次端口扫描，线程数不会保存到设置。")
                    .text_size(11.5)
                    .text_color(pal.text_secondary);

                ui.column().gap(5).children(|ui| {
                    ui.text("端口范围")
                        .text_size(12)
                        .font_medium()
                        .text_color(pal.text_primary);
                    ui.select(&mut app.port_scan_profile, &opts).w_fill();
                });

                if is_custom {
                    ui.column().gap(5).children(|ui| {
                        ui.text("自定义端口（支持逗号和 - 范围）")
                            .text_size(12)
                            .font_medium()
                            .text_color(pal.text_primary);
                        let submitted = ui
                            .text_input(&mut app.port_scan_custom_ports)
                            .placeholder("例如: 22,80,443,8000-8080")
                            .autofocus()
                            .w_fill()
                            .submitted();
                        if submitted {
                            app.submit_port_scan_modal(waker.clone());
                        }
                    });
                }

                ui.column().gap(5).children(|ui| {
                    ui.text("并发线程数（1-1024，仅本次生效）")
                        .text_size(12)
                        .font_medium()
                        .text_color(pal.text_primary);
                    let submitted = ui
                        .text_input(&mut app.port_scan_threads)
                        .placeholder("256")
                        .w_fill()
                        .submitted();
                    if submitted {
                        app.submit_port_scan_modal(waker.clone());
                    }
                });

                ui.row().w_fill().pt(6).gap(8).justify_end().children(|ui| {
                    if ui.button("取消").outline().clicked() {
                        ui.close_dialog("port_scan_modal");
                    }
                    if ui.button("开始扫描").primary().clicked() {
                        app.submit_port_scan_modal(waker.clone());
                    }
                });
            });
        });
}

pub fn build_statusbar(app: &mut IpScanApp, ui: &mut Ui<'_>, pal: Palette) {
    let is_rescanning = !app.rescanning_ip.is_empty();
    let dot_color = if app.engine.is_running() || is_rescanning {
        pal.accent
    } else if app.all_hosts.is_empty() {
        pal.offline
    } else {
        pal.online
    };

    ui.row().w_fill().h(1).bg(pal.divider);
    ui.row()
        .w_fill()
        .h(28)
        .px(16)
        .gap(8)
        .items_center()
        .bg(pal.sidebar_bg)
        .children(|ui| {
            widgets::dot(ui, dot_color, 6.5);
            ui.text(&app.status_msg)
                .text_size(11.5)
                .text_color(pal.text_secondary)
                .truncate();
            if is_rescanning && app.progress.total_ports > 0 {
                let frac = (app.progress.scanned_ports as f64 / app.progress.total_ports as f64)
                    .clamp(0.0, 1.0);
                ui.progress(frac).w(120);
            }
            if is_rescanning {
                if ui.button("停止").small().outline().clicked() {
                    app.stop_rescan();
                }
            }
            ui.spacer();
            ui.text(format_args!(
                "并发 {} · 端口超时 {}ms · CPUI 0.4.3 纯 CPU 渲染",
                app.cfg.concurrency, app.cfg.port_timeout_ms
            ))
            .text_size(11)
            .tabular_nums(true)
            .text_color(pal.text_tertiary);
        });
}
