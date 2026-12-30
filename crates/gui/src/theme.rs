//! Central design-token system. Every color, spacing, and type choice in the
//! GUI comes from here — hardcoded hexes outside this module are a defect.
//! Tokens follow an HCI brief: 4pt spacing grid, cool-neutral 5-layer dark
//! elevation, WCAG-checked contrast. Syntax colors come from
//! `egui_code_editor::ColorTheme` (AYU_DARK for dark, GITHUB_LIGHT for light)
//! — not redefined here.
use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, TextStyle};

// ── Palette (F13) — the role colours every token below aliases ──────────────
// A [`Palette`] is the single source of truth for one theme. The named `pub
// const`s further down are thin aliases of [`DARK`], so every existing caller
// keeps working byte-for-byte; [`apply_theme`] swaps in [`LIGHT`] at runtime.
//
// Contrast (WCAG 2.1 relative luminance over sRGB, computed in
// `palette::tests`): LIGHT targets AAA body text (>= 7:1) for primary and
// secondary text on the surface, AA (>= 4.5:1) for muted text, and AAA for
// the accent as link text on the background. DARK is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// App background behind panels.
    pub background: Color32,
    /// Primary elevated surface (panel fill); the elevation E1 layer.
    pub surface: Color32,
    /// Slightly darker than `surface` (toolbar strips, faint fills): E0.
    pub surface_e0: Color32,
    /// One step up from `surface` (insets, extreme bg): E2.
    pub surface_e2: Color32,
    /// Topmost layer (windows, open menus): E3.
    pub surface_e3: Color32,
    /// Hovered rows / widgets.
    pub surface_hover: Color32,
    /// Selected rows / ranges.
    pub surface_selected: Color32,
    /// Hairline borders (subtle).
    pub border: Color32,
    /// Stronger separators (window/menu outlines, hover strokes).
    pub border_strong: Color32,
    /// Primary body text.
    pub text: Color32,
    /// Secondary text (labels, captions).
    pub text_secondary: Color32,
    /// Muted text (section headers, hints).
    pub text_muted: Color32,
    /// Disabled text.
    pub text_disabled: Color32,
    /// Interactive accent (links, selection, focus).
    pub accent: Color32,
    /// Pressed / active accent.
    pub accent_pressed: Color32,
    /// Semantic: success.
    pub success: Color32,
    /// Semantic: warning.
    pub warning: Color32,
    /// Semantic: danger / error.
    pub danger: Color32,
    /// Semantic: informational.
    pub info: Color32,
    /// Receded neutral for dimmed graph chrome.
    pub dim: Color32,
}

/// The existing dark look, verbatim — the source of truth for the aliases
/// below. Changing any value here changes the dark theme everywhere.
pub const DARK: Palette = Palette {
    background: Color32::from_rgb(0x0F, 0x11, 0x15),
    surface: Color32::from_rgb(0x18, 0x1B, 0x21),
    surface_e0: Color32::from_rgb(0x14, 0x16, 0x1B),
    surface_e2: Color32::from_rgb(0x1D, 0x21, 0x28),
    surface_e3: Color32::from_rgb(0x23, 0x28, 0x30),
    surface_hover: Color32::from_rgb(0x2A, 0x30, 0x3A),
    surface_selected: Color32::from_rgb(0x1E, 0x3A, 0x5F),
    border: Color32::from_rgb(0x26, 0x2B, 0x33),
    border_strong: Color32::from_rgb(0x34, 0x3B, 0x47),
    text: Color32::from_rgb(0xE6, 0xE9, 0xEF),
    text_secondary: Color32::from_rgb(0xA8, 0xB0, 0xBD),
    text_muted: Color32::from_rgb(0x8A, 0x93, 0xA3),
    text_disabled: Color32::from_rgb(0x5A, 0x62, 0x70),
    accent: Color32::from_rgb(0x4C, 0x8D, 0xFF),
    accent_pressed: Color32::from_rgb(0x3A, 0x76, 0xDB),
    success: Color32::from_rgb(0x3F, 0xB9, 0x50),
    warning: Color32::from_rgb(0xE3, 0xB3, 0x41),
    danger: Color32::from_rgb(0xF8, 0x51, 0x49),
    info: Color32::from_rgb(0x58, 0xA6, 0xFF),
    dim: Color32::from_rgb(90, 95, 105),
};

