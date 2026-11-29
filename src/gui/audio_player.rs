use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    time::Duration,
};

use eframe::egui;

use crate::player::MusicPlayer;

pub struct AudioPlayerApp {
    current_path: Option<String>,
    selected_path: Option<String>,
    selected_filename: Option<String>,
    player: Box<dyn MusicPlayer>,
    rfd_receiver: Option<Receiver<Option<PathBuf>>>,
}

impl AudioPlayerApp {
    pub fn new(player: Box<dyn MusicPlayer>) -> Self {
        Self {
            player,
            current_path: None,
            selected_path: None,
            selected_filename: None,
            rfd_receiver: None,
        }
    }

    fn open_file_dialog(&mut self, egui_context: egui::Context) {
        let (result_sender, result_receiver) = mpsc::channel();

        std::thread::spawn(move || {
            let picked_file_path = rfd::FileDialog::new().pick_file();
            let _ = result_sender.send(picked_file_path);
            egui_context.request_repaint(); // wake the UI so it notices the result
        });

        self.rfd_receiver = Some(result_receiver);
    }

    fn collect_file_dialog_result(&mut self) {
        let Some(result_receiver) = &self.rfd_receiver else {
            return;
        };

        match result_receiver.try_recv() {
            Ok(picked_file_path) => {
                if let Some(path) = picked_file_path {
                    self.selected_path = Some(path.display().to_string());
                    self.selected_filename = path.file_name().map(|file_name_os_string| {
                        file_name_os_string.to_string_lossy().into_owned()
                    });
                }
                self.rfd_receiver = None;
            }
            Err(TryRecvError::Empty) => {} // dialog still open
            Err(TryRecvError::Disconnected) => {
                self.rfd_receiver = None; // thread died
            }
        }
    }
}

fn play_label(ui: &egui::Ui) -> &'static str {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let has = ui.ctx().fonts_mut(|f| f.has_glyph(&font_id, '\u{25B6}'));
    if has { "\u{25B6}\u{FE0E}" } else { "Play" }
}

fn pause_label(ui: &egui::Ui) -> &'static str {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let has = ui.ctx().fonts_mut(|f| f.has_glyph(&font_id, '\u{23F8}'));
    if has { "\u{23F8}\u{FE0E}" } else { "Pause" }
}

impl eframe::App for AudioPlayerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.collect_file_dialog_result();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical(|ui| {
                // File picker
                ui.horizontal(|ui| {
                    let is_rfd_open = self.rfd_receiver.is_some();
                    let open_file_button = egui::Button::new("Open");
                    if ui.add_enabled(!is_rfd_open, open_file_button).clicked() {
                        self.open_file_dialog(ui.ctx().clone());
                    }

                    if let Some(selected_filename) = &self.selected_filename {
                        ui.horizontal(|ui| {
                            ui.label("File:");
                            ui.monospace(selected_filename);
                        });
                    }
                });
                // Play buton
                if let Some(selected_path) = &self.selected_path {
                    ui.horizontal(|ui| {
                        if ui.button(play_label(ui)).clicked() {
                            if self.current_path != self.selected_path {
                                self.player.play(Some(Path::new(selected_path))).unwrap();
                            } else if self.player.is_file_loaded() && self.player.is_paused() {
                                self.player.play(None).unwrap();
                            }
                            self.current_path = self.selected_path.clone();
                        }
                        if ui.button(pause_label(ui)).clicked() {
                            self.player.pause().unwrap();
                        }
                    });
                }

                // Progress bar
                ui.horizontal(|ui| {
                    let progress = self.player.progress().unwrap();
                    ui.add(
                        egui::ProgressBar::new(progress)
                            .desired_height(10.0)
                            .corner_radius(0.0),
                    );
                });
            });
        });

        if !self.player.is_paused() && self.player.is_file_loaded() {
            ui.request_repaint_after(Duration::from_millis(16)); // 16 for 60fps 33 for 30fps
        }
    }
}
