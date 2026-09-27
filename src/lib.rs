use std::fs::{self, File};
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

pub struct HingeSensor {
    pub path: PathBuf,
}

impl HingeSensor {
    pub fn detect() -> Vec<HingeSensor> {
        let mut sensors = Vec::new();
        if let Ok(entries) = fs::read_dir("/sys/bus/iio/devices/") {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let name_path = path.join("name");
                    if let Ok(name) = fs::read_to_string(name_path) {
                        if name.trim() == "hinge" {
                            sensors.push(HingeSensor { path });
                        }
                    }
                }
            }
        }
        sensors
    }

    pub fn read_raw(&self) -> Result<i32, io::Error> {
        let raw_path = self.path.join("in_angl0_raw");
        let raw_str = fs::read_to_string(raw_path)?;
        raw_str.trim().parse().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid raw value"))
    }

    pub fn read_raw1(&self) -> Result<i32, io::Error> {
        let raw_path = self.path.join("in_angl0_raw");
        let raw_str = fs::read_to_string(raw_path)?;
        raw_str.trim().parse().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid raw value"))
    }

    pub fn read_raw2(&self) -> Result<i32, io::Error> {
        let raw_path = self.path.join("in_angl0_raw");
        let raw_str = fs::read_to_string(raw_path)?;
        raw_str.trim().parse().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid raw value"))
    }

    pub fn read_raw3(&self) -> Result<i32, io::Error> {
        let raw_path = self.path.join("in_angl0_raw");
        let raw_str = fs::read_to_string(raw_path)?;
        raw_str.trim().parse().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid raw value"))
    }

    pub fn read_scale(&self) -> f64 {
        let scale_path = self.path.join("in_angl_scale");
        fs::read_to_string(scale_path)
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(1.0)
    }

    pub fn compute_degree(&self) -> Result<f64, io::Error> {
        let raw = self.read_raw()? as f64;
        let scale = self.read_scale();
        Ok(raw * scale * 180.0 / std::f64::consts::PI)
    }
}

pub fn poll_sensor(sensor: &HingeSensor, interval_ms: u64, callback: impl Fn(i32, f64)) {
    loop {
        if let Ok(raw) = sensor.read_raw() {
            let degree = raw as f64 * sensor.read_scale() * 180.0 / std::f64::consts::PI;
            callback(raw, degree);
        }
        thread::sleep(Duration::from_millis(interval_ms));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect() {
        let sensors = HingeSensor::detect();
    }
}
