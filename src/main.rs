#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod behavior;
mod cli;
mod config;
mod icon;
mod ipc;
mod monitors;
mod pet;
mod selector;
mod sprite;
mod tray;
mod window;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use behavior::{BehaviorState, Xorshift64};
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
const SELECTOR_LAUNCH_RETRIES: usize = 20;
const SELECTOR_LAUNCH_RETRY_DELAY_MS: u64 = 50;

struct PetImages {
    right: Vec<Vec<Image>>,
    left: Vec<Vec<Image>>,
    width: u32,
    height: u32,
}

impl PetImages {
    fn build(species: Species) -> Self {
        let mut right = Vec::with_capacity(BehaviorState::ALL.len());
        let mut left = Vec::with_capacity(BehaviorState::ALL.len());
        let mut width = 0;
        let mut height = 0;
        for state in BehaviorState::ALL {
            let frames = sprite::frames_for(species, state);
            if state == BehaviorState::Idle {
                width = frames[0].width() * SPRITE_SCALE;
                height = frames[0].height() * SPRITE_SCALE;
            }
            let right_frames = frames
                .iter()
                .map(|frame| frame.render_premultiplied_bgra(SPRITE_SCALE))
                .collect();
            let left_frames = frames
                .iter()
                .map(|frame| {
                    frame
                        .flip_horizontal()
                        .render_premultiplied_bgra(SPRITE_SCALE)
                })
                .collect();
            right.push(right_frames);
            left.push(left_frames);
        }
        Self {
            right,
            left,
            width,
            height,
        }
    }

    fn frame_count(&self, state: BehaviorState) -> usize {
        self.right[state.index()].len()
    }

