use crate::currencies::{
    currency_accent_rgb, currency_zh_name, search_currencies, CurrencyInfo,
};
use crate::expr;
use crate::rates::{spawn_fetch_rates, FetchOutcome};
use crate::storage::{AppConfig, DataStore, RatesCache, ThemeMode};
use crate::theme::{configure_fonts_and_styles, UiPalette};
use crate::win_platform::{detect_windows_light_theme, local_time_now};
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::viewport::WindowLevel;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Id, Key, Layout, Margin, Pos2, Rect,
    Response, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SyncStatus {
    Syncing,
    Synced,
    Offline,
}

enum RowAction {
    MoveUp(usize),
    MoveDown(usize),
    Remove(usize),
}

pub struct HuilvjiApp {
    store: DataStore,
    config: AppConfig,
    rates: RatesCache,
    is_dark: bool,

    /// Canonical amount in USD (`None` when input is explicitly cleared).
    base_usd: Option<f64>,
    /// The currency currently/most recently edited by the user.
    active_code: String,
    /// Raw text buffer for the active currency when it holds focus.
    active_input: String,
    /// Which currency row currently holds keyboard focus (`None` if unfocused).
    focused_code: Option<String>,

    /// Request focus + select-all on this currency's TextEdit (used on startup & row switch).
    pending_select_all: Option<String>,
    /// Request focus + cursor at end on this currency's TextEdit (used after Enter / Esc).
    pending_focus_end: Option<String>,

    /// Add-currency search panel state.
    show_add_panel: bool,
    search_query: String,
    focus_search_box: bool,

    /// Background exchange-rate sync channel.
    sync_status: SyncStatus,
    rx: Receiver<FetchOutcome>,
    tx: Sender<FetchOutcome>,

    /// Brief "已复制" feedback toast for a specific currency code.
    copied_toast: Option<(String, Instant)>,
}

