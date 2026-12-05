mod audio;
mod cue;
mod ffmpeg;
mod library;
mod models;
mod tags;

use std::fs;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data = app.path().app_data_dir()?;
            fs::create_dir_all(&app_data)?;

            app.manage(library::LibraryState::load(app_data.join("library.json")));
            app.manage(audio::AudioState::new(app.handle().clone()));

            // Safety net: if the webview never calls `show()` (e.g. a broken
            // frontend build), reveal the window anyway instead of leaving the
            // user with an invisible process.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(3000));
                if let Some(window) = handle.get_webview_window("main") {
                    if !window.is_visible().unwrap_or(true) {
                        let _ = window.show();
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            library::get_library,
            library::add_library_folder,
            library::rescan_library,
            library::remove_library_folder,
            library::get_cover,
            library::get_lyrics,
            library::get_editable_tags,
            library::tag_cover_preview,
            library::update_track_tags,
            library::app_info,
            audio::audio_state,
            audio::audio_load,
            audio::audio_play,
            audio::audio_pause,
            audio::audio_seek,
            audio::audio_set_volume,
            audio::audio_stop,
        ])
        .run(tauri::generate_context!())
        .expect("error while running MoonDot");
}
