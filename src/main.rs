#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod behavior;
mod cli;
mod config;
mod cursor;
mod icon;
mod install;
mod ipc;
mod monitors;
mod pet;
mod reminder;
mod selector;
mod sprite;
mod tray;
mod update;
mod window;

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use behavior::{BehaviorState, Xorshift64, FRAME_INTERVAL_MS};
use cli::CliAction;
use monitors::{MonitorInfo, Rect};
use pet::Pet;
use sprite::{Image, Species};
use window::{should_reassert_topmost, LayeredFrame, PetWindow, TopmostTrigger};

use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{SetProcessDPIAware, SetTimer};

const MONITOR_RECHECK_INTERVAL_TICKS: u32 = 60; // ~2 s safety re-check
const SELECTOR_LAUNCH_RETRIES: usize = 20;
const SELECTOR_LAUNCH_RETRY_DELAY_MS: u64 = 50;

struct PetImages {
    right: Vec<Vec<Image>>,
    left: Vec<Vec<Image>>,
    /// Size of the species' base canvas box in screen pixels (physics box).
    width: u32,
    height: u32,
    species: Species,
    /// Cache key of the reminder bubble text baked into the duck's
    /// DuckReminder frames (`None` while no reminder text is set).
    reminder_text: Option<String>,
    /// Bumped whenever the reminder frames are rebuilt, so the same frame
    /// index with new bubble text still repaints the window.
    revision: u32,
}

impl PetImages {
    fn build(species: Species) -> Self {
        let scale = species.scale();
        let mut right = vec![Vec::new(); BehaviorState::ALL.len()];
        let mut left = vec![Vec::new(); BehaviorState::ALL.len()];
        for &state in species.states() {
            let frames = sprite::frames_for(species, state);
            right[state.index()] = frames
                .iter()
                .map(|frame| frame.render_premultiplied_bgra(scale))
                .collect();
            left[state.index()] = frames
                .iter()
                .map(|frame| frame.flip_horizontal().render_premultiplied_bgra(scale))
                .collect();
        }
        let (base_width, base_height) = species.canvas_size();
        Self {
            right,
            left,
            width: base_width * scale,
            height: base_height * scale,
            species,
            reminder_text: None,
            revision: 0,
        }
    }

    /// Rebuilds the duck's DuckReminder frames with the bubble text of the
    /// pending health reminder (or the bubble-less placeholder frames).
    fn set_reminder_text(&mut self, text: Option<&str>) {
        if self.species != Species::Duck || self.reminder_text.as_deref() == text {
            return;
        }
        self.reminder_text = text.map(str::to_string);
        let frames = match text {
            Some(text) => sprite::duck_reminder_frames(text),
            None => sprite::frames_for(Species::Duck, BehaviorState::DuckReminder),
        };
        let scale = self.species.scale();
        let flipped: Vec<sprite::Sprite> =
            frames.iter().map(sprite::Sprite::flip_horizontal).collect();
        self.right[BehaviorState::DuckReminder.index()] = frames
            .iter()
            .map(|frame| frame.render_premultiplied_bgra(scale))
            .collect();
        self.left[BehaviorState::DuckReminder.index()] = flipped
            .iter()
            .map(|frame| frame.render_premultiplied_bgra(scale))
            .collect();
        self.revision = self.revision.wrapping_add(1);
    }

    fn frame_count(&self, state: BehaviorState) -> usize {
        self.right[state.index()].len()
    }

    fn image(&self, state: BehaviorState, facing_left: bool, frame: usize) -> &Image {
        let direction = if facing_left { &self.left } else { &self.right };
        &direction[state.index()][frame]
    }

    /// Screen top-left for a frame so the character stays anchored on the
    /// pet box floor even when the frame is wider or taller than the box.
    fn origin(
        &self,
        pet_x: i32,
        pet_y: i32,
        state: BehaviorState,
        facing_left: bool,
        frame: usize,
    ) -> (i32, i32) {
        let image = self.image(state, facing_left, frame);
        sprite::frame_origin(
            self.species,
            pet_x,
            pet_y,
            image.width,
            image.height,
            facing_left,
        )
    }
}

struct PetInstance {
    pet: Pet,
    window: PetWindow,
    images: PetImages,
    rendered: LayeredFrame,
    /// Scratch bitmap for Spiderman's runtime web frames (pet + full web line).
    web_image: Image,
    /// Inputs of the last composed web frame; unchanged inputs skip the
    /// recompose and layered-window upload.
    web_inputs: Option<WebFrameInputs>,
    /// Bumped on every web composite so LayeredFrame repaints even when the
    /// enlarged box position, state and frame index stay the same.
    web_revision: u32,
}

/// Inputs that determine the composed web frame pixels: the sprite position
/// inside the work area, the displayed frame, the expanded web box with its
/// anchor point, and the sprite images revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WebFrameInputs {
    pet_x: i32,
    pet_y: i32,
    state: BehaviorState,
    facing_left: bool,
    frame: usize,
    web: pet::WebFrame,
    revision: u32,
}

