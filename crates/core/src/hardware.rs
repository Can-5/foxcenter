use std::{collections::BTreeSet, fs, path::Path};

/// The computer's PCI devices and processor, read from the kernel. Needs no program and no rights.
#[derive(Debug, Clone, Default)]
pub struct Hardware {
    /// Vendor and class, such as `10de` and `030000`.
    pci: BTreeSet<(String, String)>,
    cpu: Option<String>,
}

impl Hardware {
    pub fn detect() -> Self {
        Self::read(Path::new("/sys/bus/pci/devices"), Path::new("/proc/cpuinfo"))
    }

    pub fn read(devices: &Path, cpuinfo: &Path) -> Self {
        let number = |file: &Path| {
            Some(
                fs::read_to_string(file)
                    .ok()?
                    .trim()
                    .trim_start_matches("0x")
                    .to_ascii_lowercase(),
            )
        };
        let pci = fs::read_dir(devices)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|device| {
                Some((
                    number(&device.path().join("vendor"))?,
                    number(&device.path().join("class"))?,
                ))
            })
            .collect();
        let cpu = fs::read_to_string(cpuinfo)
            .unwrap_or_default()
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once(':')?;
                (key.trim() == "vendor_id").then(|| value.trim().to_owned())
            });
        Self { pci, cpu }
    }

    /// `pci:VENDOR:CLASS` with the start of a class and `*` for any, or `cpu:VENDOR`.
    pub fn has(&self, pattern: &str) -> bool {
        match pattern.split(':').collect::<Vec<_>>()[..] {
            ["pci", vendor, class] => self.pci.iter().any(|(has_vendor, has_class)| {
                (vendor == "*" || vendor == has_vendor) && (class == "*" || has_class.starts_with(class))
            }),
            ["cpu", vendor] => self.cpu.as_deref() == Some(vendor),
            _ => false,
        }
    }

    pub(crate) fn is_pattern(text: &str) -> bool {
        let hex = |text: &str| text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'));
        match text.split(':').collect::<Vec<_>>()[..] {
            ["pci", vendor, class] => {
                (vendor == "*" || (vendor.len() == 4 && hex(vendor)))
                    && (class == "*" || (matches!(class.len(), 2 | 4 | 6) && hex(class)))
            }
            ["cpu", vendor] => !vendor.is_empty() && vendor.chars().all(|c| c.is_ascii_alphanumeric()),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_devices_by_vendor_and_class() {
        let folder = std::env::temp_dir().join(format!("foxcenter-pci-{}", std::process::id()));
        let device = folder.join("0000:01:00.0");
        fs::create_dir_all(&device).unwrap();
        fs::write(device.join("vendor"), "0x10de\n").unwrap();
        fs::write(device.join("class"), "0x030000\n").unwrap();
        fs::write(
            folder.join("cpuinfo"),
            "processor\t: 0\nvendor_id\t: AuthenticAMD\n",
        )
        .unwrap();
        let hardware = Hardware::read(&folder, &folder.join("cpuinfo"));
        fs::remove_dir_all(&folder).unwrap();
        for yes in [
            "pci:10de:03",
            "pci:10de:0300",
            "pci:*:03",
            "pci:*:*",
            "cpu:AuthenticAMD",
        ] {
            assert!(hardware.has(yes), "{yes}");
        }
        for no in ["pci:10de:02", "pci:1002:03", "cpu:GenuineIntel", "usb:1", ""] {
            assert!(!hardware.has(no), "{no}");
        }
        assert!(!Hardware::default().has("pci:*:*"));
    }
}
