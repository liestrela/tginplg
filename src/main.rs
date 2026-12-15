use std::fs;
use std::path::PathBuf;
use std::os::fd::AsRawFd;
use std::io::{Read, Write};
use std::process::ExitCode;

const VENDOR_LG: [u8; 2] = [0x1e, 0x6d]; /* LG EDID magic number */

/* libc functions via ffi */
unsafe extern "C" {
    fn ioctl(fd: i32, op: u64, ...) -> i32;
}

#[derive(Debug)]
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

    fn set_slave_addr(&self, addr: u64) -> std::io::Result<()> {
        /* 0x0703 is I2C_SLAVE, defined in linux/i2c-dev.h */
        if unsafe { ioctl(self.s_file.as_raw_fd(), 0x0703, addr) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    fn get_edid_byte(&mut self, offset: u8) -> std::io::Result<u8> {
        let mut byte = [0u8; 1];

        /* EDID is accessible via the i2c bus at 0x50
         * https://en.wikipedia.org/wiki/Extended_Display_Identification_Data */
        let _ = self.set_slave_addr(0x50);
        let _ = self.s_file.write_all(&[offset]);

        let _ = self.s_file.read_exact(&mut byte);
        Ok(byte[0])
    }

    pub fn is_lgmon(&mut self) -> bool {
        /* for some reason, sometimes ioctl(2) is just reading shit from
         * the i2c bus, so for now, i'll just read a couple of times to
         * see if it works. TODO: find a better way to deal with this */
        for _ in 1..5 {
            let l = self.get_edid_byte(8).expect("edid read err");
            let g = self.get_edid_byte(9).expect("edid read err");

            if [l, g] == VENDOR_LG {
                return true;
            }
        }
        false
    }
}

/* working dir */
fn wd() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn bus_file() -> PathBuf {
    wd().join("lg_monitor_i2c_bus")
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

fn main() -> ExitCode {
    let Some(bus) = search_smb() else {
        return ExitCode::FAILURE;
    };

    println!("found lg bus {:?}", bus);

    todo!("send value for vcp feature")
}
