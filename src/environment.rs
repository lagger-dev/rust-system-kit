use std::env;

use crate::report::EnvironmentEntry;

pub fn collect(prefix: Option<&str>) -> Vec<EnvironmentEntry> {
    let mut entries: Vec<EnvironmentEntry> = env::vars()
        .filter_map(|(name, value)| {
            if let Some(prefix) = prefix {
                if !name
                    .to_ascii_lowercase()
                    .starts_with(&prefix.to_ascii_lowercase())
                {
                    return None;
                }
            }

            Some(EnvironmentEntry { name, value })
        })
        .collect();

    entries.sort_by(|a, b| a.name.cmp(&b.name));
    entries
}
