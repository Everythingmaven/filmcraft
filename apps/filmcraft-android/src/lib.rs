#![cfg(target_os = "android")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

mod files_bridge;
mod project_dialog;
mod project_paths;

use eframe::egui;
use filmcraft_engine::Session;
use filmcraft_ui_egui::FilmcraftApp;
use winit::platform::android::activity::AndroidApp;

struct AndroidEditor {
    app: FilmcraftApp,
    picker: project_dialog::ProjectDialog,
}

impl eframe::App for AndroidEditor {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.logic(ctx, frame);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        self.app.raw_input_hook(ctx, input);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        // Keep the original workspace layout and tool order on narrow windows.
        // Dragging the scrollbar pans the workspace. Pointer drags inside it still go to the editor.
        const WORKSPACE_WIDTH: f32 = 900.0;
        if ui.available_width() < WORKSPACE_WIDTH {
            ui.scope(|ui| {
                // Reserve room under the status bar for the workspace scroll handle.
                ui.spacing_mut().scroll.floating = false;
                egui::ScrollArea::horizontal()
                    .id_salt("android-workspace")
                    .scroll_source(egui::scroll_area::ScrollSource::SCROLL_BAR)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(WORKSPACE_WIDTH);
                        self.app.ui(ui, frame);
                    });
            });
        } else {
            self.app.ui(ui, frame);
        }
        self.picker.show(ui.ctx());
    }

    fn on_exit(&mut self) {
        self.app.on_exit();
    }
}

// Reuse the desktop host’s CPAL output and mixer integration.
#[path = "../../filmcraft/src/audio.rs"]
mod audio;

// android-activity calls this Rust symbol from the NativeActivity thread.
#[allow(unsafe_code, reason = "android-activity requires an unmangled entry symbol")]
#[unsafe(no_mangle)]
fn android_main(activity: AndroidApp) {
    let data_dir = activity.internal_data_path();
    let options = eframe::NativeOptions { android_app: Some(activity), ..Default::default() };

    let result = eframe::run_native(
        "FilmCraft",
        options,
        Box::new(move |cc| {
            let dir = data_dir.ok_or_else(|| std::io::Error::other("FilmCraft could not find its Android data directory."))?;
            let projects = dir.join("Projects");
            std::fs::create_dir_all(&projects)?;
            let (picker, run_dialog) = project_dialog::ProjectDialog::new(projects.canonicalize()?);
            let mut session = Session::default();
            session.on_output_written = Some(files_bridge::provider_save_finished);
            session.on_multi_output_written = Some(files_bridge::provider_export_finished);
            if let Err(error) = session.start_autosave(filmcraft_engine::autosave::AutosaveConfig::new(dir)) {
                log::warn!("Autosave and recovery could not start: {error}");
            }
            let mut app = FilmcraftApp::new(session);
            app.hooks.run_dialog = Some(run_dialog);
            if let Some(render_state) = cc.wgpu_render_state.clone() {
                app.set_wgpu(render_state);
            }
            let document_rate = app.session.active_sequence().map(|sequence| sequence.settings.sample_rate);
            app.scrub_out = Some(Box::new(audio::CpalScrubOut::new(&app.session.prefs.audio_hardware, document_rate)));
            app.audio = Some(Box::new(audio::CpalOut::new()));
            Ok(Box::new(AndroidEditor { app, picker }))
        }),
    );

    if let Err(error) = result {
        log::error!("FilmCraft Android startup failed: {error}");
    }
}
