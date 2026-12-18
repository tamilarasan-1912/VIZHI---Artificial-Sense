//! Shared pure-data domain types and typed events for VIZHI.
//! Engines depend ONLY on `vizhi_types`, `vizhi_platform`, and `vizhi_data` — NEVER on each other.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatingMode {
    Blind,
    Deaf,
    Public,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PriorityLevel {
    P0ImmediateDanger = 0,
    P1NearbyHazard = 1,
    P2Navigation = 2,
    P3UserRequested = 3,
    P4SceneDescription = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelativeDirection {
    Left,
    SlightLeft,
    Center,
    SlightRight,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HapticPattern {
    None,
    SoftPulse,
    UrgentDoubleBurst,
    EmergencyCountdown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BoundingBox {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl BoundingBox {
    pub fn area(&self) -> f32 {
        (self.x2 - self.x1).max(0.0) * (self.y2 - self.y1).max(0.0)
    }

    pub fn iou(&self, other: &Self) -> f32 {
        let ix1 = self.x1.max(other.x1);
        let iy1 = self.y1.max(other.y1);
        let ix2 = self.x2.min(other.x2);
        let iy2 = self.y2.min(other.y2);
        let inter = (ix2 - ix1).max(0.0) * (iy2 - iy1).max(0.0);
        if inter <= 0.0 {
            return 0.0;
        }
        let union = self.area() + other.area() - inter;
        if union > 0.0 { inter / union } else { 0.0 }
    }

    pub fn direction(&self) -> RelativeDirection {
        let cx = (self.x1 + self.x2) * 0.5;
        if cx < 0.25 {
            RelativeDirection::Left
        } else if cx < 0.42 {
            RelativeDirection::SlightLeft
        } else if cx <= 0.58 {
            RelativeDirection::Center
        } else if cx <= 0.75 {
            RelativeDirection::SlightRight
        } else {
            RelativeDirection::Right
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Detection {
    pub track_id: Option<u64>,
    pub class_id: u32,
    pub label: String,
    pub confidence: f32,
    pub bbox: BoundingBox,
    pub distance_meters: Option<f32>,
    pub depth_confidence: f32,
    pub is_approaching: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrioritizedOutput {
    pub priority: PriorityLevel,
    pub interrupt_current: bool,
    pub haptic: HapticPattern,
    pub stereo_pan: f32,
    pub spoken_text: String,
    pub visible_text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SmsDeliveryStatus {
    Sent,
    NotSent { reason: SmsFailureReason },
    OpenedSystemComposer,
    CancelledByUser,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SmsFailureReason {
    NoCellularNetwork,
    PermissionDenied,
    NoEmergencyContactConfigured,
}
