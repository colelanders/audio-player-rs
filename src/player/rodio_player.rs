use rodio::{Decoder, MixerDeviceSink, Player, Source};
use std::{
    error::Error,
    ffi::OsStr,
    fs::{self, File},
    io::{BufReader, Cursor},
    path::Path,
    time::Duration,
};

use crate::player::MusicPlayer;

const SUPPORTED_TYPES: &[&str] = &["mp3", "flac", "m4a", "ogg", "wav"];

pub struct RodioPlayer {
    _device: MixerDeviceSink,
    player: Player,
    total_duration: Option<Duration>,
}

impl MusicPlayer for RodioPlayer {
    fn play(&mut self, path: Option<&Path>) -> Result<(), Box<dyn Error>> {
        match path {
            None => {
                self.player.play();
            }
            Some(path) => {
                let Some(path_extension) = path.extension().and_then(OsStr::to_str) else {
                    return Err("File has no extension, or path is a directory".into());
                };

                if !SUPPORTED_TYPES.contains(&path_extension.to_lowercase().as_str()) {
                    return Err("Unsupported file extension".into());
                }

                match path_extension.to_lowercase().as_str() {
                    "mp3" => self.play_mp3(path).expect("mp3 started playing"),
                    "flac" => self.play_flac(path).expect("flac started playing"),
                    "m4a" => self.play_m4a(path).expect("m4a started playing"),
                    "ogg" => self.play_ogg(path).expect("ogg started playing"),
                    "wav" => self.play_wav(path).expect("wav started playing"),
                    _ => return Err("Unsupported format".into()),
                }
            }
        }
        Ok(())
    }

    fn pause(&mut self) -> Result<(), Box<dyn Error>> {
        self.player.pause();
        Ok(())
    }

    fn progress(&mut self) -> Result<f32, Box<dyn Error>> {
        let pos = self.player.get_pos();
        if let Some(total_duration) = self.total_duration {
            Ok(pos.as_secs_f32() / total_duration.as_secs_f32())
        } else {
            Ok(0.0)
        }
    }

    fn is_paused(&mut self) -> bool {
        self.player.is_paused()
    }

    fn is_file_loaded(&mut self) -> bool {
        !self.player.empty()
    }
}

impl RodioPlayer {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let device = rodio::DeviceSinkBuilder::open_default_sink()?;
        let player = rodio::Player::connect_new(device.mixer());

        Ok(Self {
            _device: device,
            player,
            total_duration: None,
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
        let bytes: Vec<u8> = fs::read(path)?;
        let source = Decoder::new(Cursor::new(bytes.clone()))?;
        self.total_duration = source.total_duration();
        self.player.append(source);

        Ok(())
    }

    fn play_generic(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        let source = Decoder::new(BufReader::new(File::open(path)?))?;
        self.total_duration = source.total_duration();
        self.player.append(source);

        Ok(())
    }
}