/// Whether the runtime web frame must be recomposed and uploaded this tick.
fn web_frame_needs_recompose(
    previous: Option<&WebFrameInputs>,
    current: &WebFrameInputs,
) -> bool {
    previous != Some(current)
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

    let plain_interactive_start = install::is_plain_interactive_start(&action);
    match action {
        CliAction::Help => write_output(cli::USAGE, false),
        CliAction::Selector => {
            if let Err(message) = selector::run() {
                write_output(&format!("error: {message}\n"), true);
                std::process::exit(1);
            }
        }
        CliAction::Autostart => {
            if let Err(message) = run(None, None, false, None, false) {
                write_output(&format!("error: {message}\n"), true);
                std::process::exit(1);
            }
        }
        CliAction::Run { count, pets } => {
            if plain_interactive_start
                && install::run_first_run_flow() == install::FirstRunOutcome::Exit
            {
                return;
            }
            if let Err(message) = run(count, pets, true, None, false) {
                write_output(&format!("error: {message}\n"), true);
                std::process::exit(1);
            }
        }
        CliAction::Updated {
            from_pid,
            open_selector,
        } => {
            if let Err(message) = run(None, None, false, Some(from_pid), open_selector) {
                write_output(&format!("error: {message}\n"), true);
                std::process::exit(1);
            }
        }
        CliAction::CheckUpdate => match update::check_latest_release() {
            Ok(outcome) => write_output(&update::format_check_update(&outcome), false),
            Err(detail) => {
                write_output(
                    &format!("No se pudo buscar actualizaciones: {detail}\n"),
                    true,
                );
                std::process::exit(1);
            }
        },
        CliAction::Version => write_output(&cli::version_output(), false),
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
    updated_from: Option<u32>,
    open_selector_flag: bool,
) -> Result<(), String> {
    enable_dpi_awareness();
    window::register_window_class()?;
    let mut update_handshake_ok = false;
    if let Some(pid) = updated_from {
        let _ = config::load_selection();
        Species::ALL
            .iter()
            .for_each(|species| drop(PetImages::build(*species)));
        update::signal_update_ready(pid);
        if !update::wait_for_process_exit(pid, update::UPDATED_FROM_WAIT_MS) {
            report_error(update::OLD_INSTANCE_RUNNING_MESSAGE);
            return Ok(());
        }
        update_handshake_ok = true;
    }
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
    let current_exe = std::env::current_exe().ok();
    let mut startup = StartupRollback(
        if updated_from.is_some() {
            current_exe.clone()
        } else {
            None
        },
        Some(_main_instance),
        updated_from.is_some(),
    );

    let mut available = available_monitors();

    let now_seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x1234_5678_9abc_def0);
    let mut rng = Xorshift64::new(now_seed);

    let saved_selection = config::load_selection();
    let show_selector_on_start = (allow_selector && count.is_none() && pets.is_none())
        || open_selector_after_update(
            updated_from.is_some(),
            open_selector_flag,
            update_handshake_ok,
        );
    let persist_moves = selection_comes_from_saved(count, pets.as_deref());
    let initial_species = match (count, pets) {
        (_, Some(pets)) => pets,
        (Some(count), None) => (0..count).map(|_| random_species(&mut rng)).collect(),
        (None, None) => saved_selection.species_list(),
    };

    // Duck and Arbolito persist their dropped positions; the other species
    // keep roaming and ignore saved positions.
    let mut pets = Vec::with_capacity(initial_species.len());
    let (duck_w, duck_h) = species_pixel_size(Species::Duck);
    let mut duck_occupied: Vec<(i32, i32)> = Vec::new();
    let mut duck_index = 0usize;
    let (arbolito_w, arbolito_h) = species_pixel_size(Species::Arbolito);
    let mut arbolito_occupied: Vec<(i32, i32)> = Vec::new();
    let mut arbolito_index = 0usize;
    for (index, species) in initial_species.into_iter().enumerate() {
        let forced_position = if species == Species::Duck {
            let saved = saved_selection
                .duck_positions
                .get(duck_index)
                .map(|position| (position.x, position.y));
            let position =
                monitors::restore_duck_position(&available, saved, duck_w, duck_h, &duck_occupied)
                    .unwrap_or((0, 0));
            duck_occupied.push(position);
            duck_index += 1;
            Some(position)
        } else if species == Species::Arbolito {
            let saved = saved_selection
                .arbolito_positions
                .get(arbolito_index)
                .map(|position| (position.x, position.y));
            let position = monitors::restore_arbolito_position(
                &available,
                saved,
                arbolito_w,
                arbolito_h,
                &arbolito_occupied,
            )
            .unwrap_or((0, 0));
            arbolito_occupied.push(position);
            arbolito_index += 1;
            Some(position)
        } else {
            None
        };
        pets.push(spawn_pet(
            &available,
            &mut rng,
            species,
            index,
            forced_position,
        )?);
    }

    let tray_sprite = icon::app_icon_sprite();
    let tray = tray::TrayIcon::new(&tray_sprite)?;

    if updated_from.is_some() {
        tray.balloon(&update::updated_balloon(env!("CARGO_PKG_VERSION")), false);
    }
    update::spawn_periodic_checker();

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
    startup.2 = false;
    if let Some(exe) = &current_exe {
        update::spawn_stale_old_cleanup(exe);
    }

    let mut monitor_recheck_ticks: u32 = 0;
    let mut topmost_ticks_since: u32 = 0;
    let mut update_state = MainUpdateState::default();
    let reminders_start = SystemTime::now();
    let mut reminders = reminder::Reminders::new();
    window::run_message_loop(|| {
        let refresh_requested = tray::take_monitor_refresh_request();
        monitor_recheck_ticks = monitor_recheck_ticks.saturating_add(1);
        if refresh_requested || monitor_recheck_ticks >= MONITOR_RECHECK_INTERVAL_TICKS {
            monitor_recheck_ticks = 0;
            refresh_monitors(&mut available, &mut pets);
        }
        for event in update::take_events() {
            match event {
                update::UpdateEvent::CheckFinished {
                    on_demand,
                    auto_install,
                    result,
                } => match result {
                    Ok(outcome) => {
                        let installable =
                            handle_check_outcome(&mut update_state, outcome, on_demand, &tray);
                        if auto_install {
                            if let Some(installable) = installable {
                                let open_selector = update_state.open_selector_after_install;
                                update_state.open_selector_after_install = false;
                                request_install(
                                    &mut update_state,
                                    &pets,
                                    &tray,
                                    current_exe.as_deref(),
                                    installable,
                                    open_selector,
                                );
                            }
                        }
                    }
                    Err(detail) => {
                        debug_log(&format!("update check failed: {detail}"));
                        if on_demand {
                            tray.balloon(update::SEARCH_FAILED_BALLOON, true);
                        }
                    }
                },
                update::UpdateEvent::InstallFinished(result) => match result {
                    Ok(()) => {
                        ipc::close_selector_window();
                        return Ok(false);
                    }
                    Err(detail) => {
                        debug_log(&format!("update install failed: {detail}"));
                        update_state.installing = false;
                        tray.balloon(&update::install_error_balloon(&detail), true);
                    }
                },
            }
        }
        for message in tray::take_bridge_messages() {
            match message {
                ipc::BridgeMessage::OpenSelector => open_pet_selector(),
                ipc::BridgeMessage::Apply { mut selection } => {
                    apply_selection(&mut pets, &available, &mut rng, &selection)?;
                    selection.duck_positions = duck_positions_of(&pets);
                    selection.arbolito_positions = arbolito_positions_of(&pets);
                    if let Err(error) = config::save_selection(&selection) {
                        report_error(&format!(
                            "No se pudo guardar la selección de mascotas: {error}"
                        ));
                    }
                }
                ipc::BridgeMessage::InstallUpdate => {
                    trigger_install(
                        &mut update_state,
                        &pets,
                        &tray,
                        current_exe.as_deref(),
                        true,
                    );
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
                tray::TrayCommand::SearchUpdates => update::spawn_check(true, false),
                tray::TrayCommand::InstallUpdate => {
                    trigger_install(
                        &mut update_state,
                        &pets,
                        &tray,
                        current_exe.as_deref(),
                        false,
                    );
                }
                tray::TrayCommand::Uninstall => {
                    if install::run_uninstall_flow() {
                        ipc::close_selector_window();
                        return Ok(false);
                    }
                }
                tray::TrayCommand::Exit => return Ok(false),
            }
        }
        let mut raised_this_tick = false;
        let mut duck_ack_click: Option<usize> = None;
        for event in window::take_input_events() {
            match event {
                window::PetInputEvent::Start {
                    hwnd,
                    cursor_x,
                    cursor_y,
                } => {
                    if let Some(instance) = pets.iter_mut().find(|i| i.window.id() == hwnd) {
                        instance.pet.begin_drag(cursor_x, cursor_y);
                        if should_reassert_topmost(
                            TopmostTrigger::DragStart,
                            topmost_ticks_since,
                            tray::is_menu_open(),
                        ) {
                            instance.window.raise_topmost();
                            raised_this_tick = true;
                        }
                    }
                }
                window::PetInputEvent::Move {
                    hwnd,
                    cursor_x,
                    cursor_y,
                } => {
                    if let Some(instance) = pets.iter_mut().find(|i| i.window.id() == hwnd) {
                        let pet_width = instance.images.width as i32;
                        instance
                            .pet
                            .drag_to_with_monitors(&available, cursor_x, cursor_y, pet_width);
                    }
                }
                window::PetInputEvent::End {
                    hwnd,
                    cursor_x,
                    cursor_y,
                } => {
                    let mut position_persisted = false;
                    if let Some(index) = pets.iter().position(|i| i.window.id() == hwnd) {
                        let instance = &mut pets[index];
                        instance.pet.drag_to(cursor_x, cursor_y);
                        let pet_width = instance.images.width as i32;
                        let pet_height = instance.images.height as i32;
                        let clicked = instance.pet.release_drag(&available, pet_width, pet_height);
                        position_persisted = matches!(
                            instance.pet.species,
                            Species::Duck | Species::Arbolito
                        );
                        if clicked {
                            duck_ack_click = Some(index);
                        }
                    }
                    if position_persisted {
                        persist_positions(
                            duck_positions_of(&pets),
                            arbolito_positions_of(&pets),
                            persist_moves,
                        );
                    }
                }
                window::PetInputEvent::Cancel { hwnd } => {
                    let mut position_persisted = false;
                    if let Some(index) = pets.iter().position(|i| i.window.id() == hwnd) {
                        let instance = &mut pets[index];
                        let pet_width = instance.images.width as i32;
                        let pet_height = instance.images.height as i32;
                        instance.pet.cancel_drag(&available, pet_width, pet_height);
                        position_persisted = matches!(
                            instance.pet.species,
                            Species::Duck | Species::Arbolito
                        );
                    }
                    if position_persisted {
                        persist_positions(
                            duck_positions_of(&pets),
                            arbolito_positions_of(&pets),
                            persist_moves,
                        );
                    }
                }
            }
        }
        // Duck health reminders follow wall-clock time, always on, and only
        // while at least one duck is on screen (the first duck shows them).
        let now = elapsed_since(reminders_start);
        let display_duck = reminder_display_duck(pets.iter().map(|i| &i.pet.species));
        let mut pending = reminders.sync(now, display_duck.is_some());
        if !pending.is_empty() && duck_ack_click.is_some() && duck_ack_click == display_duck {
            reminders.acknowledge(now);
            pending = reminders.pending(now);
        }
        let reminder_text = reminder::bubble_text(&pending);
        let mut arbolito_landed = false;
        for (index, instance) in pets.iter_mut().enumerate() {
            if instance.pet.species == Species::Duck {
                let shows = Some(index) == display_duck;
                instance.images.set_reminder_text(if shows {
                    reminder_text.as_deref()
                } else {
                    None
                });
                instance
                    .pet
                    .set_reminder_pending(shows && reminder_text.is_some());
            }
            let was_falling = instance.pet.state() == BehaviorState::Falling;
            let pet_width = instance.images.width as i32;
            let pet_height = instance.images.height as i32;
            instance.pet.advance(&available, pet_width, pet_height);
            let just_landed = was_falling && instance.pet.state() != BehaviorState::Falling;
            if just_landed && instance.pet.species == Species::Arbolito {
                arbolito_landed = true;
            }
            let state = instance.pet.state();
            let frame_count = instance.images.frame_count(state);
            instance.pet.update_frame(frame_count);
            let facing_left = instance.pet.facing_left;
            let frame = instance.pet.frame;
            if let Some(web) = instance.pet.web_frame() {
                let inputs = WebFrameInputs {
                    pet_x: instance.pet.x,
                    pet_y: instance.pet.y,
                    state,
                    facing_left,
                    frame,
                    web,
                    revision: instance.images.revision,
                };
                if web_frame_needs_recompose(instance.web_inputs.as_ref(), &inputs) {
                    let sprite_image = instance.images.image(state, facing_left, frame);
                    let (grip_dx, grip_dy) =
                        sprite::spiderman_web_grip_offset(state, facing_left, frame)
                            .unwrap_or((pet_width / 2, 0));
                    let grip = (instance.pet.x + grip_dx, instance.pet.y + grip_dy);
                    let anchor = (web.anchor.0 - web.left, web.anchor.1 - web.top);
                    let grip_in_frame = (grip.0 - web.left, grip.1 - web.top);
                    let sprite_position =
                        (instance.pet.x - web.left, instance.pet.y - web.top);
                    sprite::compose_web_frame(
                        &mut instance.web_image,
                        web.width,
                        web.height,
                        sprite_image,
                        sprite_position,
                        anchor,
                        grip_in_frame,
                    );
                    instance.web_revision = instance.web_revision.wrapping_add(1);
                    let key = LayeredFrame::new(
                        web.left,
                        web.top,
                        state,
                        facing_left,
                        frame,
                        &instance.web_image,
                    )
                    .with_revision(instance.images.revision ^ instance.web_revision);
                    if key.needs_update(&instance.rendered) {
                        instance.window.update_with_sprite_hit(
                            key,
                            &instance.web_image,
                            sprite_image,
                            sprite_position,
                        )?;
                        instance.rendered = key;
                    }
                    instance.web_inputs = Some(inputs);
                }
            } else {
                instance.web_inputs = None;
                let (raw_x, y) = instance.images.origin(
                    instance.pet.x,
                    instance.pet.y,
                    state,
                    facing_left,
                    frame,
                );
                let image = instance.images.image(state, facing_left, frame);
                let x = monitors::clamp_frame_x(
                    &available,
                    instance.pet.x + pet_width / 2,
                    raw_x,
                    image.width as i32,
                );
                let key = LayeredFrame::new(x, y, state, facing_left, frame, image)
                    .with_revision(instance.images.revision);
                if key.needs_update(&instance.rendered) {
                    instance.window.update(key, image)?;
                    instance.rendered = key;
                }
            }
            instance.window.sync_web_click_through(
                instance.pet.web_frame().is_some(),
                state == BehaviorState::Dragged,
            );
            if just_landed
                && should_reassert_topmost(
                    TopmostTrigger::Landed,
                    topmost_ticks_since,
                    tray::is_menu_open(),
                )
            {
                instance.window.raise_topmost();
                raised_this_tick = true;
            }
        }
        if arbolito_landed {
            persist_positions(
                duck_positions_of(&pets),
                arbolito_positions_of(&pets),
                persist_moves,
            );
        }
        if raised_this_tick {
            topmost_ticks_since = 0;
        } else {
            topmost_ticks_since = topmost_ticks_since.saturating_add(1);
            if should_reassert_topmost(
                TopmostTrigger::Tick,
                topmost_ticks_since,
                tray::is_menu_open(),
            ) {
                for instance in pets.iter() {
                    instance.window.raise_topmost();
                }
                topmost_ticks_since = 0;
            }
        }
        Ok(true)
    })
}

fn available_monitors() -> Vec<MonitorInfo> {
    let mut available = monitors::enumerate_monitors();
    if available.is_empty() {
        available.push(MonitorInfo {
            monitor: Rect::new(0, 0, 1920, 1080),
            work: Rect::new(0, 0, 1920, 1080),
            primary: true,
        });
    }
    available
}

fn refresh_monitors(available: &mut Vec<MonitorInfo>, pets: &mut [PetInstance]) {
    let latest = available_monitors();
    if !monitors::monitor_lists_differ(available, &latest) {
        return;
    }
    for instance in pets.iter_mut() {
        let pet_width = instance.images.width as i32;
        let pet_height = instance.images.height as i32;
        instance
            .pet
            .adjust_to_monitors(available, &latest, pet_width, pet_height);
    }
    *available = latest;
}

fn random_species(rng: &mut Xorshift64) -> Species {
    let index = (rng.next_u64() % Species::ALL.len() as u64) as usize;
    Species::ALL[index]
}

fn species_pixel_size(species: Species) -> (i32, i32) {
    let (width, height) = species.canvas_size();
    let scale = species.scale();
    ((width * scale) as i32, (height * scale) as i32)
}

fn positions_of_species(pets: &[PetInstance], species: Species) -> Vec<config::DuckPosition> {
    pets.iter()
        .filter(|instance| instance.pet.species == species)
        .map(|instance| config::DuckPosition {
            x: instance.pet.x,
            y: instance.pet.y,
        })
        .collect()
}

fn duck_positions_of(pets: &[PetInstance]) -> Vec<config::DuckPosition> {
    positions_of_species(pets, Species::Duck)
}

fn arbolito_positions_of(pets: &[PetInstance]) -> Vec<config::DuckPosition> {
    positions_of_species(pets, Species::Arbolito)
}

fn persist_positions(
    duck_positions: Vec<config::DuckPosition>,
    arbolito_positions: Vec<config::DuckPosition>,
    from_saved_selection: bool,
) {
    if !from_saved_selection {
        return;
    }
    let mut selection = config::load_selection();
    selection.duck_positions = duck_positions;
    selection.arbolito_positions = arbolito_positions;
    if let Err(error) = config::save_selection(&selection) {
        report_error(&format!(
            "No se pudo guardar la posición de las mascotas: {error}"
        ));
    }
}

/// Index of the duck that shows the health reminder bubble: only the first
/// duck on screen shows them, even when several ducks are running.
fn reminder_display_duck<'a>(species: impl IntoIterator<Item = &'a Species>) -> Option<usize> {
    species
        .into_iter()
        .position(|species| *species == Species::Duck)
}

