use sysinfo::Networks;

use crate::report::NetworkInterface;

pub fn collect() -> Vec<NetworkInterface> {
    let networks = Networks::new_with_refreshed_list();

    networks
        .iter()
        .map(|(name, _)| NetworkInterface {
            name: name.clone(),
            address: "interface active".to_string(),
        })
        .collect()
}
