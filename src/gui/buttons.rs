use eframe::egui::{self};

use crate::player::MusicPlayer;

pub struct PlayButton<'a> {
    pub player: Option<&'a mut dyn MusicPlayer>,
}

fn play_label(ui: &egui::Ui) -> &'static str {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let has = ui.ctx().fonts_mut(|f| f.has_glyph(&font_id, '\u{25B6}'));
    if has { "\u{25B6}\u{FE0E}" } else { "Play" }
}

impl<'a> egui::Widget for PlayButton<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let response = ui.button(play_label(ui));
        if response.clicked() {
            self.player.unwrap().play().expect("audio played");
        }
        response
    }
}

pub struct PauseButton<'a> {
    pub player: Option<&'a mut dyn MusicPlayer>,
}

fn pause_label(ui: &egui::Ui) -> &'static str {
    let font_id = egui::TextStyle::Button.resolve(ui.style());
    let has = ui.ctx().fonts_mut(|f| f.has_glyph(&font_id, '\u{23F8}'));
    if has { "\u{23F8}\u{FE0E}" } else { "Pause" }
}

impl<'a> egui::Widget for PauseButton<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let repsonse = ui.button(pause_label(ui));
        if let Some(player) = self.player
            && player.is_paused()
            && repsonse.clicked()
        {
            player.pause().expect("audio paused");
        }
        repsonse
    }
}