impl HuilvjiApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        store: DataStore,
        config: AppConfig,
    ) -> Self {
        let is_dark = resolve_initial_dark_mode(config.theme);
        configure_fonts_and_styles(&cc.egui_ctx, is_dark);

        let rates = store.load_rates();
        let active_code = config.active_currency.clone();
        let active_rate = rates.rates.get(&active_code).copied().unwrap_or(1.0);
        let base_usd = if active_rate > 0.0 {
            Some(config.last_amount / active_rate)
        } else {
            Some(0.0)
        };
        let active_input = expr::format_editable(config.last_amount);

        let (tx, rx) = mpsc::channel();
        spawn_fetch_rates(tx.clone(), cc.egui_ctx.clone());

        Self {
            store,
            config,
            rates,
            is_dark,
            base_usd,
            active_code: active_code.clone(),
            active_input,
            focused_code: Some(active_code.clone()),
            pending_select_all: Some(active_code),
            pending_focus_end: None,
            show_add_panel: false,
            search_query: String::new(),
            focus_search_box: false,
            sync_status: SyncStatus::Syncing,
            rx,
            tx,
            copied_toast: None,
        }
    }

    fn rate_for(&self, code: &str) -> f64 {
        self.rates.rates.get(code).copied().unwrap_or(1.0)
    }

    fn amount_for(&self, code: &str) -> Option<f64> {
        let usd = self.base_usd?;
        let r = self.rate_for(code);
        Some(usd * r)
    }

    fn to_usd(&self, code: &str, amount: f64) -> Option<f64> {
        let r = self.rate_for(code);
        if r > 0.0 && amount.is_finite() {
            Some(amount / r)
        } else {
            None
        }
    }

    fn input_id(code: &str) -> Id {
        Id::new(("huilvji_amount_input", code))
    }

    fn poll_rate_updates(&mut self) {
        while let Ok(outcome) = self.rx.try_recv() {
            match outcome {
                FetchOutcome::Success(new_cache) => {
                    // Preserve the user's current active currency value when rates refresh
                    let current_active_val = if self.focused_code.as_deref()
                        == Some(self.active_code.as_str())
                    {
                        expr::eval_expr(&self.active_input)
                    } else {
                        self.amount_for(&self.active_code)
                    };

                    // Keep fallback entries for any currency missing from the remote response
                    let mut merged = self.rates.rates.clone();
                    for (k, v) in new_cache.rates {
                        merged.insert(k, v);
                    }
                    merged.insert("USD".to_owned(), 1.0);

                    self.rates = RatesCache {
                        rates: merged,
                        updated_date: new_cache.updated_date,
                        updated_time: new_cache.updated_time,
                        updated_month_day_time: new_cache.updated_month_day_time,
                        source: new_cache.source,
                    };

                    if let Some(val) = current_active_val {
                        self.base_usd = self.to_usd(&self.active_code, val);
                    }

                    self.store.save_rates(&self.rates);
                    self.sync_status = SyncStatus::Synced;
                }
                FetchOutcome::Failed => {
                    self.sync_status = SyncStatus::Offline;
                }
            }
        }
    }

    fn trigger_manual_refresh(&mut self, ctx: &egui::Context) {
        if self.sync_status == SyncStatus::Syncing {
            return;
        }
        self.sync_status = SyncStatus::Syncing;
        spawn_fetch_rates(self.tx.clone(), ctx.clone());
    }

    fn toggle_always_on_top(&mut self, ctx: &egui::Context) {
        self.config.always_on_top = !self.config.always_on_top;
        let level = if self.config.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
        self.store.save_config(&self.config);
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.is_dark = !self.is_dark;
        self.config.theme = if self.is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        ctx.set_theme(if self.is_dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        self.store.save_config(&self.config);
    }

    fn handle_global_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.show_add_panel {
                self.show_add_panel = false;
                self.search_query.clear();
                self.focused_code = Some(self.active_code.clone());
                self.pending_focus_end = Some(self.active_code.clone());
            } else {
                // Esc clears current amount and keeps active currency focused for immediate typing
                self.active_input.clear();
                self.base_usd = None;
                self.config.last_amount = 0.0;
                self.focused_code = Some(self.active_code.clone());
                self.pending_focus_end = Some(self.active_code.clone());
                let id = Self::input_id(&self.active_code);
                ctx.memory_mut(|m| m.request_focus(id));
            }
        }
    }

    fn track_window_geometry(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            let vp = i.viewport();
            if let Some(outer) = vp.outer_rect {
                let p = outer.min;
                if p.x.is_finite()
                    && p.y.is_finite()
                    && p.x > -4000.0
                    && p.y > -4000.0
                    && p.x < 10000.0
                    && p.y < 10000.0
                {
                    self.config.window_pos = Some([p.x, p.y]);
                }
            }
            if let Some(inner) = vp.inner_rect {
                let sz = inner.size();
                if sz.x >= 300.0 && sz.y >= 340.0 && sz.x <= 1200.0 && sz.y <= 1600.0 {
                    self.config.window_size = Some([sz.x, sz.y]);
                }
            }
        });
    }

    fn render_top_bar(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        egui::TopBottomPanel::top("huilvji_top_bar")
            .exact_height(42.0)
            .frame(
                Frame::new()
                    .fill(palette.bar_bg)
                    .inner_margin(Margin::symmetric(12, 6))
                    .stroke(Stroke::new(1.0, palette.bar_border)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // App title on the left
                    ui.label(
                        RichText::new("汇率计")
                            .size(16.0)
                            .strong()
                            .color(palette.text_primary),
                    );

                    // Compact vector icon buttons on the right
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;

                        // 1. Light/Dark theme toggle
                        let theme_tip = if self.is_dark {
                            "切换浅色主题"
                        } else {
                            "切换深色主题"
                        };
                        let is_dark_now = self.is_dark;
                        if toolbar_icon_button(ui, palette, false, theme_tip, |p, r, c| {
                            draw_theme_icon(p, r, c, is_dark_now);
                        })
                        .clicked()
                        {
                            self.toggle_theme(ctx);
                        }

                        // 2. Add currency (+)
                        let add_active = self.show_add_panel;
                        let add_tip = if add_active { "返回换算列表" } else { "添加货币" };
                        if toolbar_icon_button(ui, palette, add_active, add_tip, draw_plus_icon)
                            .clicked()
                        {
                            self.show_add_panel = !self.show_add_panel;
                            if self.show_add_panel {
                                self.search_query.clear();
                                self.focus_search_box = true;
                            } else {
                                self.focused_code = Some(self.active_code.clone());
                                self.pending_focus_end = Some(self.active_code.clone());
                            }
                        }

                        // 3. Manual refresh rates
                        let syncing = self.sync_status == SyncStatus::Syncing;
                        let refresh_tip = if syncing {
                            "正在同步汇率..."
                        } else {
                            "刷新汇率"
                        };
                        if toolbar_icon_button(
                            ui,
                            palette,
                            syncing,
                            refresh_tip,
                            draw_refresh_icon,
                        )
                        .clicked()
                        {
                            self.trigger_manual_refresh(ctx);
                        }

                        // 4. Pin / Always on top toggle
                        let pinned = self.config.always_on_top;
                        let pin_tip = if pinned { "取消窗口置顶" } else { "窗口置顶" };
                        if toolbar_icon_button(ui, palette, pinned, pin_tip, |p, r, c| {
                            draw_pin_icon(p, r, c, pinned);
                        })
                        .clicked()
                        {
                            self.toggle_always_on_top(ctx);
                        }
                    });
                });
            });
    }

    fn render_status_bar(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        egui::TopBottomPanel::bottom("huilvji_status_bar")
            .exact_height(26.0)
            .frame(
                Frame::new()
                    .fill(palette.bar_bg)
                    .inner_margin(Margin::symmetric(12, 4))
                    .stroke(Stroke::new(1.0, palette.bar_border)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (dot_color, text) = self.status_indicator(palette);

                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter()
                        .circle_filled(dot_rect.center(), 3.2, dot_color);

                    ui.label(RichText::new(text).size(11.5).color(palette.text_muted));

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("Esc 清空 · 支持 +-*/")
                                .size(11.0)
                                .color(palette.text_muted),
                        );
                    });
                });
            });
    }

    fn status_indicator(&self, palette: &UiPalette) -> (Color32, String) {
        match self.sync_status {
            SyncStatus::Syncing => (palette.accent, "同步中...".to_owned()),
            SyncStatus::Synced => {
                let today = local_time_now().date_key();
                let ts = if self.rates.updated_date == today && !self.rates.updated_time.is_empty()
                {
                    self.rates.updated_time.clone()
                } else if !self.rates.updated_month_day_time.is_empty() {
                    self.rates.updated_month_day_time.clone()
                } else {
                    "刚刚".to_owned()
                };
                (palette.success, format!("已同步 {}", ts))
            }
            SyncStatus::Offline => {
                if self.rates.has_live_sync() {
                    (
                        palette.warning,
                        format!("离线缓存 {}", self.rates.updated_month_day_time),
                    )
                } else {
                    (palette.warning, "离线模式 (内置基准汇率)".to_owned())
                }
            }
        }
    }

    fn render_currency_list(&mut self, ctx: &egui::Context, ui: &mut Ui, palette: &UiPalette) {
        // Expire copy toast smoothly
        if let Some((_, ts)) = &self.copied_toast {
            let elapsed = ts.elapsed();
            if elapsed >= Duration::from_millis(1400) {
                self.copied_toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(150));
            }
        }

        let currencies_snapshot = self.config.currencies.clone();
        let total = currencies_snapshot.len();
        let mut pending_action: Option<RowAction> = None;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;

                for (idx, code) in currencies_snapshot.iter().enumerate() {
                    if let Some(act) = self.render_currency_card(ctx, ui, palette, code, idx, total)
                    {
                        pending_action = Some(act);
                    }
                }
            });

        if let Some(action) = pending_action {
            self.apply_row_action(action);
        }
    }

    fn render_currency_card(
        &mut self,
        ctx: &egui::Context,
        ui: &mut Ui,
        palette: &UiPalette,
        code: &str,
        idx: usize,
        total: usize,
    ) -> Option<RowAction> {
        let mut action: Option<RowAction> = None;
        let is_focused_row = self.focused_code.as_deref() == Some(code);
        let is_active_row = self.active_code == code;
        let input_id = Self::input_id(code);

        let card_bg = if is_focused_row {
            palette.card_bg_active
        } else {
            palette.card_bg
        };
        let border_stroke = if is_focused_row {
            Stroke::new(1.5, palette.card_border_active)
        } else {
            Stroke::new(1.0, palette.card_border)
        };

        Frame::new()
            .fill(card_bg)
            .stroke(border_stroke)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(11, 9))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // Top row: left currency badge + name, right large amount input
                ui.horizontal(|ui| {
                    // Left identity column
                    ui.vertical(|ui| {
                        ui.set_min_width(96.0);
                        ui.set_max_width(104.0);
                        ui.spacing_mut().item_spacing.y = 3.0;

                        let (badge_bg, badge_fg) =
                            palette.badge_colors(currency_accent_rgb(code), self.is_dark);

                        Frame::new()
                            .fill(badge_bg)
                            .corner_radius(CornerRadius::same(5))
                            .inner_margin(Margin::symmetric(7, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(code)
                                        .size(12.5)
                                        .strong()
                                        .color(badge_fg),
                                );
                            });

                        ui.add(
                            egui::Label::new(
                                RichText::new(currency_zh_name(code))
                                    .size(12.0)
                                    .color(palette.text_secondary),
                            )
                            .truncate(),
                        );
                    });

                    // Right large right-aligned amount input
                    let input_width = (ui.available_width()).max(110.0);

                    // Bind directly to `active_input` while this row is actively being edited;
                    // otherwise show a cleanly formatted display string with thousand separators.
                    let mut display_buf = if is_focused_row {
                        String::new()
                    } else {
                        match self.amount_for(code) {
                            Some(val) => expr::format_display(val),
                            None => String::new(),
                        }
                    };

                    let text_ref: &mut String = if is_focused_row {
                        &mut self.active_input
                    } else {
                        &mut display_buf
                    };

                    #[allow(deprecated)]
                    let mut output = TextEdit::singleline(text_ref)
                        .id(input_id)
                        .frame(false)
                        .desired_width(input_width)
                        .font(FontId::proportional(22.0))
                        .horizontal_align(Align::RIGHT)
                        .hint_text(
                            RichText::new("0.00")
                                .size(22.0)
                                .color(palette.text_muted),
                        )
                        .show(ui);

                    // Handle startup / explicit select-all focus request
                    if self.pending_select_all.as_deref() == Some(code) {
                        output.response.request_focus();
                        let char_len = self.active_input.chars().count();
                        output.state.cursor.set_char_range(Some(CCursorRange::two(
                            CCursor::new(0),
                            CCursor::new(char_len),
                        )));
                        output.state.store(ctx, input_id);
                        if output.response.has_focus() {
                            self.pending_select_all = None;
                        } else {
                            ctx.request_repaint();
                        }
                    } else if self.pending_focus_end.as_deref() == Some(code) {
                        output.response.request_focus();
                        let char_len = self.active_input.chars().count();
                        output
                            .state
                            .cursor
                            .set_char_range(Some(CCursorRange::one(CCursor::new(char_len))));
                        output.state.store(ctx, input_id);
                        if output.response.has_focus() {
                            self.pending_focus_end = None;
                        } else {
                            ctx.request_repaint();
                        }
                    }

                    // User clicked into a different currency row
                    if output.response.gained_focus() && !is_focused_row {
                        let editable = match self.amount_for(code) {
                            Some(val) => expr::format_editable(val),
                            None => String::new(),
                        };
                        self.active_code = code.to_owned();
                        self.config.active_currency = code.to_owned();
                        self.active_input = editable;
                        self.focused_code = Some(code.to_owned());
                        self.pending_select_all = Some(code.to_owned());
                        ctx.request_repaint();
                    }

                    // User is editing the currently focused row
                    if is_focused_row {
                        if output.response.changed() {
                            if self.active_input.trim().is_empty() {
                                self.base_usd = None;
                                self.config.last_amount = 0.0;
                            } else if let Some(val) = expr::eval_expr(&self.active_input) {
                                self.base_usd = self.to_usd(code, val);
                                self.config.last_amount = val;
                                self.config.active_currency = code.to_owned();
                            }
                        }

                        // Press Enter: evaluate expression in-place into clean pure number
                        let enter_pressed = (output.response.has_focus()
                            || output.response.lost_focus())
                            && ctx.input(|i| i.key_pressed(Key::Enter));

                        if enter_pressed {
                            if let Some(val) = expr::eval_expr(&self.active_input) {
                                self.base_usd = self.to_usd(code, val);
                                self.config.last_amount = val;
                                self.active_input = expr::format_editable(val);
                            }
                            self.pending_focus_end = Some(code.to_owned());
                            output.response.request_focus();
                        } else if output.response.lost_focus()
                            && self.focused_code.as_deref() == Some(code)
                            && self.pending_focus_end.is_none()
                            && self.pending_select_all.is_none()
                        {
                            // Lost focus normally -> switch back to formatted display with commas
                            if let Some(val) = expr::eval_expr(&self.active_input) {
                                self.base_usd = self.to_usd(code, val);
                                self.config.last_amount = val;
                            }
                            self.focused_code = None;
                        }
                    }
                });

                ui.add_space(4.0);

                // Bottom utility strip: left unit rate / expression preview, right lightweight actions
                ui.horizontal(|ui| {
                    // Left hint: either live arithmetic preview `= 59.70` or unit cross-rate
                    let hint_text = if is_focused_row && expr::is_compound_expression(&self.active_input)
                    {
                        match expr::eval_expr(&self.active_input) {
                            Some(v) => format!("= {}", expr::format_display(v)),
                            None => "输入算式中...".to_owned(),
                        }
                    } else if !is_active_row {
                        let active_r = self.rate_for(&self.active_code);
                        let this_r = self.rate_for(code);
                        if active_r > 0.0 {
                            let cross = this_r / active_r;
                            format!(
                                "1 {} = {} {}",
                                self.active_code,
                                expr::format_unit_rate(cross),
                                code
                            )
                        } else {
                            String::new()
                        }
                    } else {
                        "当前基准".to_owned()
                    };

                    let hint_color = if is_focused_row
                        && expr::is_compound_expression(&self.active_input)
                    {
                        palette.accent
                    } else {
                        palette.text_muted
                    };

                    ui.label(RichText::new(hint_text).size(11.0).color(hint_color));

                    // Right micro-actions: Remove, Down, Up, Copy
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;

                        if total > 1
                            && mini_icon_button(ui, palette, "移除该币种", true, draw_close_icon)
                                .clicked()
                        {
                            action = Some(RowAction::Remove(idx));
                        }

                        if idx + 1 < total
                            && mini_icon_button(ui, palette, "下移", false, draw_down_icon)
                                .clicked()
                        {
                            action = Some(RowAction::MoveDown(idx));
                        }

                        if idx > 0
                            && mini_icon_button(ui, palette, "上移", false, draw_up_icon).clicked()
                        {
                            action = Some(RowAction::MoveUp(idx));
                        }

                        let just_copied = self
                            .copied_toast
                            .as_ref()
                            .is_some_and(|(c, _)| c == code);

                        if just_copied {
                            ui.label(
                                RichText::new("已复制")
                                    .size(11.0)
                                    .strong()
                                    .color(palette.success),
                            );
                        } else if mini_icon_button(
                            ui,
                            palette,
                            "复制纯数字结果",
                            false,
                            draw_copy_icon,
                        )
                        .clicked()
                        {
                            let val = if is_focused_row {
                                expr::eval_expr(&self.active_input)
                                    .or_else(|| self.amount_for(code))
                                    .unwrap_or(0.0)
                            } else {
                                self.amount_for(code).unwrap_or(0.0)
                            };
                            ctx.copy_text(expr::format_copyable(val));
                            self.copied_toast = Some((code.to_owned(), Instant::now()));
                        }
                    });
                });
            });

        action
    }

    fn apply_row_action(&mut self, action: RowAction) {
        match action {
            RowAction::MoveUp(idx) => {
                if idx > 0 && idx < self.config.currencies.len() {
                    self.config.currencies.swap(idx, idx - 1);
                    self.store.save_config(&self.config);
                }
            }
            RowAction::MoveDown(idx) => {
                if idx + 1 < self.config.currencies.len() {
                    self.config.currencies.swap(idx, idx + 1);
                    self.store.save_config(&self.config);
                }
            }
            RowAction::Remove(idx) => {
                if self.config.currencies.len() > 1 && idx < self.config.currencies.len() {
                    let removed = self.config.currencies.remove(idx);
                    if self.active_code == removed {
                        self.active_code = self.config.currencies[0].clone();
                        self.config.active_currency = self.active_code.clone();
                        if let Some(val) = self.amount_for(&self.active_code) {
                            self.active_input = expr::format_editable(val);
                            self.config.last_amount = val;
                        } else {
                            self.active_input.clear();
                        }
                    }
                    if self.focused_code.as_deref() == Some(removed.as_str()) {
                        self.focused_code = None;
                    }
                    self.store.save_config(&self.config);
                }
            }
        }
    }

    fn render_add_currency_panel(&mut self, ui: &mut Ui, palette: &UiPalette) {
        // Header row
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("添加货币")
                    .size(14.5)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let close_btn = egui::Button::new(
                    RichText::new("返回")
                        .size(12.0)
                        .color(palette.text_secondary),
                )
                .fill(palette.icon_hover_bg)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(6));
                if ui.add(close_btn).clicked() {
                    self.show_add_panel = false;
                    self.search_query.clear();
                    self.focused_code = Some(self.active_code.clone());
                    self.pending_focus_end = Some(self.active_code.clone());
                }
            });
        });

        ui.add_space(6.0);

        // Search input box
        Frame::new()
            .fill(palette.card_bg)
            .stroke(Stroke::new(1.2, palette.accent))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                let resp = ui.add(
                    TextEdit::singleline(&mut self.search_query)
                        .frame(false)
                        .desired_width(ui.available_width())
                        .font(FontId::proportional(13.5))
                        .hint_text(
                            RichText::new("输入中文或代码筛选，如 里拉 / TRY / 日元")
                                .size(12.5)
                                .color(palette.text_muted),
                        ),
                );
                if self.focus_search_box {
                    resp.request_focus();
                    self.focus_search_box = false;
                }
            });

        ui.add_space(8.0);

        let matches: Vec<&'static CurrencyInfo> = search_currencies(&self.search_query);
        let mut selected_to_add: Option<String> = None;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if matches.is_empty() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("未找到匹配的货币")
                                .size(13.0)
                                .color(palette.text_muted),
                        );
                    });
                    return;
                }

                ui.spacing_mut().item_spacing.y = 5.0;

                for info in matches {
                    let already_added = self
                        .config
                        .currencies
                        .iter()
                        .any(|c| c.eq_ignore_ascii_case(info.code));

                    let row_frame = Frame::new()
                        .fill(palette.card_bg)
                        .stroke(Stroke::new(1.0, palette.card_border))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 7));

                    let inner_resp = row_frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (badge_bg, badge_fg) =
                                palette.badge_colors(info.accent_rgb, self.is_dark);

                            Frame::new()
                                .fill(badge_bg)
                                .corner_radius(CornerRadius::same(5))
                                .inner_margin(Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(info.code)
                                            .size(12.0)
                                            .strong()
                                            .color(badge_fg),
                                    );
                                });

                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(
                                    RichText::new(info.zh_name)
                                        .size(13.0)
                                        .color(palette.text_primary),
                                );
                                ui.label(
                                    RichText::new(info.en_name)
                                        .size(10.5)
                                        .color(palette.text_muted),
                                );
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if already_added {
                                    ui.label(
                                        RichText::new("已添加")
                                            .size(11.5)
                                            .color(palette.text_muted),
                                    );
                                } else {
                                    let add_btn = egui::Button::new(
                                        RichText::new("+ 添加")
                                            .size(11.5)
                                            .strong()
                                            .color(palette.accent),
                                    )
                                    .fill(palette.accent_soft_bg)
                                    .stroke(Stroke::NONE)
                                    .corner_radius(CornerRadius::same(5));
                                    if ui.add(add_btn).clicked() {
                                        selected_to_add = Some(info.code.to_owned());
                                    }
                                }
                            });
                        });
                    });

                    // Allow clicking anywhere on an unadded card row to add it quickly
                    if !already_added {
                        let click_resp = ui.interact(
                            inner_resp.response.rect,
                            Id::new(("add_currency_row", info.code)),
                            Sense::click(),
                        );
                        if click_resp.hovered() {
                            ui.painter().rect_stroke(
                                inner_resp.response.rect,
                                CornerRadius::same(8),
                                Stroke::new(1.2, palette.accent),
                                StrokeKind::Inside,
                            );
                        }
                        if click_resp.clicked() {
                            selected_to_add = Some(info.code.to_owned());
                        }
                    }
                }
            });

        if let Some(code) = selected_to_add {
            if !self.config.currencies.contains(&code) {
                self.config.currencies.push(code);
                self.store.save_config(&self.config);
            }
            self.show_add_panel = false;
            self.search_query.clear();
            self.focused_code = Some(self.active_code.clone());
            self.pending_focus_end = Some(self.active_code.clone());
        }
    }
}

