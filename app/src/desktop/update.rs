//! Finds a newer published version and downloads its installer.
//! The network is used only after a click; the user starts the installer.
use eframe::egui;
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex, PoisonError,
    },
    time::Duration,
};

pub const RELEASES_PAGE: &str = "https://github.com/d9911/PiStream/releases/latest";
const GITHUB: Source = Source {
    manifest: "https://github.com/d9911/PiStream/releases/latest/download/latest.json",
    downloads: "https://github.com/d9911/PiStream/releases/download",
    https_only: true,
};
const MANIFEST_LIMIT: u64 = 64 * 1024;
/// Written by the packager next to the program. The main installers have no such file.
const KIND_FILE: &str = "package-kind";
const INSTALLER_EXTENSIONS: [&str; 7] = [
    ".dmg",
    ".exe",
    ".deb",
    ".rpm",
    ".pkg.tar.zst",
    ".AppImage",
    ".tar.gz",
];
const INSTALLER_LIMIT: u64 = 300 * 1024 * 1024;

#[derive(Clone, Copy)]
struct Source<'a> {
    manifest: &'a str,
    downloads: &'a str,
    https_only: bool,
}

type Version = (u64, u64, u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    name: String,
    sha256: String,
    pub size: u64,
}

#[derive(Clone)]
pub enum State {
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    Downloading(Release),
    Ready(PathBuf),
    Failed(String),
}

#[derive(Default)]
struct Shared {
    state: Mutex<Option<State>>,
    received: AtomicU64,
    cancelled: AtomicBool,
}

#[derive(Default)]
pub struct Updater(Arc<Shared>);

impl Updater {
    pub fn state(&self) -> State {
        self.0
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .unwrap_or(State::Idle)
    }
    fn set(&self, state: State) {
        *self.0.state.lock().unwrap_or_else(PoisonError::into_inner) = Some(state);
    }
    pub fn received(&self) -> u64 {
        self.0.received.load(Ordering::Relaxed)
    }
    pub fn cancel(&self) {
        self.0.cancelled.store(true, Ordering::Relaxed);
    }
    pub fn check(&self, ctx: &egui::Context) {
        self.work(ctx, State::Checking, |_| {
            Ok(
                match find(GITHUB, env!("CARGO_PKG_VERSION"), &platform())? {
                    Some(release) => State::Available(release),
                    None => State::UpToDate,
                },
            )
        });
    }
    pub fn download(&self, ctx: &egui::Context, release: Release) {
        self.work(ctx, State::Downloading(release.clone()), move |shared| {
            download(GITHUB, &release, &downloads_folder(), shared).map(State::Ready)
        });
    }
    fn work(
        &self,
        ctx: &egui::Context,
        busy: State,
        job: impl FnOnce(&Shared) -> Result<State, String> + Send + 'static,
    ) {
        if matches!(self.state(), State::Checking | State::Downloading(_)) {
            return;
        }
        self.0.received.store(0, Ordering::Relaxed);
        self.0.cancelled.store(false, Ordering::Relaxed);
        self.set(busy);
        let updater = Self(Arc::clone(&self.0));
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("pistream-update".into())
            .spawn(move || {
                let state = job(&updater.0).unwrap_or_else(State::Failed);
                updater.set(if updater.0.cancelled.load(Ordering::Relaxed) {
                    State::Idle
                } else {
                    state
                });
                ctx.request_repaint();
            });
        if let Err(error) = spawned {
            self.set(State::Failed(format!("Не удалось начать: {error}")));
        }
    }
}

/// Installers are started by the system, except on Linux, where a package needs the administrator.
pub fn open_installer(path: &Path) -> std::io::Result<()> {
    let mut command = if cfg!(target_os = "macos") {
        let mut open = std::process::Command::new("open");
        open.arg(path);
        open
    } else {
        std::process::Command::new(path)
    };
    command.spawn().map(drop)
}

pub fn linux_command(path: &Path) -> String {
    let quote = |path: &Path| format!("'{}'", path.display().to_string().replace('\'', r"'\''"));
    let file = quote(path);
    match path.extension().and_then(|end| end.to_str()) {
        Some("rpm") => format!("sudo dnf install {file}"),
        Some("zst") => format!("sudo pacman -U {file}"),
        Some("AppImage") => format!("chmod +x {file} && {file}"),
        Some("gz") => {
            let folder = quote(path.parent().unwrap_or(Path::new(".")));
            format!("tar -xzf {file} -C {folder}")
        }
        _ => format!("sudo apt install {file}"),
    }
}

