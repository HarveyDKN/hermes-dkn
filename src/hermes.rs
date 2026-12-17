//! Núcleo de Hermes DKN: rutas, detección de Hermes y operaciones oficiales.
//!
//! No hay código de DSH DKN aquí. Todo se apoya en la CLI oficial de Hermes y en
//! operaciones de archivo propias de esta app.

use serde::{Deserialize, Serialize};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

pub const APP_NAME: &str = "Hermes DKN";
pub const APP_SLUG: &str = "hermes-dkn";
pub const APP_ID: &str = "dev.dkn.HermesDkn";
pub const BUNDLED_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const UI_HTML: &str = include_str!("../assets/ui.html");
pub const UI_CSS: &str = include_str!("../assets/style.css");
pub const UI_JS: &str = include_str!("../assets/app.js");
pub const ICON_SVG: &str = include_str!("../assets/hermes-dkn.svg");

const HERMES_INSTALL_URL: &str = "https://hermes-agent.nousresearch.com/install.sh";

#[derive(Clone, Serialize, Default, Debug)]
pub struct Status {
    pub app_version: String,
    pub hermes_installed: bool,
    pub hermes_version: Option<String>,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub gateway_active: bool,
    pub gateway_owned: bool,
    pub app_installed: bool,
    pub restore_available: bool,
    pub installed_version: Option<String>,
    pub launcher_latest: Option<String>,
    pub launcher_update_available: bool,
    pub launcher_release_url: Option<String>,
    pub launcher_asset_url: Option<String>,
    pub launcher_sha_url: Option<String>,
    pub launcher_asset_name: Option<String>,
    pub launcher_checking: bool,
    pub launcher_checked: bool,
    pub dependencies_ok: Option<bool>,
    pub dependencies_message: Option<String>,
    pub message: String,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct LauncherCache {
    checked_at: u64,
    version: String,
    release_url: String,
    asset_url: Option<String>,
    asset_name: Option<String>,
    sha_url: Option<String>,
}

pub struct Paths {
    pub home: PathBuf,
    pub app_log: PathBuf,
    pub app_cache: PathBuf,
    pub app_bin: PathBuf,
    pub desktop: PathBuf,
    pub icon: PathBuf,
    pub hermes_home: PathBuf,
    pub hermes_agent: PathBuf,
    pub restore_dir: PathBuf,
    pub app_installed_marker: PathBuf,
}

impl Paths {
    pub fn detect() -> Self {
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"));
        let xdg = |name: &str, fallback: &str| {
            env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(fallback))
        };
        let data = xdg("XDG_DATA_HOME", ".local/share");
        let app_data = data.join(APP_SLUG);
        let cache = xdg("XDG_CACHE_HOME", ".cache");
        let state = xdg("XDG_STATE_HOME", ".local/state");
        let hermes_home = env::var_os("HERMES_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".hermes"));
        Self {
            home,
            app_cache: cache.join(APP_SLUG),
            app_log: state.join(APP_SLUG).join("hermes-dkn.log"),
            app_bin: app_data.join(APP_SLUG),
            desktop: data.join("applications").join(format!("{APP_SLUG}.desktop")),
            icon: data
                .join("icons/hicolor/scalable/apps")
                .join(format!("{APP_SLUG}.svg")),
            hermes_home,
            hermes_agent: PathBuf::new(),
            restore_dir: app_data.join("restore"),
            app_installed_marker: app_data.join("install.json"),
        }
    }

    pub fn finalize(mut self) -> Self {
        self.hermes_agent = self.hermes_home.join("hermes-agent");
        self
    }
}

pub struct App {
    pub paths: Paths,
    pub token: String,
    ui_port: AtomicU16,
    hermes_port: AtomicU16,
    gateway_owned: AtomicBool,
    status: Mutex<Status>,
    log: Mutex<Vec<String>>,
}

impl App {
    pub fn new() -> Self {
        let paths = Paths::detect().finalize();
        let app = Self {
            paths,
            token: random_token(),
            ui_port: AtomicU16::new(0),
            hermes_port: AtomicU16::new(0),
            gateway_owned: AtomicBool::new(false),
            status: Mutex::new(Status {
                app_version: BUNDLED_VERSION.into(),
                message: "Listo.".into(),
                ..Default::default()
            }),
            log: Mutex::new(Vec::new()),
        };
        app.log("Hermes DKN iniciado");
        app
    }

