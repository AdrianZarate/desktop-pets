use std::ffi::c_void;
use std::io::{Read, Write};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::config;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
    WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_LOCATION,
    WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::Security::Cryptography::{
    BCryptCloseAlgorithmProvider, BCryptHash, BCryptOpenAlgorithmProvider, BCRYPT_ALG_HANDLE,
    BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS, BCRYPT_SHA256_ALGORITHM,
};
use windows::Win32::System::Threading::{
    CreateEventW, OpenEventW, OpenProcess, SetEvent, WaitForMultipleObjects, WaitForSingleObject,
    EVENT_MODIFY_STATE, PROCESS_SYNCHRONIZE,
};

pub const EXE_ASSET: &str = "mascota-virtual.exe";
pub const SHA_ASSET: &str = "mascota-virtual.exe.sha256";
pub const MAX_DOWNLOAD_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_API_BYTES: u64 = 1024 * 1024;
pub const ALLOWED_HOSTS: [&str; 4] = [
    "api.github.com",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];
pub const RELEASES_LATEST_URL: &str =
    "https://api.github.com/repos/AdrianZarate/desktop-pets/releases/latest";
pub const FIRST_CHECK_DELAY_SECS: u64 = 30;
pub const CHECK_INTERVAL_SECS: u64 = 24 * 60 * 60;
pub const UPDATED_FROM_WAIT_MS: u32 = 10_000;
pub const UPDATE_FLAG: &str = "--updated-from";
pub const OPEN_SELECTOR_FLAG: &str = "--open-selector";
const HTTP_TIMEOUT_MS: i32 = 15_000;
const MAX_REDIRECTS: usize = 5;

pub const DOWNLOADING_BALLOON: &str = "Descargando actualización…";
pub const SEARCH_FAILED_BALLOON: &str = "No se pudo buscar actualizaciones";
pub const INSTALLING_BALLOON: &str = "Ya se está descargando la actualización…";
pub const OLD_INSTANCE_RUNNING_MESSAGE: &str =
    "La versión anterior de Mascota virtual sigue abierta; cerrala y volvé a abrir la aplicación.";
pub const UPDATE_CACHE_FILE: &str = "update-check.json";
pub const UPDATE_CACHE_TTL_SECS: u64 = 3_600;
pub const UPDATE_DOWNLOAD_DEADLINE_SECS: u64 = 300;

const DOWNLOAD_DEADLINE_ERROR: &str = "se agotó el tiempo máximo para descargar la actualización";

#[derive(Serialize, Deserialize)]
struct UpdateCache {
    checked_at: u64,
    outcome: CheckOutcome,
}
fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
pub fn save_cached_update(dir: &Path, outcome: &CheckOutcome, now: u64) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("no se pudo crear el directorio de configuración: {e}"))?;
    let json = serde_json::to_vec(&UpdateCache {
        checked_at: now,
        outcome: outcome.clone(),
    })
    .map_err(|e| format!("no se pudo guardar la caché de actualizaciones: {e}"))?;
    std::fs::write(dir.join(UPDATE_CACHE_FILE), json)
        .map_err(|e| format!("no se pudo guardar la caché de actualizaciones: {e}"))
}
pub fn load_cached_update(dir: &Path, now: u64) -> Option<CheckOutcome> {
    let text = std::fs::read_to_string(dir.join(UPDATE_CACHE_FILE)).ok()?;
    let cache: UpdateCache = serde_json::from_str(&text).ok()?;
    (now.saturating_sub(cache.checked_at) < UPDATE_CACHE_TTL_SECS).then_some(cache.outcome)
}
pub fn normalize_cached_outcome(outcome: CheckOutcome, current: Version) -> CheckOutcome {
    match outcome {
        CheckOutcome::Available { version, .. } if version <= current => {
            CheckOutcome::UpToDate { latest: version }
        }
        other => other,
    }
}
pub fn check_latest_release_cached() -> Result<CheckOutcome, String> {
    if let Some(dir) = config::config_dir() {
        if let Some(outcome) = load_cached_update(&dir, now_unix_secs()) {
            return Ok(normalize_cached_outcome(outcome, current_version()));
        }
    }
    check_latest_release()
}
pub fn check_latest_release_fresh_or_cached() -> Result<CheckOutcome, String> {
    let cached =
        config::config_dir().and_then(|dir| load_cached_update(&dir, now_unix_secs()));
    check_latest_release_fresh_or_cached_with(check_latest_release, cached, current_version())
}
pub fn check_latest_release_fresh_or_cached_with<F>(
    fetch: F,
    cached: Option<CheckOutcome>,
    current: Version,
) -> Result<CheckOutcome, String>
where
    F: FnOnce() -> Result<CheckOutcome, String>,
{
    match fetch() {
        Ok(outcome) => Ok(outcome),
        Err(error) => match cached {
            Some(outcome) => Ok(normalize_cached_outcome(outcome, current)),
            None => Err(error),
        },
    }
}
struct DeadlineReader<'a, R> {
    inner: &'a mut R,
    deadline: Instant,
}
impl<R: Read> Read for DeadlineReader<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if Instant::now() >= self.deadline {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                DOWNLOAD_DEADLINE_ERROR,
            ));
        }
        self.inner.read(buf)
    }
}
pub const UPDATE_ROLLED_BACK_BALLOON: &str =
    "No se pudo completar la actualización; se mantuvo la versión anterior.";
