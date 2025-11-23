Implementation Plan: Ultra Low-Latency Voice Mode with sherpa-rs

Phase 1: Foundation & STT (Weeks 1-2)

Backend (Rust):
- Add sherpa-rs dependency to Cargo.toml with vad, asr, tts, speaker-id features
- Create voice.rs module with VoiceEngine struct (VAD + STT initially)
- Implement model download system for speech models (similar to LLM downloads)
- Add Tauri commands: start_voice_session, process_voice_chunk, stop_voice_session, get_voice_models, download_voice_model
- Set up audio chunk processing pipeline with tokio channels for streaming
- Initialize VoiceEngine in lib.rs and add to managed state
- Support all 3 Whisper model sizes (tiny/base/medium) with user selection

Frontend (React/TypeScript):
- Create VoiceInput component with microphone button
- Implement Web Audio API audio capture (getUserMedia, AudioContext)
- Add real-time transcription display UI
- Implement audio chunking and PCM data transfer to Rust
- Add voice activity indicator (recording animation)

Testing:
- Test audio capture on macOS, Windows, Linux
- Verify transcription accuracy with various accents
- Test model switching (tiny/base/medium)

*****DONE IN 1 HOUR******* Logged at 12:06 23/11/2025

Phase 2: TTS & Full Voice Conversations (Weeks 3-4)

Backend (Rust):
- Add TTS engine to VoiceEngine struct
- Implement synthesize_speech command for text-to-audio conversion
- Set up audio streaming from Rust to frontend (emit audio chunks)
- Integrate TTS with existing LLM streaming pipeline (convert tokens → audio)
- Add voice settings module: TTS voice selection (male/female), speaking rate, pitch

Frontend (React/TypeScript):
- Create AudioPlayer component for TTS playback
- Implement audio buffering for smooth playback
- Add interrupt handling (stop TTS when user starts speaking)
- Create voice conversation UI mode (toggle between text/voice)
- Add visual feedback for "AI is speaking" state

Testing:
- Test full voice conversation loop on all platforms
- Test interrupt scenarios (user speaks while AI is talking)
- Verify audio quality and latency

Phase 3: Speaker Diarization (Weeks 5-6)

Backend (Rust):
- Add speaker identification model to VoiceEngine
- Create speaker enrollment system (register new speakers with audio samples)
- Implement speaker database (HashMap or SQLite table for embeddings)
- Add commands: enroll_speaker, identify_speaker, list_speakers, delete_speaker
- Modify conversation storage to include speaker_id in messages table

Frontend (React/TypeScript):
- Create speaker enrollment UI (record voice samples)
- Add speaker management settings panel (list, rename, delete speakers)
- Display speaker tags in conversation history
- Add multi-user conversation mode indicator

Database:
- Extend messages table with speaker_id column
- Add speakers table for metadata (name, enrollment_date, sample_count)

Testing:
- Test speaker identification accuracy
- Test multi-speaker conversations
- Verify speaker data persistence

Phase 4: Wake Word Detection (Weeks 7-8)

Backend (Rust):
- Add keyword spotting model to VoiceEngine
- Implement background listening mode with buffering
- Add commands: start_wake_word_detection, stop_wake_word_detection, configure_wake_words
- Implement ephemeral audio buffer (privacy: only keep last 3 seconds)
- Add configurable keywords ("Hey Enklayve", "Enklayve", custom phrases)

Frontend (React/TypeScript):
- Create wake word settings panel (enable/disable, keyword selection)
- Add always-listening mode indicator (clear privacy UI)
- Implement permission request flow for continuous microphone access
- Add notification when wake word is detected

Privacy & Security:
- Document wake word privacy model in UI
- Add opt-in consent dialog
- Implement audio buffer management (never stored, only in RAM)
- Add settings to disable background listening

Testing:
- Test wake word detection accuracy in various noise conditions
- Test false positive rate
- Verify privacy: no audio storage when background listening

Phase 5: Push-to-Talk Integration (Week 9)

Frontend (React/TypeScript):
- Implement both activation modes (button and wake word)
- Add keyboard shortcut for push-to-talk (e.g., Space bar hold)
- Create settings toggle: "Activation Method" (Button Only / Wake Word Only / Hybrid)
- Add mode-specific UI indicators

Testing:
- Test mode switching
- Verify keyboard shortcuts work across all platforms
- Test accessibility features

Phase 6: Cross-Platform Polish & Optimization (Weeks 10-11)

All Platforms:
- Add platform-specific permission handling (macOS microphone entitlement, Windows manifest)
- Optimize audio buffer sizes for each platform
- Test on various hardware (different CPUs, RAM configurations)
- Performance profiling and optimization
- Add telemetry for latency monitoring (local only)

Settings & Configuration:
- Create comprehensive voice settings panel:
- Model selection (Whisper tiny/base/medium)
- TTS voice (male/female, multiple options)
- Speaking rate and pitch
- Activation method
- Wake words
- Speaker diarization on/off
- Export/import voice settings
- Voice model management (download, delete, update)

Documentation:
- Update CLAUDE.md with voice architecture
- Add user documentation for voice features
- Create troubleshooting guide for audio issues

Testing:
- Full end-to-end testing on all platforms
- Stress testing (long conversations, multiple speakers)
- Edge case testing (poor audio quality, background noise)
- Accessibility testing

Key Technical Decisions:

1. Audio Capture: Web Audio API (frontend) for simplicity and cross-platform compatibility
2. Model Storage: Same directory as LLM models via dirs crate
3. Streaming: Use Tauri events for audio chunks (both directions)
4. Threading: Dedicated thread pool for VAD/STT/TTS to avoid blocking LLM inference
5. GPU: Keep speech models on CPU, LLM stays on GPU (Metal/CUDA)
6. Sample Rate: 16kHz standard for all speech processing
7. Default Models: Whisper base (75MB), VITS TTS (50MB), Silero VAD (1MB)

Estimated Total Effort:

- 11 weeks (1 developer full-time)
- ~2,500-3,500 lines of Rust code
- ~800-1,200 lines of TypeScript/React code
- Additional 300-500MB disk space for speech models
- Additional 100-300MB RAM at runtime

Deliverables:

- Full voice conversation mode with STT + TTS
- Multi-user speaker diarization
- Hybrid activation (push-to-talk + wake word)
- User-selectable model quality (tiny/base/medium)
- Cross-platform support (macOS, Windows, Linux)
- Comprehensive settings and privacy controls