impl eframe::App for HuilvjiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_rate_updates();
        self.track_window_geometry(ctx);
        self.handle_global_shortcuts(ctx);

        let palette = UiPalette::for_theme(self.is_dark);

        self.render_top_bar(ctx, &palette);
        self.render_status_bar(ctx, &palette);

        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(palette.app_bg)
                    .inner_margin(Margin::symmetric(11, 10)),
            )
            .show(ctx, |ui| {
                if self.show_add_panel {
                    self.render_add_currency_panel(ui, &palette);
                } else {
                    self.render_currency_list(ctx, ui, &palette);
                }
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.store.save_config(&self.config);
    }
}

fn resolve_initial_dark_mode(mode: ThemeMode) -> bool {
    match mode {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => !detect_windows_light_theme().unwrap_or(true),
    }
}

// ---------------------------------------------------------------------------
// Crisp painter-drawn Fluent micro-icons (zero missing-glyph boxes on Win10)
// ---------------------------------------------------------------------------

fn toolbar_icon_button(
    ui: &mut Ui,
    palette: &UiPalette,
    active: bool,
    tooltip: &str,
    draw_fn: impl FnOnce(&egui::Painter, Rect, Color32),
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if active {
            palette.accent_soft_bg
        } else if resp.hovered() {
            palette.icon_hover_bg
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
        }
        let fg = if active {
            palette.accent
        } else if resp.hovered() {
            palette.text_primary
        } else {
            palette.icon_color
        };
        draw_fn(ui.painter(), rect, fg);
    }
    resp.on_hover_text(tooltip)
}

