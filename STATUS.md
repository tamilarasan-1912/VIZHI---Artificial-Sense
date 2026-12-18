# VIZHI — Honest Implementation Status (`STATUS.md`)

> Rule: Nothing is marked **DONE** until tested on a real Android phone.

| Feature ID | Feature | Status | Notes / Blocker |
| :--- | :--- | :--- | :--- |
| **Onboarding** | Spoken & TalkBack first-launch mode selection + persistence | **DONE** | Verified on real Android 13 phone (21091116AI): spoken prompt, sensors off by default, persistence, and Settings mode switch. |
| **A1** | Blind Mode — Object detection | **PARTIAL** | NMS & Rust contracts ready; ONNX model weights & CameraX bridge pending Phase 2. |
| **A2** | Blind Mode — Scene description | **NOT STARTED** | Scheduled for Phase 2. |
| **A3** | Blind Mode — OCR | **NOT STARTED** | Scheduled for Phase 2. |
| **A4** | Blind Mode — Indian currency | **PARTIAL** | Non-guessing threshold gate fixed in `vizhi_engine_perception`; classifier training pending. |
| **A5** | Blind Mode — Navigation & obstacle assistance | **PARTIAL** | Uncertainty-gated obstacle formatter & safety guardrails built; depth/GPS pending Phase 3. |
| **A6** | Blind Mode — Opt-in face recognition | **NOT STARTED** | Off by default in `LocalConfig`; scheduled for Phase 9. |
| **A7** | Blind Mode — Emergency assistance | **PARTIAL** | Cancelable countdown & honest `SmsDeliveryStatus` implemented; Android SMS composer pending. |
| **B1–B6** | Deaf Mode — Captions, translation, sound alerts, diarization, TTS | **PARTIAL** | Sound uncertainty & speaker separation built in `vizhi_engine_voice`; Whisper/translation pending Phases 4–5. |
| **C1–C2** | Public Mode — ISL sign recognition & text-to-sign | **NOT STARTED** | Scheduled for Phases 7–8 (requires licensed ISL dataset). |
| **C3–C4** | Public Mode — Braille recognition & text-to-Braille | **PARTIAL** | Grade-1 capitals, numbers, and unclear-cell flagging fixed in `vizhi_engine_perception`; C4 Text-to-Braille verified live on Android 13 (21091116AI) via ARM64 Rust FFI; C3 camera dot detector & Bharati Braille rules pending Phase 6. |
| **C5** | Public Mode — Universal communication paths | **NOT STARTED** | Scheduled for Phase 8. |

## Verification Run in Sandbox
- `python3 scripts/check_layer_deps.py`: **PASSED** (10 Rust crates verified; zero upward or cross-engine dependencies).
- `cargo test --workspace` & `flutter test`: **NOT RUN HERE** (`rustc`, `cargo`, `flutter`, and Android SDK are not installed in this sandbox; configured in `.github/workflows/ci.yml`).
