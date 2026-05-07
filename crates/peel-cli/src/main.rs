use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use peel_core::{SUPPORTED_FORMATS, default_output_dir, detect_archive, extract_archive};

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Extract an archive into a destination directory.
    Extract {
        /// Archive to extract.
        archive: PathBuf,
        /// Destination directory. Defaults to a sibling directory named after the archive.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Print the detected archive format.
    Detect {
        /// Archive to inspect.
        archive: PathBuf,
    },
    /// Print supported archive formats.
    Formats,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Extract { archive, output } => {
            let output = output.unwrap_or_else(|| default_output_dir(&archive));
            extract_archive(&archive, &output)
                .with_context(|| format!("failed to extract {}", archive.display()))?;
            println!("extracted {} to {}", archive.display(), output.display());
        }
        Command::Detect { archive } => match detect_archive(&archive) {
            Some(kind) => println!("{kind}"),
            None => println!("unknown"),
        },
        Command::Formats => {
            for format in SUPPORTED_FORMATS {
                println!("{format}");
            }
        }
    }

    Ok(())
}
