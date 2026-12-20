use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowThreadProcessId, MessageBoxW, IDYES, MB_ICONERROR, MB_ICONINFORMATION,
    MB_ICONQUESTION, MB_OK, MB_YESNO, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE,
};

use crate::autostart;
use crate::cli::CliAction;
use crate::config;
use crate::update::{self, Version};

pub const INSTALL_DIR_ENV: &str = "MASCOTA_VIRTUAL_INSTALL_DIR";
pub const SHORTCUT_DIR_ENV: &str = "MASCOTA_VIRTUAL_SHORTCUT_DIR";
pub const EXE_NAME: &str = "mascota-virtual.exe";
pub const INSTALL_DIR_NAME: &str = "MascotaVirtual";
pub const SHORTCUT_NAME: &str = "Mascota virtual.lnk";
pub const SHORTCUT_DESCRIPTION: &str = "Mascotas virtuales para tu escritorio";
pub const APP_TITLE: &str = "Mascota virtual";
pub const INSTALL_PROMPT: &str = "¿Querés instalar Mascota virtual en esta computadora?\n\nSe copia a tu carpeta de programas y se crea un acceso directo en el escritorio y en el menú Inicio.";
pub const UNINSTALL_PROMPT: &str = "¿Desinstalar Mascota virtual? Se borran el programa, los accesos directos y el inicio con Windows. Tus mascotas guardadas no se borran.";
pub const CLOSE_INSTALLED_FIRST_MESSAGE: &str = "Mascota virtual está abierta. Cerrá la app desde la bandeja del sistema (Salir) y volvé a intentar.";
const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);
const INSTALL_TEMP_SUFFIX: &str = ".installing";
const UNINSTALL_CLEANUP_ATTEMPTS: usize = 15;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstRunContext {
    pub plain_interactive: bool,
    pub running_from_install: bool,
    pub installed_exists: bool,
    pub installed_version: Option<Version>,
    pub opened_version: Version,
    pub declined_for_here: bool,
    pub update_declined_for_here: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FirstRunAction {
    Skip,
    PromptInstall,
    LaunchInstalled,
    PromptUpdateInstalled { installed: Version, opened: Version },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstRunOutcome {
    ContinuePortable,
    Exit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutSpec {
    pub target: PathBuf,
    pub arguments: String,
    pub working_dir: PathBuf,
    pub icon_path: PathBuf,
    pub icon_index: i32,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutInfo {
    pub target: PathBuf,
    pub arguments: String,
    pub working_dir: PathBuf,
    pub icon_path: PathBuf,
    pub icon_index: i32,
    pub description: String,
}

pub fn normalize_path(path: &Path) -> String {
    let text = path.to_string_lossy().replace('/', "\\");
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let trimmed = text.trim_end_matches('\\');
    let base = if trimmed.len() == 2 && trimmed.as_bytes()[1] == b':' {
        format!("{trimmed}\\")
    } else {
        trimmed.to_string()
    };
    base.to_lowercase()
}

pub fn same_path(a: &Path, b: &Path) -> bool {
    normalize_path(a) == normalize_path(b)
}

pub fn resolve_install_dir(
    env_override: Option<&OsStr>,
    local_appdata: Option<&OsStr>,
) -> Option<PathBuf> {
    if let Some(dir) = env_override.filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    local_appdata
        .filter(|value| !value.is_empty())
        .map(|base| PathBuf::from(base).join("Programs").join(INSTALL_DIR_NAME))
}

fn resolve_install_dir_for_runtime(
    env_override: Option<&OsStr>,
    local_appdata: Option<&OsStr>,
) -> Option<PathBuf> {
    #[cfg(test)]
    {
        let _ = local_appdata;
        // Never fall back to the real %LOCALAPPDATA% install dir during tests;
        // only an explicit override (pointing at a temp dir) is honored.
        resolve_install_dir(env_override, None)
    }
    #[cfg(not(test))]
    {
        resolve_install_dir(env_override, local_appdata)
    }
}

pub fn install_dir() -> Option<PathBuf> {
    resolve_install_dir_for_runtime(
        std::env::var_os(INSTALL_DIR_ENV).as_deref(),
        std::env::var_os("LOCALAPPDATA").as_deref(),
    )
}

pub fn installed_exe_path(install_dir: &Path) -> PathBuf {
    install_dir.join(EXE_NAME)
}

pub fn shortcut_path(dir: &Path) -> PathBuf {
    dir.join(SHORTCUT_NAME)
}

pub fn install_temp_path(target: &Path) -> PathBuf {
    let mut value = target.as_os_str().to_os_string();
    value.push(INSTALL_TEMP_SUFFIX);
    PathBuf::from(value)
}

pub fn is_installed_copy(current_exe: &Path, install_dir: &Path) -> bool {
    same_path(current_exe, &installed_exe_path(install_dir))
}

pub fn running_from_install() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(dir) = install_dir() else {
        return false;
    };
    is_installed_copy(&exe, &dir)
}

pub fn resolve_shortcut_dirs(
    env_override: Option<&OsStr>,
    desktop: Option<&Path>,
    programs: Option<&Path>,
) -> Vec<PathBuf> {
    if let Some(dir) = env_override.filter(|value| !value.is_empty()) {
        return vec![PathBuf::from(dir)];
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    for candidate in [desktop, programs].into_iter().flatten() {
        if !dirs
            .iter()
            .any(|existing| same_path(existing.as_path(), candidate))
        {
            dirs.push(candidate.to_path_buf());
        }
    }
    dirs
}

#[cfg(not(test))]
fn known_folder(id: &windows::core::GUID) -> Option<PathBuf> {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, HANDLE::default()).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as *const c_void));
        text.filter(|value| !value.is_empty()).map(PathBuf::from)
    }
}