/// The light look (F13). Inverted surfaces, darkened accent/semantics so text
/// stays legible on white; the ratios are asserted in the module tests.
pub const LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    surface: Color32::from_rgb(0xF5, 0xF6, 0xF8),
    surface_e0: Color32::from_rgb(0xFB, 0xFB, 0xFC),
    surface_e2: Color32::from_rgb(0xEC, 0xEE, 0xF2),
    surface_e3: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    surface_hover: Color32::from_rgb(0xE3, 0xE7, 0xEE),
    surface_selected: Color32::from_rgb(0xD6, 0xE4, 0xFF),
    border: Color32::from_rgb(0xD6, 0xDA, 0xE0),
    border_strong: Color32::from_rgb(0xB4, 0xBA, 0xC4),
    text: Color32::from_rgb(0x1A, 0x1D, 0x23),
    text_secondary: Color32::from_rgb(0x4A, 0x51, 0x5C),
    text_muted: Color32::from_rgb(0x5B, 0x64, 0x72),
    text_disabled: Color32::from_rgb(0x9A, 0xA1, 0xAC),
    accent: Color32::from_rgb(0x0D, 0x4A, 0xBF),
    accent_pressed: Color32::from_rgb(0x0A, 0x3A, 0x99),
    success: Color32::from_rgb(0x1E, 0x7A, 0x34),
    warning: Color32::from_rgb(0x8A, 0x61, 0x00),
    danger: Color32::from_rgb(0xB3, 0x26, 0x1E),
    info: Color32::from_rgb(0x0B, 0x5F, 0xA5),
    dim: Color32::from_rgb(0x6B, 0x72, 0x80),
};

/// Which palette [`apply_theme`] installs. Defaults to `Dark` so an app that
/// never asks for a mode keeps today's look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ThemeMode {
    /// The original dark theme (default).
    #[default]
    Dark,
    /// The light theme (F13). Wired to the toolbar/palette theme toggle; the
    /// runtime token accessors repaint every surface when it is installed.
    Light,
}

impl ThemeMode {
    /// The palette this mode drives.
    pub fn palette(self) -> &'static Palette {
        match self {
            ThemeMode::Dark => &DARK,
            ThemeMode::Light => &LIGHT,
        }
    }
}

/// U1 display polish: how tightly the shell packs its rows. Comfortable is the
/// default (today's metrics); Compact scales spacing and row heights down so
/// more of the codebase fits on one screen. Persisted in [`crate::app::Session`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

thread_local! {
    static REDUCE_MOTION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static DENSITY: std::cell::Cell<Density> =
        const { std::cell::Cell::new(Density::Comfortable) };
}

pub fn set_reduced_motion(value: bool) {
    REDUCE_MOTION.with(|r| r.set(value));
}
pub fn reduced_motion() -> bool {
    REDUCE_MOTION.with(|r| r.get())
}

/// Install the spacing density for this thread.
pub fn set_density(density: Density) {
    DENSITY.with(|d| d.set(density));
}

/// The spacing density currently installed on this thread.
pub fn active_density() -> Density {
    DENSITY.with(|d| d.get())
}

/// Multiplier applied to spacing and row metrics.
fn density_scale() -> f32 {
    match active_density() {
        Density::Comfortable => 1.0,
        Density::Compact => 0.8,
    }
}

// ── Active palette (runtime) ────────────────────────────────────────────────
// The tokens below are *functions*, not `const`s: they read the palette the
// app last installed, so toggling the theme actually repaints every surface,
// border, and text colour. The active mode is thread-local because egui
// renders on one thread (and so parallel tests never race on global state).
thread_local! {
    static ACTIVE: std::cell::Cell<ThemeMode> =
        const { std::cell::Cell::new(ThemeMode::Dark) };
}

/// The palette installed on this thread.
fn active() -> &'static Palette {
    ACTIVE.with(|m| m.get().palette())
}

/// Install `mode` for this thread. [`apply_theme`] calls this before styling.
pub fn set_active(mode: ThemeMode) {
    ACTIVE.with(|m| m.set(mode));
}

/// The mode currently installed on this thread.
pub fn active_mode() -> ThemeMode {
    ACTIVE.with(|m| m.get())
}

// ── Elevation (light/dark: higher elevation = a step away from the base) ────
pub fn bg_base() -> Color32 {
    active().background
}
pub fn surface_e0() -> Color32 {
    active().surface_e0
}
pub fn surface_e1() -> Color32 {
    active().surface
}
pub fn surface_e2() -> Color32 {
    active().surface_e2
}
pub fn surface_e3() -> Color32 {
    active().surface_e3
}
pub fn surface_hover() -> Color32 {
    active().surface_hover
}
pub fn surface_selected() -> Color32 {
    active().surface_selected
}

