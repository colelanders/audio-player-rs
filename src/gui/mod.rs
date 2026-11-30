mod audio_player;
mod buttons;

use eframe::egui;
use std::error::Error;

use crate::player::{PlayerType, build_player};
use audio_player::AudioPlayerApp;

pub fn run() -> eframe::Result<(), Box<dyn Error>> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };

    let player = build_player(PlayerType::RodioPlayer)?;
    eframe::run_native(
        "audio-player-rs",
        options,
        Box::new(|_| Ok(Box::new(AudioPlayerApp::new(player)))),
    )?;

    Ok(())
}
