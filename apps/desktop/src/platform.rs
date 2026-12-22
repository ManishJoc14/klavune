//! Windows FFI boundary. All handles are used only on the owning UI thread.
use crate::audio::{self, Audio, Controls};
use crossbeam_queue::ArrayQueue;
use sound_core::{HeldKeys, PROFILES, Settings, SoundEvent, category};
use std::{
    cell::RefCell,
    ffi::c_void,
    mem::size_of,
    path::PathBuf,
    ptr::{null, null_mut},
    sync::{Arc, atomic::Ordering},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    Storage::FileSystem::*,
    System::{LibraryLoader::*, Registry::*, Threading::*},
    UI::{
        Controls::*,
        HiDpi::*,
        Input::{KeyboardAndMouse::*, *},
        Shell::*,
        WindowsAndMessaging::*,
    },
};

const TRAY: u32 = WM_APP + 1;
const AUDIO_ERROR: u32 = WM_APP + 2;
const SHOW: u32 = WM_APP + 3;
const EXIT: u32 = WM_APP + 4;
const PAGE: usize = 31;
const MUTE: usize = 10;
const PREVIEW: usize = 11;
const RECONNECT: usize = 12;
const UNIFORM: usize = 13;
const REPEAT: usize = 14;
const STARTUP: usize = 15;
const SAVE_EXCLUSIONS: usize = 16;
const DEVICE: usize = 17;
const RESET: usize = 18;
const VOL_DOWN: usize = 19;
const VOL_UP: usize = 20;
const RELEASE: usize = 21;
const WIDTH: usize = 22;
const EXCLUDE_EDIT: usize = 30;
thread_local! {static APP:RefCell<Option<App>>=const {RefCell::new(None)};}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn with_app(f: impl FnOnce(&mut App)) {
    APP.with(|a| {
        if let Ok(mut value) = a.try_borrow_mut()
            && let Some(app) = value.as_mut()
        {
            f(app);
        }
    });
}
fn color(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}
fn background() -> u32 {
    color(17, 19, 21)
}
fn surface() -> u32 {
    color(35, 39, 41)
}
fn ink() -> u32 {
    color(231, 232, 226)
}
fn accent() -> u32 {
    color(184, 214, 173)
}