fn mini_icon_button(
    ui: &mut Ui,
    palette: &UiPalette,
    tooltip: &str,
    danger_on_hover: bool,
    draw_fn: impl FnOnce(&egui::Painter, Rect, Color32),
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(4), palette.icon_hover_bg);
        }
        let fg = if resp.hovered() {
            if danger_on_hover {
                palette.danger
            } else {
                palette.text_primary
            }
        } else {
            palette.text_muted
        };
        draw_fn(ui.painter(), rect, fg);
    }
    resp.on_hover_text(tooltip)
}

fn draw_pin_icon(p: &egui::Painter, r: Rect, color: Color32, filled: bool) {
    let c = r.center();
    let s = Stroke::new(1.5, color);
    // Pin head bar
    p.line_segment([Pos2::new(c.x - 4.0, c.y - 5.5), Pos2::new(c.x + 4.0, c.y - 5.5)], s);
    // Pin body
    let body = Rect::from_min_max(
        Pos2::new(c.x - 3.0, c.y - 5.0),
        Pos2::new(c.x + 3.0, c.y + 0.5),
    );
    if filled {
        p.rect_filled(body, CornerRadius::same(1), color);
    } else {
        p.rect_stroke(body, CornerRadius::same(1), s, StrokeKind::Inside);
    }
    // Collar + needle
    p.line_segment([Pos2::new(c.x - 5.0, c.y + 1.0), Pos2::new(c.x + 5.0, c.y + 1.0)], s);
    p.line_segment([Pos2::new(c.x, c.y + 1.0), Pos2::new(c.x, c.y + 6.0)], s);
}

