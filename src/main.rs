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
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Sync { platform, target } => {
            println!("Syncing platform={} target={}", platform, target);
        }
    }
}
