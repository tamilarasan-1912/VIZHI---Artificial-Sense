//! Layer 2: Application Core / Orchestrator (`vizhi_core`)
//! Coordinates all 6 isolated engines via typed events, enforces mode persistence,
//! and exposes panic-safe C-ABI FFI functions for Flutter (`flutter_rust_bridge` / `dart:ffi`).

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use thiserror::Error;
use vizhi_data::{DataError, LocalConfig, LocalDatabase};
use vizhi_engine_context::ContextMemory;
use vizhi_engine_navigation::describe_obstacle;
use vizhi_engine_perception::{apply_nms, braille_to_text, evaluate_indian_currency, text_to_braille};
use vizhi_engine_safety::{classify_priority, sanitize_output, stereo_pan};
use vizhi_types::{Detection, HapticPattern, OperatingMode, PrioritizedOutput, PriorityLevel};

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Storage error: {0}")]
    Data(#[from] DataError),
    #[error("Safety disclaimer must be accepted before Blind Mode camera starts")]
    DisclaimerRequired,
}

pub struct VizhiOrchestrator {
    db: LocalDatabase,
    config: LocalConfig,
    context: ContextMemory,
}

impl VizhiOrchestrator {
    pub fn new(db: LocalDatabase) -> Result<Self, CoreError> {
        let config = db.load_config()?;
        Ok(Self {
            db,
            config,
            context: ContextMemory::default(),
        })
    }

    pub fn config(&self) -> &LocalConfig {
        &self.config
    }

    pub fn complete_onboarding(
        &mut self,
        mode: OperatingMode,
        language: &str,
        accepted_disclaimer: bool,
    ) -> Result<LocalConfig, CoreError> {
        self.config.first_launch = false;
        self.config.selected_mode = Some(mode);
        self.config.preferred_language = language.to_string();
        self.config.safety_disclaimer_accepted = accepted_disclaimer;
        self.db.save_config(&self.config)?;
        Ok(self.config.clone())
    }

    pub fn process_detections(
        &mut self,
        raw: &[Detection],
        now_ms: i64,
    ) -> Result<Vec<PrioritizedOutput>, CoreError> {
        if !self.config.safety_disclaimer_accepted {
            return Err(CoreError::DisclaimerRequired);
        }

        let clean = apply_nms(raw, 0.45, 0.45);
        let tracked = self.context.update(clean, now_ms);
        let mut outputs = Vec::new();

        for det in &tracked {
            let priority = classify_priority(det);
            let is_critical = matches!(
                priority,
                PriorityLevel::P0ImmediateDanger | PriorityLevel::P1NearbyHazard
            );
            if !self.context.should_announce(det.track_id, is_critical, now_ms) {
                continue;
            }
            let raw_desc = describe_obstacle(det);
            let (safe_desc, _) = sanitize_output(&raw_desc, &self.config.preferred_language);
            let haptic = match priority {
                PriorityLevel::P0ImmediateDanger => HapticPattern::UrgentDoubleBurst,
                PriorityLevel::P1NearbyHazard => HapticPattern::SoftPulse,
                _ => HapticPattern::None,
            };
            outputs.push(PrioritizedOutput {
                priority,
                interrupt_current: priority == PriorityLevel::P0ImmediateDanger,
                haptic,
                stereo_pan: stereo_pan(det.bbox.direction()),
                spoken_text: safe_desc.clone(),
                visible_text: safe_desc,
            });
        }

        outputs.sort_by_key(|o| o.priority);
        outputs.truncate(3);
        Ok(outputs)
    }
}

fn c_out(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap()).into_raw()
}

/// # Safety
/// `input` must be a valid NUL-terminated UTF-8 string. Never panics across FFI boundary.
#[no_mangle]
pub unsafe extern "C" fn vizhi_text_to_braille_json(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return c_out(r#"{"braille":"","unsupported_chars":[]}"#.to_string());
    }
    let s = CStr::from_ptr(input).to_string_lossy();
    let res = text_to_braille(&s);
    c_out(serde_json::to_string(&res).unwrap_or_else(|_| "{}".to_string()))
}

/// # Safety
/// `input` must be a valid NUL-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn vizhi_braille_to_text_json(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        return c_out(r#"{"text":"","unclear_cell_indices":[]}"#.to_string());
    }
    let s = CStr::from_ptr(input).to_string_lossy();
    let res = braille_to_text(&s);
    c_out(serde_json::to_string(&res).unwrap_or_else(|_| "{}".to_string()))
}

/// # Safety
/// `input` and `lang` must be valid NUL-terminated UTF-8 strings.
#[no_mangle]
pub unsafe extern "C" fn vizhi_sanitize_safety_json(
    input: *const c_char,
    lang: *const c_char,
) -> *mut c_char {
    let text = if input.is_null() { "" } else { &CStr::from_ptr(input).to_string_lossy() };
    let language = if lang.is_null() { "english" } else { &CStr::from_ptr(lang).to_string_lossy() };
    let (clean, flagged) = sanitize_output(text, language);
    c_out(serde_json::json!({ "text": clean, "flagged": flagged }).to_string())
}

#[no_mangle]
pub extern "C" fn vizhi_evaluate_currency_json(
    denomination: u32,
    confidence: f32,
    image_quality_ok: bool,
) -> *mut c_char {
    let denom = if denomination == 0 { None } else { Some(denomination) };
    let res = evaluate_indian_currency(denom, confidence, image_quality_ok);
    c_out(serde_json::to_string(&res).unwrap_or_else(|_| "{}".to_string()))
}

/// # Safety
/// `ptr` must have been returned by a `vizhi_*_json` function.
#[no_mangle]
pub unsafe extern "C" fn vizhi_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}
