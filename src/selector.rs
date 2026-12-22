use std::time::Duration;

use eframe::egui;
use egui::{Color32, Margin, Rounding, Stroke};

use crate::autostart::{self, AutostartState};
use crate::behavior::BehaviorState;
use crate::config::{self, Selection};
use crate::ipc::{self, BridgeMessage};
use crate::sprite::{self, Image, Species};

pub const SELECTOR_TITLE: &str = "Mascota virtual — Elegí tus mascotas";
pub const APPLY_LABEL: &str = "Soltar mascotas";
pub const SELECTOR_HEADING: &str = "Elegí tus mascotas";
pub const FOOTER_HINT: &str = "Podés arrastrar a tus mascotas con el mouse";
pub const AUTOSTART_LABEL: &str = crate::tray::MENU_LABEL_AUTOSTART;
pub const UPDATE_BANNER_PREFIX: &str = "Hay una nueva versión: ";
pub const UPDATE_BUTTON_LABEL: &str = "Actualizar";
pub const UPDATE_REQUEST_FAILED: &str = "No se pudo avisar a la app para actualizar";

pub fn update_banner_text(version: &str) -> String {
    format!("{UPDATE_BANNER_PREFIX}{version}")
}

pub fn selector_version_label() -> String {
    format!("v{}", env!("CARGO_PKG_VERSION"))
}

#[derive(Default)]
struct SelectorUpdateState {
    available_version: Option<String>,
    update_requested: bool,
    message: Option<String>,
}

const AUTOSTART_REFRESH_INTERVAL: f64 = 2.0;
const HEADER_SUBTITLE: &str = "Elegí cuántas mascotas querés soltar en tu pantalla";
const WINDOW_WIDTH: f32 = 1050.0;
const WINDOW_HEIGHT: f32 = 770.0;
const PREVIEW_SIZE: f32 = 128.0;
const CARD_WIDTH: f32 = 160.0;
const CARD_HEIGHT: f32 = 192.0;
const CARD_COLUMNS: usize = 6;
const CARD_SPACING: f32 = 10.0;
const ROW_GAP: f32 = 10.0;
/// Pet simulation runs at roughly 30 ticks per second; the selector preview
/// advances a virtual clock at the same rate so blink/gesture timing matches.
const PREVIEW_TICKS_PER_SECOND: f64 = 30.0;
const REPAINT_INTERVAL_MS: u64 = 100;

const BG: Color32 = Color32::from_rgb(250, 244, 236);
const FOOTER_BG: Color32 = Color32::from_rgb(247, 237, 226);
const TEXT_DARK: Color32 = Color32::from_rgb(74, 54, 48);
const TEXT_MUTED: Color32 = Color32::from_rgb(142, 114, 100);
const CARD_SURFACE: Color32 = Color32::from_rgb(255, 252, 246);
const CARD_HOVER: Color32 = Color32::from_rgb(255, 247, 233);
const CARD_BORDER: Color32 = Color32::from_rgb(235, 219, 205);
const CARD_BORDER_HOVER: Color32 = Color32::from_rgb(242, 176, 142);
const ACCENT: Color32 = Color32::from_rgb(236, 132, 100);
const ACCENT_HOVER: Color32 = Color32::from_rgb(226, 112, 82);
const ACCENT_ACTIVE: Color32 = Color32::from_rgb(202, 94, 66);
const BUTTON_SOFT: Color32 = Color32::from_rgb(255, 232, 214);
const BUTTON_HOVER: Color32 = Color32::from_rgb(255, 214, 188);
const BUTTON_ACTIVE: Color32 = Color32::from_rgb(246, 190, 158);
const BUTTON_DISABLED: Color32 = Color32::from_rgb(244, 236, 228);
const BORDER: Color32 = Color32::from_rgb(232, 214, 198);
const ERROR_TEXT: Color32 = Color32::from_rgb(178, 74, 62);

trait AutostartProvider {
    fn state(&self) -> AutostartState;
    fn toggle(&self) -> Result<(), String>;
}

struct SystemAutostart;

impl AutostartProvider for SystemAutostart {
    fn state(&self) -> AutostartState {
        autostart::current_state()
    }

    fn toggle(&self) -> Result<(), String> {
        autostart::toggle_current()
    }
}

struct AutostartView {
    state: AutostartState,
    error: Option<String>,
}

impl AutostartView {
    fn load(provider: &dyn AutostartProvider) -> Self {
        Self {
            state: provider.state(),
            error: None,
        }
    }
}

pub fn autostart_error_message(detail: &str) -> String {
    format!("No se pudo cambiar «Iniciar con Windows»: {detail}")
}

fn refresh_autostart_if_due(
    provider: &dyn AutostartProvider,
    view: &mut AutostartView,
    last_refresh: &mut f64,
    now: f64,
    focus_gained: bool,
) {
    if focus_gained || now - *last_refresh >= AUTOSTART_REFRESH_INTERVAL {
        view.state = provider.state();
        *last_refresh = now;
    }
}

pub fn run() -> Result<(), String> {
    let _selector_instance = match ipc::acquire_instance_mutex(ipc::selector_mutex_name())? {
        Some(guard) => guard,
        None => {
            // Only one selector process may exist: restore and focus the
            // already-open one instead of silently exiting.
            ipc::focus_existing_selector();
            return Ok(());
        }
    };
    let selection = config::load_selection();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_min_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_resizable(false)
            .with_maximized(false)
            .with_title(SELECTOR_TITLE)
            .with_icon({
                let icon = crate::icon::render_icon(&crate::icon::app_icon_sprite(), 64);
                egui::IconData {
                    rgba: icon.rgba,
                    width: icon.size,
                    height: icon.size,
                }
            }),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        SELECTOR_TITLE,
        options,
        Box::new(move |cc| Box::new(SelectorApp::new(cc, selection))),
    )
    .map_err(|error| format!("selector window failed: {error}"))
}

struct SelectorApp {
    selection: Selection,
    preview_frames: Vec<Vec<egui::TextureHandle>>,
    autostart_provider: Box<dyn AutostartProvider>,
    autostart: AutostartView,
    autostart_last_refresh: f64,
    update_state: SelectorUpdateState,
    update_check: Option<std::sync::mpsc::Receiver<Result<crate::update::CheckOutcome, String>>>,
}