fn draw_refresh_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let c = r.center();
    let rad = 5.4f32;
    let s = Stroke::new(1.5, color);
    // Draw ~285-degree arc using short line segments
    let steps = 16;
    let start_deg = -45.0f32;
    let sweep_deg = 285.0f32;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let ang = (start_deg + sweep_deg * (i as f32 / steps as f32)).to_radians();
        pts.push(Pos2::new(c.x + rad * ang.cos(), c.y + rad * ang.sin()));
    }
    p.add(egui::Shape::line(pts, s));
    // Arrowhead at top-right of arc
    let tip = Pos2::new(c.x + rad * (-45.0f32).to_radians().cos(), c.y + rad * (-45.0f32).to_radians().sin());
    p.line_segment([tip, Pos2::new(tip.x - 3.6, tip.y - 0.5)], s);
    p.line_segment([tip, Pos2::new(tip.x - 0.5, tip.y - 3.6)], s);
}

fn draw_plus_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let c = r.center();
    let s = Stroke::new(1.7, color);
    p.line_segment([Pos2::new(c.x - 5.5, c.y), Pos2::new(c.x + 5.5, c.y)], s);
    p.line_segment([Pos2::new(c.x, c.y - 5.5), Pos2::new(c.x, c.y + 5.5)], s);
}