pub fn shortcut_dirs() -> Vec<PathBuf> {
    let env_override = std::env::var_os(SHORTCUT_DIR_ENV);
    #[cfg(test)]
    {
        resolve_shortcut_dirs(env_override.as_deref(), None, None)
    }
    #[cfg(not(test))]
    {
        let desktop = known_folder(&windows::Win32::UI::Shell::FOLDERID_Desktop);
        let programs = known_folder(&windows::Win32::UI::Shell::FOLDERID_Programs);
        resolve_shortcut_dirs(
            env_override.as_deref(),
            desktop.as_deref(),
            programs.as_deref(),
        )
    }
}

pub fn parse_version_output(text: &str) -> Option<Version> {
    let mut tokens = text.split_whitespace();
    if tokens.next()? != "mascota-virtual" {
        return None;
    }
    let version = tokens.next()?;
    Version::parse_numeric(version)
}

pub fn is_plain_interactive_start(action: &CliAction) -> bool {
    matches!(
        action,
        CliAction::Run {
            count: None,
            pets: None
        }
    )
}

pub fn decide_first_run(ctx: &FirstRunContext) -> FirstRunAction {
    if !ctx.plain_interactive || ctx.running_from_install {
        return FirstRunAction::Skip;
    }
    if !ctx.installed_exists {
        return if ctx.declined_for_here {
            FirstRunAction::Skip
        } else {
            FirstRunAction::PromptInstall
        };
    }
    match ctx.installed_version {
        Some(installed) if ctx.opened_version > installed && ctx.update_declined_for_here => {
            FirstRunAction::Skip
        }
        Some(installed) if ctx.opened_version > installed => {
            FirstRunAction::PromptUpdateInstalled {
                installed,
                opened: ctx.opened_version,
            }
        }
        _ => FirstRunAction::LaunchInstalled,
    }
}

pub fn update_prompt_text(installed: &Version, opened: &Version) -> String {
    format!(
        "Hay una versión más nueva que la instalada ({} → {}). ¿Actualizar la instalación?",
        installed.tag(),
        opened.tag()
    )
}

fn parse_run_value(stored: &str) -> Option<(&str, &str)> {
    let rest = stored.strip_prefix('"')?;
    let end = rest.find('"')?;
    let target = &rest[..end];
    if target.is_empty() {
        return None;
    }
    let tail = rest[end + 1..].trim();
    if !tail.is_empty() && tail != autostart::AUTOSTART_FLAG {
        return None;
    }
    Some((target, tail))
}

pub fn run_value_after_install(
    stored: Option<&str>,
    opened_exe: &Path,
    installed_exe: &Path,
) -> Option<String> {
    let stored = stored?;
    let (target, tail) = parse_run_value(stored)?;
    if tail != autostart::AUTOSTART_FLAG {
        return None;
    }
    if same_path(Path::new(target), opened_exe) {
        Some(autostart::format_run_value(installed_exe))
    } else {
        None
    }
}

pub fn should_remove_run_value(stored: Option<&str>, installed_exe: &Path) -> bool {
    let Some(stored) = stored else {
        return false;
    };
    let Some((target, _tail)) = parse_run_value(stored) else {
        return false;
    };
    same_path(Path::new(target), installed_exe)
}

pub fn validate_uninstall_dir(dir: &Path) -> Result<(), String> {
    if !dir.is_absolute() {
        return Err("la carpeta de instalación no es una ruta absoluta".to_string());
    }
    if dir
        .components()
        .any(|component| matches!(component, Component::ParentDir | Component::CurDir))
    {
        return Err("la carpeta de instalación contiene segmentos no permitidos".to_string());
    }
    let name = dir
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "la carpeta de instalación no tiene nombre".to_string())?;
    if !name.eq_ignore_ascii_case(INSTALL_DIR_NAME) {
        return Err(format!(
            "se rechazó la carpeta de instalación: se esperaba {INSTALL_DIR_NAME}"
        ));
    }
    let parent = dir
        .parent()
        .ok_or_else(|| "la carpeta de instalación no tiene carpeta padre".to_string())?;
    let parent_name = parent
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "la carpeta de instalación no tiene padre válido".to_string())?;
    if !parent_name.eq_ignore_ascii_case("Programs") || parent.parent().is_none() {
        return Err(
            "se rechazó la carpeta de instalación: debe estar dentro de Programs".to_string(),
        );
    }
    let text = dir.to_string_lossy();
    if text
        .chars()
        .any(|c| c == '"' || c == '%' || c == '\r' || c == '\n' || c.is_control())
    {
        return Err("la carpeta de instalación contiene caracteres no permitidos".to_string());
    }
    Ok(())
}

pub fn build_uninstall_command(dir: &Path) -> Result<String, String> {
    validate_uninstall_dir(dir)?;
    let quoted = format!("\"{}\"", dir.to_string_lossy());
    let mut command = format!("ping -n 2 127.0.0.1 >nul & rmdir /s /q {quoted} 2>nul");
    for _ in 1..UNINSTALL_CLEANUP_ATTEMPTS {
        command.push_str(&format!(
            " & if exist {quoted} ping -n 2 127.0.0.1 >nul & if exist {quoted} rmdir /s /q {quoted} 2>nul"
        ));
    }
    Ok(command)
}

pub fn shortcut_spec(installed_exe: &Path, install_dir: &Path) -> ShortcutSpec {
    ShortcutSpec {
        target: installed_exe.to_path_buf(),
        arguments: String::new(),
        working_dir: install_dir.to_path_buf(),
        icon_path: installed_exe.to_path_buf(),
        icon_index: 0,
        description: SHORTCUT_DESCRIPTION.to_string(),
    }
}

