//! Window geometry belongs beside the launcher config, including in portable mode.
//! Keep it out of frontend config snapshots so delayed UI saves can't undo a move.
use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, Window, WindowEvent};

use crate::{Config, Launcher, settings, settings_write};

const FILE: &str = "launcher-window.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Placement {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    maximized: bool,
}

#[derive(Clone, Copy)]
struct WorkArea {
    origin: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale: f64,
}

impl From<&tauri::Monitor> for WorkArea {
    fn from(m: &tauri::Monitor) -> Self {
        Self {
            origin: m.work_area().position,
            size: m.work_area().size,
            scale: m.scale_factor(),
        }
    }
}

/// The launcher window has exactly one size: the design size below, shrunk
/// only when the work area of the monitor it opens on is smaller than that.
const TARGET_WIDTH: f64 = 2001.;
const TARGET_HEIGHT: f64 = 1252.;

/// Fixed logical window size for a work area given in logical units: the
/// target size, never exceeding the available space on either axis.
fn fixed_logical_size(available_width: f64, available_height: f64) -> (f64, f64) {
    (
        TARGET_WIDTH.min(available_width).max(1.),
        TARGET_HEIGHT.min(available_height).max(1.),
    )
}

impl WorkArea {
    /// Fixed logical window size for this monitor's work area.
    fn fixed_size(&self) -> (f64, f64) {
        fixed_logical_size(
            f64::from(self.size.width) / self.scale,
            f64::from(self.size.height) / self.scale,
        )
    }

    /// The same fixed size in physical pixels, the units placements use.
    fn fixed_physical_size(&self) -> (u32, u32) {
        let (width, height) = self.fixed_size();
        (
            (width * self.scale).round() as u32,
            (height * self.scale).round() as u32,
        )
    }
}

impl Placement {
    fn monitor(self, monitors: impl Iterator<Item = WorkArea>) -> Option<WorkArea> {
        // Use wide arithmetic even for invalid input and monitors left of the primary.
        let overlap = |p: i32, len: u32, start: i32, size: u32| {
            let end = i64::from(p) + i64::from(len);
            let limit = i64::from(start) + i64::from(size);
            (end.min(limit) - i64::from(p.max(start))).max(0)
        };
        let (area, monitor) = monitors
            .map(|m| {
                let x = overlap(self.x, self.width, m.origin.x, m.size.width);
                let y = overlap(self.y, self.height, m.origin.y, m.size.height);
                (x * y, m)
            })
            .max_by_key(|(area, _)| *area)?;
        (area > 0).then_some(monitor)
    }

    fn fit(self, monitors: impl Iterator<Item = WorkArea>, minimum: (f64, f64)) -> Option<Self> {
        if self.width < minimum.0 as u32
            || self.height < minimum.1 as u32
            || self.width > u16::MAX.into()
            || self.height > u16::MAX.into()
        {
            return None;
        }
        Some(self.clamp_to(self.monitor(monitors)?, minimum))
    }

    fn clamp_to(self, monitor: WorkArea, minimum: (f64, f64)) -> Self {
        let fit_axis = |pos: i32, size: u32, start: i32, available: u32, min: f64| {
            let size = size
                .max((min * monitor.scale).round() as u32)
                .min(available);
            let end = start.saturating_add_unsigned(available - size);
            (pos.clamp(start, end), size)
        };
        let (x, width) = fit_axis(
            self.x,
            self.width,
            monitor.origin.x,
            monitor.size.width,
            minimum.0,
        );
        let (y, height) = fit_axis(
            self.y,
            self.height,
            monitor.origin.y,
            monitor.size.height,
            minimum.1,
        );
        Self {
            x,
            y,
            width,
            height,
            ..self
        }
    }

    fn maximized_on(mut self, source: Option<WorkArea>, dest: WorkArea) -> Self {
        self.maximized = true;
        if let Some(source) = source {
            if source.origin == dest.origin && source.scale == dest.scale {
                return self;
            }
            // Move the *normal* rectangle by its logical offset from the work area.
            let scale = dest.scale / source.scale;
            let translate = |pos: i32, old: i32, new: i32| {
                (f64::from(new) + (f64::from(pos) - f64::from(old)) * scale).round() as i32
            };
            self.x = translate(self.x, source.origin.x, dest.origin.x);
            self.y = translate(self.y, source.origin.y, dest.origin.y);
            self.width = (f64::from(self.width) * scale).round() as u32;
            self.height = (f64::from(self.height) * scale).round() as u32;
        }
        self.clamp_to(dest, (0., 0.))
    }