/// The key of the installer in latest.json: the system, the processor and the kind of package.
fn platform() -> String {
    let kind = env::current_exe()
        .ok()
        .and_then(|program| fs::read_to_string(program.with_file_name(KIND_FILE)).ok());
    platform_of(kind.as_deref())
}

fn platform_of(kind: Option<&str>) -> String {
    let system = format!("{}-{}", env::consts::OS, env::consts::ARCH);
    match kind.map(str::trim) {
        Some(kind) if !kind.is_empty() => format!("{system}-{kind}"),
        _ => system,
    }
}

fn downloads_folder() -> PathBuf {
    env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(|home| PathBuf::from(home).join("Downloads"))
        .filter(|folder| folder.is_dir())
        .unwrap_or_else(env::temp_dir)
}

fn parse_version(text: &str) -> Option<Version> {
    let mut parts = text.split('.').map(|part| {
        part.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| part.parse().ok())
            .flatten()
    });
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

fn safe_name(name: &str) -> bool {
    !name.starts_with('.')
        && INSTALLER_EXTENSIONS.iter().any(|end| name.ends_with(end))
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

fn get(source: Source, url: &str) -> Result<ureq::Body, String> {
    use ureq::tls::{RootCerts, TlsConfig};
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(source.https_only)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_recv_body(Some(Duration::from_secs(30 * 60)))
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .user_agent(concat!("PiStreamTerminal/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    match agent.get(url).call() {
        Ok(response) => Ok(response.into_body()),
        Err(ureq::Error::StatusCode(404)) => Err("Опубликованных версий пока нет.".into()),
        Err(ureq::Error::StatusCode(code)) => Err(format!("GitHub ответил ошибкой {code}.")),
        Err(error) => Err(format!(
            "Не удалось связаться с GitHub. Проверьте интернет и попробуйте ещё раз. ({error})"
        )),
    }
}

fn find(source: Source, current: &str, platform: &str) -> Result<Option<Release>, String> {
    let text = get(source, source.manifest)?
        .with_config()
        .limit(MANIFEST_LIMIT)
        .read_to_string()
        .map_err(|error| format!("Не удалось прочитать сведения о версии: {error}"))?;
    let damaged = || "Сведения о новой версии повреждены.".to_string();
    let manifest: serde_json::Value = serde_json::from_str(&text).map_err(|_| damaged())?;
    let version = manifest["version"].as_str().ok_or_else(damaged)?;
    let published = parse_version(version).ok_or_else(damaged)?;
    if Some(published) <= parse_version(current) {
        return Ok(None);
    }
    let file = &manifest["files"][platform];
    if file.is_null() {
        return Err(format!(
            "Вышла версия {version}, но установщика для вашей системы ({platform}) в ней нет."
        ));
    }
    let release = Release {
        version: version.into(),
        name: file["name"].as_str().ok_or_else(damaged)?.into(),
        sha256: file["sha256"].as_str().ok_or_else(damaged)?.into(),
        size: file["size"].as_u64().ok_or_else(damaged)?,
    };
    if !safe_name(&release.name) || release.size > INSTALLER_LIMIT || release.size == 0 {
        return Err(damaged());
    }
    Ok(Some(release))
}

fn download(
    source: Source,
    release: &Release,
    folder: &Path,
    shared: &Shared,
) -> Result<PathBuf, String> {
    let url = format!("{}/v{}/{}", source.downloads, release.version, release.name);
    let mut body = get(source, &url)?;
    let partial = folder.join(format!("{}.part", release.name));
    let result = receive(&mut body.as_reader(), release, &partial, shared).and_then(|()| {
        let path = folder.join(&release.name);
        fs::rename(&partial, &path)
            .map(|()| path)
            .map_err(|error| format!("Не удалось сохранить установщик: {error}"))
    });
    if result.is_err() {
        // The unfinished file is ours; a failure to remove it does not change the answer.
        let _ = fs::remove_file(&partial);
    }
    result
}

fn receive(
    reader: &mut impl Read,
    release: &Release,
    partial: &Path,
    shared: &Shared,
) -> Result<(), String> {
    let save = |error| format!("Не удалось сохранить установщик: {error}");
    let mut file = File::create(partial).map_err(save)?;
    let mut hash = Sha256::new();
    let mut received = 0;
    let mut buffer = vec![0; 64 * 1024];
    loop {
        if shared.cancelled.load(Ordering::Relaxed) {
            return Err("Загрузка отменена.".into());
        }
        let count = reader
            .read(&mut buffer)
            .map_err(|error| format!("Загрузка прервалась: {error}"))?;
        if count == 0 {
            break;
        }
        received += count as u64;
        if received > release.size {
            break;
        }
        hash.update(&buffer[..count]);
        file.write_all(&buffer[..count]).map_err(save)?;
        shared.received.store(received, Ordering::Relaxed);
    }
    file.sync_all().map_err(save)?;
    let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if received != release.size || !actual.eq_ignore_ascii_case(&release.sha256) {
        return Err("Файл скачался с ошибкой: контрольная сумма не совпала. Он удалён.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::BufRead, net::TcpListener};

    /// Serves the given answers in order; a missing answer is a 404.
    fn serve(answers: Vec<Option<Vec<u8>>>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("port");
        let address = format!("http://{}", listener.local_addr().expect("address"));
        std::thread::spawn(move || {
            for answer in answers {
                let (mut stream, _) = listener.accept().expect("client");
                let mut lines = std::io::BufReader::new(stream.try_clone().expect("clone")).lines();
                while lines.next().is_some_and(|l| l.is_ok_and(|l| !l.is_empty())) {}
                let (status, body) = match answer {
                    Some(body) => ("200 OK", body),
                    None => ("404 Not Found", Vec::new()),
                };
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream.write_all(head.as_bytes()).expect("head");
                stream.write_all(&body).expect("body");
            }
        });
        address
    }
    fn source(address: &str) -> Source<'_> {
        Source {
            manifest: address,
            downloads: address,
            https_only: false,
        }
    }
    fn manifest(version: &str, name: &str) -> Option<Vec<u8>> {
        Some(
            serde_json::json!({"version": version, "files": {"test": {
                "name": name, "size": 3,
                "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}})
            .to_string()
            .into_bytes(),
        )
    }

    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(parse_version("0.10.0") > parse_version("0.9.9"));
        for invalid in [
            "", "1", "1.2", "1.2.3.4", "1.2.x", "+1.2.3", "1..3", "v1.2.3",
        ] {
            assert_eq!(parse_version(invalid), None, "{invalid}");
        }
    }
    #[test]
    fn linux_packages_are_updated_by_their_own_tool() {
        for (name, command) in [
            ("a.deb", "sudo apt install '/d/a.deb'"),
            ("a.rpm", "sudo dnf install '/d/a.rpm'"),
            ("a.pkg.tar.zst", "sudo pacman -U '/d/a.pkg.tar.zst'"),
            ("a.AppImage", "chmod +x '/d/a.AppImage' && '/d/a.AppImage'"),
            ("a.tar.gz", "tar -xzf '/d/a.tar.gz' -C '/d'"),
        ] {
            assert!(safe_name(name), "{name}");
            assert_eq!(linux_command(&Path::new("/d").join(name)), command);
        }
        let system = platform_of(None);
        assert_eq!(platform_of(Some("rpm\n")), format!("{system}-rpm"));
        assert_eq!(platform_of(Some("\n")), system);
    }
    #[test]
    fn only_a_newer_version_is_offered() {
        let address = serve(vec![
            manifest("0.2.0", "a.deb"),
            manifest("0.1.9", "a.deb"),
            manifest("0.3.0", "a.deb"),
            manifest("0.3.0", "../a.deb"),
            manifest("0.3.0", "a.sh"),
            Some(b"<html>".to_vec()),
            None,
        ]);
        let find = |platform| find(source(&address), "0.2.0", platform);
        assert_eq!(find("test"), Ok(None));
        assert_eq!(find("test"), Ok(None));
        assert_eq!(find("test").unwrap().unwrap().version, "0.3.0");
        for _ in 0..4 {
            assert!(find("test").is_err());
        }
    }
    #[test]
    fn installer_is_kept_only_when_its_checksum_matches() {
        let folder = env::temp_dir().join(format!("pistream-update-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("folder");
        let address = serve(vec![
            manifest("0.3.0", "a.deb"),
            Some(b"abd".to_vec()),
            Some(b"abcd".to_vec()),
            Some(b"abc".to_vec()),
        ]);
        let release = find(source(&address), "0.2.0", "test").unwrap().unwrap();
        let shared = Shared::default();
        for _ in 0..2 {
            assert!(download(source(&address), &release, &folder, &shared).is_err());
            assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
        }
        let path = download(source(&address), &release, &folder, &shared).expect("installer");
        assert_eq!(fs::read(path).unwrap(), b"abc");
        fs::remove_dir_all(folder).expect("cleanup");
    }
    #[test]
    fn plain_http_is_refused_for_the_real_source() {
        let address = serve(vec![]);
        let strict = Source {
            https_only: true,
            ..source(&address)
        };
        assert!(find(strict, "0.2.0", "test").is_err());
    }
}