/// Whether the running pets come from the saved selection (no explicit
/// `--count`/`--pets` CLI arguments). An ad-hoc CLI run must never overwrite
/// the user's saved duck positions.
fn selection_comes_from_saved(count: Option<usize>, pets: Option<&[Species]>) -> bool {
    count.is_none() && pets.is_none()
}

/// Wall-clock time elapsed since `start`; a backward clock step reads as zero
/// until the clock passes `start` again (the reminder schedule treats the
/// backward step as zero elapsed and continues from the new reading).
fn elapsed_since(start: SystemTime) -> Duration {
    SystemTime::now()
        .duration_since(start)
        .unwrap_or(Duration::ZERO)
}

/// Facing for a newly spawned pet: a duck faces the centre of the monitor it
/// sits on, while every other species keeps its random walking direction.
fn spawn_facing_left(
    species: Species,
    monitors: &[MonitorInfo],
    x: i32,
    pet_w: i32,
    random_left: bool,
) -> bool {
    if species == Species::Duck {
        monitors::faces_left_toward_centre(monitors, x, pet_w)
    } else {
        random_left
    }
}

fn spawn_pet(
    available: &[MonitorInfo],
    rng: &mut Xorshift64,
    species: Species,
    index: usize,
    forced_position: Option<(i32, i32)>,
) -> Result<PetInstance, String> {
    let monitor = available[index % available.len()];
    let t = rng.next_f64();
    let behavior_seed = rng.next_u64();
    let facing_left = rng.next_u64() & 1 == 0;

    let mut pet = Pet::new(0, 0, species, behavior_seed, facing_left);
    let images = PetImages::build(pet.species);
    let pet_width = images.width as i32;
    let pet_height = images.height as i32;
    let (x, y) = match forced_position {
        Some(position) => position,
        None => monitors::spawn_position(monitor.work, pet_width, pet_height, t),
    };
    pet.x = x;
    pet.y = y;
    pet.facing_left = spawn_facing_left(species, available, x, pet_width, facing_left);
    let state = pet.state();
    let frame_count = images.frame_count(state);
    pet.update_frame(frame_count);
    let frame = pet.frame;
    let image = images.image(state, pet.facing_left, frame);
    let mut pet_window = PetWindow::new(x, y, images.width, images.height)?;
    let (raw_ox, oy) = images.origin(x, y, state, pet.facing_left, frame);
    let ox = monitors::clamp_frame_x(available, x + pet_width / 2, raw_ox, image.width as i32);
    let rendered = LayeredFrame::new(ox, oy, state, pet.facing_left, frame, image);
    pet_window.update(rendered, image)?;
    Ok(PetInstance {
        pet,
        window: pet_window,
        images,
        rendered,
        web_image: Image {
            width: 0,
            height: 0,
            bgra: Vec::new(),
        },
        web_inputs: None,
        web_revision: 0,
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
    let saved_selection = config::load_selection();
    let (duck_w, duck_h) = species_pixel_size(Species::Duck);
    let mut duck_occupied: Vec<(i32, i32)> = pets
        .iter()
        .filter(|instance| instance.pet.species == Species::Duck)
        .map(|instance| (instance.pet.x, instance.pet.y))
        .collect();
    let mut duck_index = duck_occupied.len();
    let (arbolito_w, arbolito_h) = species_pixel_size(Species::Arbolito);
    let mut arbolito_occupied: Vec<(i32, i32)> = pets
        .iter()
        .filter(|instance| instance.pet.species == Species::Arbolito)
        .map(|instance| (instance.pet.x, instance.pet.y))
        .collect();
    let mut arbolito_index = arbolito_occupied.len();
    let mut next_spawn_index = pets.len();
    for species in Species::ALL {
        for _ in 0..diff.spawn[species.index()] {
            let forced_position = if species == Species::Duck {
                let saved = saved_selection
                    .duck_positions
                    .get(duck_index)
                    .map(|position| (position.x, position.y));
                let position = monitors::restore_duck_position(
                    available,
                    saved,
                    duck_w,
                    duck_h,
                    &duck_occupied,
                )
                .unwrap_or((0, 0));
                duck_occupied.push(position);
                duck_index += 1;
                Some(position)
            } else if species == Species::Arbolito {
                let saved = saved_selection
                    .arbolito_positions
                    .get(arbolito_index)
                    .map(|position| (position.x, position.y));
                let position = monitors::restore_arbolito_position(
                    available,
                    saved,
                    arbolito_w,
                    arbolito_h,
                    &arbolito_occupied,
                )
                .unwrap_or((0, 0));
                arbolito_occupied.push(position);
                arbolito_index += 1;
                Some(position)
            } else {
                None
            };
            let instance = spawn_pet(available, rng, species, next_spawn_index, forced_position)?;
            next_spawn_index += 1;
            pets.push(instance);
        }
    }
    for instance in pets.iter_mut() {
        let pet_width = instance.images.width as i32;
        instance.pet.sync_duck_facing(available, pet_width);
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

struct StartupRollback(Option<PathBuf>, Option<ipc::InstanceGuard>, bool);

impl Drop for StartupRollback {
    fn drop(&mut self) {
        if !self.2 {
            return;
        }
        self.1 = None;
        if let Some(exe) = &self.0 {
            let _ = update::restore_old_exe_with(exe, |path| {
                rollback_relaunch_command(path)
                    .spawn()
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            });
        }
    }
}

fn rollback_relaunch_command(path: &Path) -> std::process::Command {
    let mut command = std::process::Command::new(path);
    command.arg("--autostart");
    command
}

fn debug_log(message: &str) {
    #[cfg(debug_assertions)]
    eprintln!("{message}");
    #[cfg(not(debug_assertions))]
    let _ = message;
}

#[derive(Default)]
struct MainUpdateState {
    outcome: Option<update::CheckOutcome>,
    notified_version: Option<update::Version>,
    installing: bool,
    open_selector_after_install: bool,
}

fn installable_from_state(state: &MainUpdateState) -> Option<update::InstallableUpdate> {
    match &state.outcome {
        Some(update::CheckOutcome::Available {
            installable: Some(installable),
            ..
        }) => Some(installable.clone()),
        _ => None,
    }
}

fn handle_check_outcome(
    state: &mut MainUpdateState,
    outcome: update::CheckOutcome,
    on_demand: bool,
    tray: &tray::TrayIcon,
) -> Option<update::InstallableUpdate> {
    match outcome {
        update::CheckOutcome::UpToDate { latest } => {
            tray::set_available_update(None);
            if on_demand {
                tray.balloon(&update::up_to_date_balloon(&latest), false);
            }
            state.outcome = Some(update::CheckOutcome::UpToDate { latest });
            None
        }
        update::CheckOutcome::Available {
            version,
            release_page,
            installable,
        } => {
            let installable_for_result = installable.clone();
            tray::set_available_update(installable.as_ref().map(|_| version.tag()));
            let already_notified = state.notified_version == Some(version);
            if !already_notified || on_demand {
                state.notified_version = Some(version);
                match &installable {
                    Some(_) => tray.balloon(&update::newer_balloon(&version), false),
                    None => tray.balloon(
                        &update::newer_without_assets_balloon(&version, &release_page),
                        false,
                    ),
                }
            }
            state.outcome = Some(update::CheckOutcome::Available {
                version,
                release_page,
                installable,
            });
            installable_for_result
        }
    }
}

fn request_install(
    state: &mut MainUpdateState,
    pets: &[PetInstance],
    tray: &tray::TrayIcon,
    current_exe: Option<&Path>,
    installable: update::InstallableUpdate,
    open_selector: bool,
) {
    if state.installing {
        tray.balloon(update::INSTALLING_BALLOON, true);
        return;
    }
    let running = config::Selection::from_species(pets.iter().map(|instance| instance.pet.species));
    // Save running pets only when the selection is non-empty and fits the
    // config caps; otherwise leave the user's saved selection untouched.
    if let Some(mut selection) = config::update_save_selection(&running) {
        selection.install_prompt_declined_for =
            config::load_selection().install_prompt_declined_for;
        selection.duck_positions = duck_positions_of(pets);
        selection.arbolito_positions = arbolito_positions_of(pets);
        if let Err(error) = config::save_selection(&selection) {
            tray.balloon(
                &update::install_error_balloon(&format!(
                    "no se pudo guardar la configuración: {error}"
                )),
                true,
            );
            return;
        }
    }
    let Some(exe) = current_exe else {
        tray.balloon(
            &update::install_error_balloon("no se pudo determinar la ruta de la aplicación"),
            true,
        );
        return;
    };
    state.installing = true;
    tray.balloon(update::DOWNLOADING_BALLOON, false);
    update::spawn_install(
        installable,
        exe.to_path_buf(),
        std::process::id(),
        open_selector,
    );
}

fn trigger_install(
    state: &mut MainUpdateState,
    pets: &[PetInstance],
    tray: &tray::TrayIcon,
    current_exe: Option<&Path>,
    open_selector: bool,
) {
    match installable_from_state(state) {
        Some(installable) => {
            request_install(state, pets, tray, current_exe, installable, open_selector)
        }
        None => {
            state.open_selector_after_install = open_selector;
            update::spawn_check(true, true);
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

fn open_selector_after_update(updated: bool, open_selector_flag: bool, handshake_ok: bool) -> bool {
    updated && open_selector_flag && handshake_ok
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
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;

    static CONFIG_ENV_LOCK: Mutex<()> = Mutex::new(());

    struct EnvGuard {
        key: &'static str,
        old: Option<OsString>,
    }

    impl EnvGuard {
        fn set(key: &'static str, value: &std::ffi::OsStr) -> Self {
            let old = std::env::var_os(key);
            std::env::set_var(key, value);
            Self { key, old }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            match &self.old {
                Some(value) => std::env::set_var(self.key, value),
                None => std::env::remove_var(self.key),
            }
        }
    }

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let seq = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "mascota-virtual-{label}-{}-{nanos}-{seq}",
                std::process::id()
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn web_frame_recomposes_only_when_its_inputs_change() {
        let web = pet::WebFrame {
            left: 100,
            top: 40,
            width: 128,
            height: 960,
            anchor: (164, 44),
        };
        let base = WebFrameInputs {
            pet_x: 100,
            pet_y: 200,
            state: BehaviorState::HangUpsideDown,
            facing_left: false,
            frame: 1,
            web,
            revision: 3,
        };
        assert!(
            web_frame_needs_recompose(None, &base),
            "the first web frame must recompose"
        );
        assert!(
            !web_frame_needs_recompose(Some(&base), &base),
            "identical web frame inputs must not recompose or upload"
        );
        let changed = [
            WebFrameInputs {
                pet_x: 101,
                ..base
            },
            WebFrameInputs {
                pet_y: 201,
                ..base
            },
            WebFrameInputs {
                state: BehaviorState::WebSwing,
                ..base
            },
            WebFrameInputs {
                facing_left: true,
                ..base
            },
            WebFrameInputs { frame: 2, ..base },
            WebFrameInputs {
                web: pet::WebFrame {
                    anchor: (165, 44),
                    ..web
                },
                ..base
            },
            WebFrameInputs {
                web: pet::WebFrame { left: 99, ..web },
                ..base
            },
            WebFrameInputs {
                web: pet::WebFrame { top: 39, ..web },
                ..base
            },
            WebFrameInputs {
                web: pet::WebFrame { width: 129, ..web },
                ..base
            },
            WebFrameInputs {
                web: pet::WebFrame { height: 961, ..web },
                ..base
            },
            WebFrameInputs {
                revision: 4,
                ..base
            },
        ];
        for next in changed {
            assert!(
                web_frame_needs_recompose(Some(&base), &next),
                "a changed web frame input must recompose: {next:?}"
            );
        }
    }

    #[test]
    fn duck_spawns_facing_the_monitor_centre_and_other_species_keep_random_facing() {
        let monitors = [MonitorInfo {
            monitor: Rect::new(0, 0, 1920, 1080),
            work: Rect::new(0, 40, 1920, 1040),
            primary: true,
        }];
        assert!(
            spawn_facing_left(Species::Duck, &monitors, 1400, 128, false),
            "a duck restored in the right half faces left even if random facing was right"
        );
        assert!(
            !spawn_facing_left(Species::Duck, &monitors, 100, 128, true),
            "a duck restored in the left half faces right even if random facing was left"
        );
        assert!(spawn_facing_left(Species::Cat, &monitors, 1400, 48, true));
        assert!(!spawn_facing_left(Species::Cat, &monitors, 100, 48, false));
    }

    #[test]
    fn only_the_first_duck_on_screen_shows_health_reminders() {
        assert_eq!(
            reminder_display_duck(&[Species::Cat, Species::Duck, Species::Duck]),
            Some(1)
        );
        assert_eq!(
            reminder_display_duck(&[Species::Duck, Species::Cat]),
            Some(0)
        );
        assert_eq!(reminder_display_duck(&[Species::Cat, Species::Dog]), None);
        assert_eq!(reminder_display_duck(&[]), None);
    }

    #[test]
    fn cli_runs_never_overwrite_the_saved_duck_positions() {
        let _lock = CONFIG_ENV_LOCK.lock().unwrap();
        let temp = TempDir::new("duckpersist");
        let _guard = EnvGuard::set(config::CONFIG_DIR_ENV, temp.path().as_os_str());
        let seeded = config::Selection {
            pato: 1,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: vec![config::DuckPosition { x: 10, y: 20 }],
            ..Default::default()
        };
        config::save_selection(&seeded).unwrap();

        assert!(selection_comes_from_saved(None, None));
        assert!(!selection_comes_from_saved(Some(2), None));
        assert!(!selection_comes_from_saved(None, Some(&[Species::Duck])));

        // An explicit `--count`/`--pets` run that drops a duck must leave the
        // user's saved duck positions untouched.
        let cli_spot = vec![config::DuckPosition { x: 999, y: 888 }];
        persist_positions(
            cli_spot,
            Vec::new(),
            selection_comes_from_saved(Some(2), None),
        );
        persist_positions(
            vec![config::DuckPosition { x: 777, y: 666 }],
            Vec::new(),
            selection_comes_from_saved(None, Some(&[Species::Duck])),
        );
        assert_eq!(
            config::load_selection().duck_positions,
            vec![config::DuckPosition { x: 10, y: 20 }],
            "an ad-hoc CLI run must not overwrite the saved duck positions"
        );

        // A run restored from the saved selection does persist where the duck
        // was dropped.
        persist_positions(
            vec![config::DuckPosition { x: 999, y: 888 }],
            Vec::new(),
            selection_comes_from_saved(None, None),
        );
        assert_eq!(
            config::load_selection().duck_positions,
            vec![config::DuckPosition { x: 999, y: 888 }]
        );
    }

    #[test]
    fn arbolito_positions_persist_with_ducks_and_cli_runs_never_overwrite_them() {
        let _lock = CONFIG_ENV_LOCK.lock().unwrap();
        let temp = TempDir::new("arbolitopersist");
        let _guard = EnvGuard::set(config::CONFIG_DIR_ENV, temp.path().as_os_str());
        let seeded = config::Selection {
            pato: 1,
            arbolito: 2,
            duck_positions: vec![config::DuckPosition { x: 10, y: 20 }],
            arbolito_positions: vec![
                config::DuckPosition { x: 300, y: 912 },
                config::DuckPosition { x: 500, y: 912 },
            ],
            ..Default::default()
        };
        config::save_selection(&seeded).unwrap();

        persist_positions(
            vec![config::DuckPosition { x: 999, y: 888 }],
            vec![config::DuckPosition { x: 777, y: 666 }],
            selection_comes_from_saved(Some(2), None),
        );
        persist_positions(
            vec![config::DuckPosition { x: 888, y: 777 }],
            vec![config::DuckPosition { x: 555, y: 444 }],
            selection_comes_from_saved(None, Some(&[Species::Arbolito])),
        );
        assert_eq!(
            config::load_selection().arbolito_positions,
            seeded.arbolito_positions,
            "an ad-hoc CLI run must not overwrite saved Arbolito positions"
        );
        assert_eq!(
            config::load_selection().duck_positions,
            seeded.duck_positions,
            "an ad-hoc CLI run must not overwrite saved duck positions"
        );

        persist_positions(
            vec![config::DuckPosition { x: 40, y: 50 }],
            vec![config::DuckPosition { x: 640, y: 912 }],
            selection_comes_from_saved(None, None),
        );
        let loaded = config::load_selection();
        assert_eq!(loaded.duck_positions, vec![config::DuckPosition { x: 40, y: 50 }]);
        assert_eq!(
            loaded.arbolito_positions,
            vec![config::DuckPosition { x: 640, y: 912 }]
        );
        assert_eq!(loaded.count(Species::Duck), 1);
        assert_eq!(loaded.count(Species::Arbolito), 2);
    }

    #[test]
    fn reminder_images_swap_bubble_text_and_force_a_window_repaint() {
        let mut images = PetImages::build(Species::Duck);
        assert_eq!(images.frame_count(BehaviorState::DuckReminder), 4);
        images.set_reminder_text(Some("ESTIRATE"));
        let estirate = images.image(BehaviorState::DuckReminder, false, 0).width;
        let estirate_revision = images.revision;
        images.set_reminder_text(Some("TOMATE UN AGUA"));
        assert_ne!(
            images.revision, estirate_revision,
            "new text rebuilds frames"
        );
        let water = images.image(BehaviorState::DuckReminder, false, 0).width;
        assert!(
            water > estirate,
            "a longer reminder text needs a wider bubble frame: {water} vs {estirate}"
        );
        let image = images.image(BehaviorState::DuckReminder, false, 0);
        let fresh = LayeredFrame::new(0, 0, BehaviorState::DuckReminder, false, 0, image)
            .with_revision(images.revision);
        let stale = LayeredFrame::new(0, 0, BehaviorState::DuckReminder, false, 0, image)
            .with_revision(estirate_revision);
        assert!(
            fresh.needs_update(&stale),
            "the same frame index with new bubble text must repaint"
        );
        assert!(!fresh.needs_update(&fresh));
        let revision = images.revision;
        images.set_reminder_text(Some("TOMATE UN AGUA"));
        assert_eq!(images.revision, revision, "unchanged text does not rebuild");
        images.set_reminder_text(None);
        assert_eq!(images.frame_count(BehaviorState::DuckReminder), 4);
    }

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
    fn selector_opens_after_update_only_with_flag_and_successful_handshake() {
        assert!(open_selector_after_update(true, true, true));
        for (updated, flag, handshake_ok) in [
            (true, false, true),
            (true, true, false),
            (false, true, true),
            (false, false, false),
        ] {
            assert!(
                !open_selector_after_update(updated, flag, handshake_ok),
                "updated={updated} flag={flag} handshake_ok={handshake_ok}"
            );
        }
    }

    #[test]
    fn rollback_relaunch_does_not_request_the_selector() {
        let args: Vec<String> = rollback_relaunch_command(Path::new("mascota-virtual.exe"))
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args, vec!["--autostart"]);
        assert!(!args.iter().any(|arg| arg == update::OPEN_SELECTOR_FLAG));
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

    #[test]
    fn pet_images_use_per_species_scale_and_state_set() {
        let cat = PetImages::build(Species::Cat);
        assert_eq!((cat.width, cat.height), (96, 96));
        assert_eq!(cat.frame_count(BehaviorState::Idle), 2);
        assert_eq!(cat.frame_count(BehaviorState::Sleep), 2);

        let luffy = PetImages::build(Species::Luffy);
        assert_eq!((luffy.width, luffy.height), (128, 128), "64x64 at scale 2");
        assert_eq!(luffy.frame_count(BehaviorState::Sit), 0);
        assert_eq!(luffy.frame_count(BehaviorState::Sleep), 0);
        for state in [
            BehaviorState::EatMeat,
            BehaviorState::GomuPistol,
            BehaviorState::Laugh,
            BehaviorState::JumpForJoy,
        ] {
            assert!((3..=10).contains(&luffy.frame_count(state)), "{state:?}");
        }
        let pistol_widths: Vec<u32> = (0..luffy.frame_count(BehaviorState::GomuPistol))
            .map(|frame| luffy.image(BehaviorState::GomuPistol, false, frame).width)
            .collect();
        assert!(
            pistol_widths.iter().any(|&width| width > 128),
            "stretched arm frames must be wider than the base box: {pistol_widths:?}"
        );
        assert!(pistol_widths.iter().all(|&width| width % 2 == 0));

        let zoro = PetImages::build(Species::Zoro);
        assert_eq!((zoro.width, zoro.height), (128, 128));
        assert_eq!(zoro.frame_count(BehaviorState::Sit), 0);
        assert_eq!(zoro.frame_count(BehaviorState::Sleep), 0);
        for state in [
            BehaviorState::SwordTraining,
            BehaviorState::Lost,
            BehaviorState::Meditate,
            BehaviorState::DrinkSake,
        ] {
            assert!((3..=10).contains(&zoro.frame_count(state)), "{state:?}");
        }

        for species in Species::ALL {
            let images = PetImages::build(species);
            let (width, height) = species.canvas_size();
            let scale = species.scale();
            assert_eq!(
                (images.width, images.height),
                (width * scale, height * scale)
            );
            assert_eq!(images.right.len(), BehaviorState::ALL.len());
            for state in species.states() {
                let count = images.frame_count(*state);
                assert!(count >= 2, "{species:?} {state:?} needs frames");
                let min_height = if species == Species::Leclerc && *state == BehaviorState::Drive {
                    48 * scale
                } else {
                    images.height
                };
                for frame in 0..count {
                    let image = images.image(*state, false, frame);
                    assert!(image.width >= images.width);
                    assert!(image.height >= min_height);
                    assert_eq!(image.bgra.len(), (image.width * image.height * 4) as usize);
                }
            }
        }
    }

    #[test]
    fn six_new_characters_have_images_and_no_sit_or_sleep_frames() {
        for species in [
            Species::Sanji,
            Species::Tomoe,
            Species::Law,
            Species::Messi,
            Species::Cristiano,
            Species::Leclerc,
        ] {
            let images = PetImages::build(species);
            assert_eq!((images.width, images.height), (128, 128), "{species:?}");
            assert_eq!(images.frame_count(BehaviorState::Sit), 0, "{species:?}");
            assert_eq!(images.frame_count(BehaviorState::Sleep), 0, "{species:?}");
            assert!(images.frame_count(BehaviorState::Idle) >= 2);
            assert_eq!(images.frame_count(BehaviorState::Walk), 4);
        }
        let leclerc = PetImages::build(Species::Leclerc);
        let drive_widths: Vec<u32> = (0..leclerc.frame_count(BehaviorState::Drive))
            .map(|frame| leclerc.image(BehaviorState::Drive, false, frame).width)
            .collect();
        assert!(
            drive_widths.iter().any(|&width| width > 128),
            "Leclerc Drive frames must be wider than the base box: {drive_widths:?}"
        );
    }

    #[test]
    fn ace_has_images_with_wide_hiken_gesture_frames() {
        let ace = PetImages::build(Species::Ace);
        assert_eq!((ace.width, ace.height), (128, 128), "64x64 at scale 2");
        assert_eq!(ace.frame_count(BehaviorState::Idle), 3);
        assert_eq!(ace.frame_count(BehaviorState::Walk), 4);
        assert_eq!(ace.frame_count(BehaviorState::Sit), 0);
        assert_eq!(ace.frame_count(BehaviorState::Sleep), 0);
        for state in [
            BehaviorState::Hiken,
            BehaviorState::MeraMera,
            BehaviorState::HatBow,
        ] {
            let count = ace.frame_count(state);
            assert!((3..=10).contains(&count), "{state:?} frames: {count}");
        }
        let hiken_widths: Vec<u32> = (0..ace.frame_count(BehaviorState::Hiken))
            .map(|frame| ace.image(BehaviorState::Hiken, false, frame).width)
            .collect();
        assert!(
            hiken_widths.iter().any(|&width| width > 128),
            "Hiken flames must extend beyond the base box: {hiken_widths:?}"
        );
        assert!(hiken_widths.iter().all(|&width| width % 2 == 0));
    }

    #[test]
    fn spiderman_has_images_with_wide_web_shoot_frames() {
        let spiderman = PetImages::build(Species::Spiderman);
        assert_eq!(
            (spiderman.width, spiderman.height),
            (128, 128),
            "64x64 at scale 2"
        );
        assert_eq!(spiderman.frame_count(BehaviorState::Idle), 3);
        assert_eq!(spiderman.frame_count(BehaviorState::Walk), 4);
        assert_eq!(spiderman.frame_count(BehaviorState::Sit), 0);
        assert_eq!(spiderman.frame_count(BehaviorState::Sleep), 0);
        for state in [
            BehaviorState::Pose,
            BehaviorState::WebShoot,
            BehaviorState::ClimbWall,
            BehaviorState::WebSwing,
            BehaviorState::HangUpsideDown,
        ] {
            let count = spiderman.frame_count(state);
            assert!((3..=5).contains(&count), "{state:?} frames: {count}");
        }
        let shoot_widths: Vec<u32> = (0..spiderman.frame_count(BehaviorState::WebShoot))
            .map(|frame| spiderman.image(BehaviorState::WebShoot, false, frame).width)
            .collect();
        assert!(
            shoot_widths.iter().any(|&width| width > 128),
            "WebShoot web line must extend beyond the base box: {shoot_widths:?}"
        );
        assert!(shoot_widths.iter().all(|&width| width % 2 == 0));
    }

    #[test]
    fn duck_images_use_in_place_frames_with_bubble_headroom() {
        let duck = PetImages::build(Species::Duck);
        assert_eq!((duck.width, duck.height), (128, 128), "64x64 at scale 2");
        for state in [
            BehaviorState::Idle,
            BehaviorState::Dragged,
            BehaviorState::Squash,
            BehaviorState::HeadTilt,
            BehaviorState::Nod,
            BehaviorState::Preen,
            BehaviorState::Quack,
            BehaviorState::DuckThink,
            BehaviorState::DuckReminder,
        ] {
            assert!(
                duck.frame_count(state) >= 2,
                "{state:?} needs frames for the duck"
            );
        }
        for absent in [
            BehaviorState::Walk,
            BehaviorState::Sit,
            BehaviorState::Sleep,
            BehaviorState::Falling,
        ] {
            assert_eq!(duck.frame_count(absent), 0, "duck never uses {absent:?}");
        }
        for bubble_state in [
            BehaviorState::Squash,
            BehaviorState::Quack,
            BehaviorState::DuckThink,
        ] {
            let image = duck.image(bubble_state, false, 0);
            assert!(
                image.height > 128,
                "{bubble_state:?} needs vertical headroom for its bubble"
            );
        }
    }

    #[test]
    fn rendered_wide_frames_stay_inside_the_desktop_for_every_facing() {
        let monitors = [MonitorInfo {
            monitor: Rect::new(0, 0, 1280, 1040),
            work: Rect::new(0, 0, 1280, 1040),
            primary: true,
        }];
        for (species, state) in [
            (Species::Luffy, BehaviorState::GomuPistol),
            (Species::Leclerc, BehaviorState::Drive),
            (Species::Messi, BehaviorState::Shot),
            (Species::Duck, BehaviorState::DuckThink),
            (Species::Ace, BehaviorState::Hiken),
            (Species::Spiderman, BehaviorState::WebShoot),
        ] {
            let images = PetImages::build(species);
            let pet_w = images.width as i32;
            let pet_h = images.height as i32;
            let pet_x = 1280 - pet_w;
            let pet_y = 1040 - pet_h;
            for facing_left in [false, true] {
                for frame in 0..images.frame_count(state) {
                    let (raw_x, _) = images.origin(pet_x, pet_y, state, facing_left, frame);
                    let image = images.image(state, facing_left, frame);
                    let x = monitors::clamp_frame_x(
                        &monitors,
                        pet_x + pet_w / 2,
                        raw_x,
                        image.width as i32,
                    );
                    assert!(x >= 0, "{species:?} {state:?} frame {frame} left edge");
                    assert!(
                        x + image.width as i32 <= 1280,
                        "{species:?} {state:?} frame {frame} right edge {}",
                        x + image.width as i32
                    );
                }
            }
        }
    }

    #[test]
    fn random_species_covers_all_eighteen_species() {
        let mut rng = Xorshift64::new(0x5EED_1234_5678_9ABC);
        let mut seen = vec![0usize; Species::ALL.len()];
        for _ in 0..2000 {
            let species = random_species(&mut rng);
            seen[species.index()] += 1;
        }
        for species in [
            Species::Sanji,
            Species::Tomoe,
            Species::Law,
            Species::Messi,
            Species::Cristiano,
            Species::Leclerc,
            Species::Ace,
            Species::Spiderman,
            Species::Arbolito,
            Species::Asta,
        ] {
            assert!(
                seen[species.index()] > 0,
                "{species:?} must be reachable with --count: {seen:?}"
            );
        }
        assert!(seen.iter().all(|&count| count > 0), "{seen:?}");
    }
    #[test]
    fn arbolito_images_cover_all_light_patterns_and_states() {
        let tree = PetImages::build(Species::Arbolito);
        assert_eq!((tree.width, tree.height), (128, 128), "64x64 at scale 2");
        assert_eq!(tree.frame_count(BehaviorState::Idle), 12);
        assert_eq!(tree.frame_count(BehaviorState::Shake), 4);
        assert_eq!(tree.frame_count(BehaviorState::Dragged), 2);
        assert_eq!(tree.frame_count(BehaviorState::Falling), 2);
        for absent in [
            BehaviorState::Walk,
            BehaviorState::Sit,
            BehaviorState::Sleep,
        ] {
            assert_eq!(tree.frame_count(absent), 0, "Arbolito never uses {absent:?}");
        }
    }

}
