use std::{error::Error, fs, ffi::OsStr, io::Cursor, path::Path};
use rodio::{MixerDeviceSink, Player};

use crate::player::MusicPlayer;


const SUPPORTED_TYPES: &[&str] = &["mp3", "flac", "m4a", "ogg", "wav"];

pub struct RodioPlayer {
    _device: MixerDeviceSink,
    player: Player,
}

impl MusicPlayer for RodioPlayer {
    fn play(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        let Some(path_extension) = path.extension().and_then(OsStr::to_str) else { 
        return Err("File has no extension, or path is a directory".into());
        };

        if !SUPPORTED_TYPES.contains(&path_extension.to_lowercase().as_str()) {
            return Err("Unsupported file extension".into());
        }

        match path_extension.to_lowercase().as_str() {
            "mp3" => self.play_mp3(path)?,
            "flac" => self.play_flac(path)?,
            "m4a" => self.play_m4a(path)?,
            "ogg" => self.play_ogg(path)?,
            "wav" => self.play_wav(path)?,
            _ => return Err("Unsupported format".into())
        }

        Ok(())
    }
}

impl RodioPlayer {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let device = rodio::DeviceSinkBuilder::open_default_sink()?;
        let player = rodio::Player::connect_new(device.mixer());

        Ok(Self {
            _device: device,
            player,
        })
    }

    fn play_mp3(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        self.play_generic(path)
    }

    fn play_flac(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        self.play_generic(path)
    }

    fn play_m4a(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        self.play_generic(path)
    }

    fn play_wav(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        self.play_generic(path)
    }

    fn play_ogg(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        
        let file: Vec<u8> = fs::read(path)?;
        let cursor = Cursor::new(file);
        self.player.append(rodio::Decoder::try_from(cursor)?);

        Ok(())
    }

    fn play_generic(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        let file = std::fs::File::open(path)?;
        self.player.append(rodio::Decoder::try_from(file)?);

        Ok(())
    }
}

