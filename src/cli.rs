use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "rust-system-kit")]
#[command(about = "Cross-platform system diagnostics and inventory")]
#[command(version)]
pub struct Cli {
    #[arg(long, value_enum, default_value_t = Format::Text)]
    pub format: Format,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Format {
    Text,
    Json,
}

#[derive(Subcommand)]
pub enum Command {
    System,
    Disk {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(short, long, default_value_t = 10)]
        top: usize,
        #[arg(short = 's', long, default_value_t = 1)]
        min_size_mb: u64,
    },
    Network,
    Env {
        #[arg(short, long)]
        prefix: Option<String>,
    },
    All,
}