fn wide_null(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_buffer_to_string(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

struct ComGuard {
    uninitialize: bool,
}

impl ComGuard {
    fn init() -> Self {
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self {
            uninitialize: result.is_ok(),
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.uninitialize {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

pub fn create_shortcut(lnk_path: &Path, spec: &ShortcutSpec) -> Result<(), String> {
    let _com = ComGuard::init();
    if let Some(parent) = lnk_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("no se pudo crear la carpeta del acceso directo: {error}"))?;
    }
    let target = wide_null(&spec.target.to_string_lossy());
    let arguments = wide_null(&spec.arguments);
    let working_dir = wide_null(&spec.working_dir.to_string_lossy());
    let description = wide_null(&spec.description);
    let icon_path = wide_null(&spec.icon_path.to_string_lossy());
    let lnk = wide_null(&lnk_path.to_string_lossy());
    unsafe {
        let link: IShellLinkW = CoCreateInstance(
            &ShellLink,
            None::<&windows::core::IUnknown>,
            CLSCTX_INPROC_SERVER,
        )
        .map_err(|error| format!("no se pudo crear el acceso directo: {error}"))?;
        link.SetPath(PCWSTR(target.as_ptr()))
            .map_err(|error| format!("no se pudo fijar el destino del acceso directo: {error}"))?;
        link.SetArguments(PCWSTR(arguments.as_ptr()))
            .map_err(|error| {
                format!("no se pudo fijar los argumentos del acceso directo: {error}")
            })?;
        link.SetWorkingDirectory(PCWSTR(working_dir.as_ptr()))
            .map_err(|error| format!("no se pudo fijar la carpeta del acceso directo: {error}"))?;
        link.SetDescription(PCWSTR(description.as_ptr()))
            .map_err(|error| {
                format!("no se pudo fijar la descripción del acceso directo: {error}")
            })?;
        link.SetIconLocation(PCWSTR(icon_path.as_ptr()), spec.icon_index)
            .map_err(|error| format!("no se pudo fijar el ícono del acceso directo: {error}"))?;
        let persist: IPersistFile = link
            .cast()
            .map_err(|error| format!("no se pudo guardar el acceso directo: {error}"))?;
        persist
            .Save(PCWSTR(lnk.as_ptr()), true)
            .map_err(|error| format!("no se pudo guardar el acceso directo: {error}"))?;
    }
    Ok(())
}

pub fn read_shortcut(lnk_path: &Path) -> Result<ShortcutInfo, String> {
    let _com = ComGuard::init();
    let lnk = wide_null(&lnk_path.to_string_lossy());
    unsafe {
        let link: IShellLinkW = CoCreateInstance(
            &ShellLink,
            None::<&windows::core::IUnknown>,
            CLSCTX_INPROC_SERVER,
        )
        .map_err(|error| format!("no se pudo leer el acceso directo: {error}"))?;
        let persist: IPersistFile = link
            .cast()
            .map_err(|error| format!("no se pudo leer el acceso directo: {error}"))?;
        persist
            .Load(PCWSTR(lnk.as_ptr()), STGM_READ)
            .map_err(|error| format!("no se pudo abrir el acceso directo: {error}"))?;

        let mut path_buffer = vec![0u16; 32768];
        let mut find_data: WIN32_FIND_DATAW = std::mem::zeroed();
        link.GetPath(&mut path_buffer, &mut find_data, 0)
            .map_err(|error| format!("no se pudo leer el destino del acceso directo: {error}"))?;
        let mut arguments_buffer = vec![0u16; 32768];
        link.GetArguments(&mut arguments_buffer)
            .map_err(|error| format!("no se pudieron leer los argumentos: {error}"))?;
        let mut working_buffer = vec![0u16; 32768];
        link.GetWorkingDirectory(&mut working_buffer)
            .map_err(|error| format!("no se pudo leer la carpeta de trabajo: {error}"))?;
        let mut description_buffer = vec![0u16; 4096];
        link.GetDescription(&mut description_buffer)
            .map_err(|error| format!("no se pudo leer la descripción: {error}"))?;
        let mut icon_buffer = vec![0u16; 32768];
        let mut icon_index = 0i32;
        link.GetIconLocation(&mut icon_buffer, &mut icon_index)
            .map_err(|error| format!("no se pudo leer el ícono: {error}"))?;

        Ok(ShortcutInfo {
            target: PathBuf::from(wide_buffer_to_string(&path_buffer)),
            arguments: wide_buffer_to_string(&arguments_buffer),
            working_dir: PathBuf::from(wide_buffer_to_string(&working_buffer)),
            icon_path: PathBuf::from(wide_buffer_to_string(&icon_buffer)),
            icon_index,
            description: wide_buffer_to_string(&description_buffer),
        })
    }
}

pub fn install_exe(source: &Path, install_dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(install_dir)
        .map_err(|error| format!("no se pudo crear la carpeta de instalación: {error}"))?;
    let target = installed_exe_path(install_dir);
    let temp = install_temp_path(&target);
    let _ = fs::remove_file(&temp);
    if let Err(error) = fs::copy(source, &temp) {
        let _ = fs::remove_file(&temp);
        return Err(format!("no se pudo copiar el ejecutable: {error}"));
    }
    if let Err(error) = fs::rename(&temp, &target) {
        let _ = fs::remove_file(&temp);
        return Err(format!("no se pudo colocar el ejecutable: {error}"));
    }
    Ok(target)
}

fn rewrite_run_value_after_install(opened_exe: &Path, installed_exe: &Path) {
    #[cfg(not(test))]
    {
        if let Ok(stored) = autostart::read_value(autostart::RUN_KEY_SUBKEY, autostart::VALUE_NAME)
        {
            if let Some(updated) =
                run_value_after_install(stored.as_deref(), opened_exe, installed_exe)
            {
                let _ = autostart::write_value(
                    autostart::RUN_KEY_SUBKEY,
                    autostart::VALUE_NAME,
                    &updated,
                );
            }
        }
    }
    #[cfg(test)]
    {
        let _ = (opened_exe, installed_exe);
    }
}

pub fn install_from_source(source: &Path) -> Result<PathBuf, String> {
    let install_dir = install_dir()
        .ok_or_else(|| "no se pudo determinar la carpeta de instalación".to_string())?;
    let dirs = shortcut_dirs();
    if dirs.is_empty() {
        return Err("no se pudo determinar dónde crear los accesos directos".to_string());
    }
    install_with_dirs(source, &install_dir, &dirs)
}

fn install_with_dirs(src: &Path, dir: &Path, dirs: &[PathBuf]) -> Result<PathBuf, String> {
    let target = installed_exe_path(dir);
    let existed_before = target.is_file();
    let installed = install_exe(src, dir)?;
    let spec = shortcut_spec(&installed, dir);
    let mut created = Vec::new();
    for dir in dirs {
        let lnk = shortcut_path(dir);
        let existed = lnk.is_file();
        if let Err(error) = create_shortcut(&lnk, &spec) {
            let _ = created.drain(..).map(fs::remove_file).count();
            let _ = (!existed_before).then(|| fs::remove_file(&target));
            return Err(error);
        }
        created.extend((!existed).then_some(lnk));
    }
    rewrite_run_value_after_install(src, &installed);
    Ok(installed)
}

fn ensure_shortcuts(exe: &Path, dir: &Path, dirs: &[PathBuf]) {
    for d in dirs {
        let lnk = shortcut_path(d);
        if !lnk.is_file() {
            let _ = create_shortcut(&lnk, &shortcut_spec(exe, dir));
        }
    }
}

pub fn install_current() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("no se pudo determinar la ruta de la aplicación: {error}"))?;
    install_from_source(&exe)
}

pub fn remove_shortcuts_targeting(dirs: &[PathBuf], installed_exe: &Path) -> Result<(), String> {
    let mut errors = Vec::new();
    for dir in dirs {
        let lnk = shortcut_path(dir);
        if !lnk.is_file() {
            continue;
        }
        let Ok(info) = read_shortcut(&lnk) else {
            continue;
        };
        if same_path(&info.target, installed_exe) {
            if let Err(error) = fs::remove_file(&lnk) {
                errors.push(format!("no se pudo borrar {}: {error}", lnk.display()));
            }
        }
    }
    errors
        .is_empty()
        .then_some(())
        .ok_or_else(|| errors.join("; "))
}

fn show_message_box(text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let text_w = wide_null(text);
    let caption_w = wide_null(APP_TITLE);
    unsafe {
        MessageBoxW(
            None::<&HWND>,
            PCWSTR(text_w.as_ptr()),
            PCWSTR(caption_w.as_ptr()),
            style,
        )
    }
}

fn prompt_yes_no(text: &str) -> bool {
    show_message_box(text, MB_YESNO | MB_ICONQUESTION) == IDYES
}

fn show_error(text: &str) {
    let _ = show_message_box(text, MB_OK | MB_ICONERROR);
}

fn show_info(text: &str) {
    let _ = show_message_box(text, MB_OK | MB_ICONINFORMATION);
}

fn probe_installed_version_if_needed(
    running_from_install: bool,
    installed_exists: bool,
    probe: impl FnOnce() -> Option<Version>,
) -> Option<Version> {
    (!running_from_install && installed_exists)
        .then(probe)
        .flatten()
}

fn probe_installed_version(exe: &Path) -> Option<Version> {
    let mut child = Command::new(exe)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = std::io::BufReader::new(stdout);
        let mut text = String::new();
        let _ = reader.read_to_string(&mut text);
        let _ = sender.send(text);
    });
    let deadline = Instant::now() + PROBE_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                let text = receiver.recv_timeout(Duration::from_millis(200)).ok()?;
                return parse_version_output(&text);
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

fn tray_process_path() -> Option<PathBuf> {
    let hwnd = crate::ipc::find_tray_window()?;
    unsafe {
        let mut process_id = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut process_id as *mut u32));
        if process_id == 0 {
            return None;
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id).ok()?;
        let mut buffer = vec![0u16; 32768];
        let mut length = buffer.len() as u32;
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(process);
        result.ok()?;
        let path = String::from_utf16_lossy(&buffer[..length as usize]);
        Some(PathBuf::from(path))
    }
}