impl SelectorApp {
    fn new(cc: &eframe::CreationContext<'_>, selection: Selection) -> Self {
        configure_style(&cc.egui_ctx);
        let mut preview_textures = Vec::with_capacity(Species::ALL.len());
        for species in Species::ALL {
            let frames = preview_frames(species);
            let scale = preview_scale(species);
            let textures = frames
                .iter()
                .enumerate()
                .map(|(index, frame)| {
                    let rendered = frame.render_premultiplied_bgra(scale);
                    let color_image = bgra_premultiplied_to_color_image(&rendered);
                    cc.egui_ctx.load_texture(
                        format!("preview-{}-{index}", species.keyword()),
                        color_image,
                        egui::TextureOptions::NEAREST,
                    )
                })
                .collect();
            preview_textures.push(textures);
        }
        let autostart_provider: Box<dyn AutostartProvider> = Box::new(SystemAutostart);
        let autostart = AutostartView::load(autostart_provider.as_ref());
        let (update_tx, update_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = update_tx.send(crate::update::check_latest_release_fresh_or_cached());
        });
        Self {
            selection,
            preview_frames: preview_textures,
            autostart_provider,
            autostart,
            autostart_last_refresh: 0.0,
            update_state: SelectorUpdateState::default(),
            update_check: Some(update_rx),
        }
    }

    fn apply(&mut self) {
        let message = BridgeMessage::Apply {
            selection: self.selection.clone(),
        };
        if ipc::send_to_tray(&message) {
            return;
        }
        if let Err(error) = config::save_selection(&self.selection) {
            report_error(&format!("failed to save pet selection: {error}"));
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Err(error) = std::process::Command::new(exe).spawn() {
                report_error(&format!("failed to launch pets: {error}"));
            }
        }
    }
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = egui::Visuals::light();
    visuals.override_text_color = Some(TEXT_DARK);
    visuals.panel_fill = BG;
    visuals.window_fill = BG;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.window_rounding = Rounding::same(18.0);
    visuals.extreme_bg_color = Color32::from_rgb(255, 249, 240);
    visuals.faint_bg_color = Color32::from_rgb(253, 246, 236);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 4.0),
        blur: 16.0,
        spread: 0.0,
        color: Color32::from_rgba_unmultiplied(120, 86, 70, 50),
    };
    visuals.popup_shadow = visuals.window_shadow;
    visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = BUTTON_DISABLED;
    widgets.noninteractive.weak_bg_fill = BUTTON_DISABLED;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_DARK);
    widgets.noninteractive.rounding = Rounding::same(14.0);

    widgets.inactive.bg_fill = BUTTON_SOFT;
    widgets.inactive.weak_bg_fill = BUTTON_SOFT;
    widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    widgets.inactive.fg_stroke = Stroke::new(1.5_f32, TEXT_DARK);
    widgets.inactive.rounding = Rounding::same(14.0);

    widgets.hovered.bg_fill = BUTTON_HOVER;
    widgets.hovered.weak_bg_fill = BUTTON_HOVER;
    widgets.hovered.bg_stroke = Stroke::new(1.5_f32, ACCENT);
    widgets.hovered.fg_stroke = Stroke::new(1.5_f32, TEXT_DARK);
    widgets.hovered.rounding = Rounding::same(14.0);

    widgets.active.bg_fill = BUTTON_ACTIVE;
    widgets.active.weak_bg_fill = BUTTON_ACTIVE;
    widgets.active.bg_stroke = Stroke::new(1.5_f32, ACCENT_ACTIVE);
    widgets.active.fg_stroke = Stroke::new(1.5_f32, TEXT_DARK);
    widgets.active.rounding = Rounding::same(14.0);

    widgets.open = widgets.hovered;

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.interact_size = egui::vec2(32.0, 32.0);
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(26.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(15.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(16.0, egui::FontFamily::Proportional),
    );
    ctx.set_style(style);
}

fn render_selector(
    ctx: &egui::Context,
    selection: &mut Selection,
    preview_frames: &[Vec<egui::TextureHandle>],
    autostart_provider: &dyn AutostartProvider,
    autostart: &mut AutostartView,
    update: &mut SelectorUpdateState,
) -> bool {
    let time = ctx.input(|input| input.time);
    let mut apply = false;

    egui::TopBottomPanel::top("header")
        .frame(egui::Frame::none().fill(BG).inner_margin(Margin {
            left: 24.0,
            right: 24.0,
            top: 6.0,
            bottom: 6.0,
        }))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(SELECTOR_HEADING)
                        .strong()
                        .size(26.0)
                        .color(TEXT_DARK),
                );
                ui.add_space(2.0);
                if let Some(version) = update.available_version.clone() {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(10.0, 0.0);
                        ui.label(
                            egui::RichText::new(update_banner_text(&version))
                                .strong()
                                .size(14.0)
                                .color(ACCENT_ACTIVE),
                        );
                        let button = egui::Button::new(
                            egui::RichText::new(UPDATE_BUTTON_LABEL)
                                .strong()
                                .size(14.0)
                                .color(Color32::WHITE),
                        )
                        .min_size(egui::vec2(96.0, 28.0))
                        .rounding(Rounding::same(14.0));
                        let response = ui.scope(|ui| {
                            let widgets = &mut ui.visuals_mut().widgets;
                            widgets.inactive.weak_bg_fill = ACCENT;
                            widgets.inactive.bg_stroke = Stroke::new(1.0_f32, ACCENT_ACTIVE);
                            widgets.hovered.weak_bg_fill = ACCENT_HOVER;
                            widgets.hovered.bg_stroke =
                                Stroke::new(1.5_f32, Color32::from_rgb(255, 224, 208));
                            widgets.active.weak_bg_fill = ACCENT_ACTIVE;
                            widgets.active.bg_stroke = Stroke::new(1.5_f32, ACCENT_ACTIVE);
                            ui.add(button)
                        });
                        if response.inner.clicked() {
                            update.update_requested = true;
                        }
                    });
                } else {
                    ui.label(
                        egui::RichText::new(HEADER_SUBTITLE)
                            .size(13.0)
                            .color(TEXT_MUTED),
                    );
                }
            });
        });

    egui::TopBottomPanel::bottom("footer")
        .frame(egui::Frame::none().fill(FOOTER_BG).inner_margin(Margin {
            left: 24.0,
            right: 24.0,
            top: 4.0,
            bottom: 4.0,
        }))
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(total_label(selection.total()))
                        .strong()
                        .size(16.0)
                        .color(TEXT_DARK),
                );
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new(selector_version_label())
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let button = egui::Button::new(
                        egui::RichText::new(APPLY_LABEL)
                            .strong()
                            .size(17.0)
                            .color(Color32::WHITE),
                    )
                    .min_size(egui::vec2(180.0, 42.0))
                    .rounding(Rounding::same(21.0));
                    let response = ui.scope(|ui| {
                        let widgets = &mut ui.visuals_mut().widgets;
                        widgets.inactive.weak_bg_fill = ACCENT;
                        widgets.inactive.bg_stroke = Stroke::new(1.0_f32, ACCENT_ACTIVE);
                        widgets.hovered.weak_bg_fill = ACCENT_HOVER;
                        widgets.hovered.bg_stroke =
                            Stroke::new(2.0_f32, Color32::from_rgb(255, 224, 208));
                        widgets.active.weak_bg_fill = ACCENT_ACTIVE;
                        widgets.active.bg_stroke = Stroke::new(2.0_f32, ACCENT_ACTIVE);
                        ui.add(button)
                    });
                    if response.inner.clicked() {
                        apply = true;
                    }
                    ui.add_space(12.0);
                    autostart_checkbox(ui, autostart_provider, autostart);
                });
            });
            ui.add_space(1.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(FOOTER_HINT)
                        .size(12.0)
                        .color(TEXT_MUTED),
                );
                if let Some(error) = &autostart.error {
                    ui.label(egui::RichText::new(error).size(12.0).color(ERROR_TEXT));
                }
                if let Some(message) = &update.message {
                    ui.label(egui::RichText::new(message).size(12.0).color(ERROR_TEXT));
                }
            });
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(BG).inner_margin(Margin {
            left: 16.0,
            right: 16.0,
            top: 8.0,
            bottom: 4.0,
        }))
        .show(ctx, |ui| {
            let content_width = ui.available_width();
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            // 18 cards in 3 rows (6 + 6 + 6), all visible without a
            // scrollbar. Six columns per row fit the fixed window width.
            let first_row = CARD_COLUMNS;
            let second_row = first_row + CARD_COLUMNS;
            let rows: [&[Species]; 3] = [
                &Species::ALL[..first_row],
                &Species::ALL[first_row..second_row],
                &Species::ALL[second_row..],
            ];
            for (row_index, row) in rows.iter().enumerate() {
                if row_index > 0 {
                    ui.add_space(ROW_GAP);
                }
                let row_width = CARD_WIDTH * row.len() as f32
                    + CARD_SPACING * row.len().saturating_sub(1) as f32;
                let row_pad = ((content_width - row_width) / 2.0).max(0.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    ui.add_space(row_pad);
                    for (index, &species) in row.iter().enumerate() {
                        if index > 0 {
                            ui.add_space(CARD_SPACING);
                        }
                        species_card(
                            ui,
                            species,
                            &preview_frames[species.index()],
                            time,
                            selection,
                        );
                    }
                });
            }
        });

    apply
}