    fn capture(
        window: &Window,
        previous: Option<Self>,
        moving: bool,
    ) -> tauri::Result<Option<Self>> {
        if window.is_minimized()? {
            return Ok(previous);
        }
        // The maximized rectangle must never become the restored rectangle.
        if window.is_maximized()? {
            return Ok(previous.map(|mut p| {
                p.maximized = true;
                if let Ok(Some(current)) = window.current_monitor() {
                    let source = window
                        .available_monitors()
                        .ok()
                        .and_then(|all| p.monitor(all.iter().map(WorkArea::from)));
                    p = p.maximized_on(source, WorkArea::from(&current));
                }
                p
            }));
        }
        let PhysicalPosition { x, y } = window.outer_position()?;
        let PhysicalSize { width, height } = window.inner_size()?;
        // Windows can deliver Moved before Resized updates the maximize flag.
        // Wait for Resized if both changed to avoid losing the normal rectangle.
        if width == 0
            || height == 0
            || (moving && previous.is_some_and(|p| (p.width, p.height) != (width, height)))
        {
            return Ok(previous);
        }
        Ok(Some(Self {
            x,
            y,
            width,
            height,
            maximized: false,
        }))
    }
}

#[derive(Default)]
struct Cache {
    enabled: bool,
    last: Option<Placement>,
    saved: Option<Placement>,
}

impl Cache {
    fn flush(&mut self, base: &Path) -> anyhow::Result<()> {
        if self.enabled
            && self.last != self.saved
            && let Some(state) = self.last
        {
            settings::atomic_write(&base.join(FILE), &serde_json::to_vec(&state)?)?;
            self.saved = self.last;
        }
        Ok(())
    }
}

pub struct Memory {
    cache: Arc<Mutex<Cache>>,
    changed: mpsc::SyncSender<()>,
}

impl Memory {
    pub fn set_enabled(&self, enabled: bool) {
        let mut cache = self.cache.lock().unwrap();
        if cache.enabled == enabled {
            return;
        }
        cache.enabled = enabled;
        if enabled {
            let _ = self.changed.try_send(());
        }
    }
}

fn flush(launcher: &Launcher, cache: &Mutex<Cache>) {
    if let Ok(_guard) = settings_write(&launcher.settings_io)
        && let Err(error) = cache.lock().unwrap().flush(&launcher.base)
    {
        eprintln!("Saving launcher window state: {error:#}");
    }
}