struct App {
    root: HWND,
    ui: HWND,
    settings: Settings,
    path: PathBuf,
    audio: Option<Audio>,
    queue: Arc<ArrayQueue<SoundEvent>>,
    controls: Arc<Controls>,
    held: HeldKeys,
    advanced: bool,
    preview: bool,
    down: [bool; 256],
    foreground: HWND,
    excluded: bool,
    devices: Vec<String>,
    status: String,
    brush: HBRUSH,
    font: HFONT,
    heading: HFONT,
    scale: f32,
    taskbar: u32,
    icon: HICON,
    muted_icon: HICON,
    smoke: bool,
}
impl Drop for App {
    fn drop(&mut self) {
        self.audio.take();
        // SAFETY: resources were created for this application; controls are destroyed before fonts.
        unsafe {
            if !self.ui.is_null() {
                DestroyWindow(self.ui);
            }
            DeleteObject(self.font);
            DeleteObject(self.heading);
            DeleteObject(self.brush);
        }
    }
}
impl App {
    fn persist(&mut self) {
        if self.smoke {
            return;
        }
        if let Err(e) = self.save() {
            self.status = format!("Settings could not be saved: {e}");
        }
    }
    fn save(&self) -> Result<(), String> {
        self.settings.validate().map_err(str::to_owned)?;
        let dir = self.path.parent().ok_or("invalid settings location")?;
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let tmp = self.path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(&self.settings).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        // SAFETY: both path buffers are live and nul terminated; only the application's config is replaced.
        if unsafe {
            MoveFileExW(
                wide(&tmp.to_string_lossy()).as_ptr(),
                wide(&self.path.to_string_lossy()).as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        } == 0
        {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(())
    }
    fn restart_audio(&mut self) {
        self.audio.take();
        self.controls.reset_banks();
        self.held.clear();
        self.down.fill(false);
        while self.queue.pop().is_some() {}
        self.controls.update(&self.settings);
        match audio::open(
            &self.settings,
            self.queue.clone(),
            self.controls.clone(),
            self.root as isize,
        ) {
            Ok(a) => {
                self.status = format!(
                    "Local audio ready · {} Hz · {} channels",
                    a.rate, a.channels
                );
                self.audio = Some(a);
            }
            Err(e) => {
                self.settings.enabled = false;
                self.controls.update(&self.settings);
                self.status = format!("Audio paused: {e}");
            }
        }
        self.tray(false);
    }
    fn emit(&self, vk: u16, up: bool) {
        if self.settings.excluded_keys.contains(&vk)
            || !self.settings.enabled
            || self.audio.is_none()
        {
            return;
        }
        let (timbre, pan) = if self.settings.uniform {
            (None, 0.0)
        } else {
            sound_core::placement(vk)
        };
        let event = SoundEvent {
            timbre,
            category: if self.settings.uniform {
                0
            } else {
                category(vk)
            },
            up,
            pan,
            epoch: self.controls.epoch.load(Ordering::Acquire),
        };
        if self.queue.push(event).is_err() {
            self.controls.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
    fn cancel_timer(&self) {
        // SAFETY: timer belongs to the root window.
        unsafe {
            KillTimer(self.root, 880);
        }
    }
    fn toggle(&mut self) {
        self.cancel_timer();
        self.settings.enabled = !self.settings.enabled;
        self.held.clear();
        self.down.fill(false);
        self.controls.update(&self.settings);
        self.persist();
        self.tray(false);
        self.refresh();
    }
    fn tray(&self, add: bool) {
        // SAFETY: zero is a valid initial NOTIFYICONDATAW; hwnd and shared resource icons remain live.
        unsafe {
            let mut n: NOTIFYICONDATAW = std::mem::zeroed();
            n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            n.hWnd = self.root;
            n.uID = 1;
            n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            n.uCallbackMessage = TRAY;
            n.hIcon = if self.settings.enabled {
                self.icon
            } else {
                self.muted_icon
            };
            let tip = wide(if self.settings.enabled {
                "Klavune · sounds on · Ctrl+Alt+M to mute"
            } else {
                "Klavune · paused · Ctrl+Alt+M to resume"
            });
            n.szTip[..tip.len()].copy_from_slice(&tip);
            Shell_NotifyIconW(if add { NIM_ADD } else { NIM_MODIFY }, &n);
        }
    }
    fn refresh(&self) {
        if self.ui.is_null() {
            return;
        }
        // SAFETY: UI and child handles belong to the UI thread. Invalidations are deferred.
        unsafe {
            SetWindowTextW(
                GetDlgItem(self.ui, MUTE as i32),
                wide(if self.settings.enabled {
                    "Pause sounds"
                } else {
                    "Resume sounds"
                })
                .as_ptr(),
            );
            SetWindowTextW(
                GetDlgItem(self.ui, PREVIEW as i32),
                wide(if self.preview {
                    "Live preview: on"
                } else {
                    "Live preview: off"
                })
                .as_ptr(),
            );
            SetWindowTextW(
                GetDlgItem(self.ui, UNIFORM as i32),
                wide(if self.settings.uniform {
                    "Uniform sounds: on"
                } else {
                    "Uniform sounds: off"
                })
                .as_ptr(),
            );
            SetWindowTextW(
                GetDlgItem(self.ui, REPEAT as i32),
                wide(if self.settings.repeat {
                    "Repeat: on"
                } else {
                    "Repeat: off"
                })
                .as_ptr(),
            );
            SetWindowTextW(
                GetDlgItem(self.ui, STARTUP as i32),
                wide(if cfg!(feature = "store") {
                    "Keyboard privacy"
                } else if self.settings.startup {
                    "Start at login: on"
                } else {
                    "Start at login: off"
                })
                .as_ptr(),
            );
            SetWindowTextW(
                GetDlgItem(self.ui, RELEASE as i32),
                wide(if self.settings.release_volume > 0.0 {
                    "Release sounds: on"
                } else {
                    "Release sounds: off"
                })
                .as_ptr(),
            );
            SetWindowTextW(
                GetDlgItem(self.ui, WIDTH as i32),
                wide(if self.settings.stereo > 0.0 {
                    "Stereo: on"
                } else {
                    "Stereo: off"
                })
                .as_ptr(),
            );
            InvalidateRect(self.ui, null(), 0);
            RedrawWindow(
                self.ui,
                null(),
                null_mut(),
                RDW_INVALIDATE | RDW_ALLCHILDREN,
            );
        }
    }
    fn button(&self, id: usize, label: &str, x: i32, y: i32, w: i32, h: i32) {
        self.control(
            "BUTTON",
            label,
            id,
            x,
            y,
            w,
            h,
            BS_OWNERDRAW as u32 | WS_TABSTOP,
        );
    }
    #[allow(clippy::too_many_arguments)]
    fn control(
        &self,
        class: &str,
        label: &str,
        id: usize,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        style: u32,
    ) -> HWND {
        let scale = |v: i32| (v as f32 * self.scale).round() as i32;
        // SAFETY: class and label buffers survive CreateWindowExW; parent is live and IDs are unique.
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                wide(class).as_ptr(),
                wide(label).as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                scale(x),
                scale(y),
                scale(w),
                scale(h),
                self.ui,
                id as HMENU,
                GetModuleHandleW(null()),
                null(),
            );
            SendMessageW(hwnd, WM_SETFONT, self.font as usize, 1);
            hwnd
        }
    }
    fn open_ui(&mut self) {
        // SAFETY: UI-thread window creation and owned GDI resources. Reentrant messages use try_borrow_mut.
        unsafe {
            if !self.ui.is_null() {
                ShowWindow(self.ui, SW_RESTORE);
                SetForegroundWindow(self.ui);
                return;
            }
            let instance = GetModuleHandleW(null());
            self.ui = CreateWindowExW(
                WS_EX_CONTROLPARENT,
                wide("KlavuneWindow").as_ptr(),
                wide("Klavune — keyboard sounds").as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                840,
                760,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if self.ui.is_null() {
                self.status = "Could not open settings".into();
                return;
            }
            let mut monitor: MONITORINFO = std::mem::zeroed();
            monitor.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(
                MonitorFromWindow(self.ui, MONITOR_DEFAULTTONEAREST),
                &mut monitor,
            );
            let work = monitor.rcWork;
            self.scale = (GetDpiForWindow(self.ui) as f32 / 96.0)
                .min((work.bottom - work.top - 96) as f32 / 568.0)
                .min((work.right - work.left - 30) as f32 / 820.0)
                .max(0.65);
            DeleteObject(self.font);
            DeleteObject(self.heading);
            self.font = CreateFontW(
                (16.0 * self.scale) as i32,
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                wide("Segoe UI").as_ptr(),
            );
            self.heading = CreateFontW(
                (29.0 * self.scale) as i32,
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                wide("Segoe UI").as_ptr(),
            );
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: (820.0 * self.scale) as i32,
                bottom: (568.0 * self.scale) as i32,
            };
            AdjustWindowRectExForDpi(
                &mut rect,
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                0,
                WS_EX_CONTROLPARENT,
                GetDpiForWindow(self.ui),
            );
            SetWindowPos(
                self.ui,
                null_mut(),
                work.left + (work.right - work.left - rect.right + rect.left) / 2,
                work.top + (work.bottom - work.top - rect.bottom + rect.top) / 2,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOZORDER,
            );
        }
        self.button(MUTE, "Pause sounds", 518, 24, 148, 38);
        self.button(PAGE, "Settings", 676, 24, 112, 38);
        for (i, name) in PROFILES.iter().take(4).enumerate() {
            let step = 136;
            self.button(100 + i, name, 32 + i as i32 * step, 92, step - 12, 48);
        }
        self.button(32, "Switches ▾", 576, 92, 212, 48);
        let rows: [&[(&str, u16, i32)]; 5] = [
            &[
                ("Esc", 27, 4),
                ("1", 49, 4),
                ("2", 50, 4),
                ("3", 51, 4),
                ("4", 52, 4),
                ("5", 53, 4),
                ("6", 54, 4),
                ("7", 55, 4),
                ("8", 56, 4),
                ("9", 57, 4),
                ("0", 48, 4),
                ("-", 189, 4),
                ("=", 187, 4),
                ("Back", 8, 6),
                ("Del", 46, 4),
            ],
            &[
                ("Tab", 9, 6),
                ("Q", 81, 4),
                ("W", 87, 4),
                ("E", 69, 4),
                ("R", 82, 4),
                ("T", 84, 4),
                ("Y", 89, 4),
                ("U", 85, 4),
                ("I", 73, 4),
                ("O", 79, 4),
                ("P", 80, 4),
                ("[", 219, 4),
                ("]", 221, 4),
                ("∖", 220, 8),
            ],
            &[
                ("Caps", 20, 7),
                ("A", 65, 4),
                ("S", 83, 4),
                ("D", 68, 4),
                ("F", 70, 4),
                ("G", 71, 4),
                ("H", 72, 4),
                ("J", 74, 4),
                ("K", 75, 4),
                ("L", 76, 4),
                (";", 186, 4),
                ("'", 222, 4),
                ("Enter", 13, 11),
            ],
            &[
                ("Shift", 160, 9),
                ("Z", 90, 4),
                ("X", 88, 4),
                ("C", 67, 4),
                ("V", 86, 4),
                ("B", 66, 4),
                ("N", 78, 4),
                ("M", 77, 4),
                (",", 188, 4),
                (".", 190, 4),
                ("/", 191, 4),
                ("Shift", 161, 9),
                ("↑", 38, 4),
            ],
            &[
                ("Ctrl", 17, 6),
                ("Win", 91, 5),
                ("Alt", 18, 5),
                ("Space", 32, 28),
                ("Alt", 165, 6),
                ("←", 37, 4),
                ("↓", 40, 4),
                ("→", 39, 4),
            ],
        ];
        for (row, keys) in rows.iter().enumerate() {
            let mut unit = 0;
            for &(name, vk, span) in *keys {
                let start = unit * 761 / 62;
                unit += span;
                self.button(
                    1000 + usize::from(vk),
                    name,
                    32 + start,
                    207 + row as i32 * 47,
                    unit * 761 / 62 - start - 5,
                    43,
                );
            }
        }
        self.button(PREVIEW, "Live preview: off", 32, 480, 172, 38);
        self.button(VOL_DOWN, "−", 412, 480, 38, 38);
        self.button(VOL_UP, "+", 750, 480, 38, 38);
        for (id, name, x, y) in [
            (RELEASE, "Release sounds", 32, 129),
            (WIDTH, "Stereo", 290, 129),
            (REPEAT, "Repeat", 548, 129),
            (UNIFORM, "Uniform sounds", 32, 238),
            (STARTUP, "Start at login", 290, 238),
            (RESET, "Reset defaults", 548, 238),
        ] {
            self.button(id, name, x, y, 240, 50);
        }
        self.button(RECONNECT, "Reconnect audio", 548, 339, 240, 38);
        let combo = self.control(
            "COMBOBOX",
            "Audio output",
            DEVICE,
            32,
            343,
            495,
            200,
            CBS_DROPDOWNLIST as u32 | WS_TABSTOP | WS_VSCROLL,
        );
        self.devices = audio::devices();
        // SAFETY: combo exists; Windows copies each nul-terminated item synchronously.
        unsafe {
            SendMessageW(
                combo,
                CB_ADDSTRING,
                0,
                wide("Default Windows output").as_ptr() as isize,
            );
            for name in &self.devices {
                SendMessageW(combo, CB_ADDSTRING, 0, wide(name).as_ptr() as isize);
            }
            let index = self
                .settings
                .device
                .as_ref()
                .and_then(|d| self.devices.iter().position(|n| n == d))
                .map_or(0, |i| i + 1);
            SendMessageW(combo, CB_SETCURSEL, index, 0);
        }
        self.control(
            "EDIT",
            &self.settings.exclusions.join(", "),
            EXCLUDE_EDIT,
            32,
            444,
            601,
            30,
            WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
        );
        self.button(SAVE_EXCLUSIONS, "Save", 647, 441, 141, 38);
        self.refresh();
        self.page(false);
        // SAFETY: showing the owned top-level window after constructing its controls.
        unsafe {
            ShowWindow(self.ui, SW_SHOW);
            SetForegroundWindow(self.ui);
        }
    }
    fn startup(&self, enabled: bool) -> Result<(), String> {
        // SAFETY: HKCU Run is a documented per-user location; buffers are valid and key is always closed.
        unsafe {
            let mut key: HKEY = null_mut();
            let status = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run").as_ptr(),
                0,
                null(),
                0,
                KEY_SET_VALUE,
                null(),
                &mut key,
                null_mut(),
            );
            if status != 0 {
                return Err(format!("startup registry error {status}"));
            }
            let result = if enabled {
                let exe = std::env::current_exe().map_err(|e| e.to_string())?;
                let command = wide(&format!("\"{}\" --background", exe.display()));
                RegSetValueExW(
                    key,
                    wide("Klavune").as_ptr(),
                    0,
                    REG_SZ,
                    command.as_ptr() as *const u8,
                    (command.len() * 2) as u32,
                )
            } else {
                let r = RegDeleteValueW(key, wide("Klavune").as_ptr());
                if r == ERROR_FILE_NOT_FOUND { 0 } else { r }
            };
            RegCloseKey(key);
            if result == 0 {
                Ok(())
            } else {
                Err(format!("startup registry error {result}"))
            }
        }
    }
    fn page(&mut self, advanced: bool) {
        self.advanced = advanced;
        // SAFETY: direct children are enumerated on their owning UI thread.
        unsafe {
            let mut child = GetWindow(self.ui, GW_CHILD);
            while !child.is_null() {
                let id = GetDlgCtrlID(child) as usize;
                let detail = matches!(
                    id,
                    RELEASE
                        | WIDTH
                        | REPEAT
                        | UNIFORM
                        | STARTUP
                        | RESET
                        | RECONNECT
                        | DEVICE
                        | EXCLUDE_EDIT
                        | SAVE_EXCLUSIONS
                );
                ShowWindow(
                    child,
                    if matches!(id, MUTE | PAGE) || advanced == detail {
                        SW_SHOWNA
                    } else {
                        SW_HIDE
                    },
                );
                child = GetWindow(child, GW_HWNDNEXT);
            }
            SetWindowTextW(
                GetDlgItem(self.ui, PAGE as i32),
                wide(if advanced { "Keyboard" } else { "Settings" }).as_ptr(),
            );
        }
        self.refresh();
    }
    fn profile_count(&self) -> usize {
        if self.settings.profile == 4 || self.path.with_file_name("custom.ktb").is_file() {
            5
        } else {
            4
        }
    }
    fn switch_profile(&mut self, profile: usize) {
        if self.audio.is_none() {
            self.settings.profile = profile;
            return;
        }
        if let Err(e) = self.controls.change_bank(profile) {
            self.status = e;
            return;
        }
        self.settings.profile = profile;
        self.held.clear();
        self.down.fill(false);
        self.controls.epoch.fetch_add(1, Ordering::AcqRel);
        // SAFETY: one-shot cleanup runs on the UI thread after the audio handoff.
        unsafe {
            SetTimer(self.root, 881, 250, None);
        }
    }
    fn command(&mut self, id: usize, notification: u16) {
        match id {
            PAGE => {
                self.page(!self.advanced);
                return;
            }
            MUTE => {
                self.toggle();
                return;
            }
            PREVIEW => {
                self.preview = !self.preview;
                self.down.fill(false);
            }
            100..=110 => {
                self.switch_profile(id - 100);
                self.persist();
                self.refresh();
                self.emit(0x20, false);
                return;
            }
            1000..=1255 => {
                self.emit((id - 1000) as u16, false);
                // SAFETY: each key has a distinct one-shot release timer on our root.
                unsafe {
                    SetTimer(self.root, id, 85, None);
                }
                return;
            }
            VOL_DOWN => self.settings.volume = (self.settings.volume - 0.05).max(0.0),
            VOL_UP => self.settings.volume = (self.settings.volume + 0.05).min(1.0),
            RELEASE => {
                self.settings.release_volume = if self.settings.release_volume > 0.0 {
                    0.0
                } else {
                    0.45
                }
            }
            WIDTH => self.settings.stereo = if self.settings.stereo > 0.0 { 0.0 } else { 0.3 },
            UNIFORM => self.settings.uniform = !self.settings.uniform,
            REPEAT => self.settings.repeat = !self.settings.repeat,
            STARTUP if cfg!(feature = "store") => {
                // SAFETY: both strings and the owner remain valid during the dialog.
                unsafe {
                    MessageBoxW(self.ui,wide("Klavune uses keyboard events across apps to play sounds locally. It keeps no typing history. Pause before typing passwords. Exit from the tray to stop background processing.").as_ptr(),wide("Keyboard privacy").as_ptr(),MB_OK);
                }
                return;
            }
            STARTUP => {
                let next = !self.settings.startup;
                match self.startup(next) {
                    Ok(()) => self.settings.startup = next,
                    Err(e) => self.status = e,
                }
            }
            RECONNECT => {
                self.restart_audio();
            }
            RESET => {
                if let Err(e) = if cfg!(feature = "store") {
                    Ok(())
                } else {
                    self.startup(false)
                } {
                    self.status = e;
                } else {
                    self.cancel_timer();
                    self.settings = Settings::default();
                    self.foreground = null_mut();
                    // SAFETY: these controls are owned by the current settings window.
                    unsafe {
                        SetWindowTextW(GetDlgItem(self.ui, EXCLUDE_EDIT as i32), wide("").as_ptr());
                        SendMessageW(GetDlgItem(self.ui, DEVICE as i32), CB_SETCURSEL, 0, 0);
                    }
                    self.restart_audio();
                }
            }
            SAVE_EXCLUSIONS => {
                let mut text = [0u16; 8192];
                // SAFETY: buffer size is supplied in UTF-16 units and the child belongs to this UI.
                let len = unsafe {
                    GetWindowTextW(
                        GetDlgItem(self.ui, EXCLUDE_EDIT as i32),
                        text.as_mut_ptr(),
                        text.len() as i32,
                    )
                };
                let list = String::from_utf16_lossy(&text[..len as usize])
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_ascii_lowercase)
                    .collect();
                let mut next = self.settings.clone();
                next.exclusions = list;
                if let Err(e) = next.validate() {
                    self.status = e.into();
                    self.refresh();
                    return;
                }
                self.settings = next;
                self.foreground = null_mut();
                self.status = "Application exclusions saved".into();
            }
            DEVICE if notification == CBN_SELCHANGE as u16 => {
                // SAFETY: querying selection of a live combo box.
                let index =
                    unsafe { SendMessageW(GetDlgItem(self.ui, DEVICE as i32), CB_GETCURSEL, 0, 0) };
                self.settings.device = if index > 0 {
                    self.devices.get(index as usize - 1).cloned()
                } else {
                    None
                };
                self.restart_audio();
            }
            200 => {
                self.toggle();
                return;
            }
            201 => {
                self.open_ui();
                return;
            }
            202 => {
                // SAFETY: async exit message targets our live background window.
                unsafe {
                    PostMessageW(self.root, WM_CLOSE, 0, 0);
                }
                return;
            }
            32 => {
                self.menu(true);
                return;
            }
            33 => {
                // SAFETY: the owner and both wide strings live through this synchronous dialog.
                unsafe {
                    MessageBoxW(self.ui,wide("CC0 1.0 • Freesound.org\nhandygaber — Cherry Red #499773\ngrcekh — Topre #546165, WhiteFox #546166 and #546167\n\nBlack ABS / PBT, Blue, Brown and Panda are Klavune models made with edited CC0 recordings, not samples of those switches. No endorsement.\ncreativecommons.org/publicdomain/zero/1.0/").as_ptr(),wide("Audio Credits and Licenses").as_ptr(),MB_OK);
                }
                return;
            }
            210..=220 => {
                self.command(id - 110, 0);
                return;
            }
            420 | 421 => {
                self.settings.enabled = false;
                self.controls.update(&self.settings);
                self.held.clear();
                // SAFETY: one-shot application-owned mute timer; WM_TIMER removes it.
                unsafe {
                    SetTimer(
                        self.root,
                        880,
                        if id == 420 { 900000 } else { 3600000 },
                        None,
                    );
                }
                self.tray(false);
            }
            _ => return,
        }
        self.controls.update(&self.settings);
        self.persist();
        self.refresh();
    }
    fn input(&mut self, lparam: LPARAM) {
        // SAFETY: RAWINPUT is aligned, fully zero-initialized, large enough for keyboard packets;
        // GetRawInputData receives its actual capacity and union is read only after dwType check.
        unsafe {
            let mut raw: RAWINPUT = std::mem::zeroed();
            let mut bytes = size_of::<RAWINPUT>() as u32;
            let result = GetRawInputData(
                lparam as HRAWINPUT,
                RID_INPUT,
                &mut raw as *mut _ as *mut c_void,
                &mut bytes,
                size_of::<RAWINPUTHEADER>() as u32,
            );
            if result == u32::MAX
                || result < (size_of::<RAWINPUTHEADER>() + size_of::<RAWKEYBOARD>()) as u32
                || raw.header.dwType != RIM_TYPEKEYBOARD
            {
                return;
            }
            if !self.settings.enabled {
                return;
            }
            let mut k = raw.data.keyboard;
            if k.VKey == 17 && k.Flags & 2 != 0 {
                k.VKey = 163;
            } else if k.VKey == 16 {
                k.VKey = if k.MakeCode == 54 { 161 } else { 160 };
            } else if k.VKey == 18 && k.Flags & 2 != 0 {
                k.VKey = 165;
            }
            if k.VKey >= 255 || k.MakeCode == 255 {
                return;
            }
            let up = k.Flags & RI_KEY_BREAK as u16 != 0;
            let physical = (k.MakeCode & 0xff) | ((k.Flags & 6) << 7);
            let fg = GetForegroundWindow();
            if fg.is_null() {
                return;
            }
            if fg != self.foreground {
                self.foreground = fg;
                self.excluded = false;
                if !self.settings.exclusions.is_empty() {
                    self.excluded = foreground_name(fg).is_none_or(|name| {
                        self.settings
                            .exclusions
                            .iter()
                            .any(|x| x.eq_ignore_ascii_case(&name))
                    });
                }
                self.held.clear();
                self.down.fill(false);
            }
            let paired = self.held.event(
                raw.header.hDevice as usize,
                physical,
                up,
                self.settings.profile,
                self.settings.repeat,
            );
            if !self.ui.is_null() && self.preview && fg == self.ui {
                self.down[k.VKey as usize] = !up;
                InvalidateRect(self.ui, null(), 0);
                let child = GetDlgItem(self.ui, 1000 + i32::from(k.VKey));
                if !child.is_null() {
                    InvalidateRect(child, null(), 0);
                }
            }
            if !self.excluded && paired == Some(self.settings.profile) {
                self.emit(k.VKey, up);
            }
        }
    }
    fn menu(&mut self, switches: bool) {
        // SAFETY: popup menu is owned here and destroyed after synchronous selection.
        unsafe {
            let menu = CreatePopupMenu();
            if !switches {
                AppendMenuW(
                    menu,
                    MF_STRING,
                    200,
                    wide(if self.settings.enabled {
                        "Pause sounds"
                    } else {
                        "Resume sounds"
                    })
                    .as_ptr(),
                );
            }
            for (i, name) in PROFILES.iter().enumerate() {
                if i == 4 && self.profile_count() == 4 {
                    continue;
                }
                AppendMenuW(
                    menu,
                    MF_STRING
                        | if i == self.settings.profile {
                            MF_CHECKED
                        } else {
                            0
                        },
                    210 + i,
                    wide(name).as_ptr(),
                );
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(
                menu,
                MF_STRING,
                33,
                wide("Audio Credits and Licenses").as_ptr(),
            );
            if !switches {
                AppendMenuW(menu, MF_STRING, 420, wide("Mute for 15 minutes").as_ptr());
                AppendMenuW(menu, MF_STRING, 421, wide("Mute for one hour").as_ptr());
                AppendMenuW(menu, MF_STRING, 201, wide("Open settings").as_ptr());
                AppendMenuW(menu, MF_STRING, 202, wide("Exit Klavune").as_ptr());
            }
            let mut point = POINT { x: 0, y: 0 };
            GetCursorPos(&mut point);
            let owner = if switches { self.ui } else { self.root };
            SetForegroundWindow(owner);
            let id = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                point.x,
                point.y,
                0,
                owner,
                null(),
            );
            DestroyMenu(menu);
            if id > 0 {
                self.command(id as usize, 0);
            }
            PostMessageW(self.root, WM_NULL, 0, 0);
        }
    }
}

