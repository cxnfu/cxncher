use super::*;

pub(super) const RAW_MOUSE_THREAD: &str = "CXNCHER_MOUSE_RAW_THREAD";

// A manual uninstall can leave the backup and INI beside the restored
// loader. Only read contents when the two nonempty files are the same size.
pub(super) fn different_loaders(game_dir: &Path) -> std::io::Result<bool> {
    let original = game_dir.join("amd_fidelityfx_loader_xbox_original.dll");
    let active = game_dir.join("amd_fidelityfx_loader_xbox.dll");
    let (a, b) = (original.metadata()?, active.metadata()?);
    if !a.is_file() || !b.is_file() || a.len() == 0 || b.len() == 0 {
        return Ok(false);
    }
    if a.len() != b.len() {
        return Ok(true);
    }
    let (mut original, mut active) = (File::open(original)?, File::open(active)?);
    let (mut left, mut right) = ([0; 8192], [0; 8192]);
    let mut remaining = a.len();
    while remaining > 0 {
        let n = remaining.min(left.len() as u64) as usize;
        original.read_exact(&mut left[..n])?;
        active.read_exact(&mut right[..n])?;
        if left[..n] != right[..n] {
            return Ok(true);
        }
        remaining -= n as u64;
    }
    Ok(false)
}

/// TrueKeys needs WM_INPUT on the game window (#250). Its INI can survive an
/// uninstall, and the original loader may have been renamed before the replacement
/// was installed. Require all three files before changing the Play child.
pub(super) fn apply_truekeys_compat(
    child: &mut Command,
    kind: Kind,
    game_dir: &Path,
    user_value: Option<&std::ffi::OsStr>,
) -> bool {
    if kind != Kind::Play || user_value.is_some() || game_dir.as_os_str().is_empty() {
        return false;
    }
    if !game_dir.join("truekeys.ini").is_file() || !different_loaders(game_dir).unwrap_or(false) {
        return false;
    }
    child.env(RAW_MOUSE_THREAD, "0");
    true
}

pub(super) fn overlay_theme_env(theme: &config::Theme) -> String {
    let mut parts = Vec::with_capacity(1 + theme.colors.len());
    parts.push(theme.preset.clone());
    for (key, value) in &theme.colors {
        parts.push(format!("{key}={value}"));
    }
    parts.join(";")
}

/// The `CXNCHER_*` variables `prepare_command` sets (or leaves unset on purpose) from the
/// launcher's settings. The settings page's own launch keys (`SETTINGS` entries with an `env`,
/// such as `CXNCHER_RESOLUTION`) are managed too, through [`is_managed_cxncher_env`].
#[cfg(windows)]
pub(super) const MANAGED_CXNCHER_ENV_KEYS: &[&str] = &[
    "CXNCHER_LOG",
    "CXNCHER_GAME_DIR",
    "CXNCHER_CACHE_DIR",
    "CXNCHER_SHADER_REPLACE",
    "CXNCHER_DATA_DIR",
    "CXNCHER_DLSS_PATH",
    "CXNCHER_FSR_PATH",
    "CXNCHER_XESS_PATH",
    "CXNCHER_STREAMLINE_DIR",
    "CXNCHER_MNK_BINDINGS",
    "CXNCHER_OVERLAY_THEME",
    "CXNCHER_XESS_FG",
    "CXNCHER_MFG_UNLOCKER",
    "CXNCHER_DLSS_PRESET",
    "CXNCHER_DLSS_INT8",
    "CXNCHER_DLSS_INT8_DIR",
    "CXNCHER_OWNED",
    "CXNCHER_RT",
    "CXNCHER_SUBRENDER_WORKERS",
    "CXNCHER_LAZY_PIPELINES",
    "CXNCHER_PERF_OVERLAY",
    "CXNCHER_HIDE_PIPELINE_BANNER",
    "CXNCHER_GAME_LANGUAGE",
    "CXNCHER_ULTRAWIDE",
    "CXNCHER_MODS_DIR",
    "CXNCHER_NO_TEARING",
    "CXNCHER_VSYNC",
    "CXNCHER_ASYNC_COMPUTE",
    "CXNCHER_WEATHER_FIX",
    "CXNCHER_RAIN_FIX",
    "CXNCHER_DS_TRIGGERS",
    "CXNCHER_DS_HAPTICS",
    "CXNCHER_DS_TRIGGER_STRENGTH",
    "CXNCHER_DS_LIGHTBAR",
    "CXNCHER_MIP_BIAS",
    "CXNCHER_KEPT_MIPS_MB",
    "CXNCHER_DSTORAGE_CACHE_GB",
];