impl eframe::App for SelectorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (now, focus_gained) = ctx.input(|input| {
            (
                input.time,
                input
                    .events
                    .iter()
                    .any(|event| matches!(event, egui::Event::WindowFocused(true))),
            )
        });
        if let Some(receiver) = &self.update_check {
            match receiver.try_recv() {
                Ok(result) => {
                    self.update_state.available_version = match result {
                        Ok(crate::update::CheckOutcome::Available {
                            installable: Some(_),
                            version,
                            ..
                        }) => Some(version.tag()),
                        _ => None,
                    };
                    self.update_check = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.update_check = None;
                }
            }
        }
        refresh_autostart_if_due(
            self.autostart_provider.as_ref(),
            &mut self.autostart,
            &mut self.autostart_last_refresh,
            now,
            focus_gained,
        );
        let apply = render_selector(
            ctx,
            &mut self.selection,
            &self.preview_frames,
            self.autostart_provider.as_ref(),
            &mut self.autostart,
            &mut self.update_state,
        );
        if apply {
            self.apply();
        }
        if self.update_state.update_requested {
            self.update_state.update_requested = false;
            if ipc::send_to_tray(&BridgeMessage::InstallUpdate) {
                self.update_state.message = None;
            } else {
                self.update_state.message = Some(UPDATE_REQUEST_FAILED.to_string());
            }
        }
        ctx.request_repaint_after(Duration::from_millis(REPAINT_INTERVAL_MS));
    }
}

fn autostart_checkbox(
    ui: &mut egui::Ui,
    provider: &dyn AutostartProvider,
    view: &mut AutostartView,
) {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(AUTOSTART_LABEL.to_owned(), font, TEXT_DARK);
    let icon_size = 18.0_f32;
    let icon_gap = 8.0_f32;
    let desired = egui::vec2(
        icon_size + icon_gap + galley.size().x,
        galley.size().y.max(icon_size).max(28.0),
    );
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click());
    if response.clicked() {
        match provider.toggle() {
            Ok(()) => {
                view.error = None;
            }
            Err(error) => {
                view.error = Some(autostart_error_message(&error));
            }
        }
        view.state = provider.state();
    }

    let checked = view.state == AutostartState::Enabled;
    let hovered = response.hovered();
    if hovered {
        ui.painter().rect_filled(
            rect.expand2(egui::vec2(6.0, 2.0)),
            Rounding::same(12.0),
            CARD_HOVER,
        );
    }
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + icon_size / 2.0, rect.center().y),
        egui::vec2(icon_size, icon_size),
    );
    let fill = if checked { ACCENT } else { CARD_SURFACE };
    let stroke = if hovered {
        Stroke::new(1.8_f32, CARD_BORDER_HOVER)
    } else if checked {
        Stroke::new(1.5_f32, ACCENT_ACTIVE)
    } else {
        Stroke::new(1.4_f32, BORDER)
    };
    ui.painter()
        .rect(icon_rect, Rounding::same(6.0), fill, stroke);
    if checked {
        let stroke = Stroke::new(2.2_f32, Color32::WHITE);
        let p1 = egui::pos2(
            icon_rect.left() + icon_size * 0.22,
            icon_rect.center().y + 0.5,
        );
        let p2 = egui::pos2(
            icon_rect.left() + icon_size * 0.42,
            icon_rect.bottom() - icon_size * 0.26,
        );
        let p3 = egui::pos2(
            icon_rect.right() - icon_size * 0.2,
            icon_rect.top() + icon_size * 0.28,
        );
        ui.painter().line_segment([p1, p2], stroke);
        ui.painter().line_segment([p2, p3], stroke);
    }
    let text_pos = egui::pos2(
        icon_rect.right() + icon_gap,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(text_pos, galley, TEXT_DARK);
}

/// Idle frames drive the selector preview; higher-resolution characters are
/// scaled down so their preview fits the same card as the animals.
fn preview_frames(species: Species) -> Vec<sprite::Sprite> {
    sprite::frames_for(species, BehaviorState::Idle)
}