    pub fn set_ui_port(&self, port: u16) {
        self.ui_port.store(port, Ordering::SeqCst);
    }

    pub fn ui_port(&self) -> u16 {
        self.ui_port.load(Ordering::SeqCst)
    }

    pub fn launcher_url(&self) -> String {
        format!("http://127.0.0.1:{}/?t={}", self.ui_port(), self.token)
    }

    pub fn log(&self, message: &str) {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let line = format!("[{stamp}] {message}");
        if let Ok(mut lines) = self.log.lock() {
            lines.push(line.clone());
            if lines.len() > 400 {
                lines.remove(0);
            }
        }
        if let Some(parent) = self.paths.app_log.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.paths.app_log)
        {
            let _ = writeln!(file, "{line}");
        }
    }

    pub fn log_text(&self) -> String {
        self.log
            .lock()
            .map(|lines| lines.join("\n"))
            .unwrap_or_default()
    }

    pub fn status(&self) -> Status {
        self.status
            .lock()
            .map(|status| status.clone())
            .unwrap_or_default()
    }

    fn set_message(&self, message: &str) {
        if let Ok(mut status) = self.status.lock() {
            status.message = message.to_string();
        }
    }

    pub fn hermes_bin(&self) -> Option<PathBuf> {
        if let Some(raw) = env::var_os("HERMES_BIN").filter(|value| !value.is_empty()) {
            let path = PathBuf::from(raw);
            if is_executable(&path) {
                return Some(path);
            }
        }
        for path in [
            self.paths.home.join(".local/bin/hermes"),
            self.paths.hermes_home.join("bin/hermes"),
        ] {
            if is_executable(&path) {
                return Some(path);
            }
        }
        let path = env::var_os("PATH")?;
        for directory in env::split_paths(&path) {
            let candidate = directory.join("hermes");
            if is_executable(&candidate) {
                return Some(candidate);
            }
        }
        None
    }

    fn run_hermes(&self, args: &[&str]) -> Result<(bool, String), String> {
        let bin = self
            .hermes_bin()
            .ok_or_else(|| "No se encontró el comando `hermes`.".to_string())?;
        let output = Command::new(&bin)
            .args(args)
            .output()
            .map_err(|error| format!("No se pudo ejecutar hermes: {error}"))?;
        let mut text = String::from_utf8_lossy(&output.stdout).to_string();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        Ok((output.status.success(), text))
    }

    fn hermes_version(&self) -> Option<String> {
        let (ok, text) = self.run_hermes(&["--version"]).ok()?;
        if !ok {
            return None;
        }
        first_version(&text)
    }

    fn gateway_active(&self) -> bool {
        self.run_hermes(&["webapp", "--status"])
            .map(|(ok, text)| ok && text.to_lowercase().contains("serving at"))
            .unwrap_or(false)
    }

    fn app_installed(&self) -> bool {
        self.paths.app_bin.is_file() && self.paths.desktop.is_file()
    }

    /// Relee estado real sin tocar nada. Conserva la última versión conocida.
    pub fn refresh(&self) {
        let installed = self.hermes_bin().is_some();
        let version = if installed { self.hermes_version() } else { None };
        let gateway = if installed { self.gateway_active() } else { false };
        let restore = self.latest_restore().is_some();
        let installed_version = self.installed_version();
        if let Ok(mut status) = self.status.lock() {
            status.hermes_installed = installed;
            status.hermes_version = version.clone();
            status.gateway_active = gateway;
            status.gateway_owned = self.gateway_owned.load(Ordering::SeqCst);
            status.app_installed = self.app_installed();
            status.installed_version = installed_version.clone();
            status.restore_available = restore;
            if let Some(latest) = &status.launcher_latest {
                let current = installed_version
                    .as_deref()
                    .unwrap_or(BUNDLED_VERSION)
                    .to_string();
                status.launcher_update_available = version_gt(latest, &current);
            }
            if !installed {
                status.latest_version = None;
                status.update_available = false;
            } else if let Some(latest) = &status.latest_version {
                status.update_available = version
                    .as_deref()
                    .map(|current| version_gt(latest, current))
                    .unwrap_or(false);
            }
        }
    }