fn is_installed_instance_running_with(tray_process: Option<&Path>, installed_exe: &Path) -> bool {
    tray_process.is_some_and(|path| same_path(path, installed_exe))
}

fn installed_instance_running(installed_exe: &Path) -> bool {
    is_installed_instance_running_with(tray_process_path().as_deref(), installed_exe)
}

fn launch_installed(exe: &Path, install_dir: &Path) -> Result<(), String> {
    ensure_shortcuts(exe, install_dir, &shortcut_dirs());
    Command::new(exe)
        .current_dir(install_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("no se pudo iniciar Mascota virtual: {error}"))
}

pub fn run_first_run_flow() -> FirstRunOutcome {
    let Ok(current_exe) = std::env::current_exe() else {
        return FirstRunOutcome::ContinuePortable;
    };
    let Some(install_dir) = install_dir() else {
        return FirstRunOutcome::ContinuePortable;
    };
    let installed_exe = installed_exe_path(&install_dir);
    let running_from_install = is_installed_copy(&current_exe, &install_dir);
    let installed_exists = installed_exe.is_file();
    let installed_version =
        probe_installed_version_if_needed(running_from_install, installed_exists, || {
            probe_installed_version(&installed_exe)
        });
    let normalized_current = normalize_path(&current_exe);
    let opened_version = update::current_version();
    let selection = config::load_selection();
    let ctx = FirstRunContext {
        plain_interactive: true,
        running_from_install,
        installed_exists,
        installed_version,
        opened_version,
        declined_for_here: config::install_declined_for(&selection, &normalized_current),
        update_declined_for_here: config::install_declined_for(
            &selection,
            &config::update_decline_key(&normalized_current, &opened_version.tag()),
        ),
    };
    match decide_first_run(&ctx) {
        FirstRunAction::Skip => FirstRunOutcome::ContinuePortable,
        FirstRunAction::PromptInstall => {
            if prompt_yes_no(INSTALL_PROMPT) {
                match install_current() {
                    Ok(installed) => match launch_installed(&installed, &install_dir) {
                        Ok(()) => FirstRunOutcome::Exit,
                        Err(error) => {
                            show_error(&error);
                            FirstRunOutcome::ContinuePortable
                        }
                    },
                    Err(error) => {
                        show_error(&format!("No se pudo instalar Mascota virtual: {error}"));
                        FirstRunOutcome::ContinuePortable
                    }
                }
            } else {
                let _ = config::record_install_decline(&normalized_current);
                FirstRunOutcome::ContinuePortable
            }
        }
        FirstRunAction::PromptUpdateInstalled { installed, opened } => {
            if prompt_yes_no(&update_prompt_text(&installed, &opened)) {
                if installed_instance_running(&installed_exe) {
                    show_info(CLOSE_INSTALLED_FIRST_MESSAGE);
                } else if let Err(error) = install_exe(&current_exe, &install_dir) {
                    show_error(&format!("No se pudo actualizar la instalación: {error}"));
                    return FirstRunOutcome::ContinuePortable;
                }
            } else {
                let key = config::update_decline_key(&normalized_current, &opened.tag());
                let _ = config::record_install_decline(&key);
                return FirstRunOutcome::ContinuePortable;
            }
            match launch_installed(&installed_exe, &install_dir) {
                Ok(()) => FirstRunOutcome::Exit,
                Err(error) => {
                    show_error(&error);
                    FirstRunOutcome::ContinuePortable
                }
            }
        }
        FirstRunAction::LaunchInstalled => match launch_installed(&installed_exe, &install_dir) {
            Ok(()) => FirstRunOutcome::Exit,
            Err(error) => {
                show_error(&error);
                FirstRunOutcome::ContinuePortable
            }
        },
    }
}