pub const UPDATE_READY_TIMEOUT_MS: u32 = 20_000;
pub fn update_ready_event_name(old_pid: u32) -> String {
    format!("Local\\MascotaVirtualUpdateReady-{old_pid}")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateWait {
    Ready,
    ChildExited,
    Timeout,
}
pub fn signal_update_ready(old_pid: u32) {
    let name = wide(&update_ready_event_name(old_pid));
    if let Ok(event) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(name.as_ptr())) } {
        unsafe {
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

fn parse_version_component(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

impl Version {
    pub fn parse_numeric(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let major = parse_version_component(parts.next()?)?;
        let minor = parse_version_component(parts.next()?)?;
        let patch = parse_version_component(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }

    pub fn parse_tag(tag: &str) -> Option<Self> {
        let rest = tag.strip_prefix('v')?;
        Self::parse_numeric(rest)
    }

    pub fn tag(&self) -> String {
        format!("v{}.{}.{}", self.major, self.minor, self.patch)
    }
}

pub fn current_version() -> Version {
    Version::parse_numeric(env!("CARGO_PKG_VERSION")).expect("CARGO_PKG_VERSION is valid semver")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: Version,
    pub release_page: String,
    pub exe_url: Option<String>,
    pub sha_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallableUpdate {
    pub version: Version,
    pub exe_url: String,
    pub sha_url: String,
    pub release_page: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckOutcome {
    UpToDate {
        latest: Version,
    },
    Available {
        version: Version,
        release_page: String,
        installable: Option<InstallableUpdate>,
    },
}

#[derive(Debug)]
pub enum UpdateEvent {
    CheckFinished {
        on_demand: bool,
        auto_install: bool,
        result: Result<CheckOutcome, String>,
    },
    InstallFinished(Result<(), String>),
}

static EVENTS: Mutex<Vec<UpdateEvent>> = Mutex::new(Vec::new());

fn push_event(event: UpdateEvent) {
    if let Ok(mut events) = EVENTS.lock() {
        events.push(event);
    }
}

pub fn take_events() -> Vec<UpdateEvent> {
    match EVENTS.lock() {
        Ok(mut events) => std::mem::take(&mut *events),
        Err(_) => Vec::new(),
    }
}

#[derive(Deserialize)]
struct ReleaseJson {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<ReleaseAssetJson>,
}

#[derive(Deserialize)]
struct ReleaseAssetJson {
    name: String,
    browser_download_url: String,
}

struct HttpsUrl {
    host: String,
    path: String,
}

fn parse_https_url(url: &str) -> Result<HttpsUrl, String> {
    let reject =
        || "URL no permitida: se requiere HTTPS desde un host de GitHub autorizado".to_string();
    if url.is_empty()
        || url
            .bytes()
            .any(|byte| byte <= 0x20 || byte == 0x7f || byte == b'#')
    {
        return Err(reject());
    }
    let rest = url.strip_prefix("https://").ok_or_else(reject)?;
    let (authority, remainder) = match rest.find(['/', '?']) {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, ""),
    };
    if authority.is_empty() || authority.contains('@') || authority.contains(':') {
        return Err(reject());
    }
    let host = authority.to_ascii_lowercase();
    if !ALLOWED_HOSTS.contains(&host.as_str()) {
        return Err(reject());
    }
    let path = if remainder.is_empty() {
        "/".to_string()
    } else if remainder.starts_with('/') {
        remainder.to_string()
    } else {
        format!("/{remainder}")
    };
    Ok(HttpsUrl { host, path })
}

pub fn validate_download_url(url: &str) -> Result<(), String> {
    parse_https_url(url).map(|_| ())
}

pub fn resolve_redirect_url(current_url: &str, location: &str) -> Result<String, String> {
    let location = location.trim();
    if location.is_empty() {
        return Err("el servidor envió una redirección vacía".to_string());
    }
    let next = if location.starts_with("https://") {
        location.to_string()
    } else if location.starts_with('/') && !location.starts_with("//") {
        let base = parse_https_url(current_url)?;
        format!("https://{}{}", base.host, location)
    } else {
        return Err("el servidor envió una redirección no permitida".to_string());
    };
    parse_https_url(&next)?;
    Ok(next)
}

pub fn parse_release(json: &str) -> Option<ReleaseInfo> {
    let parsed: ReleaseJson = serde_json::from_str(json).ok()?;
    if parsed.draft || parsed.prerelease {
        return None;
    }
    let version = Version::parse_tag(&parsed.tag_name)?;
    let find_asset = |name: &str| -> Option<String> {
        parsed
            .assets
            .iter()
            .find(|asset| asset.name == name)
            .and_then(|asset| {
                validate_download_url(&asset.browser_download_url)
                    .ok()
                    .map(|_| asset.browser_download_url.clone())
            })
    };
    let exe_url = find_asset(EXE_ASSET);
    let sha_url = find_asset(SHA_ASSET);
    Some(ReleaseInfo {
        version,
        release_page: parsed.html_url,
        exe_url,
        sha_url,
    })
}

pub fn evaluate_release(json: &str, current: Version) -> Option<CheckOutcome> {
    let release = parse_release(json)?;
    if release.version <= current {
        return Some(CheckOutcome::UpToDate {
            latest: release.version,
        });
    }
    let installable = match (release.exe_url, release.sha_url) {
        (Some(exe_url), Some(sha_url)) => Some(InstallableUpdate {
            version: release.version,
            exe_url,
            sha_url,
            release_page: release.release_page.clone(),
        }),
        _ => None,
    };
    Some(CheckOutcome::Available {
        version: release.version,
        release_page: release.release_page,
        installable,
    })
}

pub fn format_check_update(outcome: &CheckOutcome) -> String {
    let current = current_version();
    match outcome {
        CheckOutcome::UpToDate { latest } => format!(
            "Versión actual: {}\nÚltima versión: {}\nEstado: ya tenés la última versión ({}).\n",
            current.tag(),
            latest.tag(),
            latest.tag()
        ),
        CheckOutcome::Available {
            version,
            release_page,
            installable,
        } => {
            if installable.is_some() {
                format!(
                    "Versión actual: {}\nÚltima versión: {}\nHay una nueva versión disponible: {}. Podés actualizar desde la bandeja o el selector.\n",
                    current.tag(),
                    version.tag(),
                    version.tag()
                )
            } else {
                format!(
                    "Versión actual: {}\nÚltima versión: {}\nHay una nueva versión ({}), pero la publicación no incluye los archivos para actualizar automáticamente. Descargala desde {}\n",
                    current.tag(),
                    version.tag(),
                    version.tag(),
                    release_page
                )
            }
        }
    }
}

pub fn newer_balloon(version: &Version) -> String {
    format!(
        "Hay una nueva versión ({}). Hacé clic en Actualizar en el menú.",
        version.tag()
    )
}

pub fn newer_without_assets_balloon(version: &Version, release_page: &str) -> String {
    format!(
        "Hay una nueva versión ({}), pero la publicación no incluye los archivos para actualizar automáticamente. Descargala desde {release_page}",
        version.tag()
    )
}

pub fn up_to_date_balloon(version: &Version) -> String {
    format!("Ya tenés la última versión ({})", version.tag())
}

pub fn updated_balloon(version: &str) -> String {
    format!("Mascota virtual se actualizó a la versión {version}.")
}

pub fn install_error_balloon(detail: &str) -> String {
    if detail == UPDATE_ROLLED_BACK_BALLOON {
        return detail.to_string();
    }
    format!("No se pudo actualizar: {detail}")
}

pub fn parse_sha256_file(text: &str) -> Option<[u8; 32]> {
    let token = text.split_whitespace().next()?;
    if token.len() != 64 {
        return None;
    }
    let mut digest = [0u8; 32];
    for (index, chunk) in token.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let high = hex_value(chunk[0])?;
        let low = hex_value(chunk[1])?;
        digest[index] = (high << 4) | low;
    }
    Some(digest)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn size_limit_error(max_bytes: u64) -> String {
    format!("la descarga supera el tamaño máximo permitido ({max_bytes} bytes)")
}

pub fn check_declared_size(content_length: Option<u64>, max_bytes: u64) -> Result<(), String> {
    match content_length {
        Some(length) if length > max_bytes => Err(size_limit_error(max_bytes)),
        _ => Ok(()),
    }
}

pub fn copy_capped<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    max_bytes: u64,
) -> Result<u64, String> {
    let mut buffer = [0u8; 16 * 1024];
    let mut total: u64 = 0;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| format!("no se pudo leer la descarga: {error}"))?;
        if read == 0 {
            break;
        }
        let read = read as u64;
        let next = total
            .checked_add(read)
            .ok_or_else(|| size_limit_error(max_bytes))?;
        if next > max_bytes {
            return Err(size_limit_error(max_bytes));
        }
        writer
            .write_all(&buffer[..read as usize])
            .map_err(|error| {
                format!("no se pudo escribir el archivo de la actualización: {error}")
            })?;
        total = next;
    }
    writer
        .flush()
        .map_err(|error| format!("no se pudo escribir el archivo de la actualización: {error}"))?;
    Ok(total)
}

pub fn sha256_bytes(data: &[u8]) -> Result<[u8; 32], String> {
    unsafe {
        let mut algorithm = BCRYPT_ALG_HANDLE(std::ptr::null_mut());
        let status = BCryptOpenAlgorithmProvider(
            &mut algorithm,
            BCRYPT_SHA256_ALGORITHM,
            PCWSTR::null(),
            BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS(0),
        );
        if status.0 < 0 {
            return Err(format!("no se pudo iniciar SHA-256 ({})", status.0));
        }
        let mut digest = [0u8; 32];
        let status = BCryptHash(algorithm, None, data, &mut digest);
        let _ = BCryptCloseAlgorithmProvider(algorithm, 0);
        if status.0 < 0 {
            return Err(format!("no se pudo calcular SHA-256 ({})", status.0));
        }
        Ok(digest)
    }
}

pub fn is_pe_executable(bytes: &[u8]) -> bool {
    bytes.starts_with(b"MZ")
}

pub fn verify_downloaded_exe(bytes: &[u8], expected: &[u8; 32]) -> Result<(), String> {
    if !is_pe_executable(bytes) {
        return Err("el archivo descargado no es un ejecutable de Windows válido".to_string());
    }
    let actual = sha256_bytes(bytes)?;
    if &actual != expected {
        return Err(
            "la suma SHA-256 del archivo descargado no coincide con la publicada".to_string(),
        );
    }
    Ok(())
}

pub fn verify_or_remove_new_file(path: &Path, expected: &[u8; 32]) -> Result<(), String> {
    let result = (|| -> Result<(), String> {
        let metadata = std::fs::metadata(path)
            .map_err(|error| format!("no se encontró el archivo descargado: {error}"))?;
        if metadata.len() > MAX_DOWNLOAD_BYTES {
            return Err(size_limit_error(MAX_DOWNLOAD_BYTES));
        }
        let bytes = std::fs::read(path)
            .map_err(|error| format!("no se pudo leer el archivo descargado: {error}"))?;
        verify_downloaded_exe(&bytes, expected)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(path);
    }
    result
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(suffix);
    PathBuf::from(value)
}

pub fn new_exe_path(exe: &Path) -> PathBuf {
    with_suffix(exe, ".new")
}

pub fn old_exe_path(exe: &Path) -> PathBuf {
    with_suffix(exe, ".old")
}

pub const OLD_CLEANUP_RETRY_DELAYS_MS: [u64; 7] = [500, 1_000, 2_000, 4_000, 8_000, 15_000, 30_000];

pub fn cleanup_stale_old_with<R, S>(exe: &Path, mut remove: R, mut sleep: S) -> bool
where
    R: FnMut(&Path) -> std::io::Result<()>,
    S: FnMut(Duration),
{
    let old_path = old_exe_path(exe);
    let mut retries = 0usize;
    loop {
        match remove(&old_path) {
            Ok(()) => return true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return true,
            Err(_) => {}
        }
        let Some(&delay_ms) = OLD_CLEANUP_RETRY_DELAYS_MS.get(retries) else {
            return false;
        };
        retries += 1;
        sleep(Duration::from_millis(delay_ms));
    }
}

pub fn cleanup_stale_old(exe: &Path) -> bool {
    cleanup_stale_old_with(exe, |path| std::fs::remove_file(path), std::thread::sleep)
}

pub fn spawn_stale_old_cleanup(exe: &Path) {
    let exe = exe.to_path_buf();
    std::thread::spawn(move || {
        cleanup_stale_old(&exe);
    });
}

pub fn install_update_with<F>(
    exe: &Path,
    new_path: &Path,
    old_pid: u32,
    spawn: F,
) -> Result<(), String>
where
    F: FnOnce(&Path, u32) -> Result<UpdateWait, String>,
{
    let old_path = old_exe_path(exe);
    let result = (|| -> Result<(), String> {
        let _ = std::fs::remove_file(&old_path);
        std::fs::rename(exe, &old_path)
            .map_err(|error| format!("no se pudo preparar el ejecutable actual: {error}"))?;
        if let Err(error) = std::fs::rename(new_path, exe) {
            let _ = std::fs::rename(&old_path, exe);
            return Err(format!("no se pudo colocar la versión nueva: {error}"));
        }
        let wait = match spawn(exe, old_pid) {
            Ok(wait) => wait,
            Err(error) => {
                restore_old_exe_with(exe, |_| Ok(()))?;
                return Err(format!("no se pudo iniciar la versión nueva: {error}"));
            }
        };
        if wait == UpdateWait::Ready {
            return Ok(());
        }
        restore_old_exe_with(exe, |_| Ok(()))?;
        Err(UPDATE_ROLLED_BACK_BALLOON.to_string())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(new_path);
    }
    result
}

pub fn restore_old_exe_with<F>(exe: &Path, relaunch: F) -> Result<(), String>
where
    F: FnOnce(&Path) -> Result<(), String>,
{
    let old_path = old_exe_path(exe);
    let bad_path = new_exe_path(exe);
    if !old_path.exists() {
        return Err("no se encontró la versión anterior para restaurar".to_string());
    }
    let _ = std::fs::remove_file(&bad_path);
    if std::fs::rename(exe, &bad_path).is_err() {
        let _ = std::fs::remove_file(exe);
    }
    std::fs::rename(&old_path, exe)
        .map_err(|error| format!("no se pudo restaurar la versión anterior: {error}"))?;
    let _ = std::fs::remove_file(&bad_path);
    relaunch(exe)
}

pub fn updated_process_command(
    exe: &Path,
    old_pid: u32,
    open_selector: bool,
) -> std::process::Command {
    let mut command = std::process::Command::new(exe);
    command.arg(UPDATE_FLAG).arg(old_pid.to_string());
    if open_selector {
        command.arg(OPEN_SELECTOR_FLAG);
    }
    command
}

fn spawn_and_wait_updated_process(
    exe: &Path,
    old_pid: u32,
    open_selector: bool,
) -> Result<UpdateWait, String> {
    let name = wide(&update_ready_event_name(old_pid));
    let event = unsafe { CreateEventW(None, true, false, PCWSTR(name.as_ptr())) }
        .map_err(|e| format!("no se pudo crear la señal de actualización: {e}"))?;
    let spawned = updated_process_command(exe, old_pid, open_selector).spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => {
            unsafe {
                let _ = CloseHandle(event);
            }
            return Err(format!("no se pudo iniciar la aplicación actualizada: {e}"));
        }
    };
    let handles = [event, HANDLE(child.as_raw_handle())];
    let result = unsafe { WaitForMultipleObjects(&handles, false, UPDATE_READY_TIMEOUT_MS) };
    unsafe {
        let _ = CloseHandle(event);
    }
    let wait = if result == WAIT_OBJECT_0 {
        UpdateWait::Ready
    } else if result == WAIT_TIMEOUT {
        UpdateWait::Timeout
    } else {
        UpdateWait::ChildExited
    };
    if wait != UpdateWait::Ready {
        let _ = child.kill();
        let _ = child.wait();
    }
    Ok(wait)
}

fn user_agent() -> String {
    format!("mascota-virtual/{}", env!("CARGO_PKG_VERSION"))
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

struct WinHttpHandle(*mut c_void);

impl WinHttpHandle {
    fn new(handle: *mut c_void) -> Option<Self> {
        if handle.is_null() {
            None
        } else {
            Some(Self(handle))
        }
    }
}

impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

struct HttpResponse {
    request: WinHttpHandle,
    _connect: WinHttpHandle,
    _session: WinHttpHandle,
}

impl Read for HttpResponse {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let mut read = 0u32;
        let length = buf.len().min(u32::MAX as usize) as u32;
        let result = unsafe {
            WinHttpReadData(
                self.request.0,
                buf.as_mut_ptr() as *mut c_void,
                length,
                &mut read,
            )
        };
        result.map_err(|error| std::io::Error::other(error.to_string()))?;
        Ok(read as usize)
    }
}

unsafe fn query_status(request: *mut c_void) -> Result<u32, String> {
    let mut status = 0u32;
    let mut length = std::mem::size_of::<u32>() as u32;
    unsafe {
        WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut c_void),
            &mut length,
            std::ptr::null_mut(),
        )
    }
    .map_err(|error| format!("no se pudo leer el estado de la respuesta: {error}"))?;
    Ok(status)
}

unsafe fn query_location(request: *mut c_void) -> Result<String, String> {
    let mut buffer = vec![0u16; 16 * 1024];
    let mut length = (buffer.len() * 2) as u32;
    unsafe {
        WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_LOCATION,
            PCWSTR::null(),
            Some(buffer.as_mut_ptr() as *mut c_void),
            &mut length,
            std::ptr::null_mut(),
        )
    }
    .map_err(|_| "el servidor envió una redirección sin destino".to_string())?;
    let chars = ((length as usize) / 2).min(buffer.len());
    let slice = &buffer[..chars];
    let end = slice
        .iter()
        .position(|&value| value == 0)
        .unwrap_or(slice.len());
    Ok(String::from_utf16_lossy(&slice[..end]).trim().to_string())
}

