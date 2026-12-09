use std::fs;
use std::path::PathBuf;

struct SMB {
    bus_n: u32,
    s_file: fs::File
}

impl SMB {
    pub fn new(bus_n: u32) -> std::io::Result<SMB> {
        /* i2c bus special file */
        let s_file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!("/dev/i2c-{bus_n}"))?;

        Ok(SMB { bus_n, s_file })
    }

    pub fn is_lgmon(&self) -> bool {
        unimplemented!()
    }
}

fn bus_file() -> PathBuf {
    unimplemented!()
}

/* working dir */
fn wd() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn is_smb(n: u32) -> bool {
    fs::read_to_string(format!("/sys/bus/i2c/devices/i2c-{n}/name"))
        .map_or(true, |name| name.starts_with("SMBus"))
}

fn search_smb() -> Option<SMB> {
    let mut c_bus: Vec<u32> = Vec::new();

    let mut all_i2c: Vec<u32> = fs::read_dir("/sys/bus/i2c/devices")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|x| x.file_name().to_str()?.strip_prefix("i2c-")?.parse().ok())
        .filter(|&n| !is_smb(n))
        .collect();

    if let Some(n) = fs::read_to_string(wd().join("lgmon_bus"))
        .ok()
        .and_then(|p| p.trim().parse().ok())
        .filter(|&n| !is_smb(n)) {
        c_bus.push(n)
    }

    all_i2c.sort();

    let cache = c_bus.first().copied();
    c_bus.extend(all_i2c.into_iter().filter(|&n| Some(n) != cache));

    for n in c_bus {
        let Ok(mut bus) = SMB::new(n) else { continue };

        if bus.is_lgmon() {
            let _ = fs::write(bus_file(), format!("{n}\n"));
            return Some(bus);
        }
    }

    None
}

fn main() {
    todo!()
}
