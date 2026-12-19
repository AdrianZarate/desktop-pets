#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod monitors;
mod pet;
mod sprite;
mod window;

use std::time::{SystemTime, UNIX_EPOCH};

use cli::CliAction;
use monitors::{MonitorInfo, Rect};
use pet::Pet;
use sprite::{Image, Species, SPRITE_SCALE};
use window::PetWindow;

use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{SetProcessDPIAware, SetTimer};

const FRAME_INTERVAL_MS: u32 = 33; // ~30 FPS

struct PetInstance {
    pet: Pet,
    window: PetWindow,
    images: Vec<Image>,
}

fn main() {
    let action = match cli::parse_args(std::env::args().skip(1)) {
        Ok(action) => action,
        Err(message) => {
            write_output(&format!("{message}\n"), true);
            write_output(cli::USAGE, true);
            std::process::exit(2);
        }
    };

    match action {
        CliAction::Help => write_output(cli::USAGE, false),
        CliAction::Run { count } => {
            if let Err(message) = run(count) {
                write_output(&format!("error: {message}\n"), true);
                std::process::exit(1);
            }
        }
    }
}

fn write_output(text: &str, to_stderr: bool) {
    #[cfg(not(debug_assertions))]
    {
        use std::io::Write;
        let attached = unsafe {
            windows::Win32::System::Console::AttachConsole(
                windows::Win32::System::Console::ATTACH_PARENT_PROCESS,
            )
            .is_ok()
        };
        if attached {
            if let Ok(mut console) = std::fs::OpenOptions::new().write(true).open("CONOUT$") {
                let _ = console.write_all(text.as_bytes());
                let _ = console.flush();
                return;
            }
        }
    }
    if to_stderr {
        eprint!("{text}");
    } else {
        print!("{text}");
    }
}

fn enable_dpi_awareness() {
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_err() {
            let _ = SetProcessDPIAware();
        }
    }
}

fn run(count: usize) -> Result<(), String> {
    enable_dpi_awareness();
    window::register_window_class()?;

    let mut available = monitors::enumerate_monitors();
    if available.is_empty() {
        available.push(MonitorInfo {
            monitor: Rect::new(0, 0, 1920, 1080),
            work: Rect::new(0, 0, 1920, 1080),
            primary: true,
        });
    }

    let now_seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x1234_5678_9abc_def0);
    let mut rng = Lcg::new(now_seed);

    let mut pets = Vec::with_capacity(count);
    for i in 0..count {
        let species = Species::Cat;
        let monitor = available[i % available.len()];
        let t = rng.next_f64();
        let pet = Pet::new(0, 0, species);
        let frames = sprite::frames_for(pet.species);
        let frames_ref: Vec<_> = frames
            .into_iter()
            .map(|frame| {
                if pet.facing_left {
                    frame.flip_horizontal()
                } else {
                    frame
                }
            })
            .collect();
        let images: Vec<Image> = frames_ref
            .iter()
            .map(|frame| frame.render_premultiplied_bgra(SPRITE_SCALE))
            .collect();
        let width = frames_ref[0].width() * SPRITE_SCALE;
        let height = frames_ref[0].height() * SPRITE_SCALE;
        let (x, y) = monitors::spawn_position(monitor.work, width as i32, height as i32, t);
        let pet = Pet::new(x, y, pet.species);
        let pet_window = PetWindow::new(x, y, width, height)?;
        pet_window.update(x, y, &images[pet.frame])?;
        pets.push(PetInstance {
            pet,
            window: pet_window,
            images,
        });
    }

    unsafe {
        let timer_id = SetTimer(
            None::<&windows::Win32::Foundation::HWND>,
            0,
            FRAME_INTERVAL_MS,
            None,
        );
        if timer_id == 0 {
            return Err("SetTimer failed".to_string());
        }
    }

    window::run_message_loop(|| {
        for instance in pets.iter_mut() {
            instance.pet.advance_animation(instance.images.len());
            instance.window.update(
                instance.pet.x,
                instance.pet.y,
                &instance.images[instance.pet.frame],
            )?;
        }
        Ok(())
    })
}

struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next_f64(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f64) / (u32::MAX as f64)
    }
}
