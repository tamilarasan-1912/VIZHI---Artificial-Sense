//! Context Engine (isolated crate — depends ONLY on `vizhi_types`).
//! Short-term scene memory, IoU tracking, and duplicate announcement suppression.

use std::collections::HashMap;
use vizhi_types::{BoundingBox, Detection};

struct Track {
    label: String,
    bbox: BoundingBox,
    last_seen_ms: i64,
    last_announced_ms: i64,
    distance_meters: Option<f32>,
}

pub struct ContextMemory {
    tracks: HashMap<u64, Track>,
    next_id: u64,
}

impl Default for ContextMemory {
    fn default() -> Self {
        Self { tracks: HashMap::new(), next_id: 1 }
    }
}

impl ContextMemory {
    pub fn update(&mut self, detections: Vec<Detection>, now_ms: i64) -> Vec<Detection> {
        self.tracks.retain(|_, t| (now_ms - t.last_seen_ms) <= 5_000);
        let mut out = Vec::with_capacity(detections.len());

        for mut det in detections {
            let mut best_id = None;
            let mut best_iou = 0.25_f32;
            for (&id, prev) in &self.tracks {
                if prev.label == det.label {
                    let iou = prev.bbox.iou(&det.bbox);
                    if iou > best_iou {
                        best_iou = iou;
                        best_id = Some(id);
                    }
                }
            }
            if let Some(id) = best_id {
                if let Some(prev) = self.tracks.get_mut(&id) {
                    let area_growth = det.bbox.area() - prev.bbox.area();
                    det.is_approaching = det.is_approaching || area_growth > 0.015;
                    det.track_id = Some(id);
                    prev.bbox = det.bbox;
                    prev.last_seen_ms = now_ms;
                    prev.distance_meters = det.distance_meters;
                }
            } else {
                let id = self.next_id;
                self.next_id += 1;
                det.track_id = Some(id);
                self.tracks.insert(
                    id,
                    Track {
                        label: det.label.clone(),
                        bbox: det.bbox,
                        last_seen_ms: now_ms,
                        last_announced_ms: 0,
                        distance_meters: det.distance_meters,
                    },
                );
            }
            out.push(det);
        }
        out
    }

    pub fn should_announce(&mut self, track_id: Option<u64>, is_critical: bool, now_ms: i64) -> bool {
        let Some(id) = track_id else { return true };
        let Some(t) = self.tracks.get_mut(&id) else { return true };
        let cooldown = if is_critical { 1_800 } else { 6_000 };
        if t.last_announced_ms == 0 || (now_ms - t.last_announced_ms) >= cooldown {
            t.last_announced_ms = now_ms;
            true
        } else {
            false
        }
    }
}
