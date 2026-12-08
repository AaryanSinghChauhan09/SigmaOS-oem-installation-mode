//! SigmaOS-oem-installation-mode — OEM / factory-mode detection.
//!
//! Inspired by Debian oem-config and Ubuntu OEM install modes:
//! detects oem-config services, first-boot state, and whether the
//! system is in a factory/OEM provisioning state vs. user-ready.

use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    OemProvisioning, // oem-config running / pending
    FirstBoot,       // installed but first user boot pending
    UserReady,       // normal multi-user operation
    Unknown,
}

#[derive(Debug, Clone, Default)]
pub struct Signals {
    pub oem_config_service: bool, // oem-config.service exists/enabled
    pub ubiquity_oem_dir: bool,   // /var/lib/ubiquity oem markers
    pub firstboot_marker: bool,   // /var/lib/firstboot or systemd first-boot
    pub oem_user_present: bool,   // oem user in passwd
    pub machine_id_fresh: bool,   // /etc/machine-id looks unrandomized
}

/// Inspect the filesystem for OEM signals.
pub fn probe(root: &Path) -> Signals {
    let has = |p: &str| root.join(p.trim_start_matches('/')).exists();
    let svc = [
        "/usr/lib/systemd/system/oem-config.service",
        "/lib/systemd/system/oem-config.service",
        "/etc/systemd/system/oem-config.service",
        "/usr/lib/systemd/system/ubiquity-oem-config.service",
    ];
    Signals {
        oem_config_service: svc.iter().any(|s| has(s)),
        ubiquity_oem_dir: has("/var/lib/ubiquity") && has("/var/lib/oem"),
        firstboot_marker: has("/var/lib/firstboot") || has("/run/systemd/first-boot"),
        oem_user_present: std::fs::read_to_string(root.join("etc/passwd"))
            .map(|p| p.lines().any(|l| l.starts_with("oem:")))
            .unwrap_or(false),
        machine_id_fresh: std::fs::read_to_string(root.join("etc/machine-id"))
            .map(|m| {
                m.trim()
                    .chars()
                    .all(|c| c == '0' || c == '-' || c.is_ascii_hexdigit())
                    && m.trim().chars().filter(|c| *c != '-' && *c != '0').count() < 16
            })
            .unwrap_or(false),
    }
}

/// Classify the mode from signals.
pub fn classify(s: &Signals) -> Mode {
    if s.oem_config_service || s.oem_user_present {
        Mode::OemProvisioning
    } else if s.firstboot_marker || s.machine_id_fresh {
        Mode::FirstBoot
    } else if s.ubiquity_oem_dir {
        Mode::OemProvisioning
    } else {
        Mode::UserReady
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oem_service_wins() {
        let s = Signals {
            oem_config_service: true,
            ..Default::default()
        };
        assert_eq!(classify(&s), Mode::OemProvisioning);
    }

    #[test]
    fn firstboot_next() {
        let s = Signals {
            firstboot_marker: true,
            ..Default::default()
        };
        assert_eq!(classify(&s), Mode::FirstBoot);
    }

    #[test]
    fn clean_is_ready() {
        assert_eq!(classify(&Signals::default()), Mode::UserReady);
    }

    #[test]
    fn real_probe_runs() {
        let s = probe(Path::new("/"));
        let _ = classify(&s);
    }
}
