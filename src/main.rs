use clap::Parser;
use id3::{Tag, TagLike, frame};
use tracing::{debug, error, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use xcfg::XCfg;

mod arg;
mod config;
fn main() -> std::io::Result<()> {
    tracing_subscriber::Registry::default()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer().with_thread_ids(true))
        .init();

    let args = arg::Cli::parse();

    if let arg::Which::FullConfig { extension } = args.command {
        let config = config::Config::example();
        println!(
            "{}",
            config
                .fmt_to_string(
                    xcfg::Format::match_ext(&extension.unwrap_or_else(|| "toml".to_string()))
                        .expect("can't match extension")
                )
                .expect("can't format config")
        );
        return Ok(());
    }
    let config = config::Config::load_or_default(&args.config)
        .expect("can't load config")
        .into_inner();

    if let arg::Which::Merge(mut margs) = args.command {
        if margs.title.is_some() {
            let config_dir = args
                .config
                .parent()
                .expect("Config file must have a parent directory")
                .to_path_buf();
            let canonicalize = |p: &Option<std::path::PathBuf>| -> Option<std::path::PathBuf> {
                let Some(p) = p else {
                    return None;
                };
                if p.is_absolute() {
                    return Some(p.canonicalize().unwrap_or_else(|_| p.clone()));
                }
                let path = config_dir.join(p);
                let path = config_dir.join(p).canonicalize().unwrap_or(path);
                debug!("Canonicalizing path: {}", path.display());
                Some(path)
            };
            for arg in &config.music {
                if arg.title != margs.title {
                    continue;
                }

                margs.path = margs.path.or_else(|| canonicalize(&arg.path));
                margs.output = margs.output.or_else(|| canonicalize(&arg.output));
                margs.lyric = margs.lyric.or_else(|| canonicalize(&arg.lyric));
                margs.cover = margs.cover.or_else(|| canonicalize(&arg.cover));
                margs.album = margs.album.or_else(|| arg.album.clone());
                margs.artist = margs.artist.or_else(|| arg.artist.clone());
                break;
            }
        }
        let path = margs.path.as_ref().expect("Path to audio file is required");
        let mut tag = Tag::read_from_path(path).unwrap_or_else(|_| Tag::new());
        if let Some(title) = margs.title {
            tag.set_title(title);
        }
        if let Some(artist) = margs.artist {
            tag.set_artist(artist);
        }
        if let Some(album) = margs.album {
            tag.set_album(album);
        }
        if let Some(cover) = margs.cover {
            info!("Adding cover image from {}", cover.display());
            let mime_type = mime_guess::from_path(&cover);
            let cover_data = std::fs::read(&cover).expect("Failed to read cover image file");
            let mime_type = mime_type
                .first()
                .expect("Failed to determine MIME type")
                .essence_str()
                .to_string();
            let cover_frame = frame::Picture {
                mime_type,
                picture_type: frame::PictureType::CoverFront,
                description: "Cover".to_string(),
                data: cover_data,
            };
            tag.add_frame(cover_frame);
        }
        if let Some(lyric) = margs.lyric {
            let lrc_content = std::fs::read_to_string(lyric).expect("Failed to read LRC file");

            let lrc = lrc::Lyrics::from_str(&lrc_content).expect("Failed to parse LRC file");

            let sylt = frame::SynchronisedLyrics {
                lang: "ch".to_string(),
                timestamp_format: frame::TimestampFormat::Ms,
                content_type: frame::SynchronisedLyricsType::Lyrics,
                description: "同步歌词".to_string(),
                content: lrc
                    .get_timed_lines()
                    .iter()
                    .map(|(ts, line)| (ts.get_timestamp() as u32, line.to_string()))
                    .collect(),
            };

            tag.add_frame(sylt);
        }
        let output_path = margs
            .output
            .unwrap_or_else(|| path.with_extension("merged.mp3"));
        std::fs::copy(path, &output_path).expect("Failed to copy original file to output path");
        if let Err(e) = tag.write_to_path(&output_path, id3::Version::Id3v24) {
            error!(
                "Failed to write ID3 tag to {}: {}",
                output_path.display(),
                e
            );
        } else {
            info!("ID3 tag written to {}", output_path.display());
        }
    }
    Ok(())
}