fn read_saved(base: &Path) -> Option<Placement> {
    let bytes = fs::read(base.join(FILE)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn webview_directory(base: &Path) -> anyhow::Result<std::path::PathBuf> {
    use anyhow::Context;
    let path = base.join("webview");
    fs::create_dir_all(&path)
        .with_context(|| format!("Creating the launcher interface folder {}", path.display()))?;
    Ok(path)
}

// WebView2 can reject a hidden window with an invalid handle (#1301).
// Check the manager after failure, since creation can register the window
// before returning an error. Both paths use the same saved placement below.
#[cfg(any(windows, test))]
fn build_windows_webview<T, E: std::fmt::Display>(
    mut build: impl FnMut(bool) -> Result<T, E>,
    main_exists: impl FnOnce() -> bool,
) -> Result<T, E> {
    match build(false) {
        Err(error) if !main_exists() => {
            eprintln!("Creating the hidden launcher window failed, retrying visible: {error}");
            build(true)
        }
        result => result,
    }
}

pub fn open(app: &AppHandle) -> anyhow::Result<()> {
    // A failed show can leave a fully initialized hidden webview. Retry it
    // without attempting to create a second window with the same label.
    if let Some(window) = app.get_webview_window("main") {
        window.show()?;
        app.state::<Launcher>()
            .session
            .lock()
            .unwrap()
            .retry_shown();
        return Ok(());
    }
    let launcher = app.state::<Launcher>().inner().clone();
    let base = &launcher.base;
    let config = &app.config().app.windows[0];
    let enabled = Config::read_saved(base).is_ok_and(|c| c.is_none_or(|c| c.remember_window_state));
    let saved = if enabled { read_saved(base) } else { None };
    // The size is fixed by the monitor the window opens on, so a saved size
    // (or a saved maximize) never comes back: only the position is restored,
    // clamped so the fixed rectangle always stays fully on screen.
    let monitors = app.available_monitors().unwrap_or_default();
    let areas: Vec<WorkArea> = monitors.iter().map(WorkArea::from).collect();
    let target = saved
        .and_then(|p| p.monitor(areas.iter().copied()))
        .or_else(|| {
            app.primary_monitor()
                .ok()
                .flatten()
                .map(|m| WorkArea::from(&m))
        })
        .or_else(|| areas.first().copied());
    let (fixed_width, fixed_height) =
        target.map_or((TARGET_WIDTH, TARGET_HEIGHT), |m| m.fixed_size());
    let restore = target.and_then(|monitor| {
        let (width, height) = monitor.fixed_physical_size();
        let candidate = match saved {
            Some(p) => Placement {
                width,
                height,
                maximized: false,
                ..p
            },
            None => Placement {
                x: monitor.origin.x + (monitor.size.width.saturating_sub(width) / 2) as i32,
                y: monitor.origin.y + (monitor.size.height.saturating_sub(height) / 2) as i32,
                width,
                height,
                maximized: false,
            },
        };
        candidate.fit(areas.iter().copied(), (0., 0.))
    });

    let directory = webview_directory(base)?;
    let build = |visible| {
        tauri::WebviewWindowBuilder::from_config(app, config)?
            .data_directory(directory.clone())
            .inner_size(fixed_width, fixed_height)
            .min_inner_size(fixed_width, fixed_height)
            .max_inner_size(fixed_width, fixed_height)
            .resizable(false)
            .maximizable(false)
            .visible(visible)
            .build()
    };
    #[cfg(windows)]
    let webview = build_windows_webview(build, || app.get_webview_window("main").is_some());
    #[cfg(not(windows))]
    let webview = build(false);
    #[cfg(target_os = "linux")]
    let webview = webview.map_err(|e| anyhow::anyhow!(
        "Cannot create the launcher window. Check WebKitGTK 4.1 and your desktop session. You can also use linux/run.sh. {e}"
    ));
    let webview = webview?;
    let window = webview.as_ref().window();
    if let Some(p) = restore {
        // Position is best effort. Some compositors do not allow positioning.
        let _ = window.set_position(PhysicalPosition::new(p.x, p.y));
        // Pin the exact physical size on the target monitor as well: the
        // builder works in logical units of the creation monitor, whose scale
        // can differ from the scale of the monitor the window opens on.
        let _ = window.set_size(PhysicalSize::new(p.width, p.height));
        let _ = window.set_min_size(Some(PhysicalSize::new(p.width, p.height)));
        let _ = window.set_max_size(Some(PhysicalSize::new(p.width, p.height)));
    }
    let _ = window.set_resizable(false);
    let _ = window.set_maximizable(false);
    let cache = Arc::new(Mutex::new(Cache {
        enabled,
        last: Placement::capture(&window, restore, false).unwrap_or(restore),
        saved,
    }));
    let (changed, pending) = mpsc::sync_channel(1);
    app.manage(Memory {
        cache: cache.clone(),
        changed,
    });
    // A bounded wakeup queue coalesces continuous dragging into one write after idle.
    std::thread::spawn(move || {
        while pending.recv().is_ok() {
            while pending.recv_timeout(Duration::from_millis(500)).is_ok() {}
            flush(&launcher, &cache);
        }
    });
    window.show()?;
    Ok(())
}

pub fn event(window: &Window, event: &WindowEvent) {
    if window.label() != "main"
        || !matches!(
            event,
            WindowEvent::Moved(_) | WindowEvent::Resized(_) | WindowEvent::CloseRequested { .. }
        )
    {
        return;
    }
    let Some(memory) = window.try_state::<Memory>() else {
        return;
    };
    let previous = memory.cache.lock().unwrap().last;
    if let Ok(current) =
        Placement::capture(window, previous, matches!(event, WindowEvent::Moved(_)))
        && current != previous
    {
        memory.cache.lock().unwrap().last = current;
        let _ = memory.changed.try_send(());
    }
    if matches!(event, WindowEvent::CloseRequested { .. }) {
        flush(&window.state::<Launcher>(), &memory.cache);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: (f64, f64) = (820., 560.);
    const NORMAL: Placement = Placement {
        x: 40,
        y: 80,
        width: 1040,
        height: 700,
        maximized: false,
    };

    fn monitor(x: i32, width: u32) -> WorkArea {
        WorkArea {
            origin: PhysicalPosition::new(x, 40),
            size: PhysicalSize::new(width, 1000),
            scale: 1.,
        }
    }

    #[test]
    fn hidden_success_never_attempts_a_visible_window() {
        let window = build_windows_webview(
            |visible| {
                assert!(!visible);
                Ok::<_, &str>(42)
            },
            || panic!("only check for a partial window after failure"),
        );
        assert_eq!(window, Ok(42));
    }

    #[test]
    fn failed_hidden_creation_retries_once_only_without_a_main_window() {
        for (exists, persistent, expected) in [
            (true, false, Err("hidden")),
            (false, true, Err("visible")),
            (false, false, Ok(42)),
        ] {
            let mut attempts = Vec::new();
            let result = build_windows_webview(
                |visible| {
                    attempts.push(visible);
                    if !visible {
                        Err("hidden")
                    } else if persistent {
                        Err("visible")
                    } else {
                        Ok(42)
                    }
                },
                || exists,
            );
            assert_eq!(result, expected);
            assert_eq!(attempts, if exists { vec![false] } else { vec![false, true] });
        }
    }

    #[test]
    fn maximized_move_translates_normal_bounds_and_dpi_only_once() {
        let a = monitor(0, 1920);
        let b = WorkArea {
            origin: PhysicalPosition::new(-2560, -80),
            size: PhysicalSize::new(2560, 1400),
            scale: 1.5,
        };
        let monitors = [a, b];
        let moved = NORMAL.maximized_on(NORMAL.monitor(monitors.into_iter()), b);
        assert_eq!(
            moved,
            Placement {
                x: -2500,
                y: -20,
                width: 1560,
                height: 1050,
                maximized: true
            }
        );
        assert_eq!(
            moved.maximized_on(moved.monitor(monitors.into_iter()), b),
            moved
        );
        assert_eq!(moved.fit(monitors.into_iter(), MIN), Some(moved));
        assert_eq!(
            moved.maximized_on(Some(b), a),
            Placement {
                maximized: true,
                ..NORMAL
            }
        );
    }

    #[test]
    fn blocked_webview_directory_reports_the_path_and_leaves_the_file_intact() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("webview");
        fs::write(&path, b"fixture").unwrap();
        let error = webview_directory(dir.path()).unwrap_err();
        assert!(error.to_string().contains(&path.display().to_string()));
        assert_eq!(fs::read(path).unwrap(), b"fixture");
    }

    #[test]
    fn selects_largest_intersection_and_clamps_to_work_area() {
        let saved = Placement {
            x: -980,
            y: -10,
            maximized: true,
            ..NORMAL
        };
        let fitted = saved
            .fit([monitor(0, 1920), monitor(-1280, 1280)].into_iter(), MIN)
            .unwrap();
        assert_eq!(
            fitted,
            Placement {
                x: -1040,
                y: 40,
                ..saved
            }
        );
        let smaller = Placement {
            width: 2400,
            height: 1400,
            ..NORMAL
        };
        assert_eq!(
            smaller.fit([monitor(0, 1280)].into_iter(), MIN),
            Some(Placement {
                x: 0,
                y: 40,
                width: 1280,
                height: 1000,
                ..NORMAL
            })
        );
        let scaled = WorkArea {
            scale: 1.5,
            ..monitor(0, 1600)
        };
        assert_eq!(
            NORMAL.fit([scaled].into_iter(), MIN),
            Some(Placement {
                width: 1230,
                height: 840,
                ..NORMAL
            })
        );
    }

    #[test]
    fn fixed_size_is_the_design_size_or_the_work_area_when_smaller() {
        // A monitor at least as large as the design gets it exactly.
        assert_eq!(fixed_logical_size(2560., 1440.), (2001., 1252.));
        assert_eq!(fixed_logical_size(2001., 1252.), (2001., 1252.));
        // A 1920x1080 screen behind a taskbar: the window shrinks to the
        // work area on both axes instead of opening larger than the display.
        assert_eq!(fixed_logical_size(1920., 1040.), (1920., 1040.));
        // A very small display is never exceeded on either axis.
        assert_eq!(fixed_logical_size(800., 600.), (800., 600.));
        assert_eq!(fixed_logical_size(1366., 728.), (1366., 728.));
        // DPI: a 3840x2160 physical work area at 200% is 1920x1080 logical,
        // and the physical fixed size is that whole work area again.
        let hidpi = WorkArea {
            origin: PhysicalPosition::new(0, 0),
            size: PhysicalSize::new(3840, 2160),
            scale: 2.,
        };
        assert_eq!(hidpi.fixed_size(), (1920., 1080.));
        assert_eq!(hidpi.fixed_physical_size(), (3840, 2160));
        // A 2560x1440 monitor at 100% gets the design size in physical pixels.
        let main = WorkArea {
            origin: PhysicalPosition::new(0, 0),
            size: PhysicalSize::new(2560, 1400),
            scale: 1.,
        };
        assert_eq!(main.fixed_physical_size(), (2001, 1252));
    }

    #[test]
    fn rejects_missing_displays_corrupt_dimensions_and_offscreen_coordinates() {
        assert_eq!(NORMAL.fit(std::iter::empty(), MIN), None);
        for p in [
            Placement {
                x: i32::MAX,
                ..NORMAL
            },
            Placement {
                x: i32::MIN,
                ..NORMAL
            },
            Placement { y: 1060, ..NORMAL },
            Placement {
                x: -1200,
                maximized: true,
                ..NORMAL
            },
            Placement {
                width: u32::MAX,
                ..NORMAL
            },
            Placement {
                height: 1,
                ..NORMAL
            },
        ] {
            assert_eq!(p.fit([monitor(0, 1920)].into_iter(), MIN), None);
        }
    }

    #[test]
    fn preference_defaults_on_and_geometry_never_overwrites_config() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path();
        let mut config: Config = serde_json::from_str("{}").unwrap();
        assert!(config.remember_window_state);
        config.remember_window_state = false;
        config.save(base).unwrap();
        let path = base.join("launcher-config.json");
        let bytes = fs::read(&path).unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()["rememberWindowState"],
            false
        );
        assert!(!Config::load(base).unwrap().remember_window_state);
        fs::write(base.join(FILE), "{invalid").unwrap();
        assert_eq!(read_saved(base), None);
        let mut cache = Cache {
            enabled: false,
            last: Some(NORMAL),
            saved: None,
        };
        cache.flush(base).unwrap();
        assert_eq!(fs::read(base.join(FILE)).unwrap(), b"{invalid");
        cache.enabled = true;
        cache.flush(base).unwrap();
        assert_eq!(read_saved(base), Some(NORMAL));
        assert_eq!(fs::read(&path).unwrap(), bytes);
        // No duplicate write, even after the user deletes the sidecar.
        fs::remove_file(base.join(FILE)).unwrap();
        cache.flush(base).unwrap();
        assert!(!base.join(FILE).exists());
    }

    #[test]
    fn frozen_updates_and_failed_writes_do_not_consume_pending_changes() {
        let dir = tempfile::tempdir().unwrap();
        let state = Launcher::new(dir.path().to_owned());
        let cache = Mutex::new(Cache {
            enabled: true,
            last: Some(NORMAL),
            saved: None,
        });
        *state.settings_io.lock().unwrap() = true;
        flush(&state, &cache);
        assert!(!dir.path().join(FILE).exists());
        *state.settings_io.lock().unwrap() = false;
        fs::create_dir(dir.path().join(FILE)).unwrap();
        assert!(cache.lock().unwrap().flush(dir.path()).is_err());
        fs::remove_dir(dir.path().join(FILE)).unwrap();
        flush(&state, &cache);
        assert_eq!(read_saved(dir.path()), Some(NORMAL));
    }
}