    fn image(&self, state: BehaviorState, facing_left: bool, frame: usize) -> &Image {
        let direction = if facing_left { &self.left } else { &self.right };
        &direction[state.index()][frame]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RenderKey {
    x: i32,
    y: i32,
    state: BehaviorState,
    facing_left: bool,
    frame: usize,
}

struct PetInstance {
    pet: Pet,
    window: PetWindow,
    images: PetImages,
    rendered: RenderKey,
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
        CliAction::Selector => {
            if let Err(message) = selector::run() {
                write_output(&format!("error: {message}\n"), true);
                std::process::exit(1);
            }
        }
        CliAction::Autostart => {
            if let Err(message) = run(None, None, false) {
                write_output(&format!("error: {message}\n"), true);
                std::process::exit(1);
            }
        }
        CliAction::Run { count, pets } => {
            if let Err(message) = run(count, pets, true) {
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
        use std::os::windows::io::FromRawHandle;
        use std::sync::Once;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::Console::{
            AttachConsole, GetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
        };

        fn write_handle(handle: HANDLE, bytes: &[u8]) -> bool {
            let mut file =
                std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_handle(handle.0) });
            file.write_all(bytes).is_ok()
        }

        static ATTACH_PARENT_CONSOLE: Once = Once::new();
        let std_handle = if to_stderr {
            STD_ERROR_HANDLE
        } else {
            STD_OUTPUT_HANDLE
        };
        if let Ok(handle) = unsafe { GetStdHandle(std_handle) } {
            if write_handle(handle, text.as_bytes()) {
                return;
            }
        }
        unsafe {
            ATTACH_PARENT_CONSOLE.call_once(|| {
                let _ = AttachConsole(ATTACH_PARENT_PROCESS);
            });
        }
        if let Ok(handle) = unsafe { GetStdHandle(std_handle) } {
            if write_handle(handle, text.as_bytes()) {
                return;
            }
        }
        if let Ok(mut console) = std::fs::OpenOptions::new().write(true).open("CONOUT$") {
            if console.write_all(text.as_bytes()).is_ok() {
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

fn run(
    count: Option<usize>,
    pets: Option<Vec<Species>>,
    allow_selector: bool,
) -> Result<(), String> {
    enable_dpi_awareness();
    let _main_instance = match ipc::acquire_instance_mutex(ipc::main_mutex_name())? {
        Some(guard) => guard,
        None => {
            match existing_instance_action(allow_selector) {
                ExistingInstanceAction::AskForSelector => ask_running_instance_for_selector(),
                ExistingInstanceAction::ExitSilently => {}
            }
            return Ok(());
        }
    };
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
    let mut rng = Xorshift64::new(now_seed);

    let show_selector_on_start = allow_selector && count.is_none() && pets.is_none();
    let initial_species = match (count, pets) {
        (_, Some(pets)) => pets,
        (Some(count), None) => (0..count).map(|_| random_species(&mut rng)).collect(),
        (None, None) => config::load_selection().species_list(),
    };

    let mut pets = Vec::with_capacity(initial_species.len());
    for (index, species) in initial_species.into_iter().enumerate() {
        pets.push(spawn_pet(&available, &mut rng, species, index)?);
    }

    let tray_sprite = icon::app_icon_sprite();
    let _tray = tray::TrayIcon::new(&tray_sprite)?;

    if show_selector_on_start {
        open_pet_selector();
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
        for message in tray::take_bridge_messages() {
            match message {
                ipc::BridgeMessage::OpenSelector => open_pet_selector(),
                ipc::BridgeMessage::Apply { selection } => {
                    apply_selection(&mut pets, &available, &mut rng, &selection)?;
                    if let Err(error) = config::save_selection(&selection) {
                        report_error(&format!(
                            "No se pudo guardar la selección de mascotas: {error}"
                        ));
                    }
                }
            }
        }
        for command in tray::take_commands() {
            match command {
                tray::TrayCommand::ChoosePets => open_pet_selector(),
                tray::TrayCommand::ToggleAutostart => {
                    if let Err(error) = autostart::toggle_current() {
                        report_error(&format!(
                            "No se pudo cambiar «Iniciar con Windows»: {error}"
                        ));
                    }
                }
                tray::TrayCommand::Exit => return Ok(false),
            }
        }
        for event in window::take_input_events() {
            match event {
                window::PetInputEvent::Start {
                    hwnd,
                    cursor_x,
                    cursor_y,
                } => {
                    if let Some(instance) = pets.iter_mut().find(|i| i.window.id() == hwnd) {
                        instance.pet.begin_drag(cursor_x, cursor_y);
                    }
                }
                window::PetInputEvent::Move {
                    hwnd,
                    cursor_x,
                    cursor_y,
                } => {
                    if let Some(instance) = pets.iter_mut().find(|i| i.window.id() == hwnd) {
                        instance.pet.drag_to(cursor_x, cursor_y);
                    }
                }
                window::PetInputEvent::End {
                    hwnd,
                    cursor_x,
                    cursor_y,
                } => {
                    if let Some(instance) = pets.iter_mut().find(|i| i.window.id() == hwnd) {
                        instance.pet.drag_to(cursor_x, cursor_y);
                        let pet_width = instance.images.width as i32;
                        instance.pet.release_drag(&available, pet_width);
                    }
                }
                window::PetInputEvent::Cancel { hwnd } => {
                    if let Some(instance) = pets.iter_mut().find(|i| i.window.id() == hwnd) {
                        let pet_width = instance.images.width as i32;
                        instance.pet.release_drag(&available, pet_width);
                    }
                }
            }
        }
        for instance in pets.iter_mut() {
            let pet_width = instance.images.width as i32;
            let pet_height = instance.images.height as i32;
            instance.pet.advance(&available, pet_width, pet_height);
            let state = instance.pet.state();
            let frame_count = instance.images.frame_count(state);
            instance.pet.update_frame(frame_count);
            let key = RenderKey {
                x: instance.pet.x,
                y: instance.pet.y,
                state,
                facing_left: instance.pet.facing_left,
                frame: instance.pet.frame,
            };
            if key != instance.rendered {
                let image =
                    instance
                        .images
                        .image(state, instance.pet.facing_left, instance.pet.frame);
                instance.window.update(key.x, key.y, image)?;
                instance.rendered = key;
            }
        }
        Ok(true)
    })
}

fn random_species(rng: &mut Xorshift64) -> Species {
    let index = (rng.next_u64() % Species::ALL.len() as u64) as usize;
    Species::ALL[index]
}

fn spawn_pet(
    available: &[MonitorInfo],
    rng: &mut Xorshift64,
    species: Species,
    index: usize,
) -> Result<PetInstance, String> {
    let monitor = available[index % available.len()];
    let t = rng.next_f64();
    let behavior_seed = rng.next_u64();
    let facing_left = rng.next_u64() & 1 == 0;

    let mut pet = Pet::new(0, 0, species, behavior_seed, facing_left);
    let images = PetImages::build(pet.species);
    let pet_width = images.width as i32;
    let pet_height = images.height as i32;
    let (x, y) = monitors::spawn_position(monitor.work, pet_width, pet_height, t);
    pet.x = x;
    pet.y = y;
    let state = pet.state();
    let frame_count = images.frame_count(state);
    pet.update_frame(frame_count);
    let frame = pet.frame;
    let image = images.image(state, pet.facing_left, frame);
    let pet_window = PetWindow::new(x, y, images.width, images.height)?;
    pet_window.update(x, y, image)?;
    let rendered = RenderKey {
        x,
        y,
        state,
        facing_left: pet.facing_left,
        frame,
    };
    Ok(PetInstance {
        pet,
        window: pet_window,
        images,
        rendered,
    })
}

fn apply_selection(
    pets: &mut Vec<PetInstance>,
    available: &[MonitorInfo],
    rng: &mut Xorshift64,
    selection: &config::Selection,
) -> Result<(), String> {
    let current_species: Vec<Species> = pets.iter().map(|instance| instance.pet.species).collect();
    let diff = config::diff_selection(&current_species, selection);
    let removal = config::removal_indices(&current_species, selection);
    if !removal.is_empty() {
        let mut removal_iter = removal.into_iter().peekable();
        let mut index = 0usize;
        pets.retain(|_| {
            let remove = removal_iter.peek().is_some_and(|&next| next == index);
            if remove {
                removal_iter.next();
            }
            index += 1;
            !remove
        });
    }
    let mut next_spawn_index = pets.len();
    for species in Species::ALL {
        for _ in 0..diff.spawn[species.index()] {
            let instance = spawn_pet(available, rng, species, next_spawn_index)?;
            next_spawn_index += 1;
            pets.push(instance);
        }
    }
    Ok(())
}

fn ask_running_instance_for_selector() {
    if let Some(tray_hwnd) = ipc::find_tray_window() {
        ipc::allow_foreground_to_window_owner(tray_hwnd);
    }
    if ipc::instance_mutex_exists(ipc::selector_mutex_name()) && ipc::focus_existing_selector() {
        return;
    }
    let message = ipc::BridgeMessage::OpenSelector;
    for attempt in 0..SELECTOR_LAUNCH_RETRIES {
        if ipc::send_to_tray(&message) {
            return;
        }
        if attempt + 1 < SELECTOR_LAUNCH_RETRIES {
            std::thread::sleep(Duration::from_millis(SELECTOR_LAUNCH_RETRY_DELAY_MS));
        }
    }
}

/// Launches the selector as a separate process using the same executable,
/// or restores and focuses the already-open selector instead of spawning a
/// second one.
fn open_pet_selector() {
    match selector_request_action(ipc::instance_mutex_exists(ipc::selector_mutex_name())) {
        SelectorRequestAction::FocusExisting => {
            ipc::focus_existing_selector();
        }
        SelectorRequestAction::SpawnNew => {
            if let Ok(exe) = std::env::current_exe() {
                if let Err(error) = std::process::Command::new(exe).arg("--selector").spawn() {
                    report_error(&format!(
                        "No se pudo abrir el selector de mascotas: {error}"
                    ));
                }
            }
        }
    }
}

fn report_error(message: &str) {
    #[cfg(debug_assertions)]
    eprintln!("{message}");
    #[cfg(not(debug_assertions))]
    unsafe {
        use windows::core::PCWSTR;
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
        let caption: Vec<u16> = "Mascota virtual"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let _ = MessageBoxW(
            None::<&windows::Win32::Foundation::HWND>,
            PCWSTR(text.as_ptr()),
            PCWSTR(caption.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExistingInstanceAction {
    AskForSelector,
    ExitSilently,
}

fn existing_instance_action(allow_selector: bool) -> ExistingInstanceAction {
    if allow_selector {
        ExistingInstanceAction::AskForSelector
    } else {
        ExistingInstanceAction::ExitSilently
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectorRequestAction {
    FocusExisting,
    SpawnNew,
}

fn selector_request_action(selector_running: bool) -> SelectorRequestAction {
    if selector_running {
        SelectorRequestAction::FocusExisting
    } else {
        SelectorRequestAction::SpawnNew
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_second_instance_exits_without_asking_for_selector() {
        assert_eq!(
            existing_instance_action(false),
            ExistingInstanceAction::ExitSilently
        );
        assert_eq!(
            existing_instance_action(true),
            ExistingInstanceAction::AskForSelector
        );
    }

    #[test]
    fn selector_request_focuses_existing_or_spawns_new() {
        assert_eq!(
            selector_request_action(false),
            SelectorRequestAction::SpawnNew
        );
        assert_eq!(
            selector_request_action(true),
            SelectorRequestAction::FocusExisting
        );
    }
}
