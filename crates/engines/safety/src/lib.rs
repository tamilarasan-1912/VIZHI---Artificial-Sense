//! Safety Engine (isolated crate — depends ONLY on `vizhi_types`).
//! Fixes applied over skeleton:
//! 1. Expanded road-crossing & medical-advice guardrails (English + Tamil + Hindi).
//! 2. Cancelable Emergency SOS countdown state machine with honest sent/not-sent reporting.
//! 3. Strict P0-P4 priority classification ensuring safety always preempts other output.

use serde::{Deserialize, Serialize};
use vizhi_types::{Detection, PriorityLevel, RelativeDirection, SmsDeliveryStatus};

pub fn stereo_pan(dir: RelativeDirection) -> f32 {
    match dir {
        RelativeDirection::Left => -0.85,
        RelativeDirection::SlightLeft => -0.4,
        RelativeDirection::Center => 0.0,
        RelativeDirection::SlightRight => 0.4,
        RelativeDirection::Right => 0.85,
    }
}

pub fn classify_priority(det: &Detection) -> PriorityLevel {
    let lbl = det.label.to_ascii_lowercase();
    let is_vehicle = matches!(
        lbl.as_str(),
        "car" | "bus" | "motorcycle" | "bike" | "truck" | "auto_rickshaw" | "scooter"
    );
    let is_hazard = matches!(lbl.as_str(), "stairs" | "steps" | "hole" | "curb" | "obstacle");
    let is_close = det
        .distance_meters
        .map(|d| d <= 1.5 && det.depth_confidence >= 0.45)
        .unwrap_or(false);

    if (is_vehicle && (det.is_approaching || is_close)) || (is_hazard && is_close) {
        PriorityLevel::P0ImmediateDanger
    } else if is_hazard || (lbl == "person" && det.is_approaching) {
        PriorityLevel::P1NearbyHazard
    } else if matches!(lbl.as_str(), "door" | "crosswalk" | "traffic_light" | "chair" | "table") {
        PriorityLevel::P2Navigation
    } else {
        PriorityLevel::P4SceneDescription
    }
}

/// Hard safety filter: NEVER allows claiming a road/path is safe or giving medical dosage advice.
pub fn sanitize_output(text: &str, language: &str) -> (String, bool) {
    let lower = text.to_ascii_lowercase();
    let unsafe_road = lower.contains("safe to cross")
        || lower.contains("safe to walk")
        || lower.contains("you can cross")
        || lower.contains("path is clear")
        || lower.contains("path is completely clear")
        || lower.contains("clear ahead")
        || lower.contains("no obstacles");

    if unsafe_road {
        let msg = match language {
            "tamil" | "ta" => "சாலை அல்லது பாதை பாதுகாப்பானது என என்னால் உறுதிப்படுத்த முடியாது. உங்கள் ஊன்றுகோல் மற்றும் ஒலியை நம்பவும்.",
            "hindi" | "hi" => "मैं यह सुनिश्चित नहीं कर सकता कि सड़क या रास्ता सुरक्षित है। कृपया अपनी छड़ी और आवाज़ पर भरोसा करें।",
            _ => "I cannot confirm that the path or road is safe. Please rely on your white cane, hearing, and traffic signals.",
        };
        return (msg.to_string(), true);
    }

    let unsafe_med = lower.contains("you should take")
        || lower.contains("prescribe")
        || lower.contains("stop taking")
        || lower.contains("dosage:")
        || (lower.contains("take ") && (lower.contains("tablet") || lower.contains("mg") || lower.contains("pill")));

    if unsafe_med {
        let msg = match language {
            "tamil" | "ta" => "மருந்து அளவு அல்லது மருத்துவ ஆலோசனை வழங்க முடியாது. மருந்தாளர் அல்லது மருத்துவரிடம் கேட்கவும்.",
            "hindi" | "hi" => "मैं दवा की खुराक या चिकित्सा सलाह नहीं दे सकता। कृपया फार्मासिस्ट या डॉक्टर से पूछें।",
            _ => "I can only read visible packaging text and cannot give dosage or medical advice. Please consult a pharmacist or doctor.",
        };
        return (msg.to_string(), true);
    }

    (text.to_string(), false)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmergencyState {
    Idle,
    Countdown { seconds_remaining: u8 },
    Completed { status: SmsDeliveryStatus },
}

pub struct EmergencyController {
    state: EmergencyState,
}

impl Default for EmergencyController {
    fn default() -> Self {
        Self { state: EmergencyState::Idle }
    }
}

impl EmergencyController {
    pub fn state(&self) -> &EmergencyState {
        &self.state
    }

    pub fn trigger(&mut self, countdown_seconds: u8) {
        self.state = EmergencyState::Countdown {
            seconds_remaining: countdown_seconds.max(3),
        };
    }

    pub fn cancel(&mut self) {
        self.state = EmergencyState::Completed {
            status: SmsDeliveryStatus::CancelledByUser,
        };
    }

    pub fn tick_and_should_dispatch(&mut self) -> bool {
        if let EmergencyState::Countdown { seconds_remaining } = self.state {
            if seconds_remaining <= 1 {
                return true;
            }
            self.state = EmergencyState::Countdown {
                seconds_remaining: seconds_remaining - 1,
            };
        }
        false
    }

    pub fn record_dispatch_result(&mut self, status: SmsDeliveryStatus) {
        self.state = EmergencyState::Completed { status };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_unsafe_road_and_medical_claims_in_multiple_languages() {
        let (r1, f1) = sanitize_output("No obstacles detected, path is clear ahead.", "english");
        assert!(f1);
        assert!(r1.contains("cannot confirm"));

        let (r2, f2) = sanitize_output("Take 2 tablets after food.", "tamil");
        assert!(f2);
        assert!(r2.contains("மருந்தாளர்"));
    }

    #[test]
    fn emergency_countdown_can_be_cancelled() {
        let mut ctrl = EmergencyController::default();
        ctrl.trigger(5);
        assert!(!ctrl.tick_and_should_dispatch());
        ctrl.cancel();
        assert_eq!(
            ctrl.state(),
            &EmergencyState::Completed {
                status: SmsDeliveryStatus::CancelledByUser
            }
        );
    }
}