unsafe fn query_content_length(request: *mut c_void) -> Option<u64> {
    let mut length = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let result = unsafe {
        WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut length as *mut u32 as *mut c_void),
            &mut size,
            std::ptr::null_mut(),
        )
    };
    result.ok().map(|_| length as u64)
}

fn http_get_response(url: &str, headers: &str, max_bytes: u64) -> Result<HttpResponse, String> {
    unsafe {
        let agent = wide(&user_agent());
        let session = WinHttpHandle::new(WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))
        .ok_or_else(|| "no se pudo iniciar la conexión HTTPS".to_string())?;
        WinHttpSetTimeouts(
            session.0,
            HTTP_TIMEOUT_MS,
            HTTP_TIMEOUT_MS,
            HTTP_TIMEOUT_MS,
            HTTP_TIMEOUT_MS,
        )
        .map_err(|error| format!("no se pudo configurar el tiempo de espera: {error}"))?;
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER.to_le_bytes();
        WinHttpSetOption(
            Some(session.0 as *const c_void),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(&policy),
        )
        .map_err(|error| format!("no se pudo configurar la política de redirecciones: {error}"))?;

        let headers_w: Vec<u16> = headers.encode_utf16().collect();
        let mut current_url = url.to_string();
        for _hop in 0..=MAX_REDIRECTS {
            let parsed = parse_https_url(&current_url)?;
            let host_w = wide(&parsed.host);
            let connect = WinHttpHandle::new(WinHttpConnect(
                session.0,
                PCWSTR(host_w.as_ptr()),
                INTERNET_DEFAULT_HTTPS_PORT,
                0,
            ))
            .ok_or_else(|| "no se pudo conectar con el servidor".to_string())?;
            let verb_w = wide("GET");
            let path_w = wide(&parsed.path);
            let request = WinHttpHandle::new(WinHttpOpenRequest(
                connect.0,
                PCWSTR(verb_w.as_ptr()),
                PCWSTR(path_w.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            ))
            .ok_or_else(|| "no se pudo preparar la solicitud HTTPS".to_string())?;
            WinHttpSendRequest(request.0, Some(&headers_w), None, 0, 0, 0)
                .map_err(|error| format!("no se pudo enviar la solicitud: {error}"))?;
            WinHttpReceiveResponse(request.0, std::ptr::null_mut())
                .map_err(|error| format!("no se pudo recibir la respuesta: {error}"))?;
            let status = query_status(request.0)?;
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                let location = query_location(request.0)?;
                current_url = resolve_redirect_url(&current_url, &location)?;
                continue;
            }
            if status != 200 {
                return Err(format!("el servidor respondió con error {status}"));
            }
            let content_length = query_content_length(request.0);
            check_declared_size(content_length, max_bytes)?;
            return Ok(HttpResponse {
                request,
                _connect: connect,
                _session: session,
            });
        }
        Err("el servidor envió demasiadas redirecciones".to_string())
    }
}

