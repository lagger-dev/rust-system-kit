use colored::Colorize;
use serde::Serialize;

use crate::cli::Format;
use crate::report::{DiskReport, EnvironmentEntry, NetworkInterface, SystemReport};

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;

    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{:.2} {}", value, UNITS[unit])
    }
}

fn print_json<T: Serialize>(value: &T) {
    println!(
        "{}",
        serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string())
    );
}

pub fn print_system(report: &SystemReport, format: Format) {
    match format {
        Format::Json => print_json(report),
        Format::Text => {
            println!("{}", "System".cyan().bold());
            println!("OS: {} {}", report.os_name, report.os_version);
            println!("Host: {}", report.host_name);
            println!("CPU: {} ({} cores)", report.cpu_brand, report.cpu_count);
            println!(
                "Memory: {} / {}",
                format_bytes(report.used_memory),
                format_bytes(report.total_memory)
            );
        }
    }
}

pub fn print_disk(report: &DiskReport, format: Format) {
    match format {
        Format::Json => print_json(report),
        Format::Text => {
            println!("{}", "Disk Audit".cyan().bold());
            println!("Path: {}", report.scanned_path);
            println!(
                "Matched: {} files, {}",
                report.matched_files,
                format_bytes(report.matched_size)
            );
            for (index, entry) in report.largest_files.iter().enumerate() {
                println!(
                    "{:>2}. {:>10}  {}",
                    index + 1,
                    format_bytes(entry.size).green(),
                    entry.path
                );
            }
        }
    }
}

pub fn print_network(report: &[NetworkInterface], format: Format) {
    match format {
        Format::Json => print_json(report),
        Format::Text => {
            println!("{}", "Network Interfaces".cyan().bold());
            for interface in report {
                println!("{}: {}", interface.name.green(), interface.address);
            }
        }
    }
}

pub fn print_environment(report: &[EnvironmentEntry], format: Format) {
    match format {
        Format::Json => print_json(report),
        Format::Text => {
            println!("{}", "Environment".cyan().bold());
            for entry in report {
                println!("{}={}", entry.name.green(), entry.value);
            }
        }
    }
}
