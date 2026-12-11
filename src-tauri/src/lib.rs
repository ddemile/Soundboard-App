// use std::ffi::c_void;

use std::{collections::HashMap, sync::{Mutex, OnceLock, mpsc}, thread, time::Duration};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source, source::LimitSettings};
use sounboard_overlay::{Overlay, SoundEntry};
use stream_download::{Settings, StreamDownload, storage::temp::TempStorageProvider};
use tauri::{
    AppHandle, Emitter, Manager, State, WindowEvent, Wry, image::Image, menu::{MenuBuilder, MenuItem, MenuItemBuilder}, tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent}
};
use tauri_plugin_autostart::MacosLauncher;
use tokio::time::sleep;

mod utils;

macro_rules! f_string {
    ($($tokens:tt)*) => {
        format!($($tokens)*)
    };
}

#[tauri::command]
fn store_focused_window() {
    utils::focus::store_last_focused_window();
}

#[tauri::command]
fn restore_focused_window() {
    utils::focus::refocus_last_window();
}

#[tauri::command]
fn show_overlay(state: State<'_, Mutex<AppStorage>>, app: AppHandle) {
    let mut overlay = Overlay::new(state.lock().unwrap().overlay_sounds.clone());

    overlay.on_sound_played(move |sound: SoundEntry| {
        app.emit("play_sound", sound.id).expect("Failed to play sound");
    });

    overlay.open();
}

#[tauri::command]
fn set_overlay_sounds(sounds: Vec<SoundEntry>, state: State<'_, Mutex<AppStorage>>) {
    let mut storage = state.lock().unwrap();

    storage.overlay_sounds = sounds;
}

#[tauri::command]
async fn play_sound(key: String, sound_url: String, volume: f32, app: AppHandle) -> Result<(), String> {
    let state = app.state::<Mutex<AppStorage>>();
    let mut storage = state.lock().unwrap();

    storage.player.play(sound_url, key.clone()).map_err(|e| {
        println!("[Playback error] {}", e);
        "Failed to play sound"
    })?;
    storage.player.set_volume(key, volume);

    Ok(())
}

#[tauri::command]
fn set_sound_volume(key: String, volume: f32, state: State<'_, Mutex<AppStorage>>) {
    let mut storage = state.lock().unwrap();

    storage.player.set_volume(key, volume);
}

#[tauri::command]
fn stop_sound(key: String, state: State<'_, Mutex<AppStorage>>) {
    let mut storage = state.lock().unwrap();

    storage.player.stop(key);
}

#[tauri::command]
fn stop_all_sounds(state: State<'_, Mutex<AppStorage>>) {
    let mut storage = state.lock().unwrap();

    storage.player.stop_all();
}

#[tauri::command]
fn set_category_volume(category: String, volume: f32, state: State<'_, Mutex<AppStorage>>) {
    let mut storage = state.lock().unwrap();

    storage.player.set_category_volume(category, volume);
}

#[cfg(windows)]
fn disable_animations(window: &tauri::WebviewWindow) {
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            use windows::{core::BOOL, Win32::{Foundation::HWND, Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED}}};

            let value: BOOL = BOOL(1); // 1 = true

            let pv_attribute = &value as *const _ as *const _;
            let cb_attribute = std::mem::size_of_val(&value) as u32;
            
            DwmSetWindowAttribute(HWND(hwnd.0 as _), DWMWA_TRANSITIONS_FORCEDISABLED, pv_attribute, cb_attribute).unwrap();
        }
    }
}

struct AppStorage {
    overlay_sounds: Vec<SoundEntry>,
    player: SoundboardPlayer
}

struct PlayerGroup {
    pub players: Vec<Player>,
    pub volume: f32
}

struct SoundboardPlayer {
    sink: MixerDeviceSink,
    player_groups: HashMap<String, PlayerGroup>,
    category_volumes: HashMap<String, f32>
}

impl SoundboardPlayer  {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let sink = DeviceSinkBuilder::open_default_sink()?;

