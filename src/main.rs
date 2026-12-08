use oem_installation_mode::*;
use std::path::Path;

fn main() {
    let s = probe(Path::new("/"));
    println!("oem-config service: {}", s.oem_config_service);
    println!("ubiquity/oem dirs:   {}", s.ubiquity_oem_dir);
    println!("firstboot marker:    {}", s.firstboot_marker);
    println!("oem user present:    {}", s.oem_user_present);
    println!("fresh machine-id:    {}", s.machine_id_fresh);
    println!("mode: {:?}", classify(&s));
}
