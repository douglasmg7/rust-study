use sysinfo::{Components, Disks, Networks, System};

fn main() {
    println!("=> sysinfo:");

    println!("System name: {:?}", System::name());
    println!("System kernel: {:?}", System::kernel_long_version());
    println!("System os version: {:?}", System::os_version());
    println!("System host name: {:?}", System::host_name());

    if let Ok(mut sys) = System::new_all() {
        sys.refresh_all();

        // RAM and swap information:
        println!("total memory: {} bytes", sys.total_memory());
        println!("used memory : {} bytes", sys.used_memory());
        println!("total swap  : {} bytes", sys.total_swap());
        println!("used swap   : {} bytes", sys.used_swap());

        // Number of CPUs:
        println!("NB CPUs: {}", sys.cpus().len());

        // // Display processes ID, name and disk usage:
        // for (pid, process) in sys.processes() {
        //     println!("[{pid}] {:?} {:?}", process.name(), process.disk_usage());
        // }
    }

    // We display all disks' information:
    println!("=> disks:");
    if let Ok(disks) = Disks::new_with_refreshed_list() {
        for disk in &disks {
            println!("{disk:?}");
        }
    }

    // Network interfaces name, total data received and total data transmitted:
    if let Ok(networks) = Networks::new_with_refreshed_list() {
        println!("=> networks:");
        for (interface_name, data) in &networks {
            println!(
                "{}: {} B (down) / {} B (up)",
                interface_name.display(),
                data.total_received(),
                data.total_transmitted(),
            );
            // If you want the amount of data received/transmitted since last call
            // to `Networks::refresh`, use `received`/`transmitted`.
        }
    }

    // Components temperature:
    if let Ok(components) = Components::new_with_refreshed_list() {
        println!("=> components:");
        for component in &components {
            println!("{component:?}");
        }
    }
}