        Ok(Self {
            sink,
            player_groups: HashMap::new(),
            category_volumes: HashMap::new()
        })
    }

    pub fn play(&mut self, sound_url: impl ToString, key: impl ToString) -> Result<(), Box<dyn std::error::Error>> {
        let (tx, rx) = mpsc::sync_channel(1);
        
        let sound_url = sound_url.to_string();

        // Dedicated HTTP streaming thread.
        thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .unwrap();

            let result = runtime.block_on(async {
                let url = sound_url
                    .parse()
                    .unwrap();

                StreamDownload::new_http(
                    url,
                    TempStorageProvider::default(),
                    Settings::default(),
                )
                .await
            });

            match result {
                Ok(reader) => {
                    tx.send(Ok(reader)).unwrap();

                    // Keep the Tokio runtime alive while downloading.
                    runtime.block_on(std::future::pending::<()>());
                }
                Err(error) => {
                    let _ = tx.send(Err(error.to_string()));
                }
            }
        });

        // Wait until the HTTP stream is initialized.
        let reader = rx.recv()??;

        let decoder = Decoder::builder()
            .with_data(reader)
            .with_hint("ogg")
            .build()?;

        let settings = LimitSettings::default()
            .with_threshold(-16.0)
            .with_knee_width(2.0)
            .with_attack(Duration::from_millis(3))
            .with_release(Duration::from_millis(50));

        let group = self.player_groups.entry(key.to_string()).or_insert_with(|| {
            PlayerGroup {
                players: vec![],
                volume: 1.0
            }
        });

        let player = Player::connect_new(self.sink.mixer());
        player.append(decoder.limit(settings));

        group.players.push(player);

        Ok(())
    }

    pub fn stop(&mut self, key: impl ToString) {
        self.player_groups.remove(&key.to_string());
    }

    pub fn set_volume(&mut self, key: impl ToString, volume: f32) {
        let Some(group) = self.player_groups.get_mut(&key.to_string()) else {
            return;
        };

        group.volume = volume;

        let key = key.to_string();

        let category = key.split("-").next().unwrap();

        for player in group.players.iter() {
            player.set_volume((volume * self.category_volumes.get(category).unwrap_or(&1.0)).clamp(0., 2.))
        }
    }

    pub fn stop_all(&mut self) {
        self.player_groups.clear();
    }

    pub fn set_category_volume(&mut self, category: String, volume: f32) {
        self.category_volumes.insert(category.clone(), volume);
        
        for (key, group) in self.player_groups.iter() {
            if key.starts_with(&category) {
                for player in group.players.iter() {
                    player.set_volume((group.volume * volume).clamp(0., 2.));
                }
            }
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    static TOGGLE_WINDOW: OnceLock<MenuItem<Wry>> = OnceLock::new();

    #[cfg(target_os = "linux")]
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            println!("a new app instance was opened with {argv:?} and the deep link event was already triggered");

            let subcommand = argv.get(1);

            if subcommand == Some(&"overlay".to_string()) {
                let mut overlay = Overlay::new(app.state::<Mutex<AppStorage>>().lock().unwrap().overlay_sounds.clone());

                let app = app.clone();

                overlay.on_sound_played(move |sound| {
                    app.emit("play_sound", sound.id).expect("Failed to play sound");
                });

                println!("Opening overlay");

                overlay.open();
            } else if subcommand == Some(&"stop-sounds".to_string()) {
                println!("Stopping sounds");
                app.emit("stop_sounds", ()).expect("Failed to stop sounds");
                app.state::<Mutex<AppStorage>>().lock().unwrap().player.stop_all();
            } else if let Some(webview_window) = app.get_webview_window("main") {
                let _ = webview_window.show();
                let _ = webview_window.set_focus();
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--flag1", "--flag2"]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_cli::init())
        .on_window_event(|window, event: &WindowEvent| {
            let toggle_window = TOGGLE_WINDOW.get().unwrap();

            if let WindowEvent::CloseRequested { api, .. } = event {
                window.hide().unwrap();
                api.prevent_close();
                let _ = toggle_window.set_text("Show window");
            } else if let WindowEvent::Focused(focused) = event {
                if *focused {
                    let _ = toggle_window.set_text("Reduce to system tray");
                }
            }
        })
        .setup(|app| {
            app.manage(Mutex::new(AppStorage {
                overlay_sounds: vec![],
                player: SoundboardPlayer::new().expect("Failed to create player")
            }));

            #[cfg(windows)]
            {
                disable_animations(&window);
            }

            let _ = TOGGLE_WINDOW.set(MenuItemBuilder::with_id("toggle_window", "Reduce to system tray").build(app)?);
            let quit = MenuItemBuilder::with_id("quit", "Quit").build(app)?;
            let toggle_window = TOGGLE_WINDOW.get().unwrap();
            let menu = MenuBuilder::new(app).items(&[TOGGLE_WINDOW.get().unwrap(), &quit]).build()?;
            let icon = Image::from_bytes(include_bytes!("../icons/icon.png")).unwrap(); // Load the icon
            let _tray = TrayIconBuilder::with_id("main")
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "toggle_window" => {
                        if let Some(webview_window) = app.get_webview_window("main") {
                            if webview_window.is_visible().unwrap() {
                                toggle_window.set_text("Show window").unwrap();
                                webview_window.hide().unwrap();
                            } else {
                                webview_window.show().unwrap();
                                webview_window.set_focus().unwrap();
                            }
                        }
                    }
                    "quit" => {
                        std::process::exit(0);
                    }
                    _ => (),
                })
                .tooltip("Soundboard")
                .icon(icon)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app: &AppHandle = tray.app_handle();
                        if let Some(webview_window) = app.get_webview_window("main") {
                            let _ = webview_window.show();
                            let _ = webview_window.set_focus();
                        }
                    }
                })
                .build(app)?;

            #[cfg(any(windows, target_os = "linux"))]
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                app.deep_link().register_all()?;
            }

            if let Some(webview_window) = app.get_webview_window("main") {
                let title = webview_window.title().unwrap();
                let version = app.package_info().version.to_string();
                let _ = webview_window.set_title(f_string!("{title} (v{version})").as_str());
            }

            let app_handle = app.app_handle().clone();

            tauri::async_runtime::spawn(async move {
                loop {
                    let state = app_handle.state::<Mutex<AppStorage>>();

                    {
                        let groups = &mut state.lock().unwrap().player.player_groups;

                        let keys: Vec<String> = groups.keys().cloned().collect();

                        for key in keys {
                            let group = groups.get_mut(&key).unwrap();

                            for j in (0..group.players.len()).rev() {
                                let player = &group.players[j];

                                if player.empty() {
                                    let _ = app_handle.emit("sound_finished", key.clone());
                                    group.players.remove(j);
                                }
                            }

                            if group.players.is_empty() {
                                let _ = app_handle.emit("group_finished", key.clone());
                                groups.remove(&key);
                            }
                        }
                    }

                    sleep(Duration::from_millis(100)).await;
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![store_focused_window, restore_focused_window, show_overlay, set_overlay_sounds, play_sound, set_sound_volume, stop_sound, stop_all_sounds, set_category_volume])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// fn pointer_to_isize(ptr: *mut c_void) -> isize {
//     ptr as isize
// }