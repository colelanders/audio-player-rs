use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    time::Duration,
};

use eframe::egui;
use lofty::{file::TaggedFileExt, probe::Probe, tag::Accessor};

use crate::{
    gui::buttons::{PauseButton, PlayButton},
    player::MusicPlayer,
};

pub struct AudioPlayerApp {
    current_filepath: Option<String>,
    selected_path: Option<Box<Path>>,
    selected_filepath: Option<String>,
    selected_filename: Option<String>,
    player: Box<dyn MusicPlayer>,
    rfd_receiver: Option<Receiver<Option<PathBuf>>>,
}

impl AudioPlayerApp {
    pub fn new(player: Box<dyn MusicPlayer>) -> Self {
        Self {
            player,
            current_filepath: None, // should be able to remove current/selected/etc gui doesn't
            // need to know that. Let player and widgets/components that handle player manage that
            selected_path: None,
            selected_filepath: None,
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
                    self.selected_filepath = Some(path.display().to_string());
                    self.selected_filename = path.file_name().map(|file_name_os_string| {
                        file_name_os_string.to_string_lossy().into_owned()
                    });
                    self.player.queue(&path).unwrap();
                    self.selected_path = Some(path.into_boxed_path());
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

impl eframe::App for AudioPlayerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.collect_file_dialog_result();
        self.player.update().expect("player updated");
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical(|ui| {
                // File picker
                ui.horizontal(|ui| {
                    let is_rfd_open = self.rfd_receiver.is_some();
                    let open_file_button = egui::Button::new("Open");
                    if ui.add_enabled(!is_rfd_open, open_file_button).clicked() {
                        self.open_file_dialog(ui.ctx().clone());
                    }
                });
                if let Some(path) = self.selected_path.as_ref() {
                    let tagged_file = Probe::open(path)
                        .expect("ERROR: Bad path provided!")
                        .read()
                        .expect("ERROR: Failed to read file!");
                    let tag = match tagged_file.primary_tag() {
                        Some(primary_tag) => primary_tag,
                        None => tagged_file.first_tag().expect("No tags found!"),
                    };
                    if let Some(title) = tag.title() {
                        ui.horizontal(|ui| {
                            ui.monospace(title.to_string());
                        });
                    }
                }
                // Action buttons
                ui.horizontal(|ui| {
                    ui.add(PlayButton {
                        player: Some(self.player.as_mut()),
                    });
                    ui.add(PauseButton {
                        player: Some(self.player.as_mut()),
                    });
                });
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
