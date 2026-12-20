use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

use crate::report::SystemReport;

pub fn collect() -> SystemReport {
    let refresh = RefreshKind::nothing()
        .with_cpu(CpuRefreshKind::everything())
        .with_memory(MemoryRefreshKind::everything());
    let mut system = System::new_with_specifics(refresh);
    system.refresh_cpu_all();
    system.refresh_memory();

    let cpu_brand = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim())
        .filter(|brand| !brand.is_empty())
        .unwrap_or("Unknown")
        .to_string();

    SystemReport {
        os_name: System::name().unwrap_or_else(|| "Unknown".to_string()),
        os_version: System::os_version().unwrap_or_else(|| "Unknown".to_string()),
        host_name: System::host_name().unwrap_or_else(|| "Unknown".to_string()),
        cpu_count: system.cpus().len(),
        cpu_brand,
        total_memory: system.total_memory(),
        used_memory: system.used_memory(),
    }
}