/// A `CXNCHER_*` variable (its name in upper case) the launcher owns: cleared before each launch
/// so a value from an earlier run or the launcher's own environment cannot leak into this one.
/// Any other `CXNCHER_*` variable is a user's diagnostic or tuning override and passes through.
#[cfg(windows)]
pub(crate) fn is_managed_cxncher_env(upper_name: &str) -> bool {
    MANAGED_CXNCHER_ENV_KEYS.contains(&upper_name)
        || SETTINGS
            .iter()
            .filter_map(|def| def.env)
            .any(|key| key.eq_ignore_ascii_case(upper_name))
}

pub(super) const NATIVE_MODS_OVERRIDE: &str = "CXNCHER_NO_MODS";

#[cfg(all(windows, test))]
pub(super) fn prepare_command(config: &Config, root: &Path, kind: Kind) -> Result<Command> {
    prepare_command_for_adapter(config, root, kind, std::env::var_os("CXNCHER_WARP").as_deref())
}
#[cfg(all(windows, test))]
pub(super) fn prepare_command_for_adapter(
    config: &Config,
    root: &Path,
    kind: Kind,
    warp: Option<&std::ffi::OsStr>,
) -> Result<Command> {
    build(&LaunchContext, config, root, kind, warp, true, None)
}

#[cfg(target_os = "linux")]
pub(crate) fn dry_check(mut config: Config) -> Result<String> {
    config.validate()?;
    let ctx = LaunchContext::new(&mut config, Kind::Play)?;
    configure_for_vendor(&mut config, Kind::Play, crate::hardware::detect().vendor_id)?;
    let root = config.paths.cxncher_exe.parent().unwrap();
    let child = build(
        &ctx,
        &config,
        root,
        Kind::Play,
        ctx.inherited("CXNCHER_WARP"),
        false,
        crate::platform::primary_display(),
    )?;
    ctx.preflight(&child, true)
}

