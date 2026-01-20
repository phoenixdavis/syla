mod state;
mod ytdlp;

use anyhow::{Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "vidsync")]
#[command(about = "Incremental video downloader", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Sync {
        platform: String,
        target: String,
    },
    Test,
}

fn main() -> Result<()> {
    ytdlp::check()?;

    let entries = ytdlp::list_entries("https://www.youtube.com/@DharmaPunxSeattle")?;
    println!("Found {} entries", entries.len());

    if let Some(first) = entries.first() {
        println!("{:#?}", first);
        println!("Parsed timestamp: {:?}", ytdlp::entry_timestamp(first));
    }

    Ok(())
}

// fn main() {
//     let cli = Cli::parse();
//
//     match cli.command {
//         Commands::Sync { platform, target } => {
//             println!("Syncing platform={} target={}", platform, target);
//         }
//         Commands::Test => {
//         }
//     }
// }