// ── Borders ─────────────────────────────────────────────────────────────────
pub fn border_subtle() -> Color32 {
    active().border
}
pub fn border_strong() -> Color32 {
    active().border_strong
}

// ── Text ────────────────────────────────────────────────────────────────────
pub fn text_primary() -> Color32 {
    active().text
}
pub fn text_secondary() -> Color32 {
    active().text_secondary
}
pub fn text_muted() -> Color32 {
    active().text_muted
}
pub fn text_disabled() -> Color32 {
    active().text_disabled
}

// ── Accent & semantics ──────────────────────────────────────────────────────
pub fn accent() -> Color32 {
    active().accent
}
#[allow(dead_code)]
pub fn accent_pressed() -> Color32 {
    active().accent_pressed
}
pub fn success() -> Color32 {
    active().success
}
pub fn warning() -> Color32 {
    active().warning
}
pub fn danger() -> Color32 {
    active().danger
}
pub fn info() -> Color32 {
    active().info
}

// ── Module palette (deterministic 8-color, plan §4.4) ──────────────────────
/// Okabe–Ito palette, which stays distinguishable for the common forms of
/// color-vision deficiency. Black is the eighth Okabe–Ito swatch; it is
/// replaced with a light neutral so a module is still visible on the dark
/// graph surface.
pub const MODULE_PALETTE: [Color32; 8] = [
    Color32::from_rgb(0x56, 0xB4, 0xE9),
    Color32::from_rgb(0x00, 0x9E, 0x73),
    Color32::from_rgb(0xE6, 0x9F, 0x00),
    Color32::from_rgb(0xF0, 0xE4, 0x42),
    Color32::from_rgb(0x00, 0x72, 0xB2),
    Color32::from_rgb(0xD5, 0x5E, 0x00),
    Color32::from_rgb(0xCC, 0x79, 0xA7),
    Color32::from_rgb(0xEE, 0xEE, 0xEE),
];

/// The same eight hues, darkened to keep >= 3:1 contrast on a light surface
/// (the raw Okabe–Ito set includes a near-white swatch and a pale yellow that
/// vanish on white). Chosen per-hue rather than by a blanket scale so the set
/// stays distinguishable for colour-vision deficiencies.
const LIGHT_MODULE_PALETTE: [Color32; 8] = [
    Color32::from_rgb(0x1F, 0x7F, 0xA8),
    Color32::from_rgb(0x00, 0x7A, 0x59),
    Color32::from_rgb(0xB0, 0x78, 0x00),
    Color32::from_rgb(0x8A, 0x7A, 0x00),
    Color32::from_rgb(0x00, 0x5A, 0x8C),
    Color32::from_rgb(0xA8, 0x48, 0x00),
    Color32::from_rgb(0xA8, 0x4F, 0x7F),
    Color32::from_rgb(0x4A, 0x4F, 0x58),
];

// ── Spacing (4pt base, 8pt rhythm; scaled by [`Density`]) ───────────────────
pub fn space_1() -> f32 {
    4.0 * density_scale()
}
pub fn space_2() -> f32 {
    8.0 * density_scale()
}
pub fn space_3() -> f32 {
    12.0 * density_scale()
}
pub fn space_4() -> f32 {
    16.0 * density_scale()
}
pub fn space_6() -> f32 {
    24.0 * density_scale()
}
pub fn space_8() -> f32 {
    32.0 * density_scale()
}

// ── Fixed metrics ───────────────────────────────────────────────────────────
/// List-row height, scaled by [`Density`].
pub fn row_height() -> f32 {
    24.0 * density_scale()
}
pub const TOOLBAR_HEIGHT: f32 = 36.0;
pub const STATUS_BAR_HEIGHT: f32 = 26.0;
pub const SIDEBAR_DEFAULT: f32 = 272.0;
pub const SIDEBAR_MIN: f32 = 180.0;
pub const SIDEBAR_MAX: f32 = 480.0;
// VS Code-like shell (B5-04): the icon strip and tab geometry.
pub const ACTIVITY_BAR_WIDTH: f32 = 48.0;
/// Height of the tab strip; the active tab carries the 2 px accent line.
pub const TAB_HEIGHT: f32 = 34.0;
/// Height of the breadcrumb row under the tab strip.
pub const BREADCRUMB_HEIGHT: f32 = 24.0;
/// Codicon glyph size in the activity bar (VS Code ~24 px icon strip).
pub const ACTIVITY_ICON: f32 = 18.0;
pub const TREE_INDENT: f32 = 14.0;
pub const CORNER_SM: u8 = 5;
pub const CORNER_MD: u8 = 8;

