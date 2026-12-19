use std::time::Duration;

use eframe::egui;
use egui::{Color32, Margin, Rounding, Stroke};

use crate::behavior::BehaviorState;
use crate::config::{self, Selection};
use crate::ipc::{self, BridgeMessage};
use crate::sprite::{self, Image, Species};

pub const SELECTOR_TITLE: &str = "Mascota virtual — Elegí tus mascotas";
pub const APPLY_LABEL: &str = "Soltar mascotas";
pub const SELECTOR_HEADING: &str = "Elegí tus mascotas";
pub const FOOTER_HINT: &str = "Podés arrastrar a tus mascotas con el mouse";
const HEADER_SUBTITLE: &str = "Elegí cuántas mascotas querés soltar en tu pantalla";
const WINDOW_WIDTH: f32 = 640.0;
const WINDOW_HEIGHT: f32 = 560.0;
const PREVIEW_SCALE: u32 = 4;
const PREVIEW_SIZE: f32 = 128.0;
const CARD_WIDTH: f32 = 176.0;
const CARD_HEIGHT: f32 = 194.0;
const CARD_COLUMNS: usize = 3;
const CARD_SPACING: f32 = 14.0;
const ROW_GAP: f32 = 12.0;
const ANIMATION_FPS: f64 = 8.0;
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
}

impl SelectorApp {
    fn new(cc: &eframe::CreationContext<'_>, selection: Selection) -> Self {
        configure_style(&cc.egui_ctx);
        let mut preview_frames = Vec::with_capacity(Species::ALL.len());
        for species in Species::ALL {
            let frames = sprite::frames_for(species, BehaviorState::Walk);
            let textures = frames
                .iter()
                .enumerate()
                .map(|(index, frame)| {
                    let rendered = frame.render_premultiplied_bgra(PREVIEW_SCALE);
                    let color_image = bgra_premultiplied_to_color_image(&rendered);
                    cc.egui_ctx.load_texture(
                        format!("preview-{}-{index}", species.keyword()),
                        color_image,
                        egui::TextureOptions::NEAREST,
                    )
                })
                .collect();
            preview_frames.push(textures);
        }
        Self {
            selection,
            preview_frames,
        }
    }

    fn apply(&mut self) {
        let message = BridgeMessage::Apply {
            selection: self.selection,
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
) -> bool {
    let time = ctx.input(|input| input.time);
    let mut apply = false;

    egui::TopBottomPanel::top("header")
        .frame(egui::Frame::none().fill(BG).inner_margin(Margin {
            left: 24.0,
            right: 24.0,
            top: 10.0,
            bottom: 10.0,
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
                ui.label(
                    egui::RichText::new(HEADER_SUBTITLE)
                        .size(13.0)
                        .color(TEXT_MUTED),
                );
            });
        });

    egui::TopBottomPanel::bottom("footer")
        .frame(egui::Frame::none().fill(FOOTER_BG).inner_margin(Margin {
            left: 24.0,
            right: 24.0,
            top: 8.0,
            bottom: 8.0,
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
                });
            });
            ui.add_space(3.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(FOOTER_HINT)
                        .size(12.0)
                        .color(TEXT_MUTED),
                );
            });
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(BG).inner_margin(Margin {
            left: 16.0,
            right: 16.0,
            top: 10.0,
            bottom: 8.0,
        }))
        .show(ctx, |ui| {
            let content_width = ui.available_width();
            let card_row_width =
                CARD_WIDTH * CARD_COLUMNS as f32 + CARD_SPACING * (CARD_COLUMNS - 1) as f32;
            let first_row_pad = ((content_width - card_row_width) / 2.0).max(0.0);
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.add_space(first_row_pad);
                for (index, species) in Species::ALL[..CARD_COLUMNS].iter().enumerate() {
                    if index > 0 {
                        ui.add_space(CARD_SPACING);
                    }
                    species_card(
                        ui,
                        *species,
                        &preview_frames[species.index()],
                        time,
                        selection,
                    );
                }
            });

            ui.add_space(ROW_GAP);

            let bottom_row_width = CARD_WIDTH * 2.0 + CARD_SPACING;
            let second_row_pad = ((content_width - bottom_row_width) / 2.0).max(0.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.add_space(second_row_pad);
                for (index, species) in Species::ALL[CARD_COLUMNS..].iter().enumerate() {
                    if index > 0 {
                        ui.add_space(CARD_SPACING);
                    }
                    species_card(
                        ui,
                        *species,
                        &preview_frames[species.index()],
                        time,
                        selection,
                    );
                }
            });
        });

    apply
}

impl eframe::App for SelectorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let apply = render_selector(ctx, &mut self.selection, &self.preview_frames);
        if apply {
            self.apply();
        }
        ctx.request_repaint_after(Duration::from_millis(REPAINT_INTERVAL_MS));
    }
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
                        let frame_index = ((time * ANIMATION_FPS) as usize) % frames.len().max(1);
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
                            ui.add_space(25.0);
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
    fn spanish_ui_strings_match_spec() {
        assert_eq!(SELECTOR_TITLE, "Mascota virtual — Elegí tus mascotas");
        assert_eq!(APPLY_LABEL, "Soltar mascotas");
        assert_eq!(SELECTOR_HEADING, "Elegí tus mascotas");
        assert_eq!(FOOTER_HINT, "Podés arrastrar a tus mascotas con el mouse");
        assert_eq!(total_label(3), "Total: 3 / 32");
    }

    #[test]
    fn window_is_fixed_and_compact() {
        assert_eq!((WINDOW_WIDTH, WINDOW_HEIGHT), (640.0, 560.0));
        assert_eq!(CARD_COLUMNS, 3);
        assert_eq!(PREVIEW_SCALE, crate::sprite::SPRITE_SCALE + 1);
    }

    struct HeadlessSelector {
        ctx: egui::Context,
        frames: Vec<Vec<egui::TextureHandle>>,
        time: f64,
    }

    impl HeadlessSelector {
        fn new() -> Self {
            let ctx = egui::Context::default();
            configure_style(&ctx);
            let texture = ctx.load_texture(
                "test-preview",
                egui::ColorImage::from_rgba_unmultiplied([1, 1], &[236, 132, 100, 255]),
                egui::TextureOptions::NEAREST,
            );
            let frames = Species::ALL.iter().map(|_| vec![texture.clone()]).collect();
            Self {
                ctx,
                frames,
                time: 0.0,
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
            let frames = &self.frames;
            let mut apply = false;
            let output = self.ctx.run(input, |ctx| {
                apply = render_selector(ctx, selection, frames);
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
                out.push((
                    text.galley.text().to_owned(),
                    egui::Rect::from_min_size(text.pos, text.galley.size()),
                ));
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
            }
        );
    }
}