    pub fn check_update(&self) {
        self.refresh();
        if self.hermes_bin().is_none() {
            self.set_message("Hermes Agent no está instalado.");
            return;
        }
        match self.run_hermes(&["update", "--check"]) {
            Ok((true, text)) => {
                let latest = parse_update_check(&text);
                let current = self.status().hermes_version;
                if let Ok(mut status) = self.status.lock() {
                    status.latest_version = latest.clone();
                    status.update_available = latest
                        .as_deref()
                        .and_then(|latest| {
                            current
                                .as_deref()
                                .map(|current| version_gt(latest, current))
                        })
                        .unwrap_or(false);
                }
                let message = if self.status().update_available {
                    format!(
                        "Actualización disponible: {}.",
                        latest.unwrap_or_else(|| "nueva versión".into())
                    )
                } else {
                    "Hermes Agent está al día.".into()
                };
                self.set_message(&message);
                self.log(&message);
            }
            Ok((false, text)) => {
                let line = last_line(&text);
                self.set_message(&format!("No se pudo comprobar: {line}"));
                self.log(&format!("Comprobación falló: {line}"));
            }
            Err(error) => {
                self.set_message(&error);
            }
        }
        self.check_dependencies();
    }

    /// Lanza la webapp oficial y devuelve el enlace de un solo uso para el webview.
    pub fn launch_hermes(&self) -> Result<String, String> {
        if self.hermes_bin().is_none() {
            return Err("Hermes Agent no está instalado.".into());
        }
        let was_active = self.gateway_active();
        let mut result = self.run_hermes(&["webapp", "--no-open"])?;
        if !result.0 && result.1.to_lowercase().contains("webapp is off") {
            self.log("Webapp apagada; habilitándola en la configuración de Hermes");
            let _ = self.run_hermes(&["config", "set", "webapp.enabled", "true"]);
            result = self.run_hermes(&["webapp", "--no-open"])?;
        }
        if !result.0 {
            let message = format!("No se pudo abrir Hermes: {}", last_line(&result.1));
            self.log(&message);
            self.set_message(&message);
            return Err(message);
        }
        let url = extract_webapp_url(&result.1)
            .ok_or_else(|| "Hermes no devolvió un enlace de webapp.".to_string())?;
        if let Some(port) = local_port(&url) {
            self.hermes_port.store(port, Ordering::SeqCst);
        }
        if !was_active {
            self.gateway_owned.store(true, Ordering::SeqCst);
            self.log("Gateway de Hermes iniciado por Hermes DKN");
        } else {
            self.log("Gateway de Hermes ya estaba activo; se reutiliza");
        }
        if let Ok(mut status) = self.status.lock() {
            status.gateway_active = true;
            status.gateway_owned = self.gateway_owned.load(Ordering::SeqCst);
            status.message = "Hermes listo.".into();
        }
        Ok(url)
    }

    pub fn stop_owned_gateway(&self) {
        if self.gateway_owned.swap(false, Ordering::SeqCst) {
            let _ = self.run_hermes(&["gateway", "stop"]);
            self.log("Gateway propio detenido");
        }
    }

    pub fn installed_version(&self) -> Option<String> {
        let raw = fs::read_to_string(&self.paths.app_installed_marker).ok()?;
        let value = serde_json::from_str::<serde_json::Value>(&raw).ok()?;
        value.get("version").and_then(|v| v.as_str()).map(str::to_string)
    }