fn http_get_bytes(url: &str, headers: &str, max_bytes: u64) -> Result<Vec<u8>, String> {
    let mut response = http_get_response(url, headers, max_bytes)?;
    let mut data = Vec::new();
    let mut buffer = [0u8; 16 * 1024];
    loop {
        let read = response
            .read(&mut buffer)
            .map_err(|error| format!("no se pudo leer la respuesta: {error}"))?;
        if read == 0 {
            break;
        }
        if (data.len() as u64).saturating_add(read as u64) > max_bytes {
            return Err(size_limit_error(max_bytes));
        }
        data.extend_from_slice(&buffer[..read]);
    }
    Ok(data)
}

fn download_asset_to_file(
    url: &str,
    headers: &str,
    destination: &Path,
    deadline: Instant,
) -> Result<(), String> {
    let result = (|| -> Result<(), String> {
        if Instant::now() >= deadline {
            return Err(DOWNLOAD_DEADLINE_ERROR.to_string());
        }
        let mut response = http_get_response(url, headers, MAX_DOWNLOAD_BYTES)?;
        let mut file = std::fs::File::create(destination)
            .map_err(|error| format!("no se pudo crear el archivo de actualización: {error}"))?;
        let mut reader = DeadlineReader {
            inner: &mut response,
            deadline,
        };
        copy_capped(&mut reader, &mut file, MAX_DOWNLOAD_BYTES)?;
        let _ = file.sync_all();
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(destination);
    }
    result
}

fn fetch_latest_release() -> Result<CheckOutcome, String> {
    let headers = format!(
        "User-Agent: {}\r\nAccept: application/vnd.github+json\r\n",
        user_agent()
    );
    let body = http_get_bytes(RELEASES_LATEST_URL, &headers, MAX_API_BYTES)?;
    let text = String::from_utf8(body)
        .map_err(|_| "la respuesta de GitHub no es texto válido".to_string())?;
    evaluate_release(&text, current_version()).ok_or_else(|| {
        "la respuesta de GitHub no contiene una versión publicada válida".to_string()
    })
}

pub fn check_latest_release() -> Result<CheckOutcome, String> {
    let outcome = fetch_latest_release()?;
    if let Some(dir) = config::config_dir() {
        let _ = save_cached_update(&dir, &outcome, now_unix_secs());
    }
    Ok(outcome)
}

pub fn install_from_release(
    installable: &InstallableUpdate,
    exe: &Path,
    old_pid: u32,
    open_selector: bool,
) -> Result<(), String> {
    let new_path = new_exe_path(exe);
    let _ = std::fs::remove_file(&new_path);
    let deadline = Instant::now() + Duration::from_secs(UPDATE_DOWNLOAD_DEADLINE_SECS);
    let sha_headers = format!(
        "User-Agent: {}\r\nAccept: application/vnd.github+json\r\n",
        user_agent()
    );
    let sha_bytes = http_get_bytes(&installable.sha_url, &sha_headers, MAX_API_BYTES)?;
    let sha_text = String::from_utf8(sha_bytes)
        .map_err(|_| "el archivo de suma SHA-256 no es texto válido".to_string())?;
    let expected = parse_sha256_file(&sha_text).ok_or_else(|| {
        "el archivo de suma SHA-256 publicado no tiene un formato válido".to_string()
    })?;
    let download_headers = format!("User-Agent: {}\r\n", user_agent());
    download_asset_to_file(&installable.exe_url, &download_headers, &new_path, deadline)?;
    verify_or_remove_new_file(&new_path, &expected)?;
    install_update_with(exe, &new_path, old_pid, move |exe, pid| {
        spawn_and_wait_updated_process(exe, pid, open_selector)
    })
}

pub fn spawn_periodic_checker() {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(FIRST_CHECK_DELAY_SECS));
        let result = check_latest_release_cached();
        push_event(UpdateEvent::CheckFinished {
            on_demand: false,
            auto_install: false,
            result,
        });
        std::thread::sleep(Duration::from_secs(CHECK_INTERVAL_SECS));
    });
}

pub fn spawn_check(on_demand: bool, auto_install: bool) {
    std::thread::spawn(move || {
        let result = if on_demand {
            check_latest_release()
        } else {
            check_latest_release_cached()
        };
        push_event(UpdateEvent::CheckFinished {
            on_demand,
            auto_install,
            result,
        });
    });
}

pub fn spawn_install(
    installable: InstallableUpdate,
    exe: PathBuf,
    old_pid: u32,
    open_selector: bool,
) {
    std::thread::spawn(move || {
        let result = install_from_release(&installable, &exe, old_pid, open_selector);
        push_event(UpdateEvent::InstallFinished(result));
    });
}

