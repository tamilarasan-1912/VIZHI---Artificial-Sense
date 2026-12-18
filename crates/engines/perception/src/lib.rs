//! Perception Engine (isolated crate — depends ONLY on `vizhi_types`).
//! Fixes applied over skeleton:
//! 1. Currency below confidence threshold asks to reposition instead of guessing.
//! 2. Grade-1 Braille supports capitals (⠠), digits via number indicator (⠼),
//!    punctuation, and explicitly flags unclear/unknown Braille cells.

use serde::{Deserialize, Serialize};
use vizhi_types::Detection;

pub const CURRENCY_CONFIDENCE_THRESHOLD: f32 = 0.78;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurrencyDecision {
    Identified {
        denomination_inr: u32,
        spoken_message: String,
    },
    RepositionNeeded {
        spoken_message: String,
    },
}

/// Evaluates Indian Rupee note classification.
/// SAFETY RULE: Never guess a denomination when confidence < threshold or image quality is poor.
pub fn evaluate_indian_currency(
    denomination: Option<u32>,
    confidence: f32,
    image_quality_ok: bool,
) -> CurrencyDecision {
    if !image_quality_ok {
        return CurrencyDecision::RepositionNeeded {
            spoken_message: "The note is too dark or blurry. Please hold it flat in better light and reposition the camera.".to_string(),
        };
    }

    match denomination {
        Some(d @ (10 | 20 | 50 | 100 | 200 | 500)) if confidence >= CURRENCY_CONFIDENCE_THRESHOLD => {
            CurrencyDecision::Identified {
                denomination_inr: d,
                spoken_message: format!(
                    "This appears to be a {d}-rupee note. Please verify before making a transaction."
                ),
            }
        }
        _ => CurrencyDecision::RepositionNeeded {
            spoken_message: "I am not confident about this note. Please reposition the note flat in good light and try again.".to_string(),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrailleEncodeResult {
    pub braille: String,
    pub unsupported_chars: Vec<char>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrailleDecodeResult {
    pub text: String,
    pub unclear_cell_indices: Vec<usize>,
}

/// Grade-1 Braille encoder supporting letters, capitals (⠠), numbers (⠼ + a-j), and punctuation.
pub fn text_to_braille(input: &str) -> BrailleEncodeResult {
    let mut out = String::new();
    let mut unsupported = Vec::new();
    let mut in_number_mode = false;

    for ch in input.chars() {
        if ch.is_ascii_digit() {
            if !in_number_mode {
                out.push('⠼'); // Grade-1 number indicator
                in_number_mode = true;
            }
            let cell = match ch {
                '1' => '⠁', '2' => '⠃', '3' => '⠉', '4' => '⠙', '5' => '⠑',
                '6' => '⠋', '7' => '⠛', '8' => '⠓', '9' => '⠊', '0' => '⠚',
                _ => unreachable!(),
            };
            out.push(cell);
            continue;
        }

        if in_number_mode && (ch == ' ' || ch.is_ascii_alphabetic()) {
            in_number_mode = false;
        }

        if ch.is_ascii_uppercase() {
            out.push('⠠'); // Grade-1 capital indicator
        }

        let lower = ch.to_ascii_lowercase();
        let mapped = match lower {
            'a' => Some('⠁'), 'b' => Some('⠃'), 'c' => Some('⠉'), 'd' => Some('⠙'), 'e' => Some('⠑'),
            'f' => Some('⠋'), 'g' => Some('⠛'), 'h' => Some('⠓'), 'i' => Some('⠊'), 'j' => Some('⠚'),
            'k' => Some('⠅'), 'l' => Some('⠇'), 'm' => Some('⠍'), 'n' => Some('⠝'), 'o' => Some('⠕'),
            'p' => Some('⠏'), 'q' => Some('⠟'), 'r' => Some('⠗'), 's' => Some('⠎'), 't' => Some('⠞'),
            'u' => Some('⠥'), 'v' => Some('⠧'), 'w' => Some('⠺'), 'x' => Some('⠭'), 'y' => Some('⠽'),
            'z' => Some('⠵'), ' ' => Some('⠀'), '.' => Some('⠲'), ',' => Some('⠂'), '?' => Some('⠦'),
            '!' => Some('⠖'), '-' => Some('⠤'),
            _ => None,
        };

        if let Some(cell) = mapped {
            out.push(cell);
        } else {
            unsupported.push(ch);
        }
    }

    BrailleEncodeResult {
        braille: out,
        unsupported_chars: unsupported,
    }
}

/// Grade-1 Braille decoder with capital/number state tracking and explicit unclear-cell flagging.
pub fn braille_to_text(braille: &str) -> BrailleDecodeResult {
    let mut out = String::new();
    let mut unclear = Vec::new();
    let mut next_upper = false;
    let mut number_mode = false;

    for (idx, cell) in braille.chars().enumerate() {
        match cell {
            '⠠' => {
                next_upper = true;
                number_mode = false;
            }
            '⠼' => {
                number_mode = true;
                next_upper = false;
            }
            '⠀' => {
                out.push(' ');
                number_mode = false;
                next_upper = false;
            }
            _ => {
                if number_mode {
                    let digit = match cell {
                        '⠁' => Some('1'), '⠃' => Some('2'), '⠉' => Some('3'), '⠙' => Some('4'),
                        '⠑' => Some('5'), '⠋' => Some('6'), '⠛' => Some('7'), '⠓' => Some('8'),
                        '⠊' => Some('9'), '⠚' => Some('0'),
                        _ => None,
                    };
                    if let Some(d) = digit {
                        out.push(d);
                        continue;
                    } else {
                        number_mode = false;
                    }
                }

                let ch = match cell {
                    '⠁' => Some('a'), '⠃' => Some('b'), '⠉' => Some('c'), '⠙' => Some('d'), '⠑' => Some('e'),
                    '⠋' => Some('f'), '⠛' => Some('g'), '⠓' => Some('h'), '⠊' => Some('i'), '⠚' => Some('j'),
                    '⠅' => Some('k'), '⠇' => Some('l'), '⠍' => Some('m'), '⠝' => Some('n'), '⠕' => Some('o'),
                    '⠏' => Some('p'), '⠟' => Some('q'), '⠗' => Some('r'), '⠎' => Some('s'), '⠞' => Some('t'),
                    '⠥' => Some('u'), '⠧' => Some('v'), '⠺' => Some('w'), '⠭' => Some('x'), '⠽' => Some('y'),
                    '⠵' => Some('z'), '⠲' => Some('.'), '⠂' => Some(','), '⠦' => Some('?'), '⠖' => Some('!'),
                    '⠤' => Some('-'),
                    _ => None,
                };

                if let Some(mut c) = ch {
                    if next_upper {
                        c = c.to_ascii_uppercase();
                        next_upper = false;
                    }
                    out.push(c);
                } else {
                    unclear.push(idx);
                    out.push('\u{FFFD}');
                    next_upper = false;
                }
            }
        }
    }

    BrailleDecodeResult {
        text: out,
        unclear_cell_indices: unclear,
    }
}

pub fn apply_nms(candidates: &[Detection], iou_threshold: f32, min_conf: f32) -> Vec<Detection> {
    let mut filtered: Vec<Detection> = candidates
        .iter()
        .filter(|d| d.confidence >= min_conf)
        .cloned()
        .collect();
    filtered.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));

    let mut kept: Vec<Detection> = Vec::new();
    for cand in filtered {
        if !kept.iter().any(|k| k.class_id == cand.class_id && k.bbox.iou(&cand.bbox) > iou_threshold) {
            kept.push(cand);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braille_handles_capitals_numbers_and_flags_unclear_cells() {
        let enc = text_to_braille("Bus 21");
        assert!(enc.unsupported_chars.is_empty());
        let dec = braille_to_text(&enc.braille);
        assert_eq!(dec.text, "Bus 21");
        assert!(dec.unclear_cell_indices.is_empty());

        // Unknown Braille cell ⠿ must be flagged, not silently dropped
        let bad = braille_to_text("⠁⠿⠃");
        assert_eq!(bad.unclear_cell_indices, vec![1]);
    }

    #[test]
    fn currency_below_threshold_asks_to_reposition_without_guessing() {
        let decision = evaluate_indian_currency(Some(500), 0.60, true);
        match decision {
            CurrencyDecision::RepositionNeeded { spoken_message } => {
                assert!(!spoken_message.contains("500"));
                assert!(spoken_message.to_lowercase().contains("reposition"));
            }
            _ => panic!("Low-confidence currency must never guess denomination"),
        }
    }
}