    /// Lanza la comprobación de release del lanzador en segundo plano.
    pub fn start_update_check(self: &Arc<Self>) {
        let app = self.clone();
        std::thread::spawn(move || {
            app.check_dependencies();
            app.check_launcher_update();
        });
    }

    pub fn check_launcher_update(&self) {
        if let Ok(mut status) = self.status.lock() {
            status.launcher_checking = true;
        }
        let cache_path = self.paths.app_cache.join("launcher-update.json");
        if let Ok(raw) = fs::read_to_string(&cache_path) {
            if let Ok(cache) = serde_json::from_str::<LauncherCache>(&raw) {
                if now_secs().saturating_sub(cache.checked_at) < 24 * 60 * 60 {
                    self.apply_launcher_cache(&cache);
                    return;
                }
            }
        }
        match fetch_launcher_release() {
            Ok(cache) => {
                let _ = fs::create_dir_all(&self.paths.app_cache);
                if let Ok(raw) = serde_json::to_string_pretty(&cache) {
                    let _ = fs::write(&cache_path, raw);
                }
                self.apply_launcher_cache(&cache);
            }
            Err(error) => {
                self.log(&format!("No se pudo comprobar la release del lanzador: {error}"));
                if let Ok(mut status) = self.status.lock() {
                    status.launcher_checking = false;
                    status.launcher_checked = true;
                }
            }
        }
    }

    fn apply_launcher_cache(&self, cache: &LauncherCache) {
        let installed = self.installed_version().unwrap_or_else(|| BUNDLED_VERSION.to_string());
        if let Ok(mut status) = self.status.lock() {
            status.launcher_latest = Some(cache.version.clone());
            status.launcher_release_url = Some(cache.release_url.clone());
            status.launcher_asset_url = cache.asset_url.clone();
            status.launcher_asset_name = cache.asset_name.clone();
            status.launcher_sha_url = cache.sha_url.clone();
            status.launcher_update_available = version_gt(&cache.version, &installed);
            status.launcher_checking = false;
            status.launcher_checked = true;
            status.installed_version = Some(installed);
        }
    }

    pub fn update_launcher(&self) -> Result<String, String> {
        let status = self.status();
        let version = status
            .launcher_latest
            .clone()
            .ok_or_else(|| "No hay información de la nueva versión.".to_string())?;
        if !status.launcher_update_available {
            return Err("Hermes DKN ya está al día.".to_string());
        }
        let asset_url = status
            .launcher_asset_url
            .clone()
            .ok_or_else(|| "La release no adjunta el AppImage esperado.".to_string())?;
        let sha_url = status
            .launcher_sha_url
            .clone()
            .ok_or_else(|| "La release no adjunta SHA256SUMS.".to_string())?;
        let asset_name = status
            .launcher_asset_name
            .clone()
            .ok_or_else(|| "La release no adjunta el nombre del AppImage.".to_string())?;
        let directory = self.paths.app_cache.join("update").join(version.replace('/', "_"));
        fs::create_dir_all(&directory).map_err(|error| format!("No se pudo crear la descarga: {error}"))?;
        let asset_path = directory.join(&asset_name);
        let sha_path = directory.join("SHA256SUMS");
        download(&asset_url, &asset_path)?;
        download(&sha_url, &sha_path)?;
        let expected = expected_sha(&sha_path, &asset_name)?;
        let actual = file_sha(&asset_path)?;
        if !expected.eq_ignore_ascii_case(&actual) {
            return Err(format!(
                "El SHA256 del AppImage no coincide (esperado {expected}, obtenido {actual})."
            ));
        }
        let _ = fs::set_permissions(&asset_path, fs::Permissions::from_mode(0o755));
        let install = Command::new(&asset_path)
            .arg("--install")
            .env("APPIMAGE_EXTRACT_AND_RUN", "1")
            .output()
            .map_err(|error| format!("No se pudo ejecutar el nuevo AppImage: {error}"))?;
        if !install.status.success() {
            return Err(format!(
                "El nuevo AppImage no pudo instalarse: {}",
                last_line(&String::from_utf8_lossy(&install.stderr))
            ));
        }
        let installed_now = self.installed_version().unwrap_or_default();
        if installed_now != version {
            return Err(format!("La instalación quedó en v{installed_now}, no en v{version}."));
        }
        self.log(&format!("Hermes DKN actualizado a {version}"));
        self.set_message(&format!("Hermes DKN actualizado a v{version}. Reiniciando…"));
        if env::var_os("HERMES_DKN_NO_RESTART").is_none() {
            self.stop_owned_gateway();
            let exe = self.paths.app_bin.display().to_string().replace('\'', "'\\''");
            let _ = Command::new("sh")
                .arg("-c")
                .arg(format!("sleep 2; exec '{exe}' --launcher"))
                .spawn();
            std::process::exit(0);
        }
        self.refresh();
        Ok(format!("Hermes DKN actualizado a v{version}."))
    }

