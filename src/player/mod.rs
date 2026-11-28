mod rodio_player;

use std::error::Error;
use std::path::Path;

pub use rodio_player::RodioPlayer;

pub trait MusicPlayer {
    fn play(&mut self, path: &Path) -> Result<(), Box<dyn Error>>;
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