fn remove_run_value_for_uninstall(_installed_exe: &Path) -> Result<(), String> {
    #[cfg(test)]
    return Ok(());
    #[cfg(not(test))]
    {
        let stored = autostart::read_value(autostart::RUN_KEY_SUBKEY, autostart::VALUE_NAME)
            .map_err(|error| format!("no se pudo leer el inicio con Windows: {error}"))?;
        if should_remove_run_value(stored.as_deref(), _installed_exe) {
            autostart::delete_value(autostart::RUN_KEY_SUBKEY, autostart::VALUE_NAME)
                .map_err(|error| format!("no se pudo borrar el inicio con Windows: {error}"))?;
        }
        Ok(())
    }
}

fn uninstall_steps<S, R, C>(remove_shortcuts: S, remove_run: R, cleanup: C) -> Result<(), String>
where
    S: FnOnce() -> Result<(), String>,
    R: FnOnce() -> Result<(), String>,
    C: FnOnce() -> Result<(), String>,
{
    let results = [remove_shortcuts(), remove_run(), cleanup()];
    let errors: Vec<String> = results.into_iter().filter_map(Result::err).collect();
    errors.is_empty().then_some(()).ok_or_else(|| {
        format!(
            "No se pudieron quitar todos los componentes: {}",
            errors.join("; ")
        )
    })
}

fn spawn_detached_cleanup(command: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("cmd")
        .raw_arg(format!("/S /C \"{command}\""))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("no se pudo programar la limpieza de la instalación: {error}"))
}

pub fn uninstall_current() -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("no se pudo determinar la ruta de la aplicación: {error}"))?;
    let install_dir = install_dir()
        .ok_or_else(|| "no se pudo determinar la carpeta de instalación".to_string())?;
    validate_uninstall_dir(&install_dir)?;
    if !is_installed_copy(&exe, &install_dir) {
        return Err("la aplicación no se está ejecutando desde la instalación".to_string());
    }
    let installed_exe = installed_exe_path(&install_dir);
    let dirs = shortcut_dirs();
    uninstall_steps(
        || remove_shortcuts_targeting(&dirs, &installed_exe),
        || remove_run_value_for_uninstall(&installed_exe),
        || {
            let command = build_uninstall_command(&install_dir)?;
            let _ = crate::ipc::close_selector_window();
            spawn_detached_cleanup(&command)
        },
    )
}