    pub fn open_browser(&self) -> Result<String, String> {
        let url = self.launch_hermes()?;
        Command::new("xdg-open")
            .arg(&url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|error| format!("No se pudo abrir el navegador: {error}"))?;
        Ok("Abriendo Hermes en el navegador…".into())
    }

    /// Comprueba el entorno de Hermes sin modificar nada.
    pub fn check_dependencies(&self) {
        if self.hermes_bin().is_none() {
            return;
        }
        match self.run_hermes(&["doctor"]) {
            Ok((ok, text)) => {
                let has_failure = text.chars().any(|c| c == '✗' || c == '✖');
                let verified = !has_failure;
                let message = if verified && ok {
                    "Entorno de Hermes verificado.".to_string()
                } else if verified {
                    "Entorno de Hermes verificado; doctor tiene avisos no críticos.".to_string()
                } else {
                    "Hermes doctor reportó problemas; revisa el registro.".to_string()
                };
                if let Ok(mut status) = self.status.lock() {
                    status.dependencies_ok = Some(verified);
                    status.dependencies_message = Some(message);
                }
            }
            Err(error) => {
                if let Ok(mut status) = self.status.lock() {
                    status.dependencies_ok = Some(false);
                    status.dependencies_message = Some(error);
                }
            }
        }
    }

    pub fn open_release(&self) {
        if let Some(url) = self.status().launcher_release_url {
            let _ = Command::new("xdg-open").arg(url).spawn();
        }
    }

    pub fn allows_uri(&self, uri: &str) -> bool {
        let Some(port) = local_port(uri) else {
            return false;
        };
        port == self.ui_port()
            || (self.hermes_port.load(Ordering::SeqCst) != 0
                && port == self.hermes_port.load(Ordering::SeqCst))
    }

    pub fn install_app(&self) {
        let exe = match env::current_exe() {
            Ok(path) => path,
            Err(error) => {
                self.set_message(&format!("No se pudo localizar el ejecutable: {error}"));
                return;
            }
        };
        if let Some(parent) = self.paths.app_bin.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Some(parent) = self.paths.desktop.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Some(parent) = self.paths.icon.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let same = fs::canonicalize(&exe).ok() == fs::canonicalize(&self.paths.app_bin).ok();
        if !same {
            if let Err(error) = fs::copy(&exe, &self.paths.app_bin) {
                self.set_message(&format!("No se pudo copiar el binario: {error}"));
                return;
            }
        }
        let _ = fs::set_permissions(&self.paths.app_bin, fs::Permissions::from_mode(0o755));
        let desktop = format!(
            "[Desktop Entry]\nType=Application\nVersion=1.0\nName=Hermes DKN\nGenericName=Lanzador de Hermes Agent\nComment=Lanzador, instalador y actualizador de Hermes Agent\nExec={} --launcher\nTryExec={}\nIcon=hermes-dkn\nTerminal=false\nCategories=Development;Utility;\nStartupNotify=true\n",
            self.paths.app_bin.display(),
            self.paths.app_bin.display()
        );
        if let Err(error) = fs::write(&self.paths.desktop, desktop) {
            self.set_message(&format!("No se pudo crear el lanzador: {error}"));
            return;
        }
        let _ = fs::write(&self.paths.icon, ICON_SVG);
        let marker = format!(
            "{{\"version\":\"{}\",\"installed_at\":{}}}\n",
            BUNDLED_VERSION,
            now_secs()
        );
        let _ = fs::write(&self.paths.app_installed_marker, marker);
        for command in [
            ("update-desktop-database", vec![self.paths.desktop.parent().unwrap_or(Path::new("."))]),
        ] {
            let _ = Command::new(command.0).arg(command.1[0]).output();
        }
        self.log("Hermes DKN instalado en el lanzador");
        self.set_message("Hermes DKN instalado. Ya aparece en el lanzador de aplicaciones.");
        self.refresh();
    }