pub fn wait_for_process_exit(pid: u32, timeout_ms: u32) -> bool {
    unsafe {
        match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            Ok(handle) => {
                let result = WaitForSingleObject(handle, timeout_ms);
                let _ = CloseHandle(handle);
                result == WAIT_OBJECT_0
            }
            Err(_) => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex as StdMutex;
    use std::time::{SystemTime, UNIX_EPOCH};

    const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn digest_from_hex(text: &str) -> [u8; 32] {
        parse_sha256_file(text).expect("valid sha256 digest")
    }

    #[test]
    fn version_parse_and_compare_is_numeric() {
        let a = Version::parse_tag("v1.2.3").expect("v1.2.3");
        assert_eq!(
            a,
            Version {
                major: 1,
                minor: 2,
                patch: 3
            }
        );
        assert_eq!(a.tag(), "v1.2.3");
        assert_eq!(Version::parse_numeric("1.2.3"), Some(a));

        let same = Version::parse_tag("v1.2.3").unwrap();
        assert_eq!(a, same);
        let older = Version::parse_tag("v1.2.2").unwrap();
        let newer = Version::parse_tag("v1.10.0").unwrap();
        assert!(older < a);
        assert!(newer > a);
        assert!(Version::parse_tag("v0.10.0").unwrap() > Version::parse_tag("v0.9.9").unwrap());
        assert!(Version::parse_tag("v2.0.0").unwrap() > Version::parse_tag("v1.99.99").unwrap());

        for malformed in [
            "",
            "1.2.3",
            "v1.2",
            "v1.2.3.4",
            "v1.x.3",
            "v1.2.3-rc.1",
            "v1.2.3+build",
            "v 1.2.3",
            "v-1.2.3",
            "v1.2.",
            "vv1.2.3",
            "V1.2.3",
        ] {
            assert_eq!(Version::parse_tag(malformed), None, "{malformed}");
        }
        assert_eq!(
            Version::parse_numeric("0.1.0"),
            Some(Version {
                major: 0,
                minor: 1,
                patch: 0
            })
        );
        assert_eq!(Version::parse_numeric("0.1.0-beta"), None);
        assert_eq!(Version::parse_numeric("0.1"), None);
        assert_eq!(
            current_version().tag(),
            format!("v{}", env!("CARGO_PKG_VERSION"))
        );
    }

    fn release_json(tag: &str, draft: bool, prerelease: bool, assets: &str) -> String {
        format!(
            r#"{{
                "tag_name": "{tag}",
                "draft": {draft},
                "prerelease": {prerelease},
                "html_url": "https://github.com/AdrianZarate/desktop-pets/releases/tag/{tag}",
                "assets": [{assets}]
            }}"#
        )
    }

    fn asset_json(name: &str, url: &str) -> String {
        format!(r#"{{"name":"{name}","browser_download_url":"{url}"}}"#)
    }

    fn full_release(tag: &str) -> String {
        let assets = [
            asset_json(
                EXE_ASSET,
                &format!(
                    "https://github.com/AdrianZarate/desktop-pets/releases/download/{tag}/{EXE_ASSET}"
                ),
            ),
            asset_json(
                SHA_ASSET,
                &format!(
                    "https://github.com/AdrianZarate/desktop-pets/releases/download/{tag}/{SHA_ASSET}"
                ),
            ),
            asset_json(
                "mascota-virtual.zip",
                "https://github.com/AdrianZarate/desktop-pets/releases/download/x/mascota-virtual.zip",
            ),
        ]
        .join(",");
        release_json(tag, false, false, &assets)
    }

    #[test]
    fn release_json_parsing_and_asset_selection() {
        let tag = "v0.2.0";
        let json = full_release(tag);
        let release = parse_release(&json).expect("valid release");
        assert_eq!(release.version, Version::parse_tag(tag).unwrap());
        assert_eq!(
            release.release_page,
            format!("https://github.com/AdrianZarate/desktop-pets/releases/tag/{tag}")
        );
        assert_eq!(
            release.exe_url.as_deref(),
            Some(
                format!(
                    "https://github.com/AdrianZarate/desktop-pets/releases/download/{tag}/{EXE_ASSET}"
                )
                .as_str()
            )
        );
        assert_eq!(
            release.sha_url.as_deref(),
            Some(
                format!(
                    "https://github.com/AdrianZarate/desktop-pets/releases/download/{tag}/{SHA_ASSET}"
                )
                .as_str()
            )
        );

        let only_exe = release_json(
            tag,
            false,
            false,
            &asset_json(EXE_ASSET, "https://github.com/a/b/mascota-virtual.exe"),
        );
        let release = parse_release(&only_exe).expect("release without sha");
        assert!(release.exe_url.is_some());
        assert_eq!(release.sha_url, None);

        let only_sha = release_json(
            tag,
            false,
            false,
            &asset_json(
                SHA_ASSET,
                "https://github.com/a/b/mascota-virtual.exe.sha256",
            ),
        );
        let release = parse_release(&only_sha).expect("release without exe");
        assert_eq!(release.exe_url, None);
        assert!(release.sha_url.is_some());

        assert_eq!(parse_release(&release_json(tag, true, false, "")), None);
        assert_eq!(parse_release(&release_json(tag, false, true, "")), None);
        assert_eq!(
            parse_release(&release_json("v0.2.0-rc.1", false, false, "")),
            None
        );
        assert_eq!(
            parse_release(&release_json("nonsense", false, false, "")),
            None
        );
        assert_eq!(parse_release("not json"), None);
        assert_eq!(
            parse_release(&release_json(
                tag,
                false,
                false,
                &asset_json(EXE_ASSET, "http://github.com/a/b/mascota-virtual.exe"),
            ))
            .and_then(|r| r.exe_url),
            None,
            "insecure asset URLs are not selectable"
        );
        assert_eq!(
            parse_release(&release_json(
                tag,
                false,
                false,
                &asset_json(EXE_ASSET, "https://evil.example/mascota-virtual.exe"),
            ))
            .and_then(|r| r.exe_url),
            None,
            "asset URLs on non allowlisted hosts are not selectable"
        );
    }

    #[test]
    fn evaluate_release_returns_newer_available_and_older_up_to_date() {
        let current = Version::parse_tag("v0.1.0").unwrap();
        let json = full_release("v0.2.0");
        match evaluate_release(&json, current).expect("outcome") {
            CheckOutcome::Available {
                version,
                release_page,
                installable,
            } => {
                assert_eq!(version, Version::parse_tag("v0.2.0").unwrap());
                assert!(release_page.contains("/releases/tag/v0.2.0"));
                let installable = installable.expect("installable assets");
                assert_eq!(installable.version, version);
                assert!(installable.exe_url.ends_with("mascota-virtual.exe"));
                assert!(installable.sha_url.ends_with("mascota-virtual.exe.sha256"));
            }
            other => panic!("expected Available, got {other:?}"),
        }

        let no_assets = release_json(
            "v0.2.0",
            false,
            false,
            &asset_json(EXE_ASSET, "https://github.com/a/b/mascota-virtual.exe"),
        );
        match evaluate_release(&no_assets, current).expect("outcome") {
            CheckOutcome::Available { installable, .. } => assert_eq!(installable, None),
            other => panic!("expected Available without installable, got {other:?}"),
        }

        match evaluate_release(&full_release("v0.1.0"), current).expect("outcome") {
            CheckOutcome::UpToDate { latest } => assert_eq!(latest, current),
            other => panic!("expected UpToDate, got {other:?}"),
        }
        match evaluate_release(&full_release("v0.0.9"), current).expect("outcome") {
            CheckOutcome::UpToDate { latest } => {
                assert_eq!(latest, Version::parse_tag("v0.0.9").unwrap())
            }
            other => panic!("expected UpToDate for older release, got {other:?}"),
        }
        assert_eq!(
            evaluate_release(&release_json("v0.2.0", true, false, ""), current),
            None
        );
        assert_eq!(
            evaluate_release(&release_json("v0.2.0", false, true, ""), current),
            None
        );
    }

    #[test]
    fn sha256_file_parsing_accepts_plain_and_filename_formats() {
        assert_eq!(hex(&digest_from_hex(ABC_SHA256)), ABC_SHA256);
        assert_eq!(
            hex(&digest_from_hex(&format!(
                "{ABC_SHA256}  mascota-virtual.exe"
            ))),
            ABC_SHA256
        );
        assert_eq!(
            hex(&digest_from_hex(&format!(
                "{ABC_SHA256} *mascota-virtual.exe\r\n"
            ))),
            ABC_SHA256
        );
        assert_eq!(
            hex(&digest_from_hex(&format!(
                "  {}\n",
                ABC_SHA256.to_uppercase()
            ))),
            ABC_SHA256
        );
        for bad in [
            "",
            "   ",
            "abc",
            &ABC_SHA256[..63],
            &format!("{ABC_SHA256}0"),
            &ABC_SHA256.replace('a', "g"),
        ] {
            assert_eq!(parse_sha256_file(bad), None, "{bad:?}");
        }
        assert_eq!(parse_sha256_file("zz"), None);
    }

    #[test]
    fn url_and_redirect_allowlist() {
        assert!(validate_download_url("https://api.github.com/repos/a/b/releases/latest").is_ok());
        assert!(validate_download_url(
            "https://github.com/AdrianZarate/desktop-pets/releases/download/v1/mascota-virtual.exe"
        )
        .is_ok());
        assert!(validate_download_url("https://objects.githubusercontent.com/x").is_ok());
        assert!(
            validate_download_url("https://release-assets.githubusercontent.com/x?y=1").is_ok()
        );
        assert!(validate_download_url("https://GITHUB.com/x").is_ok());

        for bad in [
            "",
            "http://github.com/x",
            "ftp://github.com/x",
            "https://evil.example/x",
            "https://github.com.evil.example/x",
            "https://evil.example/github.com",
            "https://user@github.com/x",
            "https://github.com:8443/x",
            "https:///x",
            "https://github.com/pa th",
            "github.com/x",
        ] {
            assert!(
                validate_download_url(bad).is_err(),
                "{bad} must be rejected"
            );
        }

        let current =
            "https://github.com/AdrianZarate/desktop-pets/releases/download/v1/mascota-virtual.exe";
        assert_eq!(
            resolve_redirect_url(
                current,
                "/AdrianZarate/desktop-pets/releases/download/v1/other"
            ),
            Ok(
                "https://github.com/AdrianZarate/desktop-pets/releases/download/v1/other"
                    .to_string()
            )
        );
        assert_eq!(
            resolve_redirect_url(
                "https://api.github.com/repos/a/releases/latest",
                "https://objects.githubusercontent.com/signed?x=1"
            ),
            Ok("https://objects.githubusercontent.com/signed?x=1".to_string())
        );
        assert!(resolve_redirect_url(current, "http://github.com/x").is_err());
        assert!(resolve_redirect_url(current, "https://evil.example/x").is_err());
        assert!(resolve_redirect_url(current, "//evil.example/x").is_err());
        assert!(resolve_redirect_url(current, "http://objects.githubusercontent.com/x").is_err());
        assert!(resolve_redirect_url(current, "").is_err());
    }

    #[test]
    fn size_cap_is_enforced_for_headers_and_streaming() {
        assert_eq!(MAX_DOWNLOAD_BYTES, 64 * 1024 * 1024);
        assert!(check_declared_size(None, MAX_DOWNLOAD_BYTES).is_ok());
        assert!(check_declared_size(Some(0), MAX_DOWNLOAD_BYTES).is_ok());
        assert!(check_declared_size(Some(MAX_DOWNLOAD_BYTES), MAX_DOWNLOAD_BYTES).is_ok());
        assert!(check_declared_size(Some(MAX_DOWNLOAD_BYTES + 1), MAX_DOWNLOAD_BYTES).is_err());
        assert!(check_declared_size(Some(5), 4).is_err());

        let data = b"MZabc";
        let mut reader = &data[..];
        let mut out = Vec::new();
        let copied = copy_capped(&mut reader, &mut out, 5).expect("fits");
        assert_eq!(copied, 5);
        assert_eq!(out, data);

        let mut reader = &data[..];
        let mut out = Vec::new();
        let error = copy_capped(&mut reader, &mut out, 4).expect_err("too large");
        assert!(error.contains("tamaño máximo"), "error: {error}");
        assert!(out.len() <= 4);
    }

    #[test]
    fn sha256_known_vectors_via_bcrypt() {
        assert_eq!(hex(&sha256_bytes(b"").unwrap()), EMPTY_SHA256);
        assert_eq!(hex(&sha256_bytes(b"abc").unwrap()), ABC_SHA256);
    }

    #[test]
    fn mz_check_and_verification() {
        assert!(is_pe_executable(b"MZ\x90\x00"));
        assert!(is_pe_executable(b"MZ"));
        assert!(!is_pe_executable(b"PK\x03\x04"));
        assert!(!is_pe_executable(b"M"));
        assert!(!is_pe_executable(b""));

        let data = b"MZ\x90\x00fake exe payload";
        let expected = sha256_bytes(data).unwrap();
        assert!(verify_downloaded_exe(data, &expected).is_ok());

        let mut wrong = expected;
        wrong[0] ^= 0xff;
        assert!(verify_downloaded_exe(data, &wrong).is_err());

        let not_exe = b"PK\x03\x04";
        let not_exe_digest = sha256_bytes(not_exe).unwrap();
        assert!(verify_downloaded_exe(not_exe, &not_exe_digest).is_err());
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
                "mascota-virtual-update-{label}-{}-{nanos}-{seq}",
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
    fn new_and_old_paths_append_suffixes() {
        let exe = Path::new(r"C:\Apps\Mascota\mascota-virtual.exe");
        assert_eq!(
            new_exe_path(exe),
            PathBuf::from(r"C:\Apps\Mascota\mascota-virtual.exe.new")
        );
        assert_eq!(
            old_exe_path(exe),
            PathBuf::from(r"C:\Apps\Mascota\mascota-virtual.exe.old")
        );
    }

    #[test]
    fn verify_or_remove_new_file_keeps_valid_and_deletes_invalid() {
        let temp = TempDir::new("verify");
        let data = b"MZ\x90\x00verified";
        let expected = sha256_bytes(data).unwrap();

        let good = temp.path().join("mascota-virtual.exe.new");
        fs::write(&good, data).unwrap();
        assert!(verify_or_remove_new_file(&good, &expected).is_ok());
        assert!(good.exists(), "verified file must stay for replacement");

        let bad_digest = temp.path().join("bad-digest.new");
        fs::write(&bad_digest, data).unwrap();
        let mut wrong = expected;
        wrong[31] ^= 0x01;
        assert!(verify_or_remove_new_file(&bad_digest, &wrong).is_err());
        assert!(!bad_digest.exists(), "unverified .new must be deleted");

        let not_exe = temp.path().join("not-exe.new");
        fs::write(&not_exe, b"PK\x03\x04").unwrap();
        assert!(verify_or_remove_new_file(&not_exe, &expected).is_err());
        assert!(!not_exe.exists(), "non-MZ .new must be deleted");
    }

    #[test]
    fn install_success_replaces_exe_and_calls_spawner_with_old_pid() {
        let temp = TempDir::new("success");
        let exe = temp.path().join("mascota-virtual.exe");
        let new_path = new_exe_path(&exe);
        let old_path = old_exe_path(&exe);
        fs::write(&exe, b"old-exe").unwrap();
        fs::write(&new_path, b"new-exe").unwrap();

        let seen = StdMutex::new(None);
        let result = install_update_with(&exe, &new_path, 4321, |path, pid| {
            *seen.lock().unwrap() = Some((path.to_path_buf(), pid));
            Ok(UpdateWait::Ready)
        });
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(fs::read(&exe).unwrap(), b"new-exe");
        assert_eq!(fs::read(&old_path).unwrap(), b"old-exe");
        assert!(!new_path.exists());
        let seen = seen.into_inner().unwrap().expect("spawner called");
        assert_eq!(seen.0, exe);
        assert_eq!(seen.1, 4321);
    }

    #[test]
    fn install_second_rename_failure_restores_old_exe() {
        let temp = TempDir::new("rename-fail");
        let exe = temp.path().join("mascota-virtual.exe");
        let new_path = new_exe_path(&exe);
        let old_path = old_exe_path(&exe);
        fs::write(&exe, b"old-exe").unwrap();
        // new_path is missing, so the second rename fails after exe moved aside.

        let result = install_update_with(&exe, &new_path, 99, |_, _| Ok(UpdateWait::Ready));
        assert!(result.is_err(), "{result:?}");
        assert_eq!(fs::read(&exe).unwrap(), b"old-exe");
        assert!(!old_path.exists());
        assert!(!new_path.exists());
    }

    #[test]
    fn install_spawn_failure_rolls_back_and_deletes_new_file() {
        let temp = TempDir::new("spawn-fail");
        let exe = temp.path().join("mascota-virtual.exe");
        let new_path = new_exe_path(&exe);
        let old_path = old_exe_path(&exe);
        fs::write(&exe, b"old-exe").unwrap();
        fs::write(&new_path, b"new-exe").unwrap();

        let error = install_update_with(&exe, &new_path, 7, |_, _| {
            Err::<UpdateWait, _>("no se pudo iniciar el proceso".to_string())
        })
        .expect_err("spawn failure must roll back");
        assert!(error.contains("no se pudo iniciar"), "{error}");
        assert_eq!(fs::read(&exe).unwrap(), b"old-exe");
        assert!(!old_path.exists());
        assert!(!new_path.exists(), "failed .new must be deleted");
    }

    #[test]
    fn stale_old_is_cleaned_up_and_missing_ignored() {
        let temp = TempDir::new("stale");
        let exe = temp.path().join("mascota-virtual.exe");
        let old_path = old_exe_path(&exe);
        fs::write(&exe, b"exe").unwrap();
        fs::write(&old_path, b"old").unwrap();
        cleanup_stale_old(&exe);
        assert!(exe.exists());
        assert!(!old_path.exists());
        cleanup_stale_old(&exe);
    }

    #[test]
    fn user_facing_update_texts_are_spanish_and_match_spec() {
        let v = Version::parse_tag("v0.2.0").unwrap();
        assert_eq!(
            newer_balloon(&v),
            "Hay una nueva versión (v0.2.0). Hacé clic en Actualizar en el menú."
        );
        assert_eq!(
            up_to_date_balloon(&v),
            "Ya tenés la última versión (v0.2.0)"
        );
        assert_eq!(DOWNLOADING_BALLOON, "Descargando actualización…");
        assert_eq!(SEARCH_FAILED_BALLOON, "No se pudo buscar actualizaciones");
        assert_eq!(
            updated_balloon("0.2.0"),
            "Mascota virtual se actualizó a la versión 0.2.0."
        );
        assert_eq!(
            install_error_balloon("fallo de red"),
            "No se pudo actualizar: fallo de red"
        );
        let without = newer_without_assets_balloon(
            &v,
            "https://github.com/AdrianZarate/desktop-pets/releases/tag/v0.2.0",
        );
        assert!(without.contains("v0.2.0"), "{without}");
        assert!(
            without.contains("https://github.com/AdrianZarate/desktop-pets/releases/tag/v0.2.0"),
            "{without}"
        );
    }

    #[test]
    fn check_update_cli_text_reports_versions_in_spanish() {
        let current = current_version();
        let up_to_date = format_check_update(&CheckOutcome::UpToDate { latest: current });
        assert!(up_to_date.contains("Versión actual: v"), "{up_to_date}");
        assert!(up_to_date.contains("Última versión: v"), "{up_to_date}");
        assert!(
            up_to_date.contains("ya tenés la última versión"),
            "{up_to_date}"
        );
        assert!(
            up_to_date.contains(&format!("({})", current.tag())),
            "{up_to_date}"
        );

        let newer = Version::parse_tag("v0.3.0").unwrap();
        let available = format_check_update(&CheckOutcome::Available {
            version: newer,
            release_page: "https://github.com/AdrianZarate/desktop-pets/releases/tag/v0.3.0"
                .to_string(),
            installable: Some(InstallableUpdate {
                version: newer,
                exe_url: "https://github.com/AdrianZarate/desktop-pets/releases/download/v0.3.0/mascota-virtual.exe".to_string(),
                sha_url: "https://github.com/AdrianZarate/desktop-pets/releases/download/v0.3.0/mascota-virtual.exe.sha256".to_string(),
                release_page: "https://github.com/AdrianZarate/desktop-pets/releases/tag/v0.3.0".to_string(),
            }),
        });
        assert!(available.contains("Última versión: v0.3.0"), "{available}");
        assert!(available.contains("v0.3.0"), "{available}");

        let no_assets = format_check_update(&CheckOutcome::Available {
            version: newer,
            release_page: "https://github.com/AdrianZarate/desktop-pets/releases/tag/v0.3.0"
                .to_string(),
            installable: None,
        });
        assert!(
            no_assets.contains("https://github.com/AdrianZarate/desktop-pets/releases/tag/v0.3.0"),
            "{no_assets}"
        );
    }

    #[test]
    fn periodic_scheduling_constants_match_design() {
        assert_eq!(FIRST_CHECK_DELAY_SECS, 30);
        assert_eq!(CHECK_INTERVAL_SECS, 24 * 60 * 60);
        assert_eq!(UPDATED_FROM_WAIT_MS, 10_000);
    }

    #[test]
    fn update_handshake_ready_keeps_old_and_failures_roll_back() {
        for outcome in [
            UpdateWait::Ready,
            UpdateWait::ChildExited,
            UpdateWait::Timeout,
        ] {
            let temp = TempDir::new("handshake");
            let exe = temp.path().join("mascota-virtual.exe");
            let new_path = new_exe_path(&exe);
            let old_path = old_exe_path(&exe);
            fs::write(&exe, b"old-exe").unwrap();
            fs::write(&new_path, b"new-exe").unwrap();
            let result = install_update_with(&exe, &new_path, 42, |_, _| Ok(outcome));
            if outcome == UpdateWait::Ready {
                assert!(result.is_ok(), "{result:?}");
                assert_eq!(fs::read(&exe).unwrap(), b"new-exe");
                assert_eq!(fs::read(&old_path).unwrap(), b"old-exe");
            } else {
                assert_eq!(result, Err(UPDATE_ROLLED_BACK_BALLOON.to_string()));
                assert_eq!(fs::read(&exe).unwrap(), b"old-exe", "{outcome:?}");
                assert!(!old_path.exists() && !new_path.exists());
            }
        }
        assert_eq!(
            install_error_balloon(UPDATE_ROLLED_BACK_BALLOON),
            UPDATE_ROLLED_BACK_BALLOON
        );
    }

    #[test]
    fn post_mutex_failure_restores_old_exe_and_relaunches_it() {
        let temp = TempDir::new("self-restore");
        let exe = temp.path().join("mascota-virtual.exe");
        fs::write(&exe, b"bad-new").unwrap();
        fs::write(old_exe_path(&exe), b"good-old").unwrap();
        let relaunched = StdMutex::new(None);
        restore_old_exe_with(&exe, |path| {
            *relaunched.lock().unwrap() = Some(path.to_path_buf());
            Ok(())
        })
        .expect("restores");
        assert_eq!(fs::read(&exe).unwrap(), b"good-old");
        assert!(!old_exe_path(&exe).exists() && !new_exe_path(&exe).exists());
        assert_eq!(relaunched.into_inner().unwrap(), Some(exe));
    }

    #[test]
    fn relaunch_command_carries_open_selector_only_when_requested() {
        let exe = Path::new(r"C:\Apps\Mascota\mascota-virtual.exe");
        let plain: Vec<String> = updated_process_command(exe, 321, false)
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(plain, vec!["--updated-from", "321"]);
        let selector: Vec<String> = updated_process_command(exe, 321, true)
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(selector, vec!["--updated-from", "321", "--open-selector"]);
    }

    #[test]
    fn spawn_updated_process_is_injected_without_executing_real_exe() {
        // File-operation tests use the injected spawner; this test documents
        // that the production spawner is only invoked through that injection point.
        let temp = TempDir::new("no-exec");
        let exe = temp.path().join("mascota-virtual.exe");
        fs::write(&exe, b"old").unwrap();
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let result = install_update_with(&exe, &new_exe_path(&exe), 1, |_, _| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(UpdateWait::Ready)
        });
        assert!(result.is_err(), "missing .new must not spawn");
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn update_cache_is_reused_for_an_hour_and_ignored_when_stale() {
        let temp = TempDir::new("cache");
        let version = Version::parse_tag("v0.2.0").unwrap();
        let outcome = CheckOutcome::Available {
            version,
            release_page: "https://github.com/AdrianZarate/desktop-pets/releases/tag/v0.2.0"
                .to_string(),
            installable: Some(InstallableUpdate {
                version,
                exe_url: "https://github.com/a/b/mascota-virtual.exe".to_string(),
                sha_url: "https://github.com/a/b/mascota-virtual.exe.sha256".to_string(),
                release_page: "https://github.com/AdrianZarate/desktop-pets/releases/tag/v0.2.0"
                    .to_string(),
            }),
        };
        save_cached_update(temp.path(), &outcome, 1_000).unwrap();
        assert_eq!(
            load_cached_update(temp.path(), 1_000),
            Some(outcome.clone())
        );
        assert_eq!(
            load_cached_update(temp.path(), 1_000 + UPDATE_CACHE_TTL_SECS - 1),
            Some(outcome.clone())
        );
        assert_eq!(
            load_cached_update(temp.path(), 1_000 + UPDATE_CACHE_TTL_SECS),
            None
        );
        assert_eq!(
            normalize_cached_outcome(outcome, version),
            CheckOutcome::UpToDate { latest: version }
        );
        std::fs::write(temp.path().join(UPDATE_CACHE_FILE), "no json").unwrap();
        assert_eq!(load_cached_update(temp.path(), 1_000), None);
    }

    fn available_outcome(tag: &str) -> CheckOutcome {
        let version = Version::parse_tag(tag).expect("valid version");
        let release_page =
            format!("https://github.com/AdrianZarate/desktop-pets/releases/tag/{tag}");
        CheckOutcome::Available {
            version,
            release_page: release_page.clone(),
            installable: Some(InstallableUpdate {
                version,
                exe_url: "https://github.com/a/b/mascota-virtual.exe".to_string(),
                sha_url: "https://github.com/a/b/mascota-virtual.exe.sha256".to_string(),
                release_page,
            }),
        }
    }

    #[test]
    fn fresh_check_wins_over_stale_cached_up_to_date() {
        let current = Version::parse_tag("v0.7.1").unwrap();
        let cached = Some(CheckOutcome::UpToDate { latest: current });
        let fresh = available_outcome("v0.7.2");
        let fetch_calls = std::cell::Cell::new(0usize);
        let result = check_latest_release_fresh_or_cached_with(
            || {
                fetch_calls.set(fetch_calls.get() + 1);
                Ok(fresh.clone())
            },
            cached,
            current,
        );
        assert_eq!(result, Ok(fresh));
        assert_eq!(fetch_calls.get(), 1);
    }

    #[test]
    fn fresh_check_failure_falls_back_to_cached_outcome() {
        let current = Version::parse_tag("v0.7.1").unwrap();
        let cached = available_outcome("v0.7.2");
        let result = check_latest_release_fresh_or_cached_with(
            || Err("no se pudo consultar GitHub".to_string()),
            Some(cached.clone()),
            current,
        );
        assert_eq!(result, Ok(cached));
        let stale = available_outcome("v0.7.0");
        let result = check_latest_release_fresh_or_cached_with(
            || Err("no se pudo consultar GitHub".to_string()),
            Some(stale),
            current,
        );
        assert_eq!(
            result,
            Ok(CheckOutcome::UpToDate {
                latest: Version::parse_tag("v0.7.0").unwrap()
            })
        );
    }

    #[test]
    fn fresh_check_failure_without_cache_returns_error() {
        let current = Version::parse_tag("v0.7.1").unwrap();
        let result = check_latest_release_fresh_or_cached_with(
            || Err("no se pudo consultar GitHub".to_string()),
            None,
            current,
        );
        assert_eq!(result, Err("no se pudo consultar GitHub".to_string()));
    }

    #[test]
    fn download_deadline_aborts_with_spanish_error() {
        assert_eq!(UPDATE_DOWNLOAD_DEADLINE_SECS, 300);
        let data = b"MZdata".to_vec();
        let mut cursor = std::io::Cursor::new(data);
        let deadline = Instant::now() - Duration::from_secs(1);
        let mut reader = DeadlineReader {
            inner: &mut cursor,
            deadline,
        };
        let mut out = Vec::new();
        let error = copy_capped(&mut reader, &mut out, 100).expect_err("deadline must abort");
        assert!(error.contains("tiempo máximo"), "{error}");
        assert!(error.contains("descargar la actualización"), "{error}");
    }

    #[test]
    fn process_wait_is_bounded_and_handles_missing_pid() {
        assert!(!wait_for_process_exit(std::process::id(), 1));
        assert!(wait_for_process_exit(u32::MAX - 1, 1));
    }

    #[test]
    fn update_followup_texts_match_spec() {
        assert_eq!(
            INSTALLING_BALLOON,
            "Ya se está descargando la actualización…"
        );
        assert!(OLD_INSTANCE_RUNNING_MESSAGE.contains("sigue abierta"));
        assert!(OLD_INSTANCE_RUNNING_MESSAGE.contains("volvé a abrir"));
    }

    #[test]
    fn cleanup_retries_with_backoff_until_removal_succeeds() {
        let temp = TempDir::new("cleanup-retry");
        let exe = temp.path().join("mascota-virtual.exe");
        let expected_path = old_exe_path(&exe);
        let mut attempts = 0usize;
        let mut sleeps = Vec::new();
        let ok = cleanup_stale_old_with(
            &exe,
            |path| {
                assert_eq!(path, expected_path);
                attempts += 1;
                if attempts <= 3 {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        "locked",
                    ))
                } else {
                    Ok(())
                }
            },
            |delay| sleeps.push(delay),
        );
        assert!(ok);
        assert_eq!(attempts, 4);
        assert_eq!(
            sleeps,
            OLD_CLEANUP_RETRY_DELAYS_MS[..3]
                .iter()
                .copied()
                .map(Duration::from_millis)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn cleanup_stops_immediately_when_old_file_is_missing() {
        let temp = TempDir::new("cleanup-missing");
        let exe = temp.path().join("mascota-virtual.exe");
        let mut attempts = 0usize;
        let mut sleeps = Vec::new();
        let ok = cleanup_stale_old_with(
            &exe,
            |_| {
                attempts += 1;
                Err(std::io::Error::new(std::io::ErrorKind::NotFound, "missing"))
            },
            |delay| sleeps.push(delay),
        );
        assert!(ok);
        assert_eq!(attempts, 1);
        assert!(sleeps.is_empty());
    }

    #[test]
    fn cleanup_stops_after_bounded_retries_when_removal_keeps_failing() {
        let temp = TempDir::new("cleanup-fail");
        let exe = temp.path().join("mascota-virtual.exe");
        let mut attempts = 0usize;
        let mut sleeps = Vec::new();
        let ok = cleanup_stale_old_with(
            &exe,
            |_| {
                attempts += 1;
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "locked",
                ))
            },
            |delay| sleeps.push(delay),
        );
        assert!(!ok);
        assert_eq!(attempts, OLD_CLEANUP_RETRY_DELAYS_MS.len() + 1);
        assert_eq!(attempts, 8);
        assert_eq!(
            sleeps,
            OLD_CLEANUP_RETRY_DELAYS_MS
                .iter()
                .copied()
                .map(Duration::from_millis)
                .collect::<Vec<_>>()
        );
    }
}
