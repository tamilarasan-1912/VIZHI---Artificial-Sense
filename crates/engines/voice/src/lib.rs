//! Voice Engine (isolated crate — depends ONLY on `vizhi_types`).
//! Deaf Mode sound alerts with uncertainty phrasing & speaker separation (Speaker 1, Speaker 2).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoundEvent {
    FireAlarm,
    VehicleHorn,
    AmbulanceSiren,
    Doorbell,
    BabyCrying,
    GlassBreaking,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundAlert {
    pub event: SoundEvent,
    pub confidence: f32,
    pub urgent: bool,
    pub text: String,
}

pub fn classify_sound_alert(event: SoundEvent, confidence: f32) -> Option<SoundAlert> {
    if confidence < 0.50 {
        return None;
    }
    let (urgent, label) = match event {
        SoundEvent::FireAlarm => (true, "Fire alarm"),
        SoundEvent::VehicleHorn => (true, "Vehicle horn"),
        SoundEvent::AmbulanceSiren => (true, "Emergency vehicle siren"),
        SoundEvent::Doorbell => (false, "Doorbell"),
        SoundEvent::BabyCrying => (false, "Baby crying"),
        SoundEvent::GlassBreaking => (true, "Glass-breaking sound"),
    };
    let text = if confidence >= 0.75 {
        format!("{label} detected.")
    } else {
        format!("Possible {label} detected (uncertain).")
    };
    Some(SoundAlert { event, confidence, urgent, text })
}

#[derive(Default)]
pub struct SpeakerSeparator {
    clusters: Vec<u32>,
}

impl SpeakerSeparator {
    pub fn label_for_cluster(&mut self, cluster_id: u32) -> String {
        if let Some(pos) = self.clusters.iter().position(|&c| c == cluster_id) {
            format!("Speaker {}", pos + 1)
        } else {
            self.clusters.push(cluster_id);
            format!("Speaker {}", self.clusters.len())
        }
    }
}