    pub fn install_hermes(&self) {
        if self.hermes_bin().is_some() {
            self.set_message("Hermes Agent ya está instalado.");
            return;
        }
        self.log("Instalando Hermes Agent con el instalador oficial");
        let result = Command::new("bash")
            .arg("-c")
            .arg(format!("curl -fsSL {HERMES_INSTALL_URL} | bash"))
            .output();
        match result {
            Ok(output) if output.status.success() => {
                self.log("Instalador oficial de Hermes terminó correctamente");
                self.set_message("Hermes Agent instalado.");
                self.refresh();
            }
            Ok(output) => {
                let text = format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                let message = format!("La instalación falló: {}", last_line(&text));
                self.log(&message);
                self.set_message(&message);
            }
            Err(error) => {
                let message = format!("No se pudo lanzar el instalador: {error}");
                self.log(&message);
                self.set_message(&message);
            }
        }
    }

    fn create_restore(&self) -> Result<PathBuf, String> {
        if self.hermes_bin().is_none() {
            return Err("Hermes Agent no está instalado.".into());
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let directory = self.paths.restore_dir.join(stamp.to_string());
        fs::create_dir_all(&directory)
            .map_err(|error| format!("No se pudo crear el punto de restauración: {error}"))?;
        let state_zip = directory.join("state.zip");
        let (ok, text) = self.run_hermes(&[
            "backup",
            "--quick",
            "--output",
            state_zip.to_string_lossy().as_ref(),
        ])?;
        if !ok {
            let _ = fs::remove_dir_all(&directory);
            return Err(format!("No se pudo respaldar el estado: {}", last_line(&text)));
        }
        let code = Command::new("cp")
            .arg("-a")
            .arg(&self.paths.hermes_agent)
            .arg(directory.join("hermes-agent"))
            .output()
            .map_err(|error| format!("No se pudo copiar el código de Hermes: {error}"))?;
        if !code.status.success() {
            let _ = fs::remove_dir_all(&directory);
            return Err("No se pudo copiar el código de Hermes.".into());
        }
        self.log(&format!(
            "Punto de restauración creado: {}",
            directory.display()
        ));
        Ok(directory)
    }

    fn latest_restore(&self) -> Option<PathBuf> {
        let mut directories: Vec<PathBuf> = fs::read_dir(&self.paths.restore_dir)
            .ok()?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.join("state.zip").is_file() && path.join("hermes-agent").is_dir())
            .collect();
        directories.sort();
        directories.pop()
    }

    pub fn update_hermes(&self) {
        if self.hermes_bin().is_none() {
            self.set_message("Hermes Agent no está instalado.");
            return;
        }
        self.check_dependencies();
        if self.status().dependencies_ok == Some(false) {
            self.set_message("El entorno de Hermes no está verificado; no se actualizó.");
            return;
        }
        let restore = match self.create_restore() {
            Ok(path) => path,
            Err(error) => {
                self.set_message(&error);
                self.log(&error);
                return;
            }
        };
        if self.gateway_owned.load(Ordering::SeqCst) {
            self.stop_owned_gateway();
        }
        self.log("Iniciando actualización oficial de Hermes Agent");
        match self.run_hermes(&["update", "--yes", "--backup", "--no-gateway-restart"]) {
            Ok((true, text)) => {
                let message = format!("Hermes actualizado. {}", last_line(&text));
                self.log(&message);
                self.set_message(&message);
                self.refresh();
                if let Ok(mut status) = self.status.lock() {
                    if let Some(version) = &status.hermes_version {
                        status.latest_version = Some(version.clone());
                    }
                    status.update_available = false;
                }
            }
            Ok((false, text)) => {
                let message = format!(
                    "La actualización falló. Punto de restauración: {}. {}",
                    restore.display(),
                    last_line(&text)
                );
                self.log(&message);
                self.set_message(&message);
                self.refresh();
            }
            Err(error) => {
                self.set_message(&error);
                self.log(&error);
            }
        }
    }

