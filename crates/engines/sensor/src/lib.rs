//! Sensor Engine (isolated crate — depends ONLY on `vizhi_platform`).
//! Adaptive FPS and auto-torch policy based on device capabilities and IMU motion.

use vizhi_platform::DeviceCapabilities;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SensorPolicy {
    pub target_fps: u8,
    pub enable_torch: bool,
}

pub fn compute_sensor_policy(
    caps: &DeviceCapabilities,
    accel_magnitude: f32,
    ambient_lux: Option<f32>,
    thermal_throttled: bool,
) -> SensorPolicy {
    let walking = (accel_magnitude - 9.81).abs() > 0.65;
    let target_fps = if thermal_throttled { 2 } else if walking { 10 } else { 3 };
    let enable_torch = caps.has_flashlight && ambient_lux.map(|l| l < 15.0).unwrap_or(false);
    SensorPolicy { target_fps, enable_torch }
}
