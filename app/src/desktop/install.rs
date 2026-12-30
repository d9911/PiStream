//! Puts a downloaded version in place of the running one, as far as the system allows it.
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex, PoisonError},
};

/// A program to start when the window is closed and nothing holds its files any more.
#[derive(Clone, Default)]
pub struct AfterExit(Arc<Mutex<Option<Command>>>);

impl AfterExit {
    fn set(&self, command: Command) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(command);
    }
    pub fn run(&self) -> io::Result<()> {
        let command = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        command.map_or(Ok(()), |mut command| command.spawn().map(drop))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// The installer replaces the installed copy and opens the program again.
    WindowsUpdate,
    /// The program runs without installation; the usual installer opens.
    WindowsInstaller,
    /// The user drags the application from the disk image.
    MacImage,
    /// The file of the running AppImage is replaced.
    AppImage(PathBuf),
    /// The setup file replaces the folder where it once put the program.
    LinuxSetup(PathBuf),
    /// A package needs the administrator, so the user runs a command.
    LinuxCommand,
}

pub fn way() -> Way {
    if cfg!(target_os = "macos") {
        return Way::MacImage;
    }
    if cfg!(target_os = "windows") {
        // Inno Setup leaves its uninstaller next to an installed program.
        let installed = env::current_exe()
            .is_ok_and(|program| program.with_file_name("unins000.exe").is_file());
        return if installed {
            Way::WindowsUpdate
        } else {
            Way::WindowsInstaller
        };
    }
    // The AppImage loader names its own file in this variable.
    match env::var_os("APPIMAGE").map(PathBuf::from) {
        Some(image) if image.is_file() => Way::AppImage(image),
        _ => match env::current_exe() {
            Ok(program) if program.with_file_name("installed-files").is_file() => {
                Way::LinuxSetup(program.parent().unwrap_or(&program).into())
            }
            _ => Way::LinuxCommand,
        },
    }
}

/// Prepares the installation. The window has to be closed after it.
pub fn start(way: &Way, file: &Path, after_exit: &AfterExit) -> io::Result<()> {
    match way {
        Way::WindowsUpdate => {
            let mut setup = Command::new(file);
            // UPDATE is our own word: installer.iss opens the program again when it sees it.
            setup.args(["/SILENT", "/NORESTART", "/UPDATE=yes"]);
            after_exit.set(setup);
        }
        Way::WindowsInstaller => after_exit.set(Command::new(file)),
        Way::MacImage => Command::new("open").arg(file).spawn().map(drop)?,
        Way::AppImage(image) => {
            replace(image, file)?;
            after_exit.set(Command::new(image));
        }
        Way::LinuxSetup(folder) => {
            let mut setup = Command::new("sh");
            setup.arg(file).arg("--update").arg(folder);
            after_exit.set(setup);
        }
        Way::LinuxCommand => {}
    }
    Ok(())
}

/// The old file stays whole until the new one lies complete next to it.
fn replace(old: &Path, new: &Path) -> io::Result<()> {
    let mut name = old.file_name().unwrap_or_default().to_os_string();
    name.push(".new");
    let prepared = old.with_file_name(name);
    let result = fs::copy(new, &prepared)
        .and_then(|_| fs::set_permissions(&prepared, fs::metadata(old)?.permissions()))
        .and_then(|()| fs::rename(&prepared, old));
    if result.is_err() {
        // The unfinished copy is ours; a failure to remove it does not change the answer.
        let _ = fs::remove_file(&prepared);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_file_takes_the_place_of_the_old_one() {
        let folder = env::temp_dir().join(format!("pistream-install-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("folder");
        let (old, new) = (folder.join("program.AppImage"), folder.join("download"));
        fs::write(&old, "old").expect("old");
        assert!(replace(&old, &new).is_err());
        assert_eq!(fs::read(&old).unwrap(), b"old");
        fs::write(&new, "new").expect("new");
        replace(&old, &new).expect("replaced");
        assert_eq!(fs::read(&old).unwrap(), b"new");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
        fs::remove_dir_all(folder).expect("cleanup");
    }
    #[test]
    fn nothing_is_started_without_an_update() {
        assert!(AfterExit::default().run().is_ok());
    }
}