pub(super) fn build(
    ctx: &LaunchContext,
    config: &Config,
    root: &Path,
    kind: Kind,
    warp: Option<&std::ffi::OsStr>,
    write: bool,
    display: Option<(u32, u32)>,
) -> Result<Command> {
    let paths = &config.paths;
    config::validate_runner_target(&paths.cxncher_exe)?;
    if let Some(reason) = crate::cpu::incompatibility(&paths.cxncher_exe) {
        anyhow::bail!(reason);
    }
    let mut child = ctx.child(config, root, kind);
    child
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    child.env("CXNCHER_LOG", "info").env("NO_COLOR", "1");
    if kind == Kind::Profile {
        return Ok(child);
    }

    #[cfg(windows)]
    config::validate_path("gameDir", &paths.game_dir)?;
    config::validate_path("cacheDir", &paths.cache_dir)?;
    config::validate_path("shaderReplace", &paths.shader_replace)?;

    // Both run and prepare-shaders open this subdirectory. A valid cache
    // root can still contain a file or an inaccessible folder named shaders.
    let shaders = config::writable_dir(&paths.cache_dir.join("shaders"))?;
    if write {
        fs::create_dir_all(&shaders).with_context(|| {
            format!("Creating the shader cache directory: {}", shaders.display())
        })?;
    }
    child
        .env("CXNCHER_GAME_DIR", &paths.game_dir)
        .env("CXNCHER_CACHE_DIR", &paths.cache_dir);
    let shader_replace = crate::pcsetup::resolve_shader_replace_dir(config, root);
    let Some(dir) = shader_replace else {
        #[cfg(target_os = "linux")]
        anyhow::bail!(
            "Missing shader-replace folder. Extract the complete Linux archive or fix Shader Replacements in Settings."
        );
        #[cfg(windows)]
        anyhow::bail!(
            "Missing 'shader-replace' folder next to cxncher.exe ({}). Extract the full cxncher-win64.zip archive (including the shader-replace folder) into one folder, not just the .exe files.",
            root.join("shader-replace").display()
        );
    };
    child.env("CXNCHER_SHADER_REPLACE", dir);
    let launch = &config.launch;
    if kind == Kind::Shaders {
        // Match the screen effects selected during play without requiring a writable profile.
        if paths.data_dir.is_absolute() {
            child.env("CXNCHER_DATA_DIR", &paths.data_dir);
        }
        // shader_cache::pipeline_host bypasses the offline hardware host for WARP.
        // Keep software validation independent of gameplay's plugin settings.
        if (!crate::platform::WRAPPED && launch.prepare_mode != "balanced")
            || warp.is_some_and(|v| v == "1")
        {
            return Ok(child);
        }
    } else {
        // A moved game folder can leave a stale, automatically saved path (#311).
        // Only a missing file should fall back. Keep reporting invalid or inaccessible paths.
        let saved_bindings = !paths.bindings.as_os_str().is_empty()
            && paths
                .bindings
                .try_exists()
                .context("Checking the key bindings file (Settings -> Keybinds)")?;
        if saved_bindings {
            config::validate_path("bindings", &paths.bindings)
                .context("Key bindings file (Settings -> Keybinds)")?;
        }
        let data = config::data_dir(&paths.data_dir)?;
        child.env("CXNCHER_DATA_DIR", data);
        let bindings_file = if saved_bindings {
            Some(paths.bindings.clone())
        } else if ctx.inherited("CXNCHER_MNK_BINDINGS").is_some() {
            None
        } else if !write {
            Some(crate::bindings::resolve_path(
                Path::new(""),
                &paths.game_dir,
                &paths.data_dir,
                root,
            ))
        } else {
            // A stale saved path falls back just like an unset one (#311).
            crate::bindings::write_resolved(
                Path::new(""),
                &paths.game_dir,
                &paths.data_dir,
                root,
                None,
                |file| {
                    if !file.is_file()
                        && let Err(err) = crate::bindings::create_defaults(file)
                    {
                        // A simultaneous editor save may have created it first.
                        if !file.is_file() {
                            return Err(err);
                        }
                    }
                    Ok(file.to_owned())
                },
            )
            .ok()
        };
        if let Some(bindings) = bindings_file {
            child.env("CXNCHER_MNK_BINDINGS", bindings);
        }
        child.env("CXNCHER_OVERLAY_THEME", overlay_theme_env(&config.theme));
    }

    // Balanced looks up Play's warm manifest before checking previously drawn shaders.
    // It hashes these environment values, including explicit defaults like CXNCHER_RT.
    // The offline host skips presentation plugins and the title's mod loader.
    let dlss_dir = resolve_runtime_dir(root, &paths.game_dir, "dlss", "nvngx_dlss.dll")
        .unwrap_or_else(|| root.join("dlss"));
    let fsr_dir = resolve_runtime_dir(
        root,
        &paths.game_dir,
        "fsr",
        "amd_fidelityfx_loader_dx12.dll",
    )
    .unwrap_or_else(|| root.join("fsr"));
    let xess_dir = resolve_runtime_dir(root, &paths.game_dir, "xess", "libxess.dll")
        .or_else(|| resolve_runtime_dir(root, &paths.game_dir, "xess", "libxess_fg.dll"))
        .unwrap_or_else(|| root.join("xess"));
    let streamline_dir =
        resolve_runtime_dir(root, &paths.game_dir, "streamline", "sl.interposer.dll");
    child
        .env(
            "CXNCHER_DLSS_PATH",
            ctx.inherited("CXNCHER_DLSS_PATH")
                .unwrap_or(dlss_dir.as_os_str()),
        )
        .env(
            "CXNCHER_FSR_PATH",
            ctx.inherited("CXNCHER_FSR_PATH")
                .unwrap_or(fsr_dir.as_os_str()),
        )
        .env(
            "CXNCHER_XESS_PATH",
            ctx.inherited("CXNCHER_XESS_PATH")
                .unwrap_or(xess_dir.as_os_str()),
        );
    if let Some(ref dir) = streamline_dir {
        child.env(
            "CXNCHER_STREAMLINE_DIR",
            ctx.inherited("CXNCHER_STREAMLINE_DIR")
                .unwrap_or(dir.as_os_str()),
        );
    }
    let saved_settings = if paths.data_dir.is_absolute() {
        settings::load(&paths.data_dir).unwrap_or_default()
    } else {
        Values::new()
    };
    let xess_fg_mult = if saved_settings.get("frame_generator").map(String::as_str) == Some("xess")
    {
        match ctx
            .inherited("CXNCHER_FRAME_GENERATION")
            .and_then(|s| s.to_str())
            .or_else(|| saved_settings.get("frame_generation").map(String::as_str))
        {
            Some("2x") => Some("2"),
            Some("3x") => Some("3"),
            Some("4x") => Some("4"),
            _ => None,
        }
    } else {
        None
    };
    if let Some(mult) = xess_fg_mult {
        if kind == Kind::Play {
            child.env("CXNCHER_XESS_FG", mult);
        }
    } else {
        match resolve_mfg_unlocker(root, &paths.game_dir, launch, streamline_dir.is_some()) {
            Ok(Some(mfg)) => {
                child.env("CXNCHER_MFG_UNLOCKER", mfg);
                if write && kind == Kind::Play {
                    mark_mfg_menu_seen(root);
                }
            }
            // A stale optional DLL path must not block offline preparation.
            Err(error) if kind == Kind::Play => return Err(error),
            _ => {}
        }
    }
    // With Auto and Ultrawide the game fills the display at its own size
    // and applies uw-options.ini. A requested size would replace both.
    let output = if launch.resolution != DEFAULT {
        Some(launch.resolution.as_str())
    } else if crate::hardware::ultrawide_display(launch.ultrawide, display).is_some() {
        None
    } else {
        let size = crate::hardware::default_resolution(&launch.console, display);
        (size != crate::hardware::default_resolution(&launch.console, None)).then_some(size)
    };
    if let Some(output) = output {
        let resolution = SETTINGS.iter().find(|def| def.key == "resolution").unwrap();
        child.env(resolution.env.unwrap(), output);
    }
    if launch.dlss_int8 != "off" {
        let dir = resolve_runtime_dir(root, &paths.game_dir, "dlss-int8", "dlssg_sm86.dll")
            .unwrap_or_else(|| root.join("dlss-int8"));
        child
            .env("CXNCHER_DLSS_INT8", &launch.dlss_int8)
            .env("CXNCHER_DLSS_INT8_DIR", dir);
    }
    child
        .env("CXNCHER_RT", &launch.rt)
        .env("CXNCHER_ULTRAWIDE", if launch.ultrawide { "1" } else { "0" });
    // Optional mods never block shader preparation or Play. A missing
    // custom folder is reported in Mods and can be cleared there.
    if kind == Kind::Play || !crate::platform::WRAPPED {
        if launch.disable_native_mods {
            child.env(NATIVE_MODS_OVERRIDE, "1");
        } else if let Ok(Some(dir)) = crate::mods::extra_dir(config) {
            child.env("CXNCHER_MODS_DIR", dir);
        }
    }
    if let Some(bias) = launch.mip_bias {
        child.env("CXNCHER_MIP_BIAS", bias.to_string());
    }
    // GPU crash diagnostics: the engine's device-removed data (DRED) switch,
    // set only when on. Not managed: a `CXNCHER_D3D12_DRED` a user set by hand
    // is a diagnostic override and still reaches the game with this off.
    if launch.gpu_crash_diagnostics {
        child.env("CXNCHER_D3D12_DRED", "1");
    }
    // Auto inherits both overrides, including a disabled HID reader. Native
    // wins over SDL in the runtime, so reset that preference when requesting
    // SDL. Auto mode still allows HID fallback if SDL cannot open the pad.
    // `CXNCHER_SDL` (`0` keeps SDL3.dll unloaded, for triage of a pad crash) is
    // set by hand and never set or cleared here, as with `CXNCHER_SDL_PATH`:
    // managing it would clear it before every launch.
    match launch.ds_input {
        PlayStationInput::Auto => {}
        PlayStationInput::Native => {
            child
                .env("CXNCHER_DUALSENSE", "native")
                .env("CXNCHER_DS_SDL", "0");
        }
        PlayStationInput::Sdl => {
            child.env("CXNCHER_DUALSENSE", "auto").env("CXNCHER_DS_SDL", "1");
        }
    }
    if !crate::platform::WRAPPED && kind == Kind::Shaders {
        return Ok(child);
    }

    if launch.dlss_preset != DEFAULT {
        child.env("CXNCHER_DLSS_PRESET", &launch.dlss_preset);
    }
    let owned = [
        (launch.ultimate_edition, "9PN4LLBR8RCH"),
        (launch.vice_city_pack, "9PLVSSH8849X"),
    ]
    .into_iter()
    .filter_map(|(owned, id)| owned.then_some(id))
    .collect::<Vec<_>>();
    if !owned.is_empty() {
        child.env("CXNCHER_OWNED", owned.join(","));
    }

    if launch.subrender_workers == 0 {
        child.env_remove("CXNCHER_SUBRENDER_WORKERS");
    } else {
        child.env("CXNCHER_SUBRENDER_WORKERS", launch.subrender_workers.to_string());
    }
    child
        .env(
            "CXNCHER_LAZY_PIPELINES",
            if launch.lazy_pipelines { "1" } else { "0" },
        )
        .env(
            "CXNCHER_PERF_OVERLAY",
            if launch.perf_overlay { "1" } else { "0" },
        );
    if launch.hide_pipeline_banner {
        child.env("CXNCHER_HIDE_PIPELINE_BANNER", "1");
    }
    if !launch.game_language.is_empty() && launch.game_language != "auto" {
        child.env("CXNCHER_GAME_LANGUAGE", &launch.game_language);
    }
    if !launch.allow_tearing {
        child.env("CXNCHER_NO_TEARING", "1");
    }
    if launch.vsync {
        child.env("CXNCHER_VSYNC", "1");
    }
    if !launch.async_compute {
        child.env("CXNCHER_ASYNC_COMPUTE", "0");
    }
    if launch.weather_fix {
        child.env("CXNCHER_WEATHER_FIX", "1");
    }
    if kind == Kind::Play && launch.rain_fix {
        child.env("CXNCHER_RAIN_FIX", "1");
    } else {
        child.env_remove("CXNCHER_RAIN_FIX");
    }
    // DualSense: left unset when on, so they turn on only while a PlayStation
    // pad is connected (`1` would force the PS5 rumble curve on Xbox pads too).
    if !launch.ds_triggers {
        child.env("CXNCHER_DS_TRIGGERS", "0");
    }
    if !launch.ds_haptics {
        child.env("CXNCHER_DS_HAPTICS", "0");
    }
    if matches!(
        launch.ds_trigger_strength.as_str(),
        "strong" | "medium" | "weak" | "off"
    ) {
        child.env("CXNCHER_DS_TRIGGER_STRENGTH", &launch.ds_trigger_strength);
    }
    if launch.ds_lightbar != "dynamic" && !launch.ds_lightbar.is_empty() {
        child.env("CXNCHER_DS_LIGHTBAR", &launch.ds_lightbar);
    }
    if let Some(mb) = launch.kept_mips_mb {
        child.env("CXNCHER_KEPT_MIPS_MB", mb.to_string());
    }
    if let Some(cap) = launch.dstorage_cache_gb {
        child.env("CXNCHER_DSTORAGE_CACHE_GB", cap.to_string());
    }

    if kind == Kind::Shaders {
        return Ok(child);
    }
    ctx.play(&mut child, config);
    child.args(["--console", &launch.console]);
    for (flag, value) in [
        ("--stream-budget", launch.stream_budget),
        ("--card-budget", launch.card_budget),
    ] {
        if let Some(value) = value {
            child.arg(flag).arg(value.to_string());
        }
    }
    child.arg("--");
    if launch.skip_intro {
        child.arg("-skipToIIS");
    }
    Ok(child)
}

#[cfg(all(windows, test))]
mod sdl_switch_tests {
    use super::*;

    /// `CXNCHER_SDL=0` rules SDL out of a pad crash from the user's own
    /// environment: no input mode sets or removes it, and the launcher does
    /// not clear it as one of its own.
    #[test]
    fn cxncher_sdl_triage_switch_passes_through_every_input_mode() {
        const KEY: &str = "CXNCHER_SDL";
        assert!(!is_managed_cxncher_env(KEY), "{KEY} must reach the game when set by hand");
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        let game = temp.path().join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                cxncher_exe: root.join("cxncher-core.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };
        for mode in [PlayStationInput::Auto, PlayStationInput::Native, PlayStationInput::Sdl] {
            config.launch.ds_input = mode;
            for kind in [Kind::Play, Kind::Shaders] {
                let child = prepare_command(&config, &root, kind).unwrap();
                assert!(
                    !child.get_envs().any(|(key, _)| key.eq_ignore_ascii_case(KEY)),
                    "{KEY} named by the launch in {mode:?} for {kind:?}"
                );
            }
        }
    }
}
