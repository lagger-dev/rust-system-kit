use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct SystemReport {
    pub os_name: String,
    pub os_version: String,
    pub host_name: String,
    pub cpu_count: usize,
    pub cpu_brand: String,
    pub total_memory: u64,
    pub used_memory: u64,
}

#[derive(Debug, Serialize)]
pub struct DiskEntry {
    pub size: u64,
    pub path: String,
}

#[derive(Debug, Serialize)]
pub struct DiskReport {
    pub scanned_path: String,
    pub matched_files: usize,
    pub matched_size: u64,
    pub largest_files: Vec<DiskEntry>,
}

#[derive(Debug, Serialize)]
pub struct NetworkInterface {
    pub name: String,
    pub address: String,
}

#[derive(Debug, Serialize)]
pub struct EnvironmentEntry {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Serialize)]
pub struct FullReport {
    pub system: SystemReport,
    pub disk: DiskReport,
    pub network: Vec<NetworkInterface>,
    pub environment: Vec<EnvironmentEntry>,
}