// ── Type scale ──────────────────────────────────────────────────────────────
pub const FONT_SMALL: f32 = 12.0;
pub const FONT_BODY: f32 = 14.0;
pub const FONT_BUTTON: f32 = 14.0;
pub const FONT_HEADING: f32 = 17.0;
pub const FONT_CODE: f32 = 13.0;

// ── Motion (100ms grid, HCI-derived) ────────────────────────────────────────
// Animation is never the only carrier of information — static fallbacks stay
// readable (WCAG 2.3.3): the stage strip, edge labels, and selection states
// must all remain legible when durations are honored at zero / suppressed by
// a reduced-motion preference.
// `allow(dead_code)`: tokens are pinned for dynamic views (flow playback,
// edge pulses) landing in follow-up tasks; consumers must reference these
// names rather than hand-roll durations.

/// Hover/selection transitions.
#[allow(dead_code)]
pub const TRANSITION_MS: u64 = 200;
/// Edge-pulse loop.
#[allow(dead_code)]
pub const PULSE_MS: u64 = 600;
/// Flow stage dwell per step.
#[allow(dead_code)]
pub const STEP_DWELL_MS: u64 = 800;

/// Smooth 0→1 easing for playhead motion: t in [0,1] -> eased in [0,1].
/// Clamped smoothstep; panics-free, allocation-free.
#[allow(dead_code)]
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Alpha wash for the active flow stage: full at progress 0.5, softer at edges.
/// Clamped to [0,1]; panics-free, allocation-free.
#[allow(dead_code)]
pub fn step_alpha(progress: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    (0.15 + 0.25 * (1.0 - (p * 2.0 - 1.0).abs())).clamp(0.0, 1.0)
}

/// Deterministic module → palette color (stable across runs; plan §4.4).
pub fn module_color(module: &str) -> Color32 {
    let mut h: u64 = 5381;
    for b in module.bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    let palette = match active_mode() {
        ThemeMode::Dark => &MODULE_PALETTE,
        ThemeMode::Light => &LIGHT_MODULE_PALETTE,
    };
    palette[(h % palette.len() as u64) as usize]
}

