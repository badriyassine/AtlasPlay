//! AtlasPlay's native launcher is the only place that can approve an update.
//! All HTTPS and disk I/O runs off its window thread. Installer launch stays on
//! that thread so a cancelled download or a closed window cannot start setup.
mod catalog;
mod network;
use catalog::Result;
pub use catalog::{REPO, Release, VERSION};
use std::{
    fs::{self, File, OpenOptions},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};
use tauri::async_runtime::block_on;
use westplay_host::{log, maps::MapStatus};
use westplay_setup::game;

const EVERY: Duration = Duration::from_secs(6 * 3600);
const RETRY: Duration = Duration::from_secs(30 * 60);
const SETUP: &str = "AtlasPlay-Setup.exe";
const DISK: &str = "Could not prepare a temporary folder for the download. Check disk space and permissions.";

pub enum Panel {
    Closed,
    Offer,
    Download(u8),
    Error(&'static str),
    Current,
}

struct Installer {
    // Deny writes, replacement and deletion after verification through process creation.
    _locked: File,
    folder: tempfile::TempDir,
}

fn prepare(dir: &Path, release: &Release, tx: &mpsc::Sender<Reply>) -> Result<Installer> {
    fs::create_dir_all(dir).map_err(|_| DISK)?;
    let folder = tempfile::Builder::new().prefix("release-").tempdir_in(dir).map_err(|_| DISK)?;
    let path = folder.path().join(SETUP);
    let mut out = OpenOptions::new().create_new(true).write(true).share_mode(0).open(&path).map_err(|_| DISK)?;
    block_on(network::download(release, &mut out, |n| tx.send(Reply::Progress(n)).is_ok()))?;
    out.sync_all().map_err(|_| DISK)?;
    drop(out);
    let mut file = OpenOptions::new().read(true).share_mode(1).open(&path).map_err(|_| DISK)?;
    catalog::verify(&mut file, release.bytes, &release.sha256)?;
    if game::executable_version(&path).map(|v| v.0) != Some(release.version) {
        return Err("The Windows installer version does not match the release tag. Nothing was installed.");
    }
    Ok(Installer { folder, _locked: file })
}

impl Installer {
    fn launch(self) -> Result<()> {
        safe_to_install()?;
        let path = self.folder.path().join(SETUP);
        let _process = std::process::Command::new(path)
            .arg(format!("/ATLASPID={}", std::process::id()))
            .current_dir(self.folder.path())
            .spawn()
            .map_err(|_| "Windows could not open the verified installer. Check permissions or retry.")?;
        let _ = self.folder.keep();
        Ok(())
    }
}

// Only our specifically named file in a directory we created. Never recurse into an unknown folder.
fn cleanup(dir: &Path) {
    let Ok(folders) = fs::read_dir(dir) else { return };
    for item in folders.flatten() {
        if !item.file_name().to_string_lossy().starts_with("release-")
            || !item.file_type().is_ok_and(|t| t.is_dir() && !t.is_symlink())
        {
            continue;
        }
        use std::os::windows::fs::MetadataExt;
        if !item.metadata().is_ok_and(|m| m.file_attributes() & 0x400 == 0) {
            continue;
        }
        let path = item.path();
        let _ = fs::remove_file(path.join(SETUP));
        let _ = fs::remove_dir(path);
    }
}

fn safe_to_install() -> Result<()> {
    if game::running() {
        return Err("Close ETS2 and ATS, then try again. Your game will not be closed for you.");
    }
    let status = crate::desktop::status();
    if matches!(status.map, MapStatus::Building { .. })
        || status.profile_maps.iter().any(|m| matches!(m.status, MapStatus::Building { .. }))
    {
        return Err("Wait for map preparation to finish, then try again.");
    }
    Ok(())
}

enum Reply {
    Found(Result<Option<Release>>),
    Progress(u8),
    Ready(Result<Installer>),
}

pub struct Updates {
    pub panel: Panel,
    pub release: Option<Release>,
    next: Instant,
    inbox: Option<Receiver<Reply>>,
    manual: bool,
    announce: bool,
    postponed: Option<String>,
    dir: Option<PathBuf>,
}

impl Updates {
    pub fn new(dir: Option<PathBuf>) -> Self {
        if let Some(folder) = dir.clone() {
            let _ = std::thread::Builder::new().name("update-cleanup".into()).spawn(move || cleanup(&folder));
        }
        Self {
            panel: Panel::Closed,
            release: None,
            next: Instant::now() + Duration::from_secs(5),
            inbox: None,
            manual: false,
            announce: false,
            postponed: None,
            dir,
        }
    }
    pub fn button(&self) -> i32 {
        if self.inbox.is_some() {
            1
        } else if self.release.is_some() {
            2
        } else {
            0
        }
    }
    fn failed(&mut self, why: &'static str) {
        log!("AtlasPlay update: {why}");
        self.inbox = None;
        self.announce = false;
        self.next = Instant::now() + RETRY;
        if self.manual || !matches!(self.panel, Panel::Closed) {
            self.panel = Panel::Error(why)
        }
    }
    fn check(&mut self, manual: bool) {
        self.manual = manual;
        let (tx, rx) = mpsc::channel();
        self.inbox = Some(rx);
        if std::thread::Builder::new()
            .name("release-check".into())
            .spawn(move || {
                let _ = tx.send(Reply::Found(block_on(network::check())));
            })
            .is_err()
        {
            self.failed("Could not start the update check.")
        }
    }
    pub fn open(&mut self) {
        if self.inbox.is_some() {
            return;
        }
        if self.release.is_some() {
            self.panel = Panel::Offer;
            self.announce = false
        } else {
            self.check(true)
        }
    }
    pub fn dismiss(&mut self) {
        // A downloader can only send bytes back. Dropping the receiver revokes consent.
        self.inbox = None;
        self.announce = false;
        self.postponed = self.release.as_ref().map(|r| r.name.clone());
        self.next = Instant::now() + EVERY;
        self.panel = Panel::Closed;
    }
    pub fn primary(&mut self) {
        match self.panel {
            Panel::Closed | Panel::Download(_) => return,
            Panel::Current => {
                self.dismiss();
                return;
            }
            Panel::Error(_) => {
                self.panel = Panel::Closed;
                self.release = None;
                self.check(true);
                return;
            }
            Panel::Offer => {}
        }
        if let Err(why) = safe_to_install() {
            self.failed(why);
            return;
        }
        let Some(release) = self.release.clone() else { return };
        let Some(dir) = self.dir.clone() else {
            self.failed(DISK);
            return;
        };
        self.manual = true;
        self.panel = Panel::Download(0);
        let (tx, rx) = mpsc::channel();
        self.inbox = Some(rx);
        log!("AtlasPlay update: user requested {}", release.name);
        if std::thread::Builder::new()
            .name("release-download".into())
            .spawn(move || {
                let outcome = prepare(&dir, &release, &tx);
                let _ = tx.send(Reply::Ready(outcome));
            })
            .is_err()
        {
            self.failed("Could not start the download.")
        }
    }
    /// Returns true only after Windows has accepted the verified installer.
    pub fn tick(&mut self, can_show: bool) -> bool {
        if self.inbox.is_none() && matches!(self.panel, Panel::Closed) && Instant::now() >= self.next {
            self.check(false)
        }
        while let Some(rx) = &self.inbox {
            match rx.try_recv() {
                Ok(Reply::Found(Ok(found))) => {
                    self.inbox = None;
                    self.next = Instant::now() + EVERY;
                    self.release = found;
                    if let Some(r) = &self.release {
                        log!("AtlasPlay update: {} available", r.name);
                        self.announce = self.manual || self.postponed.as_deref() != Some(&r.name);
                    } else if self.manual {
                        self.panel = Panel::Current
                    }
                }
                Ok(Reply::Found(Err(e))) | Ok(Reply::Ready(Err(e))) => self.failed(e),
                Ok(Reply::Progress(n)) => self.panel = Panel::Download(n),
                Ok(Reply::Ready(Ok(installer))) => {
                    self.inbox = None;
                    match installer.launch() {
                        Ok(()) => {
                            log!("AtlasPlay update: verified installer started");
                            return true;
                        }
                        Err(why) => self.failed(why),
                    }
                }
                Err(TryRecvError::Disconnected) => self.failed("Update interrupted. Please retry."),
                Err(TryRecvError::Empty) => break,
            }
        }
        if self.announce && can_show && self.release.is_some() && matches!(self.panel, Panel::Closed) {
            self.announce = false;
            self.panel = Panel::Offer;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checking(manual: bool) -> (Updates, mpsc::Sender<Reply>) {
        let mut ui = Updates::new(None);
        let (tx, rx) = mpsc::channel();
        ui.inbox = Some(rx);
        ui.manual = manual;
        (ui, tx)
    }
    fn sample() -> Release {
        Release {
            name: "2.4.1.10".into(),
            version: [2, 4, 1, 10],
            bytes: 123,
            sha256: "a".repeat(64),
            download: String::new(),
        }
    }
    #[test]
    fn offer_waits_for_idle_and_later_never_launches() {
        let (mut ui, tx) = checking(false);
        assert!(tx.send(Reply::Found(Ok(Some(sample())))).is_ok());
        assert!(!ui.tick(false));
        assert_eq!(ui.button(), 2);
        assert!(matches!(ui.panel, Panel::Closed));
        assert!(!ui.tick(true));
        assert!(matches!(ui.panel, Panel::Offer));
        ui.dismiss();
        assert!(!ui.tick(true));
        assert!(matches!(ui.panel, Panel::Closed));
        ui.open();
        assert!(matches!(ui.panel, Panel::Offer));
    }
    #[test]
    fn interrupted_and_cancelled_downloads_cannot_launch() {
        let (mut ui, tx) = checking(true);
        ui.panel = Panel::Download(0);
        assert!(tx.send(Reply::Progress(34)).is_ok());
        assert!(!ui.tick(true));
        assert!(matches!(ui.panel, Panel::Download(34)));
        ui.dismiss();
        assert!(tx.send(Reply::Progress(88)).is_err());
        assert!(!ui.tick(true));
        assert!(matches!(ui.panel, Panel::Closed));
        let (mut ui, tx) = checking(true);
        ui.panel = Panel::Download(20);
        drop(tx);
        assert!(!ui.tick(true));
        assert!(matches!(ui.panel, Panel::Error(_)));
    }
    #[test]
    fn offline_is_quiet_unless_manual() {
        for manual in [false, true] {
            let (mut ui, tx) = checking(manual);
            assert!(tx.send(Reply::Found(Err("Offline"))).is_ok());
            assert!(!ui.tick(true));
            assert_eq!(matches!(ui.panel, Panel::Error(_)), manual);
            let (mut ui, tx) = checking(manual);
            assert!(tx.send(Reply::Found(Ok(None))).is_ok());
            assert!(!ui.tick(true));
            assert_eq!(matches!(ui.panel, Panel::Current), manual);
        }
    }
}