fn preview_scale(species: Species) -> u32 {
    let (width, height) = species.canvas_size();
    ((PREVIEW_SIZE as u32) / width.max(height)).max(1)
}

fn species_card(
    ui: &mut egui::Ui,
    species: Species,
    frames: &[egui::TextureHandle],
    time: f64,
    selection: &mut Selection,
) {
    let card_size = egui::vec2(CARD_WIDTH, CARD_HEIGHT);
    let card_rect = egui::Rect::from_min_size(ui.cursor().min, card_size);
    let hovered = ui.rect_contains_pointer(card_rect);
    let fill = if hovered { CARD_HOVER } else { CARD_SURFACE };
    let border = if hovered {
        CARD_BORDER_HOVER
    } else {
        CARD_BORDER
    };
    let stroke_width = if hovered { 1.6_f32 } else { 1.0_f32 };
    let shadow_color = Color32::from_rgba_unmultiplied(120, 86, 70, if hovered { 46 } else { 26 });

    ui.allocate_ui_with_layout(
        card_size,
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            egui::Frame::none()
                .fill(fill)
                .stroke(Stroke::new(stroke_width, border))
                .rounding(Rounding::same(20.0))
                .shadow(egui::epaint::Shadow {
                    offset: egui::vec2(0.0, 3.0),
                    blur: 10.0,
                    spread: 0.0,
                    color: shadow_color,
                })
                .inner_margin(Margin::symmetric(8.0, 3.0))
                .show(ui, |ui| {
                    ui.set_min_size(egui::vec2(CARD_WIDTH - 16.0, CARD_HEIGHT - 6.0));
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    ui.vertical_centered(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                        let tick = (time.max(0.0) * PREVIEW_TICKS_PER_SECOND) as u32;
                        let frame_index =
                            crate::pet::animation_frame(BehaviorState::Idle, tick, frames.len());
                        let texture_id = frames[frame_index].id();
                        let (preview_response, painter) = ui.allocate_painter(
                            egui::vec2(PREVIEW_SIZE, PREVIEW_SIZE),
                            egui::Sense::hover(),
                        );
                        let preview_rect = preview_response.rect;
                        painter.rect_filled(preview_rect, 16.0, species_backdrop(species));
                        painter.rect_stroke(
                            preview_rect,
                            16.0,
                            Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 170),
                            ),
                        );
                        painter.image(
                            texture_id,
                            preview_rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.add_space(1.0);
                        ui.label(
                            egui::RichText::new(species.label())
                                .strong()
                                .size(18.0)
                                .color(TEXT_DARK),
                        );
                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                            ui.spacing_mut().button_padding.y = 0.0;
                            ui.add_space(15.0);
                            let count = selection.count(species);
                            let minus_label = egui::RichText::new("−")
                                .strong()
                                .size(20.0)
                                .color(if count > 0 { TEXT_DARK } else { TEXT_MUTED });
                            let minus = egui::Button::new(minus_label)
                                .min_size(egui::vec2(30.0, 30.0))
                                .rounding(Rounding::same(15.0));
                            if ui.add_enabled(count > 0, minus).clicked() {
                                selection.remove(species);
                            }
                            ui.add_space(12.0);
                            ui.add_sized(
                                [26.0, 30.0],
                                egui::Label::new(
                                    egui::RichText::new(format!("{count}"))
                                        .strong()
                                        .size(18.0)
                                        .color(TEXT_DARK),
                                ),
                            );
                            ui.add_space(12.0);
                            let plus_label = egui::RichText::new("+").strong().size(20.0).color(
                                if selection.can_add(species) {
                                    TEXT_DARK
                                } else {
                                    TEXT_MUTED
                                },
                            );
                            let plus = egui::Button::new(plus_label)
                                .min_size(egui::vec2(30.0, 30.0))
                                .rounding(Rounding::same(15.0));
                            if ui.add_enabled(selection.can_add(species), plus).clicked() {
                                selection.add(species);
                            }
                        });
                    });
                });
        },
    );
}

fn species_backdrop(species: Species) -> Color32 {
    match species {
        Species::Cat => Color32::from_rgb(255, 228, 200),
        Species::Dog => Color32::from_rgb(224, 237, 252),
        Species::Cow => Color32::from_rgb(228, 244, 228),
        Species::Horse => Color32::from_rgb(240, 228, 248),
        Species::Chicken => Color32::from_rgb(255, 243, 198),
        Species::Luffy => Color32::from_rgb(255, 222, 210),
        Species::Zoro => Color32::from_rgb(216, 240, 220),
        Species::Sanji => Color32::from_rgb(232, 238, 248),
        Species::Tomoe => Color32::from_rgb(236, 228, 250),
        Species::Law => Color32::from_rgb(248, 246, 212),
        Species::Messi => Color32::from_rgb(208, 232, 252),
        Species::Cristiano => Color32::from_rgb(232, 246, 228),
        Species::Leclerc => Color32::from_rgb(255, 220, 208),
        Species::Duck => Color32::from_rgb(206, 240, 245),
        Species::Ace => Color32::from_rgb(255, 236, 200),
        Species::Spiderman => Color32::from_rgb(252, 224, 232),
        Species::Arbolito => Color32::from_rgb(246, 234, 214),
        Species::Asta => Color32::from_rgb(221, 229, 239),
    }
}

pub fn total_label(total: usize) -> String {
    format!("Total: {total} / {}", config::MAX_TOTAL)
}

fn bgra_premultiplied_to_color_image(image: &Image) -> egui::ColorImage {
    let mut rgba = Vec::with_capacity(image.bgra.len());
    for pixel in image.bgra.as_chunks::<4>().0 {
        rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
    }
    egui::ColorImage::from_rgba_premultiplied([image.width as usize, image.height as usize], &rgba)
}