pub fn run_uninstall_flow() -> bool {
    if !prompt_yes_no(UNINSTALL_PROMPT) {
        return false;
    }
    match uninstall_current() {
        Ok(()) => true,
        Err(error) => {
            show_error(&format!("No se pudo desinstalar Mascota virtual: {error}"));
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    const LOCAL_DIR: &str = r"C:\Users\A\AppData\Local\Programs\MascotaVirtual";
    const INSTALLED_EXE: &str =
        r"C:\Users\A\AppData\Local\Programs\MascotaVirtual\mascota-virtual.exe";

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
                "mascota-virtual-install-{label}-{}-{nanos}-{seq}",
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

    struct EnvGuard {
        key: &'static str,
        old: Option<OsString>,
    }

    impl EnvGuard {
        fn set(key: &'static str, value: &OsStr) -> Self {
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

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn version(text: &str) -> Version {
        Version::parse_numeric(text).unwrap()
    }

    #[test]
    fn normalize_path_is_case_and_separator_insensitive() {
        assert_eq!(
            normalize_path(Path::new(r"C:\Apps\Mascota\mascota-virtual.exe")),
            r"c:\apps\mascota\mascota-virtual.exe"
        );
        assert_eq!(
            normalize_path(Path::new("C:/Apps/Mascota/mascota-virtual.exe")),
            r"c:\apps\mascota\mascota-virtual.exe"
        );
        assert_eq!(
            normalize_path(Path::new(r"\\?\C:\Apps\Mascota")),
            r"c:\apps\mascota"
        );
        assert_eq!(normalize_path(Path::new(r"C:\")), r"c:\");
        assert_eq!(normalize_path(Path::new(r"C:\Apps\")), r"c:\apps");
        assert!(same_path(
            Path::new(r"C:\Apps\Mascota\mascota-virtual.exe"),
            Path::new("c:/apps/mascota/MASCOTA-VIRTUAL.EXE")
        ));
        assert!(!same_path(
            Path::new(r"C:\Apps\Mascota\mascota-virtual.exe"),
            Path::new(r"C:\Apps\Other\mascota-virtual.exe")
        ));
    }

    #[test]
    fn resolve_install_dir_prefers_env_and_appends_programs_name() {
        assert_eq!(
            resolve_install_dir(
                Some(OsStr::new(r"C:\tmp\inst")),
                Some(OsStr::new(r"C:\Users\A\AppData\Local"))
            ),
            Some(PathBuf::from(r"C:\tmp\inst"))
        );
        assert_eq!(
            resolve_install_dir(None, Some(OsStr::new(r"C:\Users\A\AppData\Local"))),
            Some(
                PathBuf::from(r"C:\Users\A\AppData\Local")
                    .join("Programs")
                    .join(INSTALL_DIR_NAME)
            )
        );
        assert_eq!(resolve_install_dir(Some(OsStr::new("")), None), None);
        assert_eq!(resolve_install_dir(None, None), None);

        let real = OsStr::new(r"C:\Users\someone\AppData\Local");
        assert_eq!(resolve_install_dir_for_runtime(None, Some(real)), None);
        assert_eq!(
            resolve_install_dir_for_runtime(Some(OsStr::new(r"C:\temp\inst")), Some(real)),
            Some(PathBuf::from(r"C:\temp\inst"))
        );
    }

    #[test]
    fn resolve_shortcut_dirs_uses_override_or_desktop_and_programs() {
        let desktop = Path::new(r"C:\Users\A\Desktop");
        let programs =
            Path::new(r"C:\Users\A\AppData\Roaming\Microsoft\Windows\Start Menu\Programs");
        assert_eq!(
            resolve_shortcut_dirs(
                Some(OsStr::new(r"C:\tmp\shortcuts")),
                Some(desktop),
                Some(programs)
            ),
            vec![PathBuf::from(r"C:\tmp\shortcuts")]
        );
        assert_eq!(
            resolve_shortcut_dirs(None, Some(desktop), Some(programs)),
            vec![desktop.to_path_buf(), programs.to_path_buf()]
        );
        assert_eq!(
            resolve_shortcut_dirs(None, Some(desktop), Some(desktop)),
            vec![desktop.to_path_buf()]
        );
        assert_eq!(
            resolve_shortcut_dirs(Some(OsStr::new("")), Some(desktop), None),
            vec![desktop.to_path_buf()]
        );
    }

    #[test]
    fn installed_version_probe_is_skipped_when_running_from_install() {
        assert_eq!(PROBE_TIMEOUT, std::time::Duration::from_millis(1500));
        let skip = || -> Option<Version> { panic!("probe must not run") };
        assert_eq!(probe_installed_version_if_needed(true, true, skip), None);
        let called = || Some(version("0.1.2"));
        assert!(probe_installed_version_if_needed(false, true, called).is_some());
    }

    #[test]
    fn parse_version_output_reads_cli_version_line() {
        assert_eq!(
            parse_version_output("mascota-virtual 0.1.2\n"),
            Some(version("0.1.2"))
        );
        assert_eq!(
            parse_version_output("mascota-virtual 1.10.0"),
            Some(version("1.10.0"))
        );
        assert_eq!(parse_version_output("otra cosa 0.1.2"), None);
        assert_eq!(parse_version_output("mascota-virtual x.y.z"), None);
        assert_eq!(parse_version_output(""), None);
    }

    #[test]
    fn first_run_decision_table_covers_args_install_state_versions_and_decline() {
        let base = FirstRunContext {
            plain_interactive: true,
            running_from_install: false,
            installed_exists: false,
            installed_version: None,
            opened_version: version("0.1.3"),
            declined_for_here: false,
            update_declined_for_here: false,
        };
        assert_eq!(decide_first_run(&base), FirstRunAction::PromptInstall);

        let mut ctx = FirstRunContext {
            plain_interactive: false,
            ..base.clone()
        };
        assert_eq!(decide_first_run(&ctx), FirstRunAction::Skip);

        ctx = FirstRunContext {
            running_from_install: true,
            installed_exists: true,
            installed_version: Some(version("0.1.2")),
            ..base.clone()
        };
        assert_eq!(decide_first_run(&ctx), FirstRunAction::Skip);

        ctx = FirstRunContext {
            declined_for_here: true,
            ..base.clone()
        };
        assert_eq!(decide_first_run(&ctx), FirstRunAction::Skip);

        ctx = FirstRunContext {
            installed_exists: true,
            installed_version: Some(version("0.1.2")),
            opened_version: version("0.1.3"),
            ..base.clone()
        };
        assert_eq!(
            decide_first_run(&ctx),
            FirstRunAction::PromptUpdateInstalled {
                installed: version("0.1.2"),
                opened: version("0.1.3"),
            }
        );

        for (installed, opened) in [("0.1.3", "0.1.3"), ("0.1.3", "0.1.2")] {
            let ctx = FirstRunContext {
                installed_exists: true,
                installed_version: Some(version(installed)),
                opened_version: version(opened),
                ..base.clone()
            };
            assert_eq!(decide_first_run(&ctx), FirstRunAction::LaunchInstalled);
        }

        let ctx = FirstRunContext {
            installed_exists: true,
            installed_version: None,
            opened_version: version("0.2.0"),
            ..base.clone()
        };
        assert_eq!(decide_first_run(&ctx), FirstRunAction::LaunchInstalled);

        let mut ctx = FirstRunContext {
            installed_exists: true,
            installed_version: Some(version("0.1.2")),
            opened_version: version("0.1.3"),
            declined_for_here: true,
            ..base
        };
        assert_eq!(
            decide_first_run(&ctx),
            FirstRunAction::PromptUpdateInstalled {
                installed: version("0.1.2"),
                opened: version("0.1.3"),
            }
        );
        ctx.update_declined_for_here = true;
        assert_eq!(decide_first_run(&ctx), FirstRunAction::Skip);
    }

    #[test]
    fn first_run_is_only_for_plain_interactive_starts() {
        let plain = |args: &[&str]| {
            let action = crate::cli::parse_args(args.iter().copied()).unwrap();
            is_plain_interactive_start(&action)
        };
        assert!(plain(&[]));
        for args in [
            &["--selector"][..],
            &["--autostart"][..],
            &["--check-update"][..],
            &["--updated-from", "123"][..],
            &["--pet", "gato"][..],
            &["--count", "2"][..],
        ] {
            assert!(!plain(args), "{args:?} must skip the first-run flow");
        }
    }

    #[test]
    fn update_prompt_text_mentions_installed_then_new_version() {
        assert_eq!(
            update_prompt_text(&version("0.1.2"), &version("0.1.3")),
            "Hay una versión más nueva que la instalada (v0.1.2 → v0.1.3). ¿Actualizar la instalación?"
        );
    }

    #[test]
    fn run_value_rewrite_and_removal_rules() {
        let opened = Path::new(r"C:\Users\A\Downloads\mascota-virtual.exe");
        let installed = Path::new(INSTALLED_EXE);
        let enabled_opened = autostart::format_run_value(opened);
        assert_eq!(
            run_value_after_install(Some(&enabled_opened), opened, installed),
            Some(autostart::format_run_value(installed))
        );
        let upper = r#""C:\USERS\A\DOWNLOADS\MASCOTA-VIRTUAL.EXE" --autostart"#;
        assert_eq!(
            run_value_after_install(Some(upper), opened, installed),
            Some(autostart::format_run_value(installed))
        );
        assert_eq!(run_value_after_install(None, opened, installed), None);
        assert_eq!(
            run_value_after_install(
                Some(r#""C:\Other\mascota-virtual.exe" --autostart"#),
                opened,
                installed
            ),
            None
        );
        assert_eq!(
            run_value_after_install(
                Some(r#""C:\Users\A\Downloads\mascota-virtual.exe""#),
                opened,
                installed
            ),
            None
        );

        assert!(should_remove_run_value(
            Some(&autostart::format_run_value(installed)),
            installed
        ));
        assert!(should_remove_run_value(
            Some(
                r#""C:\USERS\A\APPDATA\LOCAL\PROGRAMS\MASCOTAVIRTUAL\MASCOTA-VIRTUAL.EXE" --autostart"#
            ),
            installed
        ));
        assert!(!should_remove_run_value(
            Some(&autostart::format_run_value(opened)),
            installed
        ));
        assert!(!should_remove_run_value(None, installed));
    }

    #[test]
    fn uninstall_path_guard_accepts_only_programs_mascota_virtual() {
        assert!(validate_uninstall_dir(Path::new(LOCAL_DIR)).is_ok());
        assert!(validate_uninstall_dir(Path::new(
            r"C:\Users\A\AppData\Local\programs\mascotavirtual"
        ))
        .is_ok());
        for bad in [
            r"C:\Windows\System32",
            r"C:\Users\A\AppData\Local\Programs",
            r"C:\Users\A\AppData\Local\Programs\MascotaVirtual\sub",
            r"C:\Users\A\AppData\Local\Programs\Other",
            r"C:\Users\A\Evil\MascotaVirtual",
            r"Programs\MascotaVirtual",
            r"C:\Users\A\AppData\Local\Programs\MascotaVirtual\..",
            r"C:\Users\A\AppData\Local\Programs\MascotaVirtual%",
            r"C:\",
        ] {
            assert!(
                validate_uninstall_dir(Path::new(bad)).is_err(),
                "{bad} must be refused"
            );
        }

        let command = build_uninstall_command(Path::new(LOCAL_DIR)).unwrap();
        assert_eq!(
            command
                .matches(&format!("rmdir /s /q \"{LOCAL_DIR}\""))
                .count(),
            15
        );
        assert!(build_uninstall_command(Path::new(r"C:\Windows\System32")).is_err());
        assert!(
            build_uninstall_command(Path::new(r"C:\Users\A\100%\Programs\MascotaVirtual")).is_err()
        );
    }

    #[test]
    fn uninstall_cleanup_command_quotes_and_retries_paths_with_special_chars() {
        let dir = Path::new(r"C:\Users\A\One & Two ^ Three\Programs\MascotaVirtual");
        let command = build_uninstall_command(dir).unwrap();
        let quoted = format!("\"{}\"", dir.display());
        assert_eq!(
            command.matches(&format!("rmdir /s /q {quoted}")).count(),
            15
        );
        assert_eq!(command.matches(&format!("if exist {quoted}")).count(), 28);
        assert!(!command.contains("\"\""));
    }

    #[test]
    fn uninstall_cleanup_command_deletes_temp_dir_with_space_and_ampersand() {
        let temp = TempDir::new("cleanupcmd");
        let dir = temp
            .path()
            .join("A B & C^D")
            .join("Programs")
            .join(INSTALL_DIR_NAME);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("marker.txt"), b"x").unwrap();
        let command = build_uninstall_command(&dir).unwrap();
        spawn_detached_cleanup(&command).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < deadline && dir.exists() {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(
            !dir.exists(),
            "cleanup command must delete the temp dir: {command}"
        );
    }

    #[test]
    fn shortcut_spec_targets_installed_exe_with_no_arguments() {
        let dir = Path::new(LOCAL_DIR);
        let exe = Path::new(INSTALLED_EXE);
        let spec = shortcut_spec(exe, dir);
        assert_eq!(
            spec,
            ShortcutSpec {
                target: exe.to_path_buf(),
                arguments: String::new(),
                working_dir: dir.to_path_buf(),
                icon_path: exe.to_path_buf(),
                icon_index: 0,
                description: SHORTCUT_DESCRIPTION.to_string(),
            }
        );
        assert_eq!(spec.description, "Mascotas virtuales para tu escritorio");
        assert_eq!(shortcut_path(dir), dir.join("Mascota virtual.lnk"));
    }

    #[test]
    fn install_temp_path_never_uses_self_update_suffixes() {
        let target = Path::new(INSTALLED_EXE);
        let temp = install_temp_path(target);
        assert_eq!(temp, PathBuf::from(format!("{INSTALLED_EXE}.installing")));
        assert!(!temp.ends_with(".new"));
        assert!(!temp.ends_with(".old"));
    }

    #[test]
    fn installed_instance_detection_matches_only_the_installed_exe() {
        let installed = Path::new(INSTALLED_EXE);
        assert!(is_installed_instance_running_with(
            Some(Path::new(
                r"c:\users\a\appdata\local\programs\mascotavirtual\MASCOTA-VIRTUAL.EXE"
            )),
            installed
        ));
        assert!(!is_installed_instance_running_with(
            Some(Path::new(r"C:\Users\A\Downloads\mascota-virtual.exe")),
            installed
        ));
        assert!(!is_installed_instance_running_with(None, installed));
    }

    #[test]
    fn install_into_temp_dir_with_env_overrides_creates_shortcut_readback() {
        let _lock = ENV_LOCK.lock().unwrap();
        let temp = TempDir::new("envinstall");
        let root = temp.path();
        let install_dir = root.join("Programs").join(INSTALL_DIR_NAME);
        let shortcut_dir = root.join("shortcuts");
        let source_dir = root.join("download");
        fs::create_dir_all(&source_dir).unwrap();
        let source = source_dir.join(EXE_NAME);
        fs::write(&source, b"MZ fake executable v1").unwrap();
        let _install_guard = EnvGuard::set(INSTALL_DIR_ENV, install_dir.as_os_str());
        let _shortcut_guard = EnvGuard::set(SHORTCUT_DIR_ENV, shortcut_dir.as_os_str());

        let installed = install_from_source(&source).expect("install must succeed");
        assert!(same_path(&installed, &install_dir.join(EXE_NAME)));
        assert_eq!(fs::read(&installed).unwrap(), b"MZ fake executable v1");
        let entries: Vec<String> = fs::read_dir(&install_dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec![EXE_NAME.to_string()]);

        let lnk = shortcut_dir.join(SHORTCUT_NAME);
        assert!(lnk.is_file(), "shortcut must exist at {}", lnk.display());
        let info = read_shortcut(&lnk).expect("shortcut must be readable");
        assert!(same_path(&info.target, &installed), "{:?}", info.target);
        assert_eq!(info.arguments, "");
        assert!(
            same_path(&info.working_dir, &install_dir),
            "{:?}",
            info.working_dir
        );
        assert!(same_path(&info.icon_path, &installed));
        assert_eq!(info.icon_index, 0);
        assert_eq!(info.description, SHORTCUT_DESCRIPTION);

        let next = source_dir.join("next.exe");
        fs::write(&next, b"MZ fake executable v2").unwrap();
        install_exe(&next, &install_dir).expect("update install must succeed");
        assert_eq!(fs::read(&installed).unwrap(), b"MZ fake executable v2");
        let entries: Vec<String> = fs::read_dir(&install_dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec![EXE_NAME.to_string()]);
    }

    #[test]
    fn install_from_source_rolls_back_created_files_when_a_shortcut_fails() {
        let temp = TempDir::new("rollback");
        let root = temp.path();
        let install_dir = root.join("Programs").join(INSTALL_DIR_NAME);
        let blocked = root.join("blocked");
        fs::write(&blocked, b"file").unwrap();
        let source = root.join("download.exe");
        fs::write(&source, b"MZ").unwrap();
        let good = root.join("good");
        let dirs = [good.clone(), blocked];
        assert!(install_with_dirs(&source, &install_dir, &dirs).is_err());
        assert!(!install_dir.join(EXE_NAME).exists() && !good.join(SHORTCUT_NAME).exists());
    }

    #[test]
    fn ensure_shortcuts_recreates_missing_links() {
        let temp = TempDir::new("repairshortcuts");
        let installed = temp.path().join("app").join(EXE_NAME);
        let missing = temp.path().join("missing");
        ensure_shortcuts(&installed, temp.path(), std::slice::from_ref(&missing));
        let created = read_shortcut(&missing.join(SHORTCUT_NAME)).unwrap();
        assert!(same_path(&created.target, &installed));
    }

    #[test]
    fn uninstall_removes_shortcuts_then_run_value_then_schedules_cleanup() {
        let error = uninstall_steps(
            || Err("1-accesos".to_string()),
            || Err("2-inicio".to_string()),
            || Err("3-limpieza".to_string()),
        )
        .unwrap_err();
        assert!(error.starts_with("No se pudieron quitar todos los componentes"));
        assert!(error.contains("1-accesos; 2-inicio; 3-limpieza"));
    }

    #[test]
    fn install_failure_leaves_no_installed_exe() {
        let temp = TempDir::new("failinstall");
        let install_dir = temp.path().join("Programs").join(INSTALL_DIR_NAME);
        let missing = temp.path().join("missing.exe");
        assert!(install_exe(&missing, &install_dir).is_err());
        assert!(!install_dir.join(EXE_NAME).exists());
    }

    #[test]
    fn remove_shortcuts_only_deletes_links_targeting_installed_exe() {
        let temp = TempDir::new("shortcutremove");
        let installed = temp
            .path()
            .join("Programs")
            .join(INSTALL_DIR_NAME)
            .join(EXE_NAME);
        let other = temp.path().join("other").join(EXE_NAME);
        let target_dir = temp.path().join("shortcut-target");
        let other_dir = temp.path().join("shortcut-other");
        fs::create_dir_all(&target_dir).unwrap();
        fs::create_dir_all(&other_dir).unwrap();
        let spec_installed = shortcut_spec(&installed, installed.parent().unwrap());
        let spec_other = shortcut_spec(&other, other.parent().unwrap());
        let installed_lnk = target_dir.join(SHORTCUT_NAME);
        let other_lnk = other_dir.join(SHORTCUT_NAME);
        create_shortcut(&installed_lnk, &spec_installed).unwrap();
        create_shortcut(&other_lnk, &spec_other).unwrap();

        remove_shortcuts_targeting(&[target_dir.clone(), other_dir.clone()], &installed).unwrap();
        assert!(!installed_lnk.exists());
        assert!(other_lnk.exists());
    }
}