/// Apply the token set for `mode` while retaining spacing and widget layout.
pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    // Install the runtime palette first: every token accessor reads it, so the
    // app's own painted surfaces switch together with egui's widget visuals.
    set_active(mode);
    let p = mode.palette();
    let theme = match mode {
        ThemeMode::Dark => egui::Theme::Dark,
        ThemeMode::Light => egui::Theme::Light,
    };

    ctx.set_theme(theme);

    let mut style = (*ctx.style_of(theme)).clone();
    style.animation_time = if reduced_motion() {
        0.
    } else {
        egui::Style::default().animation_time
    };

    // The icon font (VS Code codicons) rides along with the theme switch —
    // `icons::register` is idempotent, so toggling never re-pushes it.
    crate::icons::register(ctx);

    style.text_styles = [
        (
            TextStyle::Small,
            FontId::new(FONT_SMALL, FontFamily::Proportional),
        ),
        (
            TextStyle::Body,
            FontId::new(FONT_BODY, FontFamily::Proportional),
        ),
        (
            TextStyle::Button,
            FontId::new(FONT_BUTTON, FontFamily::Proportional),
        ),
        (
            TextStyle::Heading,
            FontId::new(FONT_HEADING, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(FONT_CODE, FontFamily::Monospace),
        ),
    ]
    .into();

    style.spacing.item_spacing = egui::vec2(space_2(), space_2());
    style.spacing.interact_size.y = row_height() + space_1();
    style.spacing.button_padding = egui::vec2(space_2() + 2., space_1() + 1.);
    style.spacing.combo_height = 300.;
    style.spacing.text_edit_width = 180.;
    style.spacing.menu_margin = Margin::symmetric(space_2() as i8, space_2() as i8);
    style.spacing.indent = TREE_INDENT;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.bar_outer_margin = 2.0;
    style.spacing.scroll.bar_inner_margin = 2.0;

    let v = &mut style.visuals;
    v.dark_mode = matches!(mode, ThemeMode::Dark);

    v.panel_fill = p.surface;
    v.window_fill = p.surface_e3;
    v.extreme_bg_color = p.surface_e2;
    v.faint_bg_color = p.surface_e0;
    v.code.bg_color = p.surface_e2;

    v.override_text_color = Some(p.text);
    v.weak_text_color = Some(p.text_muted);
    v.warn_fg_color = p.warning;
    v.error_fg_color = p.danger;

    let corner = CornerRadius::same(CORNER_SM);
    let border = Stroke::new(1.0, p.border);

    v.widgets.noninteractive.bg_fill = p.surface;
    v.widgets.noninteractive.weak_bg_fill = p.surface;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_secondary);
    v.widgets.noninteractive.bg_stroke = border;
    v.widgets.noninteractive.corner_radius = corner;

    v.widgets.inactive.bg_fill = p.surface_e2;
    v.widgets.inactive.weak_bg_fill = p.surface_e2;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_secondary);
    v.widgets.inactive.bg_stroke = Stroke::new(1., p.border_strong);
    v.widgets.inactive.corner_radius = corner;

    v.widgets.hovered.bg_fill = p.surface_hover;
    v.widgets.hovered.weak_bg_fill = p.surface_hover;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.hovered.bg_stroke = Stroke::new(1., p.accent);
    v.widgets.hovered.corner_radius = corner;

    // egui also uses the pressed widget foreground for strong labels on
    // ordinary panels. Use a surface and text pair that works in both roles.
    v.widgets.active.bg_fill = p.surface_selected;
    v.widgets.active.weak_bg_fill = p.surface_selected;
    v.widgets.active.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    v.widgets.active.corner_radius = corner;

    v.widgets.open.bg_fill = p.surface_e3;
    v.widgets.open.weak_bg_fill = p.surface_e3;
    v.widgets.open.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.open.bg_stroke = Stroke::new(1.0, p.border_strong);
    v.widgets.open.corner_radius = corner;

    v.selection.bg_fill = p.surface_selected;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.slider_trailing_fill = true;
    v.grid.striped = true;
    v.table.striped = true;
    v.hyperlink_color = p.accent;

    v.window_corner_radius = CornerRadius::same(CORNER_MD);
    v.menu_corner_radius = CornerRadius::same(CORNER_MD);
    v.window_stroke = Stroke::new(1.0, p.border_strong);
    v.popup_shadow = egui::epaint::Shadow::NONE;
    v.window_highlight_topmost = false;

    // Scroll bars: solid, thin, derived from widget visuals (egui 0.38 ScrollStyle).
    style.spacing.scroll.floating = false;
    style.spacing.scroll.foreground_color = false;

    ctx.set_global_style(style);
}

/// Alpha-blended accent wash (toggle-on fills, selected-row tint).
pub fn accent_subtle(alpha: u8) -> Color32 {
    let a = accent();
    Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), alpha)
}

/// Muted neutral for dimmed/de-emphasized graph elements. Single source so the
/// "receded" state is one token, not scattered `from_rgba_unmultiplied` calls.
pub fn dim() -> Color32 {
    active().dim
}

/// `dim()` at a given alpha — for dimmed node fills, edges, and halos.
pub fn dim_alpha(alpha: u8) -> Color32 {
    let d = dim();
    Color32::from_rgba_unmultiplied(d.r(), d.g(), d.b(), alpha)
}

/// Any theme color at a given alpha (edges at 55%, halos, washes).
pub fn with_alpha(c: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
}

/// Small uppercase section header ("MAP", "HEALTH", …). Gestalt: common region
/// via consistent styling, not heavy boxes.
pub fn section_header(ui: &mut egui::Ui, text: &str) {
    ui.add_space(space_1());
    ui.colored_label(
        text_muted(),
        egui::RichText::new(text.to_uppercase())
            .size(FONT_SMALL)
            .strong(),
    );
    ui.add_space(space_1());
}

/// Hairline separator with breathing room.
pub fn separator(ui: &mut egui::Ui) {
    ui.add_space(space_1());
    ui.separator();
    ui.add_space(space_1());
}

/// Paint a full-width row background for the given rect (hover / selection).
pub fn paint_row_bg(ui: &egui::Ui, rect: egui::Rect, selected: bool, hovered: bool) {
    if !selected && !hovered {
        return;
    }
    let fill = if selected {
        surface_selected()
    } else {
        surface_hover()
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(CORNER_SM), fill);
}

