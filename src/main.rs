use clap::Parser;
use std::path::PathBuf;

mod git;
mod repo;
mod sync;

#[derive(Parser)]
#[command(name = "sog", about = "Trivial git-based file sync")]
struct Cli {
    /// Repository path (defaults to current directory)
    #[arg(default_value = ".")]
    path: PathBuf,
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = sync::run(&cli.path) {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}
