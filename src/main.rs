mod cli;
mod disk;
mod environment;
mod network;
mod output;
mod report;
mod system;

use clap::Parser;

use cli::{Cli, Command};
use report::FullReport;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::System => {
            let report = system::collect();
            output::print_system(&report, cli.format);
        }
        Command::Disk {
            path,
            top,
            min_size_mb,
        } => {
            if !path.exists() {
                eprintln!("Path not found: {}", path.display());
                std::process::exit(2);
            }
            let report = disk::collect(&path, top, min_size_mb);
            output::print_disk(&report, cli.format);
        }
        Command::Network => {
            let report = network::collect();
            output::print_network(&report, cli.format);
        }
        Command::Env { prefix } => {
            let report = environment::collect(prefix.as_deref());
            output::print_environment(&report, cli.format);
        }
        Command::All => {
            let system_report = system::collect();
            let disk_report = disk::collect(std::path::Path::new("."), 10, 1);
            let network_report = network::collect();
            let environment_report = environment::collect(None);

            match cli.format {
                cli::Format::Json => {
                    let report = FullReport {
                        system: system_report,
                        disk: disk_report,
                        network: network_report,
                        environment: environment_report,
                    };
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_string())
                    );
                }
                cli::Format::Text => {
                    output::print_system(&system::collect(), cli::Format::Text);
                    println!();
                    output::print_disk(
                        &disk::collect(std::path::Path::new("."), 10, 1),
                        cli::Format::Text,
                    );
                    println!();
                    output::print_network(&network::collect(), cli::Format::Text);
                }
            }
        }
    }
}