/// A clickable full-width list row with hover/selection visuals and
/// horizontally laid-out contents. Returns the click response.
pub fn list_row(
    ui: &mut egui::Ui,
    selected: bool,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let width = ui.available_width();
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(width, row_height()), egui::Sense::click());
    paint_row_bg(ui, rect, selected, resp.hovered());

    let inner = rect.shrink2(egui::vec2(space_2(), 0.0));
    ui.scope_builder(
        egui::UiBuilder::new()
            .id_salt(id_salt)
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = space_1();
            add_contents(ui);
        },
    );
    resp
}

pub const WELCOME_TITLE: f32 = 30.;
pub const ATLAS_TITLE: f32 = 22.;
pub const MAP_ROW: f32 = 68.;
pub fn map_colors() -> [Color32; 3] {
    if active_mode() == ThemeMode::Dark {
        [
            Color32::from_rgb(176, 153, 255),
            Color32::from_rgb(107, 176, 255),
            Color32::from_rgb(61, 211, 178),
        ]
    } else {
        [
            Color32::from_rgb(99, 63, 192),
            accent(),
            Color32::from_rgb(12, 111, 95),
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// sRGB channel (0..255) -> linear component, per WCAG 2.1.
    fn linear(v: u8) -> f64 {
        let c = v as f64 / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    /// WCAG 2.1 relative luminance of an sRGB colour (0.0..=1.0).
    fn luminance(c: Color32) -> f64 {
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }

    /// WCAG 2.1 contrast ratio between two opaque colours (1.0..=21.0).
    fn contrast(a: Color32, b: Color32) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    fn rgb(r: u8, g: u8, b: u8) -> Color32 {
        Color32::from_rgb(r, g, b)
    }

    /// (c) The dark palette *is* the pre-F13 look. Literal bytes, so a silent
    /// change to any dark role fails here.
    #[test]
    fn dark_palette_matches_legacy_literals() {
        assert_eq!(DARK.background, rgb(0x0F, 0x11, 0x15));
        assert_eq!(DARK.surface, rgb(0x18, 0x1B, 0x21));
        assert_eq!(DARK.surface_e0, rgb(0x14, 0x16, 0x1B));
        assert_eq!(DARK.surface_e2, rgb(0x1D, 0x21, 0x28));
        assert_eq!(DARK.surface_e3, rgb(0x23, 0x28, 0x30));
        assert_eq!(DARK.surface_hover, rgb(0x2A, 0x30, 0x3A));
        assert_eq!(DARK.surface_selected, rgb(0x1E, 0x3A, 0x5F));
        assert_eq!(DARK.border, rgb(0x26, 0x2B, 0x33));
        assert_eq!(DARK.border_strong, rgb(0x34, 0x3B, 0x47));
        assert_eq!(DARK.text, rgb(0xE6, 0xE9, 0xEF));
        assert_eq!(DARK.text_secondary, rgb(0xA8, 0xB0, 0xBD));
        assert_eq!(DARK.text_muted, rgb(0x8A, 0x93, 0xA3));
        assert_eq!(DARK.text_disabled, rgb(0x5A, 0x62, 0x70));
        assert_eq!(DARK.accent, rgb(0x4C, 0x8D, 0xFF));
        assert_eq!(DARK.accent_pressed, rgb(0x3A, 0x76, 0xDB));
        assert_eq!(DARK.success, rgb(0x3F, 0xB9, 0x50));
        assert_eq!(DARK.warning, rgb(0xE3, 0xB3, 0x41));
        assert_eq!(DARK.danger, rgb(0xF8, 0x51, 0x49));
        assert_eq!(DARK.info, rgb(0x58, 0xA6, 0xFF));
        assert_eq!(DARK.dim, rgb(90, 95, 105));

        // The runtime accessors resolve to the dark palette by default: the
        // dark look cannot drift from the palette.
        set_active(ThemeMode::Dark);
        assert_eq!(bg_base(), DARK.background);
        assert_eq!(surface_e0(), DARK.surface_e0);
        assert_eq!(surface_e1(), DARK.surface);
        assert_eq!(surface_e2(), DARK.surface_e2);
        assert_eq!(surface_e3(), DARK.surface_e3);
        assert_eq!(surface_hover(), DARK.surface_hover);
        assert_eq!(surface_selected(), DARK.surface_selected);
        assert_eq!(border_subtle(), DARK.border);
        assert_eq!(border_strong(), DARK.border_strong);
        assert_eq!(text_primary(), DARK.text);
        assert_eq!(text_secondary(), DARK.text_secondary);
        assert_eq!(text_muted(), DARK.text_muted);
        assert_eq!(text_disabled(), DARK.text_disabled);
        assert_eq!(accent(), DARK.accent);
        assert_eq!(accent_pressed(), DARK.accent_pressed);
        assert_eq!(success(), DARK.success);
        assert_eq!(warning(), DARK.warning);
        assert_eq!(danger(), DARK.danger);
        assert_eq!(info(), DARK.info);
        assert_eq!(dim(), DARK.dim);
    }

    /// Installing the light palette must repaint the tokens, not just egui's
    /// own widgets — the bug that left half the app dark after toggling.
    #[test]
    fn tokens_follow_the_active_palette() {
        set_active(ThemeMode::Light);
        assert_eq!(active_mode(), ThemeMode::Light);
        assert_eq!(bg_base(), LIGHT.background);
        assert_eq!(surface_e1(), LIGHT.surface);
        assert_eq!(text_primary(), LIGHT.text);
        assert_eq!(accent(), LIGHT.accent);
        assert_eq!(dim(), LIGHT.dim);
        assert_ne!(surface_e1(), DARK.surface);

        set_active(ThemeMode::Dark);
        assert_eq!(active_mode(), ThemeMode::Dark);
        assert_eq!(surface_e1(), DARK.surface);
    }

    /// (a) Roles that must differ do differ, in both palettes.
    #[test]
    fn palettes_have_distinct_roles() {
        for (name, p) in [("dark", &DARK), ("light", &LIGHT)] {
            // Five-layer elevation must not collapse.
            assert_ne!(p.surface_e0, p.surface, "{name}: E0 vs E1");
            assert_ne!(p.surface, p.surface_e2, "{name}: E1 vs E2");
            assert_ne!(p.surface_e2, p.surface_e3, "{name}: E2 vs E3");
            // Borders must be visible against the surface.
            assert_ne!(p.border, p.surface, "{name}: border vs surface");
            assert_ne!(p.border_strong, p.border, "{name}: strong vs subtle border");
            // Text ramp must be three distinct steps.
            assert_ne!(p.text, p.text_secondary, "{name}: text vs secondary");
            assert_ne!(p.text_secondary, p.text_muted, "{name}: secondary vs muted");
            // Accent must stand off the neutrals it is drawn over.
            assert_ne!(p.accent, p.background, "{name}: accent vs background");
            assert_ne!(p.accent, p.surface, "{name}: accent vs surface");
            // Semantic colours must never collide (colour is not the only cue,
            // but two identical semantics would be a defect regardless).
            for (a, b) in [
                (p.accent, p.success),
                (p.accent, p.warning),
                (p.accent, p.danger),
                (p.accent, p.info),
                (p.success, p.warning),
                (p.success, p.danger),
                (p.success, p.info),
                (p.warning, p.danger),
                (p.warning, p.info),
                (p.danger, p.info),
            ] {
                assert_ne!(a, b, "{name}: semantic role collision");
            }
        }
    }

    #[test]
    fn strong_labels_remain_legible_after_switching_themes() {
        let ctx = egui::Context::default();
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            apply_theme(&ctx, mode);
            let style = ctx.style_of(if mode == ThemeMode::Light {
                egui::Theme::Light
            } else {
                egui::Theme::Dark
            });
            let v = &style.visuals;
            for bg in [v.panel_fill, v.window_fill, v.widgets.active.bg_fill] {
                assert!(
                    contrast(v.strong_text_color(), bg) >= 4.5,
                    "{mode:?} {bg:?}"
                );
            }
        }
    }

    /// (b) Light-theme legibility, computed from the sRGB bytes.
    /// Targets: AAA (>= 7:1) primary/secondary body text on the surface and
    /// the accent as link text on the background; AA (>= 4.5:1) muted text and
    /// the semantic colours as text.
    #[test]
    fn light_palette_meets_wcag_aa_body_text() {
        let text_surface = contrast(LIGHT.text, LIGHT.surface);
        assert!(
            text_surface >= 7.0,
            "text on surface {text_surface:.2} < 7.0 (AAA)"
        );
        let text_bg = contrast(LIGHT.text, LIGHT.background);
        assert!(
            text_bg >= 7.0,
            "text on background {text_bg:.2} < 7.0 (AAA)"
        );
        let sec_surface = contrast(LIGHT.text_secondary, LIGHT.surface);
        assert!(
            sec_surface >= 7.0,
            "secondary on surface {sec_surface:.2} < 7.0 (AAA)"
        );
        let muted_surface = contrast(LIGHT.text_muted, LIGHT.surface);
        assert!(
            muted_surface >= 4.5,
            "muted on surface {muted_surface:.2} < 4.5 (AA)"
        );
        let accent_bg = contrast(LIGHT.accent, LIGHT.background);
        assert!(
            accent_bg >= 4.5,
            "accent on background {accent_bg:.2} < 4.5 (AA)"
        );
        let accent_surface = contrast(LIGHT.accent, LIGHT.surface);
        assert!(
            accent_surface >= 4.5,
            "accent on surface {accent_surface:.2} < 4.5 (AA)"
        );
        for (name, c) in [
            ("success", LIGHT.success),
            ("warning", LIGHT.warning),
            ("danger", LIGHT.danger),
            ("info", LIGHT.info),
        ] {
            let r = contrast(c, LIGHT.background);
            assert!(r >= 4.5, "{name} on background {r:.2} < 4.5 (AA)");
        }
        // Custom accent buttons can still use a white label.
        let on_active = contrast(Color32::WHITE, LIGHT.accent_pressed);
        assert!(
            on_active >= 4.5,
            "white on accent_pressed {on_active:.2} < 4.5"
        );
    }

    /// The mode plumbing the integrator wires up.
    #[test]
    fn theme_mode_defaults_to_dark_and_selects_palettes() {
        assert_eq!(ThemeMode::default(), ThemeMode::Dark);
        assert_eq!(*ThemeMode::Dark.palette(), DARK);
        assert_eq!(*ThemeMode::Light.palette(), LIGHT);
        assert_ne!(DARK.surface, LIGHT.surface);
        assert_ne!(DARK.text, LIGHT.text);
    }

    #[test]
    fn module_palette_is_eight_distinct_colors_visible_on_the_dark_surface() {
        let mut seen = Vec::new();
        for color in MODULE_PALETTE {
            assert!(!seen.contains(&color), "duplicate module color {color:?}");
            seen.push(color);
            assert!(
                contrast(color, DARK.background) >= 3.0,
                "module color {color:?} is hard to see on the dark background"
            );
        }
        assert_eq!(seen.len(), 8);
    }

    /// The light-theme swatches must stay distinct and readable on white —
    /// the raw Okabe–Ito set includes a near-white swatch that would vanish.
    #[test]
    fn light_module_palette_is_distinct_and_visible_on_white() {
        let mut seen = Vec::new();
        for color in LIGHT_MODULE_PALETTE {
            assert!(!seen.contains(&color), "duplicate module color {color:?}");
            seen.push(color);
            assert!(
                contrast(color, LIGHT.background) >= 3.0,
                "module color {color:?} is hard to see on the light background"
            );
        }
        assert_eq!(seen.len(), 8);
    }

    #[test]
    fn reduced_motion_survives_theme_switch_and_can_be_reset() {
        let ctx = egui::Context::default();
        set_reduced_motion(true);
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            apply_theme(&ctx, mode);
            assert_eq!(ctx.global_style().animation_time, 0.);
        }
        set_reduced_motion(false);
        apply_theme(&ctx, ThemeMode::Dark);
        assert!(ctx.global_style().animation_time > 0.);
    }

    /// U1 display polish: Compact density must actually shrink the spacing and
    /// row metrics, and switching back restores the comfortable defaults.
    #[test]
    fn compact_density_shrinks_spacing_and_rows() {
        set_density(Density::Comfortable);
        let (comfortable_space, comfortable_row) = (space_3(), row_height());
        set_density(Density::Compact);
        let (compact_space, compact_row) = (space_3(), row_height());
        assert!(
            compact_space < comfortable_space,
            "compact spacing should be tighter: {compact_space} !< {comfortable_space}"
        );
        assert!(
            compact_row < comfortable_row,
            "compact rows should be shorter: {compact_row} !< {comfortable_row}"
        );
        set_density(Density::Comfortable);
        assert_eq!(space_3(), comfortable_space);
        assert_eq!(row_height(), comfortable_row);
    }
}
