use eframe::egui::{self, Color32, CornerRadius, Stroke, Style, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct UiPalette {
    pub app_bg: Color32,
    pub bar_bg: Color32,
    pub bar_border: Color32,
    pub card_bg: Color32,
    pub card_bg_active: Color32,
    pub card_border: Color32,
    pub card_border_active: Color32,
    pub accent: Color32,
    pub accent_soft_bg: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub icon_color: Color32,
    pub icon_hover_bg: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub input_bg: Color32,
}

impl UiPalette {
    pub fn for_theme(is_dark: bool) -> Self {
        if is_dark {
            Self {
                app_bg: Color32::from_rgb(24, 26, 30),
                bar_bg: Color32::from_rgb(30, 33, 38),
                bar_border: Color32::from_rgb(46, 50, 58),
                card_bg: Color32::from_rgb(33, 36, 42),
                card_bg_active: Color32::from_rgb(37, 42, 51),
                card_border: Color32::from_rgb(50, 55, 64),
                card_border_active: Color32::from_rgb(66, 146, 250),
                accent: Color32::from_rgb(76, 154, 255),
                accent_soft_bg: Color32::from_rgba_unmultiplied(76, 154, 255, 36),
                text_primary: Color32::from_rgb(238, 241, 246),
                text_secondary: Color32::from_rgb(168, 176, 189),
                text_muted: Color32::from_rgb(122, 130, 144),
                icon_color: Color32::from_rgb(196, 203, 214),
                icon_hover_bg: Color32::from_rgb(48, 53, 62),
                success: Color32::from_rgb(62, 196, 128),
                warning: Color32::from_rgb(236, 168, 66),
                danger: Color32::from_rgb(234, 96, 96),
                input_bg: Color32::from_rgb(26, 29, 34),
            }
        } else {
            Self {
                app_bg: Color32::from_rgb(243, 245, 248),
                bar_bg: Color32::from_rgb(250, 251, 253),
                bar_border: Color32::from_rgb(225, 230, 237),
                card_bg: Color32::from_rgb(255, 255, 255),
                card_bg_active: Color32::from_rgb(250, 252, 255),
                card_border: Color32::from_rgb(228, 233, 240),
                card_border_active: Color32::from_rgb(28, 112, 228),
                accent: Color32::from_rgb(24, 108, 224),
                accent_soft_bg: Color32::from_rgba_unmultiplied(24, 108, 224, 24),
                text_primary: Color32::from_rgb(26, 32, 42),
                text_secondary: Color32::from_rgb(92, 102, 118),
                text_muted: Color32::from_rgb(138, 148, 164),
                icon_color: Color32::from_rgb(74, 84, 98),
                icon_hover_bg: Color32::from_rgb(233, 238, 245),
                success: Color32::from_rgb(24, 152, 92),
                warning: Color32::from_rgb(208, 128, 24),
                danger: Color32::from_rgb(212, 62, 62),
                input_bg: Color32::from_rgb(246, 248, 251),
            }
        }
    }

    /// Computes soft pill background & crisp foreground text colors for a currency badge.
    pub fn badge_colors(&self, rgb: [u8; 3], is_dark: bool) -> (Color32, Color32) {
        let [r, g, b] = rgb;
        if is_dark {
            let bg = Color32::from_rgba_unmultiplied(r, g, b, 46);
            // Lift luminance for clear contrast on dark cards
            let fg = Color32::from_rgb(
                r.saturating_add(65),
                g.saturating_add(65),
                b.saturating_add(65),
            );
            (bg, fg)
        } else {
            let bg = Color32::from_rgba_unmultiplied(r, g, b, 28);
            // Slightly deepen for crisp readability on light cards
            let fg = Color32::from_rgb(
                (r as u16 * 82 / 100) as u8,
                (g as u16 * 82 / 100) as u8,
                (b as u16 * 82 / 100) as u8,
            );
            (bg, fg)
        }
    }
}

pub fn build_style(is_dark: bool) -> Style {
    let palette = UiPalette::for_theme(is_dark);
    let mut style = Style::default();

    let mut visuals = if is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = palette.app_bg;
    visuals.window_fill = palette.card_bg;
    visuals.extreme_bg_color = palette.input_bg;
    visuals.faint_bg_color = palette.bar_bg;
    visuals.override_text_color = Some(palette.text_primary);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(8);
    visuals.window_stroke = Stroke::new(1.0, palette.card_border);

    visuals.selection.bg_fill = if is_dark {
        Color32::from_rgba_unmultiplied(66, 146, 250, 96)
    } else {
        Color32::from_rgba_unmultiplied(28, 112, 228, 52)
    };
    visuals.selection.stroke = Stroke::new(1.5, palette.accent);

    let r = CornerRadius::same(7);
    visuals.widgets.noninteractive.corner_radius = r;
    visuals.widgets.noninteractive.bg_fill = palette.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.card_border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text_primary);

    visuals.widgets.inactive.corner_radius = r;
    visuals.widgets.inactive.bg_fill = palette.input_bg;
    visuals.widgets.inactive.weak_bg_fill = palette.input_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.card_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text_primary);

    visuals.widgets.hovered.corner_radius = r;
    visuals.widgets.hovered.bg_fill = palette.icon_hover_bg;
    visuals.widgets.hovered.weak_bg_fill = palette.icon_hover_bg;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text_primary);

    visuals.widgets.active.corner_radius = r;
    visuals.widgets.active.bg_fill = palette.accent_soft_bg;
    visuals.widgets.active.weak_bg_fill = palette.accent_soft_bg;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, palette.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.text_primary);

    visuals.widgets.open.corner_radius = r;

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.window_margin = egui::Margin::same(10);

    style
}

pub fn configure_fonts_and_styles(ctx: &egui::Context, is_dark: bool) {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(bytes) = crate::win_platform::load_system_chinese_font() {
        fonts.font_data.insert(
            "win_cjk".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            family.insert(0, "win_cjk".to_owned());
        }
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            family.push("win_cjk".to_owned());
        }
    }
    ctx.set_fonts(fonts);

    ctx.set_style_of(egui::Theme::Light, build_style(false));
    ctx.set_style_of(egui::Theme::Dark, build_style(true));
    ctx.set_theme(if is_dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
}