    pub fn rollback_hermes(&self) {
        let Some(restore) = self.latest_restore() else {
            self.set_message("No hay punto de restauración.");
            return;
        };
        if self.hermes_bin().is_none() {
            self.set_message("Hermes Agent no está instalado.");
            return;
        }
        if self.gateway_owned.load(Ordering::SeqCst) {
            self.stop_owned_gateway();
        }
        self.log("Restaurando el punto de Hermes");
        let state_zip = restore.join("state.zip");
        match self.run_hermes(&[
            "import",
            state_zip.to_string_lossy().as_ref(),
            "--force",
        ]) {
            Ok((true, _)) => {}
            Ok((false, text)) => {
                let message = format!("No se pudo restaurar el estado: {}", last_line(&text));
                self.log(&message);
                self.set_message(&message);
                return;
            }
            Err(error) => {
                self.set_message(&error);
                self.log(&error);
                return;
            }
        }
        let current = &self.paths.hermes_agent;
        let old = self
            .paths
            .hermes_home
            .join(format!("hermes-agent.rollback-{}", now_secs()));
        if current.exists() {
            if let Err(error) = fs::rename(current, &old) {
                let message = format!("No se pudo apartar el código actual: {error}");
                self.log(&message);
                self.set_message(&message);
                return;
            }
        }
        let copy = Command::new("cp")
            .arg("-a")
            .arg(restore.join("hermes-agent"))
            .arg(current)
            .output();
        let copied = copy.map(|output| output.status.success()).unwrap_or(false);
        if !copied {
            if old.exists() {
                let _ = fs::rename(&old, current);
            }
            let message = "No se pudo restaurar el código; se conservó el actual.".to_string();
            self.log(&message);
            self.set_message(&message);
            return;
        }
        let _ = fs::remove_dir_all(&old);
        let message = format!("Versión anterior restaurada desde {}.", restore.display());
        self.log(&message);
        self.set_message(&message);
        self.refresh();
    }
}

fn download(url: &str, destination: &Path) -> Result<(), String> {
    let output = Command::new("curl")
        .args(["-fsSL", "--connect-timeout", "5", "--max-time", "300", "-o"])
        .arg(destination)
        .arg(url)
        .output()
        .map_err(|error| format!("No se pudo descargar la actualización: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "No se pudo descargar la actualización: {}",
            last_line(&String::from_utf8_lossy(&output.stderr))
        ));
    }
    Ok(())
}

fn expected_sha(path: &Path, asset_name: &str) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("No se pudo leer SHA256SUMS: {error}"))?;
    let expected = text
        .lines()
        .find_map(|line| {
            let mut pieces = line.split_whitespace();
            let hash = pieces.next()?;
            let name = pieces.next()?;
            (name == asset_name).then(|| hash.to_string())
        })
        .ok_or_else(|| format!("SHA256SUMS no contiene a {asset_name}."))?;
    Ok(expected)
}

