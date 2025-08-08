use clap::Parser;
use std::path::PathBuf;

fn default_config() -> PathBuf {
    home::home_dir()
        .expect("can't find home directory")
        .join(".config/umile/config.toml")
}

#[derive(Parser, Debug)]
#[command(version = env!("CARGO_PKG_VERSION"), about = "Simple CLI to merge music files with metadata")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Which,
    #[arg(short, long, default_value_os_t = default_config())]
    pub config: PathBuf,
}

#[derive(clap::Subcommand, Debug)]
pub enum Which {
    #[command(visible_alias = "fc", about = "Print full config")]
    FullConfig { extension: Option<String> },
    #[command(visible_alias = "m", about = "Merge audio files with metadata")]
    Merge(Merge),
}

#[derive(Parser, Debug, serde::Serialize, serde::Deserialize)]
#[command(group(
    clap::ArgGroup::new("input")
        .required(true)
        .args(["title", "path"])
))]
pub struct Merge {
    #[arg(required = true, help = "Path to the audio file")]
    pub path: Option<PathBuf>,
    #[arg(
        short,
        long,
        help = "Output path for the modified audio file, default ${path}.merged.mp3"
    )]
    pub output: Option<PathBuf>,
    #[arg(short, long, help = "Path to the LRC file for lyrics")]
    pub lyric: Option<PathBuf>,
    #[arg(short, long, help = "Path to the cover image file")]
    pub cover: Option<PathBuf>,
    #[arg(short, long, help = "Album name to set in the ID3 tag")]
    pub album: Option<String>,
    #[arg(short = 'r', long, help = "Artist name to set in the ID3 tag")]
    pub artist: Option<String>,
    #[arg(short, long, help = "Title to set in the ID3 tag")]
    pub title: Option<String>,
}