fn report_error(message: &str) {
    #[cfg(debug_assertions)]
    eprintln!("{message}");
    #[cfg(not(debug_assertions))]
    let _ = message;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_shows_update_banner_and_requests_update_without_apply() {
        let mut harness = HeadlessSelector::new();
        harness.update.available_version = Some("v0.2.0".to_string());
        let mut selection = Selection::default();
        let (apply, output) = harness.frame(&mut selection, Vec::new());
        assert!(!apply);
        let texts = text_rects(&output);
        assert!(texts
            .iter()
            .any(|(text, _)| text == "Hay una nueva versión: v0.2.0"));
        assert!(texts.iter().any(|(text, _)| text == UPDATE_BUTTON_LABEL));
        let current_label = format!("v{}", env!("CARGO_PKG_VERSION"));
        assert!(texts.iter().any(|(text, _)| *text == current_label));
        let window = egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(WINDOW_WIDTH, WINDOW_HEIGHT),
        );
        for (text, rect) in &texts {
            assert!(
                window.contains_rect(*rect),
                "banner layout text {text} outside window: {rect:?}"
            );
        }
        let mut rects = Vec::new();
        for clipped in &output.shapes {
            collect_rect_fills(&clipped.shape, &mut rects);
        }
        let cards: Vec<egui::Rect> = rects
            .iter()
            .filter(|(rect, fill)| {
                *fill == CARD_SURFACE && rect.width() > 100.0 && rect.height() > 100.0
            })
            .map(|(rect, _)| *rect)
            .collect();
        assert_eq!(cards.len(), 18);
        for card in &cards {
            assert!(
                window.contains_rect(*card),
                "banner layout card outside window: {card:?}"
            );
        }
        let center = text_center_in(&output, UPDATE_BUTTON_LABEL);
        assert!(!harness.click_at(&mut selection, center));
        assert!(harness.update.update_requested);
        assert_eq!(selection, Selection::default());
    }

    #[test]
    fn selector_footer_shows_current_version_without_banner_when_current() {
        let mut harness = HeadlessSelector::new();
        let mut selection = Selection::default();
        let (_, output) = harness.frame(&mut selection, Vec::new());
        let texts = text_rects(&output);
        let current_label = format!("v{}", env!("CARGO_PKG_VERSION"));
        assert!(texts.iter().any(|(text, _)| *text == current_label));
        assert!(!texts
            .iter()
            .any(|(text, _)| text.starts_with(UPDATE_BANNER_PREFIX)));
        assert_eq!(selector_version_label(), current_label);
        assert_eq!(
            update_banner_text("v0.2.0"),
            "Hay una nueva versión: v0.2.0"
        );
        assert!(!harness.update.update_requested);
    }

    #[test]
    fn spanish_ui_strings_match_spec() {
        assert_eq!(SELECTOR_TITLE, "Mascota virtual — Elegí tus mascotas");
        assert_eq!(APPLY_LABEL, "Soltar mascotas");
        assert_eq!(SELECTOR_HEADING, "Elegí tus mascotas");
        assert_eq!(FOOTER_HINT, "Podés arrastrar a tus mascotas con el mouse");
        assert_eq!(AUTOSTART_LABEL, "Iniciar con Windows");
        assert_eq!(
            autostart_error_message("fallo"),
            "No se pudo cambiar «Iniciar con Windows»: fallo"
        );
        assert_eq!(total_label(3), "Total: 3 / 32");
    }

    #[test]
    fn window_is_fixed_and_compact() {
        assert_eq!((WINDOW_WIDTH, WINDOW_HEIGHT), (1050.0, 770.0));
        assert_eq!(CARD_COLUMNS, 6);
        assert_eq!(preview_scale(Species::Cat), 4);
        assert_eq!(preview_scale(Species::Luffy), 2);
        assert_eq!(preview_scale(Species::Zoro), 2);
        for species in [
            Species::Sanji,
            Species::Tomoe,
            Species::Law,
            Species::Messi,
            Species::Cristiano,
            Species::Leclerc,
            Species::Duck,
            Species::Ace,
            Species::Spiderman,
            Species::Arbolito,
            Species::Asta,
        ] {
            assert_eq!(preview_scale(species), 2, "{species:?}");
        }
        assert_eq!(Species::ALL.len(), 18);
    }

    #[test]
    fn previews_use_idle_frames_and_fit_the_card() {
        for species in Species::ALL {
            let frames = preview_frames(species);
            assert!(frames.len() >= 2, "{species:?} preview frames");
            let scale = preview_scale(species);
            assert!(scale >= 1);
            for frame in &frames {
                assert!(
                    frame.width() * scale <= PREVIEW_SIZE as u32,
                    "{species:?} preview overflows the card"
                );
                assert!(frame.height() * scale <= PREVIEW_SIZE as u32);
            }
        }
        assert_eq!(
            preview_frames(Species::Cat),
            sprite::frames_for(Species::Cat, BehaviorState::Idle)
        );
        assert_eq!(
            preview_frames(Species::Luffy),
            sprite::frames_for(Species::Luffy, BehaviorState::Idle)
        );
        assert!(preview_frames(Species::Luffy).len() >= 3);
        assert!(preview_frames(Species::Zoro).len() >= 3);
    }

    #[test]
    fn selector_renders_eighteen_cards_without_overlap_in_rows_6_6_6() {
        let mut harness = HeadlessSelector::new();
        let mut selection = Selection::default();
        let (_, output) = harness.frame(&mut selection, Vec::new());
        let texts = text_rects(&output);
        for label in [
            "Gato",
            "Perro",
            "Vaca",
            "Caballo",
            "Pollo",
            "Luffy",
            "Zoro",
            "Sanji",
            "Tomoe",
            "Law",
            "Messi",
            "Cristiano",
            "Leclerc",
            "Pato",
            "Ace",
            "Spiderman",
            "Arbolito",
            "Asta",
        ] {
            assert!(
                texts.iter().any(|(text, _)| text == label),
                "label {label} not rendered"
            );
        }
        let window = egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(WINDOW_WIDTH, WINDOW_HEIGHT),
        );
        let mut card_rects = Vec::new();
        for clipped in &output.shapes {
            collect_rect_fills(&clipped.shape, &mut card_rects);
        }
        let cards: Vec<egui::Rect> = card_rects
            .into_iter()
            .filter(|(rect, fill)| {
                *fill == CARD_SURFACE && rect.width() > 100.0 && rect.height() > 100.0
            })
            .map(|(rect, _)| rect)
            .collect();
        assert_eq!(cards.len(), 18, "expected 18 species cards, got {cards:?}");
        for (index, card) in cards.iter().enumerate() {
            assert!(
                window.contains_rect(*card),
                "card {index} outside window: {card:?}"
            );
            for other in &cards[index + 1..] {
                let overlap = card.intersect(*other);
                assert!(
                    overlap.width() <= 0.5 || overlap.height() <= 0.5,
                    "cards overlap: {card:?} and {other:?}"
                );
            }
        }
        let mut rows: Vec<i64> = cards.iter().map(|r| r.center().y.round() as i64).collect();
        rows.sort_unstable();
        rows.dedup();
        assert_eq!(rows.len(), 3, "cards must be laid out in 3 rows: {rows:?}");
        let mut per_row = vec![0usize; rows.len()];
        for card in &cards {
            let row = rows
                .iter()
                .position(|&y| (card.center().y.round() as i64 - y).abs() <= 1)
                .expect("card row");
            per_row[row] += 1;
        }
        assert_eq!(per_row, vec![6, 6, 6], "rows must be 6+6+6");
    }

    #[test]
    fn clicking_new_character_counters_updates_selection_and_backdrops_differ() {
        let mut harness = HeadlessSelector::new();
        let mut selection = Selection::default();
        for species in [
            Species::Sanji,
            Species::Tomoe,
            Species::Law,
            Species::Messi,
            Species::Cristiano,
            Species::Leclerc,
            Species::Duck,
            Species::Ace,
            Species::Spiderman,
            Species::Arbolito,
            Species::Asta,
        ] {
            let before = selection.count(species);
            assert!(!harness.click(&mut selection, species, "+"));
            assert_eq!(selection.count(species), before + 1, "{species:?}");
            assert!(!harness.click(&mut selection, species, "−"));
            assert_eq!(selection.count(species), before, "{species:?}");
        }
        let mut backdrops: Vec<Color32> = Species::ALL
            .iter()
            .map(|species| species_backdrop(*species))
            .collect();
        backdrops.sort_by_key(|color| (color.r(), color.g(), color.b()));
        backdrops.dedup();
        assert_eq!(
            backdrops.len(),
            Species::ALL.len(),
            "every species needs its own card backdrop"
        );
    }

    #[test]
    fn clicking_new_character_counters_updates_selection_and_respects_caps() {
        let luffy = Species::from_keyword("luffy").expect("luffy species");
        let zoro = Species::from_keyword("zoro").expect("zoro species");
        let mut harness = HeadlessSelector::new();
        let mut selection = Selection::default();
        assert!(!harness.click(&mut selection, luffy, "+"));
        assert_eq!(selection.count(luffy), 1);
        assert!(!harness.click(&mut selection, zoro, "+"));
        assert_eq!(selection.count(zoro), 1);
        assert_eq!(selection.total(), 3);
        assert!(!harness.click(&mut selection, luffy, "−"));
        assert_eq!(selection.count(luffy), 0);
        for expected in 1..=config::MAX_PER_SPECIES {
            assert!(!harness.click(&mut selection, luffy, "+"));
            assert_eq!(selection.count(luffy), expected);
        }
        assert!(!harness.click(&mut selection, luffy, "+"));
        assert_eq!(selection.count(luffy), config::MAX_PER_SPECIES);
        assert_eq!(selection.count(zoro), 1);
        assert_ne!(species_backdrop(luffy), species_backdrop(zoro));
    }

    struct FakeAutostart {
        state: std::cell::Cell<AutostartState>,
        failure: std::cell::RefCell<Option<String>>,
        toggles: std::cell::Cell<usize>,
    }

    impl FakeAutostart {
        fn new(state: AutostartState) -> Self {
            Self {
                state: std::cell::Cell::new(state),
                failure: std::cell::RefCell::new(None),
                toggles: std::cell::Cell::new(0),
            }
        }

        fn set_state(&self, state: AutostartState) {
            self.state.set(state);
        }

        fn fail_with(&self, message: &str) {
            *self.failure.borrow_mut() = Some(message.to_owned());
        }

        fn toggle_count(&self) -> usize {
            self.toggles.get()
        }
    }

    impl AutostartProvider for FakeAutostart {
        fn state(&self) -> AutostartState {
            self.state.get()
        }

        fn toggle(&self) -> Result<(), String> {
            self.toggles.set(self.toggles.get() + 1);
            if let Some(error) = self.failure.borrow().clone() {
                return Err(error);
            }
            let next = match autostart::toggle_action(self.state.get()) {
                autostart::AutostartAction::Enable => AutostartState::Enabled,
                autostart::AutostartAction::Disable => AutostartState::Disabled,
            };
            self.state.set(next);
            Ok(())
        }
    }

    struct HeadlessSelector {
        ctx: egui::Context,
        frames: Vec<Vec<egui::TextureHandle>>,
        time: f64,
        provider: FakeAutostart,
        autostart: AutostartView,
        update: SelectorUpdateState,
    }

    impl HeadlessSelector {
        fn new() -> Self {
            Self::with_provider(FakeAutostart::new(AutostartState::Disabled))
        }

        fn with_provider(provider: FakeAutostart) -> Self {
            let ctx = egui::Context::default();
            configure_style(&ctx);
            let texture = ctx.load_texture(
                "test-preview",
                egui::ColorImage::from_rgba_unmultiplied([1, 1], &[236, 132, 100, 255]),
                egui::TextureOptions::NEAREST,
            );
            let frames = Species::ALL.iter().map(|_| vec![texture.clone()]).collect();
            let autostart = AutostartView::load(&provider);
            Self {
                ctx,
                frames,
                time: 0.0,
                provider,
                autostart,
                update: SelectorUpdateState::default(),
            }
        }

        fn frame(
            &mut self,
            selection: &mut Selection,
            events: Vec<egui::Event>,
        ) -> (bool, egui::FullOutput) {
            self.time += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(WINDOW_WIDTH, WINDOW_HEIGHT),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let ctx = self.ctx.clone();
            let frames = &self.frames;
            let provider = &self.provider;
            let autostart = &mut self.autostart;
            let update = &mut self.update;
            let mut apply = false;
            let output = ctx.run(input, |ctx| {
                apply = render_selector(ctx, selection, frames, provider, autostart, update);
            });
            (apply, output)
        }

        fn button_center(
            &mut self,
            selection: &mut Selection,
            species: Species,
            sign: &str,
        ) -> egui::Pos2 {
            let (_, output) = self.frame(selection, Vec::new());
            button_center_in(&output, species.label(), sign)
        }

        fn click(&mut self, selection: &mut Selection, species: Species, sign: &str) -> bool {
            let center = self.button_center(selection, species, sign);
            self.click_at(selection, center)
        }

        fn click_at(&mut self, selection: &mut Selection, center: egui::Pos2) -> bool {
            self.frame(
                selection,
                vec![
                    egui::Event::PointerMoved(center),
                    egui::Event::PointerButton {
                        pos: center,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
            );
            let (apply, _) = self.frame(
                selection,
                vec![egui::Event::PointerButton {
                    pos: center,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::default(),
                }],
            );
            self.frame(
                selection,
                vec![egui::Event::PointerMoved(egui::pos2(1.0, 1.0))],
            );
            apply
        }
    }

    fn collect_text_shapes(shape: &egui::epaint::Shape, out: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::epaint::Shape::Text(text) => {
                out.push((text.galley.text().to_owned(), text.visual_bounding_rect()));
            }
            egui::epaint::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect_text_shapes(shape, out);
                }
            }
            _ => {}
        }
    }

    fn text_rects(output: &egui::FullOutput) -> Vec<(String, egui::Rect)> {
        let mut texts = Vec::new();
        for clipped in &output.shapes {
            collect_text_shapes(&clipped.shape, &mut texts);
        }
        texts
    }

    fn collect_rect_fills(shape: &egui::epaint::Shape, out: &mut Vec<(egui::Rect, Color32)>) {
        match shape {
            egui::epaint::Shape::Rect(rect) => out.push((rect.rect, rect.fill)),
            egui::epaint::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect_rect_fills(shape, out);
                }
            }
            _ => {}
        }
    }

    fn autostart_icon_fill(output: &egui::FullOutput, label: &str) -> Color32 {
        let label_rect = text_rects(output)
            .into_iter()
            .find(|(text, _)| text == label)
            .map(|(_, rect)| rect)
            .unwrap_or_else(|| panic!("label {label} not rendered"));
        let mut rects = Vec::new();
        for clipped in &output.shapes {
            collect_rect_fills(&clipped.shape, &mut rects);
        }
        rects
            .into_iter()
            .filter(|(rect, _)| {
                (rect.center().y - label_rect.center().y).abs() < 4.0
                    && rect.right() <= label_rect.left() + 1.0
                    && label_rect.left() - rect.right() < 20.0
                    && (12.0..=24.0).contains(&rect.width())
                    && (12.0..=24.0).contains(&rect.height())
            })
            .min_by(|a, b| {
                (a.0.right() - label_rect.left())
                    .abs()
                    .total_cmp(&(b.0.right() - label_rect.left()).abs())
            })
            .map(|(_, fill)| fill)
            .unwrap_or_else(|| panic!("checkbox icon for {label} not rendered"))
    }

    fn text_center_in(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
        text_rects(output)
            .into_iter()
            .find(|(text, _)| text == label)
            .map(|(_, rect)| rect.center())
            .unwrap_or_else(|| panic!("text {label} not rendered"))
    }

    fn button_center_in(output: &egui::FullOutput, label: &str, sign: &str) -> egui::Pos2 {
        let texts = text_rects(output);
        let label_rect = texts
            .iter()
            .find(|(text, _)| text == label)
            .map(|(_, rect)| *rect)
            .unwrap_or_else(|| panic!("label {label} not rendered"));
        let button_rect = texts
            .iter()
            .filter(|(text, _)| text == sign)
            .map(|(_, rect)| *rect)
            .filter(|rect| {
                let delta = rect.center() - label_rect.center();
                delta.y > 0.0 && delta.y < CARD_HEIGHT && delta.x.abs() < CARD_WIDTH * 0.5
            })
            .min_by(|a, b| {
                let da = (a.center().x - label_rect.center().x).abs();
                let db = (b.center().x - label_rect.center().x).abs();
                da.total_cmp(&db)
            })
            .unwrap_or_else(|| panic!("button {sign} for {label} not found"));
        button_rect.center()
    }

    #[test]
    fn clicking_counter_buttons_updates_selection_without_apply() {
        let mut harness = HeadlessSelector::new();
        let mut selection = Selection::default();
        assert_eq!(selection.count(Species::Cat), 1);
        assert_eq!(selection.count(Species::Dog), 0);

        let apply = harness.click(&mut selection, Species::Dog, "+");
        assert!(!apply, "changing a count must not trigger apply");
        assert_eq!(selection.count(Species::Dog), 1);

        let apply = harness.click(&mut selection, Species::Cat, "+");
        assert!(!apply);
        assert_eq!(selection.count(Species::Cat), 2);

        let apply = harness.click(&mut selection, Species::Cat, "−");
        assert!(!apply);
        assert_eq!(selection.count(Species::Cat), 1);

        let apply = harness.click(&mut selection, Species::Dog, "−");
        assert!(!apply);
        assert_eq!(selection.count(Species::Dog), 0);

        let apply = harness.click(&mut selection, Species::Dog, "−");
        assert!(!apply);
        assert_eq!(selection.count(Species::Dog), 0);
    }

    #[test]
    fn clicking_counters_respects_per_species_and_total_caps() {
        let mut harness = HeadlessSelector::new();
        let mut selection = Selection {
            cat: 0,
            dog: 0,
            cow: 0,
            horse: 0,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };

        for expected in 1..=config::MAX_PER_SPECIES {
            assert!(!harness.click(&mut selection, Species::Cat, "+"));
            assert_eq!(selection.count(Species::Cat), expected);
            assert_eq!(selection.total(), expected);
        }
        assert!(!harness.click(&mut selection, Species::Cat, "+"));
        assert_eq!(selection.count(Species::Cat), config::MAX_PER_SPECIES);
        assert_eq!(selection.total(), config::MAX_PER_SPECIES);

        selection = Selection {
            cat: 10,
            dog: 10,
            cow: 10,
            horse: 2,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        assert_eq!(selection.total(), config::MAX_TOTAL);
        assert!(!harness.click(&mut selection, Species::Chicken, "+"));
        assert_eq!(selection.count(Species::Chicken), 0);
        assert_eq!(selection.total(), config::MAX_TOTAL);

        assert!(!harness.click(&mut selection, Species::Horse, "−"));
        assert_eq!(selection.count(Species::Horse), 1);
        assert_eq!(selection.total(), config::MAX_TOTAL - 1);

        assert!(!harness.click(&mut selection, Species::Chicken, "+"));
        assert_eq!(selection.count(Species::Chicken), 1);
        assert_eq!(selection.total(), config::MAX_TOTAL);
    }

    #[test]
    fn clicking_apply_button_still_requests_apply_without_changing_selection() {
        let mut harness = HeadlessSelector::new();
        let mut selection = Selection {
            cat: 2,
            dog: 3,
            cow: 0,
            horse: 1,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        let (_, output) = harness.frame(&mut selection, Vec::new());
        let center = text_center_in(&output, APPLY_LABEL);
        assert!(harness.click_at(&mut selection, center));
        assert_eq!(
            selection,
            Selection {
                cat: 2,
                dog: 3,
                cow: 0,
                horse: 1,
                chicken: 0,
                luffy: 0,
                zoro: 0,
                sanji: 0,
                tomoe: 0,
                law: 0,
                messi: 0,
                cristiano: 0,
                leclerc: 0,
                pato: 0,
                ace: 0,
                spiderman: 0,
                arbolito: 0,
                asta: 0,
                duck_positions: Vec::new(),
                arbolito_positions: Vec::new(),
                install_prompt_declined_for: None,
            }
        );
    }

    #[test]
    fn clicking_autostart_checkbox_toggles_via_provider_and_renders_state() {
        let mut harness =
            HeadlessSelector::with_provider(FakeAutostart::new(AutostartState::Disabled));
        let mut selection = Selection::default();

        let (_, output) = harness.frame(&mut selection, Vec::new());
        assert_eq!(autostart_icon_fill(&output, AUTOSTART_LABEL), CARD_SURFACE);
        let center = text_center_in(&output, AUTOSTART_LABEL);
        assert!(!harness.click_at(&mut selection, center));
        assert_eq!(harness.provider.state(), AutostartState::Enabled);
        assert_eq!(harness.provider.toggle_count(), 1);
        assert_eq!(harness.autostart.state, AutostartState::Enabled);

        let (_, output) = harness.frame(&mut selection, Vec::new());
        assert_eq!(autostart_icon_fill(&output, AUTOSTART_LABEL), ACCENT);
        let center = text_center_in(&output, AUTOSTART_LABEL);
        assert!(!harness.click_at(&mut selection, center));
        assert_eq!(harness.provider.state(), AutostartState::Disabled);
        assert_eq!(harness.provider.toggle_count(), 2);

        let (_, output) = harness.frame(&mut selection, Vec::new());
        assert_eq!(autostart_icon_fill(&output, AUTOSTART_LABEL), CARD_SURFACE);
    }

    #[test]
    fn stale_autostart_renders_unchecked_and_click_enables_it() {
        let mut harness =
            HeadlessSelector::with_provider(FakeAutostart::new(AutostartState::StalePath));
        let mut selection = Selection::default();

        let (_, output) = harness.frame(&mut selection, Vec::new());
        assert_eq!(autostart_icon_fill(&output, AUTOSTART_LABEL), CARD_SURFACE);
        let center = text_center_in(&output, AUTOSTART_LABEL);
        assert!(!harness.click_at(&mut selection, center));
        assert_eq!(harness.provider.state(), AutostartState::Enabled);
        assert_eq!(harness.provider.toggle_count(), 1);

        let (_, output) = harness.frame(&mut selection, Vec::new());
        assert_eq!(autostart_icon_fill(&output, AUTOSTART_LABEL), ACCENT);
    }

    #[test]
    fn failed_autostart_toggle_shows_error_and_keeps_registry_state() {
        let mut harness =
            HeadlessSelector::with_provider(FakeAutostart::new(AutostartState::Enabled));
        harness.provider.fail_with("permiso denegado");
        let mut selection = Selection::default();

        let (_, output) = harness.frame(&mut selection, Vec::new());
        assert_eq!(autostart_icon_fill(&output, AUTOSTART_LABEL), ACCENT);
        let center = text_center_in(&output, AUTOSTART_LABEL);
        assert!(!harness.click_at(&mut selection, center));
        assert_eq!(harness.provider.toggle_count(), 1);
        assert_eq!(harness.provider.state(), AutostartState::Enabled);
        assert_eq!(harness.autostart.state, AutostartState::Enabled);

        let (_, output) = harness.frame(&mut selection, Vec::new());
        let error = autostart_error_message("permiso denegado");
        assert!(
            text_rects(&output).iter().any(|(text, _)| text == &error),
            "error message {error} not rendered"
        );
        assert_eq!(autostart_icon_fill(&output, AUTOSTART_LABEL), ACCENT);
        assert_eq!(harness.provider.state(), AutostartState::Enabled);
    }

    #[test]
    fn layout_fits_fixed_window_with_hint_checkbox_and_error_without_overlap() {
        let mut harness =
            HeadlessSelector::with_provider(FakeAutostart::new(AutostartState::Enabled));
        harness.provider.fail_with("permiso denegado");
        let mut selection = Selection::default();
        let (_, output) = harness.frame(&mut selection, Vec::new());
        let center = text_center_in(&output, AUTOSTART_LABEL);
        harness.click_at(&mut selection, center);
        let (_, output) = harness.frame(&mut selection, Vec::new());

        let texts = text_rects(&output);
        let error = autostart_error_message("permiso denegado");
        assert!(texts.iter().any(|(text, _)| text == FOOTER_HINT));
        assert!(texts.iter().any(|(text, _)| text == AUTOSTART_LABEL));
        assert!(texts.iter().any(|(text, _)| text == &error));
        let window = egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(WINDOW_WIDTH, WINDOW_HEIGHT),
        );
        for (text, rect) in &texts {
            assert!(
                window.contains_rect(*rect),
                "text {text} outside window: {rect:?}"
            );
        }
        for i in 0..texts.len() {
            for j in (i + 1)..texts.len() {
                let (text_a, rect_a) = &texts[i];
                let (text_b, rect_b) = &texts[j];
                let overlap = rect_a.intersect(*rect_b);
                assert!(
                    overlap.width() <= 0.5 || overlap.height() <= 0.5,
                    "text {text_a} {rect_a:?} overlaps {text_b} {rect_b:?}"
                );
            }
        }

        let mut rects = Vec::new();
        for clipped in &output.shapes {
            collect_rect_fills(&clipped.shape, &mut rects);
        }
        let footer = rects
            .iter()
            .find(|(rect, fill)| *fill == FOOTER_BG && rect.width() > WINDOW_WIDTH - 5.0)
            .map(|(rect, _)| *rect)
            .expect("footer background not found");
        for (rect, fill) in &rects {
            if *fill == CARD_SURFACE && rect.width() > 100.0 && rect.height() > 100.0 {
                assert!(
                    rect.intersect(footer).height() <= 0.5,
                    "card {rect:?} overlaps footer {footer:?}"
                );
            }
        }
    }

    #[test]
    fn selector_reads_autostart_on_open_and_refreshes_periodically_or_on_focus() {
        let provider = FakeAutostart::new(AutostartState::Enabled);
        let mut view = AutostartView::load(&provider);
        assert_eq!(view.state, AutostartState::Enabled);

        provider.set_state(AutostartState::Disabled);
        let mut last_refresh = 0.0;
        refresh_autostart_if_due(&provider, &mut view, &mut last_refresh, 1.0, false);
        assert_eq!(view.state, AutostartState::Enabled);
        refresh_autostart_if_due(&provider, &mut view, &mut last_refresh, 2.5, false);
        assert_eq!(view.state, AutostartState::Disabled);
        assert_eq!(last_refresh, 2.5);

        provider.set_state(AutostartState::StalePath);
        refresh_autostart_if_due(&provider, &mut view, &mut last_refresh, 2.6, true);
        assert_eq!(view.state, AutostartState::StalePath);
    }
}