fn draw_theme_icon(p: &egui::Painter, r: Rect, color: Color32, is_dark: bool) {
    let c = r.center();
    let s = Stroke::new(1.5, color);
    if is_dark {
        // Sun icon (to switch to light mode)
        p.circle_stroke(c, 3.3, s);
        for i in 0..8 {
            let ang = (i as f32 * 45.0).to_radians();
            let p1 = Pos2::new(c.x + 5.2 * ang.cos(), c.y + 5.2 * ang.sin());
            let p2 = Pos2::new(c.x + 6.9 * ang.cos(), c.y + 6.9 * ang.sin());
            p.line_segment([p1, p2], Stroke::new(1.3, color));
        }
    } else {
        // Crescent moon icon (to switch to dark mode)
        let steps = 16;
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let ang = (-60.0 + 250.0 * (i as f32 / steps as f32)).to_radians();
            pts.push(Pos2::new(c.x + 5.5 * ang.cos(), c.y + 5.5 * ang.sin()));
        }
        p.add(egui::Shape::line(pts, s));
        let mut inner = Vec::with_capacity(11);
        for i in 0..=10 {
            let ang = (190.0 - 150.0 * (i as f32 / 10.0)).to_radians();
            inner.push(Pos2::new(
                c.x + 2.2 + 4.0 * ang.cos(),
                c.y - 1.6 + 4.0 * ang.sin(),
            ));
        }
        p.add(egui::Shape::line(inner, s));
    }
}

