//! Navigation Engine (isolated crate — depends ONLY on `vizhi_types`).
//! States uncertainty when depth confidence is low; never claims a path or road is safe.

use vizhi_types::{Detection, RelativeDirection};

pub fn describe_obstacle(det: &Detection) -> String {
    let dir = match det.bbox.direction() {
        RelativeDirection::Left => "on your left",
        RelativeDirection::SlightLeft => "slightly to your left",
        RelativeDirection::Center => "directly ahead",
        RelativeDirection::SlightRight => "slightly to your right",
        RelativeDirection::Right => "on your right",
    };
    if let Some(dist) = det.distance_meters {
        if det.depth_confidence >= 0.45 {
            return format!("{} approximately {:.1} metres {}.", det.label, dist, dir);
        }
    }
    format!("{} {} (distance uncertain).", det.label, dir)
}
