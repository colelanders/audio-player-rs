mod rodio_player;

use std::error::Error;
use std::path::Path;

pub use rodio_player::RodioPlayer;

pub trait MusicPlayer {
    fn update(&mut self) -> Result<(), Box<dyn Error>>;
    fn queue(&mut self, path: &Path) -> Result<(), Box<dyn Error>>;
    fn play(&mut self) -> Result<(), Box<dyn Error>>;
    fn pause(&mut self) -> Result<(), Box<dyn Error>>;
    fn progress(&mut self) -> Result<f32, Box<dyn Error>>;
    fn is_paused(&mut self) -> bool;
    fn is_file_loaded(&mut self) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerType {
    RodioPlayer,
}

pub fn build_player(player_type: PlayerType) -> Result<Box<dyn MusicPlayer>, Box<dyn Error>> {
    match player_type {
        PlayerType::RodioPlayer => Ok(Box::new(RodioPlayer::new()?)),
    }
}