fn foreground_name(hwnd: HWND) -> Option<String> {
    // SAFETY: process is opened with query-only rights and always closed; fixed path buffer is bounded.
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buf = [0u16; 2048];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(process);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().map(str::to_owned)
    }
}
fn label(dc: HDC, font: HFONT, text: &str, rect: RECT, tint: u32, flags: u32) {
    // SAFETY: dc is valid for painting, font remains live; Windows reads the UTF-16 buffer synchronously.
    unsafe {
        let old = SelectObject(dc, font);
        SetTextColor(dc, tint);
        SetBkMode(dc, TRANSPARENT as i32);
        let mut r = rect;
        let value = wide(text);
        DrawTextW(
            dc,
            value.as_ptr(),
            (value.len() - 1) as i32,
            &mut r,
            flags | DT_NOPREFIX,
        );
        SelectObject(dc, old);
    }
}
fn deck() -> u32 {
    color(51, 56, 59)
}
fn palette(i: usize) -> u32 {
    [
        accent(),
        color(223, 176, 131),
        color(149, 210, 228),
        color(186, 174, 230),
        color(230, 181, 181),
    ][i % 5]
}
fn rounded(dc: HDC, r: RECT, radius: i32, tint: u32) {
    // SAFETY: brush and pen are restored before the temporary brush is deleted.
    unsafe {
        let b = CreateSolidBrush(tint);
        let old = SelectObject(dc, b);
        let pen = SelectObject(dc, GetStockObject(NULL_PEN));
        RoundRect(dc, r.left, r.top, r.right, r.bottom, radius, radius);
        SelectObject(dc, pen);
        SelectObject(dc, old);
        DeleteObject(b);
    }
}
fn paint(app: &App, hwnd: HWND) {
    // SAFETY: BeginPaint/EndPaint pair for the WM_PAINT target; all temporary GDI objects are restored/deleted.
    unsafe {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        FillRect(dc, &ps.rcPaint, app.brush);
        let s = |n: i32| (n as f32 * app.scale).round() as i32;
        let r = |x, y, w, h| RECT {
            left: s(x),
            top: s(y),
            right: s(x + w),
            bottom: s(y + h),
        };
        let tone = palette(app.settings.profile);
        let muted = color(167, 175, 175);
        let text = |t: &str, x, y, w, c| {
            label(
                dc,
                app.font,
                t,
                r(x, y, w, 26),
                c,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            )
        };
        DrawIconEx(
            dc,
            s(32),
            s(26),
            app.icon,
            s(33),
            s(33),
            0,
            null_mut(),
            DI_NORMAL,
        );
        label(
            dc,
            app.heading,
            "Klavune",
            r(77, 20, 280, 44),
            ink(),
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        text("Ctrl + Alt + M", 401, 30, 115, muted);
        if app.advanced {
            text("Sound and playback", 32, 93, 600, tone);
            text(
                if cfg!(feature = "store") {
                    "Privacy and preferences"
                } else {
                    "Privacy and startup"
                },
                32,
                202,
                600,
                tone,
            );
            text("Audio output", 32, 308, 600, tone);
            text(
                "Mute in these apps   ·   Separate names with commas, e.g. Code.exe, notepad.exe",
                32,
                405,
                760,
                tone,
            );
            text(
                "Uniform sounds hide differences between keys. Pause before typing sensitive details.",
                32,
                491,
                756,
                muted,
            );
        } else {
            text(
                [
                    "Creamy  /  Soft, rounded landings",
                    "Thock  /  Deep, full-bodied impacts",
                    "Clack  /  Crisp, bright returns",
                    "Silent  /  Low, cushioned taps",
                    "Custom  /  Your own sound bank",
                    "MX Black ABS  /  Linear model",
                    "MX Black PBT  /  Linear model",
                    "MX Blue  /  Clicky model",
                    "MX Brown  /  Tactile model",
                    "Holy Panda  /  Tactile model",
                    "WhiteFox  /  Hako Violet",
                ][app.settings.profile],
                32,
                150,
                520,
                tone,
            );
            text("Click a key to listen", 652, 150, 140, muted);
            rounded(dc, r(19, 194, 782, 266), s(20), color(8, 9, 10));
            rounded(dc, r(19, 193, 782, 259), s(20), color(96, 102, 104));
            rounded(dc, r(19, 194, 782, 258), s(20), deck());
            text(
                &format!("Volume   {}%", (app.settings.volume * 100.).round() as i32),
                293,
                486,
                120,
                ink(),
            );
            let pos = (260. * app.settings.volume) as i32;
            rounded(dc, r(470, 497, 260, 4), s(4), color(62, 68, 70));
            rounded(dc, r(470, 497, pos, 4), s(4), tone);
            rounded(dc, r(462 + pos, 491, 16, 16), s(16), tone);
        }
        let ready = app.status.starts_with("Local audio ready");
        text(
            if ready {
                "Runs offline   ·   Close to tray"
            } else {
                &app.status
            },
            32,
            532,
            756,
            if ready { muted } else { tone },
        );
        EndPaint(hwnd, &ps);
    }
}
fn draw_button(app: &App, info: &DRAWITEMSTRUCT) {
    // SAFETY: DRAWITEMSTRUCT and its DC are valid only for this synchronous WM_DRAWITEM.
    unsafe {
        let id = info.CtlID as usize;
        let pressed = info.itemState & ODS_SELECTED != 0
            || ((1000..1256).contains(&id) && app.preview && app.down[id - 1000]);
        let active = (id == 32 && app.settings.profile >= 4)
            || ((100..105).contains(&id) && id - 100 == app.settings.profile)
            || (id == MUTE && app.settings.enabled);
        let key = id >= 1000;
        let tone = palette(app.settings.profile);
        let dc = info.hDC;
        let mut tile = info.rcItem;
        let s = |x: f32| (x * app.scale).round() as i32;
        let light = matches!(id,1048..=1057|1065..=1090|1186..=1222);
        let tinted = matches!(id, 1032 | 1027 | 1013) || pressed;
        let face = if key {
            if tinted {
                tone
            } else if light {
                color(232, 231, 221)
            } else {
                color(78, 86, 92)
            }
        } else if active {
            tone
        } else if pressed {
            color(66, 73, 73)
        } else {
            surface()
        };
        let radius = if key { s(8.) } else { s(20.) };
        if key {
            let base = CreateSolidBrush(deck());
            FillRect(dc, &tile, base);
            DeleteObject(base);
            rounded(dc, tile, radius, color(19, 22, 24));
            tile.bottom -= s(2.);
            if pressed {
                tile.top += s(4.);
            }
            rounded(
                dc,
                tile,
                radius,
                if light || tinted {
                    color(136, 139, 130)
                } else {
                    color(35, 40, 44)
                },
            );
            tile.bottom -= if pressed { 1 } else { s(5.) };
            rounded(
                dc,
                tile,
                radius,
                if light || tinted {
                    color(251, 251, 241)
                } else {
                    color(111, 120, 125)
                },
            );
            tile.top += s(1.);
            InflateRect(&mut tile, -s(1.), 0);
        } else {
            FillRect(dc, &tile, app.brush);
            if (100..105).contains(&id) && !active {
                let mut dot = tile;
                dot.left += s(15.);
                dot.right = dot.left + s(10.);
                dot.top += s(19.);
                dot.bottom = dot.top + s(10.);
                rounded(dc, tile, radius, face);
                rounded(dc, dot, s(10.), palette(id - 100));
            }
        }
        if key || !(100..105).contains(&id) || active {
            rounded(dc, tile, radius, face);
        }
        let mut text = [0u16; 128];
        let len = GetWindowTextW(info.hwndItem, text.as_mut_ptr(), 128);
        let text = String::from_utf16_lossy(&text[..len as usize]);
        let mut rect = tile;
        if pressed {
            rect.top += 2;
        }
        label(
            info.hDC,
            app.font,
            &text,
            rect,
            if face == tone || (key && light) {
                background()
            } else if active {
                tone
            } else {
                ink()
            },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        if !key && info.itemState & (ODS_FOCUS | ODS_NOFOCUSRECT) == ODS_FOCUS {
            let mut focus = info.rcItem;
            InflateRect(&mut focus, -4, -4);
            DrawFocusRect(info.hDC, &focus);
        }
    }
}

/// # Safety
/// Called by User32 with a live window and message-specific pointer lifetimes.
unsafe extern "system" fn wndproc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == WM_PAINT {
        with_app(|a| {
            if a.ui == hwnd {
                paint(a, hwnd);
            }
        });
    }
    if message == WM_DRAWITEM && l != 0 {
        // SAFETY: User32 supplies a valid DRAWITEMSTRUCT for the duration of this message.
        let info = unsafe { &*(l as *const DRAWITEMSTRUCT) };
        with_app(|a| draw_button(a, info));
        return 1;
    }
    let mut handled = false;
    with_app(|a| {
        if a.taskbar != 0 && message == a.taskbar {
            a.tray(true);
            handled = true;
            return;
        }
        match message {
            WM_LBUTTONDOWN | WM_MOUSEMOVE if hwnd == a.ui && !a.advanced => {
                let x = (l as i16) as f32 / a.scale;
                let y = ((l >> 16) as i16) as f32 / a.scale;
                // SAFETY: capture belongs to this UI only during a slider drag.
                unsafe {
                    if message == WM_LBUTTONDOWN
                        && (460.0..740.0).contains(&x)
                        && (480.0..520.0).contains(&y)
                    {
                        SetCapture(hwnd);
                    }
                    if GetCapture() == hwnd {
                        a.settings.volume = ((x - 470.) / 260.).clamp(0., 1.);
                        a.controls.update(&a.settings);
                        InvalidateRect(hwnd, null(), 0);
                        handled = true;
                    }
                }
            }
            WM_LBUTTONUP if hwnd == a.ui => {
                // SAFETY: release only capture from the volume track.
                unsafe {
                    if GetCapture() == hwnd {
                        ReleaseCapture();
                        a.persist();
                        handled = true;
                    }
                }
            }
            WM_INPUT => a.input(l),
            WM_INPUT_DEVICE_CHANGE => {
                a.held.clear();
                a.down.fill(false);
            }
            WM_TIMER if (1000..=1255).contains(&w) => {
                // SAFETY: cancel the preview timer before playing the return.
                unsafe {
                    KillTimer(a.root, w);
                }
                a.emit((w - 1000) as u16, true);
                handled = true;
            }
            WM_TIMER if w == 881 => {
                // SAFETY: timer was set by our profile control.
                unsafe {
                    KillTimer(a.root, 881);
                }
                a.controls.reclaim();
                handled = true;
            }
            WM_COMMAND if matches!(w & 0xffff, DEVICE | RECONNECT | RESET) => {
                // SAFETY: post only integer IDs, so COM initialization runs after SendMessage.
                unsafe {
                    PostMessageW(a.root, WM_APP + 5, w, 0);
                }
                handled = true;
            }
            WM_COMMAND | 0x8005 => {
                a.command(w & 0xffff, ((w >> 16) & 0xffff) as u16);
                handled = true;
            }
            WM_HOTKEY => {
                a.toggle();
                handled = true;
            }
            TRAY => {
                if l as u32 == WM_RBUTTONUP {
                    a.menu(false);
                } else if l as u32 == WM_LBUTTONUP {
                    a.open_ui();
                }
                handled = true;
            }
            SHOW => {
                a.open_ui();
                handled = true;
            }
            EXIT => {
                // SAFETY: request close on our root via asynchronous message.
                unsafe {
                    PostMessageW(a.root, WM_CLOSE, 0, 0);
                }
                handled = true;
            }
            AUDIO_ERROR => {
                a.cancel_timer();
                a.settings.enabled = false;
                a.controls.update(&a.settings);
                a.status =
                    "Audio disconnected. Choose your output, reconnect audio, then resume.".into();
                a.tray(false);
                a.refresh();
                handled = true;
            }
            WM_POWERBROADCAST if w == 7 => {
                a.cancel_timer();
                a.settings.enabled = false;
                a.restart_audio();
                a.status = "Resumed from sleep. Check your output, then resume sounds.".into();
                a.refresh();
            }
            WM_DPICHANGED if hwnd == a.ui => {
                // SAFETY: destroy the old settings window; recreated on demand with current monitor DPI.
                unsafe {
                    DestroyWindow(a.ui);
                }
                a.ui = null_mut();
                a.open_ui();
                handled = true;
            }
            WM_TIMER if w == 880 => {
                // SAFETY: cancelling the application's own one-shot timer.
                unsafe {
                    KillTimer(a.root, 880);
                }
                a.settings.enabled = true;
                a.controls.update(&a.settings);
                a.persist();
                a.tray(false);
                a.refresh();
                handled = true;
            }
            WM_TIMER if w == 990 => {
                let report = serde_json::json!({"callbacks":a.controls.callbacks.load(Ordering::Relaxed),"maximum_callback_ns":a.controls.max_callback_ns.load(Ordering::Relaxed),"queue_drops":a.controls.dropped.load(Ordering::Relaxed),"sample_rate":a.audio.as_ref().map(|a|a.rate),"channels":a.audio.as_ref().map(|a|a.channels)});
                let _ = std::fs::create_dir_all("benchmarks");
                let _ = std::fs::write("benchmarks/smoke.json", report.to_string());
                // SAFETY: test timer exits only this app instance.
                unsafe {
                    PostMessageW(a.root, WM_CLOSE, 0, 0);
                }
                handled = true;
            }
            WM_TIMER if w == 991 => {
                a.emit(0x20, false);
                a.emit(0x20, true);
                handled = true;
            }
            WM_SIZE if w == SIZE_MINIMIZED as usize && hwnd == a.ui => {
                // SAFETY: schedule closure of our settings window.
                unsafe {
                    PostMessageW(hwnd, WM_CLOSE, 0, 0);
                }
                handled = true;
            }
            WM_CLOSE => {
                if hwnd == a.ui {
                    a.preview = false;
                    a.down.fill(false);
                    // SAFETY: destroying settings destroys its children and releases their resources.
                    unsafe {
                        DestroyWindow(a.ui);
                    }
                    a.ui = null_mut();
                } else {
                    if !a.smoke {
                        a.persist();
                    }
                    // SAFETY: root shutdown unregisters input/hotkey and removes the tray icon before destruction.
                    unsafe {
                        let device = RAWINPUTDEVICE {
                            usUsagePage: 1,
                            usUsage: 6,
                            dwFlags: RIDEV_REMOVE,
                            hwndTarget: null_mut(),
                        };
                        RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32);
                        UnregisterHotKey(a.root, 1);
                        let mut n: NOTIFYICONDATAW = std::mem::zeroed();
                        n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
                        n.hWnd = a.root;
                        n.uID = 1;
                        Shell_NotifyIconW(NIM_DELETE, &n);
                        DestroyWindow(a.root);
                        PostQuitMessage(0);
                    }
                }
                handled = true;
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORSTATIC => {
                handled = true;
            }
            _ => {}
        }
    });
    if matches!(
        message,
        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORSTATIC
    ) {
        let mut brush = 0;
        with_app(|a| {
            // SAFETY: wParam is the control's drawing DC for color messages.
            unsafe {
                SetTextColor(w as HDC, ink());
                SetBkColor(w as HDC, background());
            }
            brush = a.brush as isize;
        });
        return brush;
    }
    if handled {
        return 0;
    }
    // SAFETY: all unhandled input is forwarded; this app never suppresses normal keyboard input.
    unsafe { DefWindowProcW(hwnd, message, w, l) }
}

pub fn audio_failed(root: isize) {
    // SAFETY: asynchronous notification contains no borrowed data. Stale/destroyed HWND simply fails.
    unsafe {
        PostMessageW(root as HWND, AUDIO_ERROR, 0, 0);
    }
}
pub fn config_dir() -> PathBuf {
    std::env::var_os("KEYTONE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()))
                .join("Klavune")
        })
}
pub fn run() {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--benchmark") {
        if let Some(path) = args.get(2)
            && let Ok(data) = audio::benchmark()
        {
            let _ = std::fs::write(path, data);
        }
        return;
    }
    let smoke = args.iter().any(|a| a == "--smoke");
    // SAFETY: top-level process initialization; all handles are checked before use and closed at shutdown.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if args.iter().any(|a| a == "--quit") {
            let root = FindWindowW(
                wide("KlavuneWindow").as_ptr(),
                wide("KlavuneBackground").as_ptr(),
            );
            if !root.is_null() {
                PostMessageW(root, EXIT, 0, 0);
            }
            return;
        }
        let mutex = CreateMutexW(null(), 0, wide("Local\\KlavuneDesktop-0.1").as_ptr());
        if mutex.is_null() {
            MessageBoxW(
                null_mut(),
                wide("Could not create the application instance lock.").as_ptr(),
                wide("Klavune").as_ptr(),
                MB_OK | MB_ICONERROR,
            );
            return;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let root = FindWindowW(
                wide("KlavuneWindow").as_ptr(),
                wide("KlavuneBackground").as_ptr(),
            );
            if !root.is_null() {
                PostMessageW(root, SHOW, 0, 0);
            }
            CloseHandle(mutex);
            return;
        }
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = instance;
        let class = wide("KlavuneWindow");
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hIcon = LoadIconW(instance, std::ptr::without_provenance::<u16>(1));
        RegisterClassW(&wc);
        let root = CreateWindowExW(
            0,
            class.as_ptr(),
            wide("KlavuneBackground").as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if root.is_null() {
            CloseHandle(mutex);
            return;
        }
        let path = config_dir().join("settings.json");
        let mut status = String::new();
        let settings = if smoke {
            Settings::default()
        } else {
            match std::fs::read(&path) {
                Ok(bytes) => {
                    let parsed = if bytes.len() <= 65536 {
                        serde_json::from_slice::<Settings>(&bytes)
                            .ok()
                            .filter(|s| s.validate().is_ok())
                    } else {
                        None
                    };
                    parsed.unwrap_or_else(|| {
                        let backup = path.with_extension("invalid.json");
                        if !backup.exists() {
                            let _ = std::fs::copy(&path, backup);
                        }
                        status = "Invalid settings backed up. Defaults loaded with sounds paused."
                            .into();
                        Settings {
                            enabled: false,
                            ..Settings::default()
                        }
                    })
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Settings::default(),
                Err(_) => {
                    status = "Could not read settings. Sounds are paused.".into();
                    Settings {
                        enabled: false,
                        ..Settings::default()
                    }
                }
            }
        };
        let controls = Arc::new(Controls::new(&settings));
        let taskbar = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        let icon = LoadIconW(instance, std::ptr::without_provenance::<u16>(1));
        let muted_icon = LoadIconW(null_mut(), IDI_WARNING);
        let app = App {
            root,
            ui: null_mut(),
            settings,
            path,
            audio: None,
            queue: Arc::new(ArrayQueue::new(256)),
            controls,
            held: HeldKeys::default(),
            advanced: false,
            preview: false,
            down: [false; 256],
            foreground: null_mut(),
            excluded: false,
            devices: Vec::new(),
            status: String::new(),
            brush: CreateSolidBrush(background()),
            font: null_mut(),
            heading: null_mut(),
            scale: 1.0,
            taskbar,
            icon,
            muted_icon,
            smoke,
        };
        APP.with(|a| *a.borrow_mut() = Some(app));
        let device = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 6,
            dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
            hwndTarget: root,
        };
        let input_ok =
            smoke || RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0;
        let hotkey_ok = smoke
            || RegisterHotKey(
                root,
                1,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                u32::from(b'M'),
            ) != 0;
        with_app(|a| {
            a.restart_audio();
            if !input_ok {
                a.cancel_timer();
                a.settings.enabled = false;
                a.controls.update(&a.settings);
                a.status = "Raw Input registration failed. Restart Klavune.".into();
            } else if !hotkey_ok {
                a.status="Mute shortcut unavailable; another app owns Ctrl+Alt+M. Use the tray to pause.".into();
            }
            if !status.is_empty() {
                a.status = status;
            }
            a.tray(true);
            if !args.iter().any(|v| v == "--background") && !smoke {
                a.open_ui();
            }
        });
        if smoke {
            SetTimer(root, 990, 8000, None);
            if args.iter().any(|a| a == "--active") {
                SetTimer(root, 991, 50, None);
            }
            if args.iter().any(|a| a == "--ui") {
                with_app(|a| a.open_ui());
            }
        }
        let mut msg: MSG = std::mem::zeroed();
        loop {
            let result = GetMessageW(&mut msg, null_mut(), 0, 0);
            if result <= 0 {
                break;
            }
            let mut ui = null_mut();
            with_app(|a| ui = a.ui);
            if ui.is_null() || IsDialogMessageW(ui, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        APP.with(|a| {
            a.borrow_mut().take();
        });
        CloseHandle(mutex);
    }
}
