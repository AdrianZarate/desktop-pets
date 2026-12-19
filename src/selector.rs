use std::time::Duration;

use eframe::egui;

use crate::behavior::BehaviorState;
use crate::config::{self, Selection};
use crate::ipc::{self, BridgeMessage};
use crate::sprite::{self, Image, Species, SPRITE_SCALE};

pub const SELECTOR_TITLE: &str = "Mascota virtual — Choose your pets";
pub const APPLY_LABEL: &str = "Release pets";
const PREVIEW_SIZE: f32 = 96.0;
const ANIMATION_FPS: f64 = 8.0;
const REPAINT_INTERVAL_MS: u64 = 100;

pub fn run() -> Result<(), String> {
    let _selector_instance = match ipc::acquire_instance_mutex(ipc::selector_mutex_name())? {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let selection = config::load_selection();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([460.0, 620.0])
            .with_min_inner_size([420.0, 520.0])
            .with_title(SELECTOR_TITLE),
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
        let mut preview_frames = Vec::with_capacity(Species::ALL.len());
        for species in Species::ALL {
            let frames = sprite::frames_for(species, BehaviorState::Walk);
            let textures = frames
                .iter()
                .enumerate()
                .map(|(index, frame)| {
                    let rendered = frame.render_premultiplied_bgra(SPRITE_SCALE);
                    let color_image = bgra_premultiplied_to_color_image(&rendered);
                    cc.egui_ctx.load_texture(
                        format!("preview-{}-{index}", species.label()),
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

impl eframe::App for SelectorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let preview_frames = &self.preview_frames;
        let mut selection = self.selection;
        let mut apply = false;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);
            ui.heading("Choose your pets");
            ui.add_space(8.0);
            egui::ScrollArea::vertical()
                .max_height(440.0)
                .show(ui, |ui| {
                    for (row, species) in Species::ALL.iter().copied().enumerate() {
                        let frames = &preview_frames[row];
                        let frame_index = ((ctx.input(|input| input.time) * ANIMATION_FPS)
                            as usize)
                            % frames.len().max(1);
                        let texture_id = frames[frame_index].id();
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.add(egui::Image::new((
                                    texture_id,
                                    egui::vec2(PREVIEW_SIZE, PREVIEW_SIZE),
                                )));
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(species.label()).strong().size(18.0),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        let count = selection.count(species);
                                        if ui
                                            .add_enabled(
                                                count > 0,
                                                egui::Button::new("−")
                                                    .min_size(egui::vec2(28.0, 28.0)),
                                            )
                                            .clicked()
                                        {
                                            selection.remove(species);
                                        }
                                        ui.add_space(6.0);
                                        ui.monospace(format!("{count}"));
                                        ui.add_space(6.0);
                                        if ui
                                            .add_enabled(
                                                selection.can_add(species),
                                                egui::Button::new("+")
                                                    .min_size(egui::vec2(28.0, 28.0)),
                                            )
                                            .clicked()
                                        {
                                            selection.add(species);
                                        }
                                    });
                                });
                            });
                        });
                        ui.add_space(8.0);
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Total pets: {} / {}",
                    selection.total(),
                    config::MAX_TOTAL
                ));
                ui.add_space(12.0);
                if ui
                    .add(egui::Button::new(APPLY_LABEL).min_size(egui::vec2(110.0, 30.0)))
                    .clicked()
                {
                    apply = true;
                }
            });
        });

        if apply {
            self.selection = selection;
            self.apply();
        }
        ctx.request_repaint_after(Duration::from_millis(REPAINT_INTERVAL_MS));
    }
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