fn file_sha(path: &Path) -> Result<String, String> {
    let output = Command::new("sha256sum")
        .arg(path)
        .output()
        .map_err(|error| format!("No se pudo calcular el SHA256: {error}"))?;
    if !output.status.success() {
        return Err("sha256sum falló.".to_string());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.split_whitespace()
        .next()
        .map(str::to_string)
        .ok_or_else(|| "sha256sum no devolvió un hash.".to_string())
}

fn fetch_launcher_release() -> Result<LauncherCache, String> {
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "--connect-timeout",
            "4",
            "--max-time",
            "10",
            "-H",
            "User-Agent: Hermes-DKN",
            "-H",
            "Accept: application/vnd.github+json",
            "https://api.github.com/repos/HarveyDKN/hermes-dkn/releases/latest",
        ])
        .output()
        .map_err(|error| format!("curl falló: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "HTTP falló: {}",
            last_line(&String::from_utf8_lossy(&output.stderr))
        ));
    }
    let value: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("Respuesta de GitHub inválida: {error}"))?;
    parse_launcher_release(&value).ok_or_else(|| "La release no tiene un formato esperado.".to_string())
}

fn parse_launcher_release(value: &serde_json::Value) -> Option<LauncherCache> {
    let tag = value.get("tag_name")?.as_str()?;
    let version = tag.trim_start_matches('v').to_string();
    let release_url = value.get("html_url")?.as_str()?.to_string();
    let assets = value.get("assets")?.as_array()?;
    let mut asset_url = None;
    let mut asset_name = None;
    let mut sha_url = None;
    for asset in assets {
        let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let url = asset.get("browser_download_url").and_then(|v| v.as_str()).unwrap_or("");
        if name.ends_with("-x86_64.AppImage") {
            asset_url = Some(url.to_string());
            asset_name = Some(name.to_string());
        } else if name == "SHA256SUMS" {
            sha_url = Some(url.to_string());
        }
    }
    Some(LauncherCache {
        checked_at: now_secs(),
        version,
        release_url,
        asset_url,
        asset_name,
        sha_url,
    })
}

fn is_executable(path: &Path) -> bool {
    path.metadata()
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

fn random_token() -> String {
    let mut bytes = [0u8; 16];
    if let Ok(mut file) = fs::File::open("/dev/urandom") {
        use std::io::Read;
        let _ = file.read_exact(&mut bytes);
    } else {
        let seed = now_secs() ^ (std::process::id() as u64);
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = ((seed >> (index % 8 * 8)) as u8).wrapping_add(index as u8);
        }
    }
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn last_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .last()
        .unwrap_or("sin detalle")
        .chars()
        .take(240)
        .collect()
}

/// Primer número de versión con forma `vMAJOR.MINOR...` del texto.
pub fn first_version(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    for index in 0..bytes.len() {
        if bytes[index] == b'v' && index + 1 < bytes.len() && bytes[index + 1].is_ascii_digit() {
            let mut value = String::new();
            let mut cursor = index + 1;
            while cursor < bytes.len() && (bytes[cursor].is_ascii_digit() || bytes[cursor] == b'.') {
                value.push(bytes[cursor] as char);
                cursor += 1;
            }
            while value.ends_with('.') {
                value.pop();
            }
            if !value.is_empty() {
                return Some(value);
            }
        }
    }
    None
}

pub fn parse_update_check(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let marker = "selected release available:";
    let position = lower.find(marker)?;
    first_version(&text[position + marker.len()..])
}

pub fn extract_webapp_url(text: &str) -> Option<String> {
    for line in text.lines() {
        if let Some(position) = line.find("http://127.0.0.1:") {
            let candidate = line[position..].trim();
            let url = candidate.split_whitespace().next()?.trim_matches('"');
            if url.contains("/webapp/launch") {
                return Some(url.to_string());
            }
        }
    }
    None
}

pub fn local_port(uri: &str) -> Option<u16> {
    let rest = uri
        .strip_prefix("http://127.0.0.1:")
        .or_else(|| uri.strip_prefix("http://localhost:"))?;
    rest.split(['/', '?', '#']).next()?.parse().ok()
}

pub fn version_gt(left: &str, right: &str) -> bool {
    let parse = |version: &str| -> Vec<u64> {
        version
            .split(['.', '-', '+'])
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let mut a = parse(left);
    let mut b = parse(right);
    let length = a.len().max(b.len());
    a.resize(length, 0);
    b.resize(length, 0);
    a > b
}