fn draw_copy_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let c = r.center();
    let s = Stroke::new(1.3, color);
    let front = Rect::from_min_max(
        Pos2::new(c.x - 2.0, c.y - 2.5),
        Pos2::new(c.x + 4.5, c.y + 5.0),
    );
    p.rect_stroke(front, CornerRadius::same(1), s, StrokeKind::Inside);
    // Back sheet top + left edges
    p.line_segment([Pos2::new(c.x - 4.5, c.y - 5.0), Pos2::new(c.x + 1.5, c.y - 5.0)], s);
    p.line_segment([Pos2::new(c.x - 4.5, c.y - 5.0), Pos2::new(c.x - 4.5, c.y + 2.0)], s);
}

fn draw_up_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let c = r.center();
    let s = Stroke::new(1.4, color);
    p.line_segment([Pos2::new(c.x - 3.8, c.y + 1.8), Pos2::new(c.x, c.y - 2.2)], s);
    p.line_segment([Pos2::new(c.x, c.y - 2.2), Pos2::new(c.x + 3.8, c.y + 1.8)], s);
}

fn draw_down_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let c = r.center();
    let s = Stroke::new(1.4, color);
    p.line_segment([Pos2::new(c.x - 3.8, c.y - 1.8), Pos2::new(c.x, c.y + 2.2)], s);
    p.line_segment([Pos2::new(c.x, c.y + 2.2), Pos2::new(c.x + 3.8, c.y - 1.8)], s);
}

fn draw_close_icon(p: &egui::Painter, r: Rect, color: Color32) {
    let c = r.center();
    let s = Stroke::new(1.4, color);
    p.line_segment([Pos2::new(c.x - 3.5, c.y - 3.5), Pos2::new(c.x + 3.5, c.y + 3.5)], s);
    p.line_segment([Pos2::new(c.x + 3.5, c.y - 3.5), Pos2::new(c.x - 3.5, c.y + 3.5)], s);
}
