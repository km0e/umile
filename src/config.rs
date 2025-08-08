use std::path::PathBuf;

use serde::Deserialize;
use serde::Serialize;
use xcfg::XCfg;

use crate::arg::Merge;
#[derive(Debug, Serialize, Deserialize, XCfg, Default)]
pub struct Config {
    pub music: Vec<Merge>,
}

impl Config {
    pub fn example() -> Self {
        Self {
            music: vec![Merge {
                path: Some(PathBuf::from("path/to/audio/file.mp3")),
                output: Some(PathBuf::from("path/to/output/file.mp3")),
                lyric: Some(PathBuf::from("path/to/lyrics/file.lrc")),
                cover: Some(PathBuf::from("path/to/cover/image.jpg")),
                album: Some("Album Name".to_string()),
                artist: Some("Artist Name".to_string()),
                title: Some("Song Title".to_string()),
            }],
        }
    }
}
