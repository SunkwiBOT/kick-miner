use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime};

struct Autostart(AutoLaunch);

#[derive(Debug, thiserror::Error)]
pub enum AutostartError {
    #[error(transparent)]
    Launcher(#[from] auto_launch::Error),
    #[error("the start with the system could not be set up")]
    Unavailable,
    #[error("the start with the system is registered for every user, which only a run with admin rights can remove")]
    MachineEntry,
}

// ! What `rewrite` and `switch` ask of the system's start entries.
trait Launcher {
    fn registered(&self) -> bool;
    fn enable(&self) -> auto_launch::Result<()>;
    fn disable(&self) -> auto_launch::Result<()>;
}

impl Launcher for AutoLaunch {
    fn registered(&self) -> bool {
        self.is_enabled().unwrap_or(false)
    }

    fn enable(&self) -> auto_launch::Result<()> {
        AutoLaunch::enable(self)
    }

    fn disable(&self) -> auto_launch::Result<()> {
        AutoLaunch::disable(self)
    }
}

// ! Built here rather than by tauri-plugin-autostart, whose Windows entry goes to the
// machine's `Run` key whenever the app runs with admin rights: the app is installed per
// user, so that entry would start one user's copy at every user's sign-in, and a later
// run without admin rights could never turn it off. Entries are this user's only.
fn launcher<R: Runtime>(app: &AppHandle<R>) -> auto_launch::Result<AutoLaunch> {
    let mut builder = AutoLaunchBuilder::new();
    let exe = std::env::current_exe()?;

    #[cfg(target_os = "linux")]
    let exe = app
        .env()
        .appimage
        .map(std::path::PathBuf::from)
        .unwrap_or(exe);
    #[cfg(target_os = "macos")]
    let exe = exe.canonicalize()?;

    #[cfg(target_os = "macos")]
    builder.set_macos_launch_mode(auto_launch::MacOSLaunchMode::LaunchAgent);
    #[cfg(windows)]
    builder.set_windows_enable_mode(auto_launch::WindowsEnableMode::CurrentUser);

    builder
        .set_app_name(&app.package_info().name)
        .set_app_path(&exe.display().to_string())
        .build()
}

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("miner-autostart")
        .setup(|app, _api| {
            match launcher(app) {
                Ok(launcher) => {
                    app.manage(Autostart(launcher));
                }
                Err(error) => tracing::warn!("start with the system unavailable: {error}"),
            }

            Ok(())
        })
        .build()
}

pub fn enabled<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<Autostart>()
        .is_some_and(|autostart| autostart.0.registered())
}

pub fn set<R: Runtime>(app: &AppHandle<R>, enabled: bool) -> Result<(), AutostartError> {
    let autostart = app
        .try_state::<Autostart>()
        .ok_or(AutostartError::Unavailable)?;

    switch(&autostart.0, enabled)
}

// ! A registered entry for every user is enough to start the app: a second one for this
// user would start it twice.
fn switch(launcher: &impl Launcher, enabled: bool) -> Result<(), AutostartError> {
    if enabled {
        if !launcher.registered() {
            launcher.enable()?;
        }

        return Ok(());
    }

    launcher.disable()?;

    if launcher.registered() {
        return Err(AutostartError::MachineEntry);
    }

    Ok(())
}

pub fn refresh<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<Autostart>()
        .is_some_and(|autostart| rewrite(&autostart.0))
}

// ! The entry holds the executable's path from the day it was turned on, and the
// enabled check only looks for the entry: a portable copy moved or renamed since
// would never start. Every entry is removed, a machine-wide one included (older
// versions wrote it when run with admin rights), then this user's is written on the
// current file. A machine-wide entry this run may not remove is left alone.
fn rewrite(launcher: &impl Launcher) -> bool {
    if !launcher.registered() {
        return false;
    }

    if let Err(error) = launcher.disable() {
        tracing::warn!("start with the system not refreshed: {error}");

        return true;
    }

    if launcher.registered() {
        tracing::warn!("start with the system left for every user: only a run with admin rights can move it to this user");

        return true;
    }

    if let Err(error) = launcher.enable() {
        tracing::warn!("start with the system not refreshed: {error}");
    }

    true
}
