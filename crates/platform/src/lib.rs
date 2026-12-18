//! Layer 4: Platform / Device Abstraction Layer
//! Traits for Android Kotlin hardware access + runtime capability detection + test fakes.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use vizhi_types::{HapticPattern, SmsDeliveryStatus};

#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Hardware unavailable: {0}")]
    HardwareUnavailable(String),
    #[error("Platform I/O error: {0}")]
    Io(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCapabilities {
    pub has_rear_camera: bool,
    pub has_front_camera: bool,
    pub has_microphone: bool,
    pub has_accelerometer: bool,
    pub has_gyroscope: bool,
    pub has_magnetometer: bool,
    pub has_gps: bool,
    pub has_proximity: bool,
    pub has_ambient_light: bool,
    pub has_vibrator: bool,
    pub has_flashlight: bool,
}

impl Default for DeviceCapabilities {
    fn default() -> Self {
        Self {
            has_rear_camera: true,
            has_front_camera: true,
            has_microphone: true,
            has_accelerometer: true,
            has_gyroscope: false,
            has_magnetometer: false,
            has_gps: true,
            has_proximity: true,
            has_ambient_light: true,
            has_vibrator: true,
            has_flashlight: true,
        }
    }
}

pub trait SpeakerHal: Send + Sync {
    fn speak(&self, text: &str, lang: &str, pan: f32) -> Result<(), PlatformError>;
    fn stop(&self) -> Result<(), PlatformError>;
}

pub trait HapticHal: Send + Sync {
    fn vibrate(&self, pattern: HapticPattern) -> Result<(), PlatformError>;
}

pub trait MessagingHal: Send + Sync {
    /// Respects Play Store SMS rules: uses direct SMS only when permitted, otherwise opens system SMS composer.
    fn send_emergency_sms(&self, phone: &str, body: &str) -> SmsDeliveryStatus;
}

pub trait PrivacyIndicatorHal: Send + Sync {
    fn set_camera_indicator(&self, active: bool);
    fn set_microphone_indicator(&self, active: bool);
}
