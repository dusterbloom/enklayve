use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use crate::logger;

/// Voice engine for speech recognition and synthesis
pub struct VoiceEngine {
    /// Session ID for tracking voice sessions
    session_id: Option<String>,
    
    /// Current voice session state
    session_state: VoiceSessionState,
    
    /// Audio sample rate (Hz)
    sample_rate: u32,
    
    /// Audio chunk size for processing
    chunk_size: usize,
    
    /// Voice Activity Detection (VAD) settings
    vad_settings: VadSettings,
    
    /// Automatic Speech Recognition (ASR) settings
    asr_settings: AsrSettings,
    
    /// Text-to-Speech (TTS) settings
    tts_settings: TtsSettings,
    
    /// Speaker diarization settings
    speaker_diarization: SpeakerDiarizationSettings,
    
    /// Wake word detector
    wake_word_detector: Option<Arc<Mutex<WakeWordDetector>>>,
    
    /// Audio chunk receiver for streaming pipeline
    audio_rx: Arc<Mutex<Option<mpsc::Receiver<Vec<f32>>>>>,
    
    /// Audio chunk sender for streaming pipeline
    audio_tx: Option<mpsc::Sender<Vec<f32>>>,
    
    /// Transcription result sender
    transcription_tx: Option<mpsc::Sender<TranscriptionResult>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VoiceSessionState {
    /// No active session
    Inactive,
    /// Session is initializing
    Initializing,
    /// Session is active and listening
    Listening,
    /// Session is processing speech
    Processing,
    /// Session is speaking/synthesizing
    Speaking,
    /// Session is stopped
    Stopped,
    /// Session encountered an error
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VadSettings {
    /// Voice Activity Detection enabled
    enabled: bool,
    /// Silence threshold (0.0 to 1.0)
    silence_threshold: f32,
    /// Minimum speech duration in ms
    min_speech_duration: u32,
    /// Speech padding in ms
    speech_padding: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AsrSettings {
    /// Automatic Speech Recognition model path
    model_path: Option<String>,
    /// Language code (e.g., "en", "es", "fr")
    language: String,
    /// Enable real-time transcription
    real_time: bool,
    /// Maximum transcription alternatives
    max_alternatives: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TtsSettings {
    /// Text-to-Speech model path
    pub model_path: Option<String>,
    /// Voice gender (male, female, neutral)
    pub voice_gender: String,
    /// Speaking rate (0.1 to 2.0)
    pub speaking_rate: f32,
    /// Voice pitch (0.0 to 2.0)
    pub pitch: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeakerDiarizationSettings {
    /// Speaker diarization enabled
    enabled: bool,
    /// Number of speakers to detect
    num_speakers: usize,
    /// Minimum speaker duration for identification
    min_speaker_duration: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WakeWordSettings {
    /// Wake word detection enabled
    pub enabled: bool,
    /// Wake words to detect
    pub wake_words: Vec<String>,
    /// Detection confidence threshold (0.0 to 1.0)
    pub confidence_threshold: f32,
    /// Background listening buffer duration in seconds
    pub buffer_duration: u32,
    /// Keyword spotting model path
    pub model_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WakeWordEvent {
    /// Detected wake word
    pub wake_word: String,
    /// Detection confidence score
    pub confidence: f32,
    /// Detection timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Audio buffer position where detected
    pub buffer_position: usize,
}

/// Wake word detector for background keyword spotting
#[derive(Debug)]
pub struct WakeWordDetector {
    /// Detection is active
    is_active: bool,
    /// Circular audio buffer (3 seconds max)
    buffer: CircularBuffer<f32>,
    /// Confidence threshold for detection
    confidence_threshold: f32,
    /// Wake words to detect
    wake_words: Vec<String>,
}

/// Circular buffer for ephemeral audio storage
#[derive(Debug)]
pub struct CircularBuffer<T> {
    buffer: Vec<T>,
    capacity: usize,
    head: usize,
    tail: usize,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: Vec::with_capacity(capacity),
            capacity,
            head: 0,
            tail: 0,
        }
    }
    
    pub fn push(&mut self, item: T) {
        if self.buffer.len() < self.capacity {
            self.buffer.push(item);
        } else {
            // Overwrite oldest data
            self.buffer[self.tail] = item;
            self.tail = (self.tail + 1) % self.capacity;
        }
    }
    
    pub fn as_slice(&self) -> &[T] {
        if self.head <= self.tail {
            &self.buffer[self.head..self.tail]
        } else {
            &self.buffer[self.head..]
                .iter()
                .chain(&self.buffer[..self.tail])
                .collect::<Vec<_>>()
                .as_slice()
        }
    }
    
    pub fn clear(&mut self) {
        self.buffer.clear();
        self.head = 0;
        self.tail = 0;
    }
}

impl WakeWordDetector {
    /// Create new wake word detector
    pub fn new(config: WakeWordSettings) -> Result<Self> {
        Ok(Self {
            is_active: false,
            buffer: CircularBuffer::new((config.buffer_duration as usize) * 16000), // 16kHz sample rate
            confidence_threshold: config.confidence_threshold,
            wake_words: config.wake_words,
        })
    }
    
    /// Start wake word detection
    pub fn start(&mut self) -> Result<()> {
        self.is_active = true;
        self.buffer.clear();
        logger::log_info("Wake word detection started");
        Ok(())
    }
    
    /// Stop wake word detection
    pub fn stop(&mut self) -> Result<()> {
        self.is_active = false;
        self.buffer.clear();
        logger::log_info("Wake word detection stopped");
        Ok(())
    }
    
    /// Process audio chunk for wake word detection
    pub fn process_audio_chunk(&mut self, audio_data: &[f32]) -> Option<WakeWordEvent> {
        if !self.is_active {
            return None;
        }
        
        // Add audio to circular buffer
        for &sample in audio_data {
            self.buffer.push(sample);
        }
        
        // TODO: Run keyword detection on buffer
        // For now, return None (will implement actual detection)
        None
    }
    
    /// Check if wake word detection is active
    pub fn is_active(&self) -> bool {
        self.is_active
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceSession {
    /// Unique session identifier
    pub id: String,
    /// Session creation timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Current session state
    pub state: VoiceSessionState,
    /// Session configuration
    pub config: VoiceSessionConfig,
    /// Transcription results
    pub transcriptions: Vec<TranscriptionResult>,
    /// Audio processing statistics
    pub stats: VoiceSessionStats,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceSessionConfig {
    /// Audio sample rate
    pub sample_rate: u32,
    /// Audio chunk size
    pub chunk_size: usize,
    /// VAD configuration
    pub vad: VadSettings,
    /// ASR configuration
    pub asr: AsrSettings,
    /// TTS configuration
    pub tts: TtsSettings,
    /// Speaker diarization configuration
    pub speaker_diarization: SpeakerDiarizationSettings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranscriptionResult {
    /// Transcription text
    pub text: String,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
    /// Timestamp of transcription
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Speaker identifier (if diarization enabled)
    pub speaker_id: Option<String>,
    /// Start time in milliseconds
    pub start_time: u64,
    /// End time in milliseconds
    pub end_time: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceSessionStats {
    /// Total audio processed in bytes
    pub audio_bytes_processed: u64,
    /// Total speech duration in milliseconds
    pub speech_duration_ms: u64,
    /// Number of speech segments detected
    pub speech_segments: u32,
    /// Average confidence score
    pub average_confidence: f32,
    /// Processing latency in milliseconds
    pub average_latency_ms: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceSessionStatus {
    /// Current session ID (if active)
    pub session_id: Option<String>,
    /// Current session state
    pub state: VoiceSessionState,
    /// Whether voice engine is initialized
    pub initialized: bool,
    /// Current audio sample rate
    pub sample_rate: u32,
    /// Whether microphone is active
    pub microphone_active: bool,
    /// Last transcription result (if any)
    pub last_transcription: Option<TranscriptionResult>,
    /// Session statistics (if active)
    pub stats: Option<VoiceSessionStats>,
}

impl Default for VoiceEngine {
    fn default() -> Self {
        Self {
            session_id: None,
            session_state: VoiceSessionState::Inactive,
            sample_rate: 16000, // Standard for speech recognition
            chunk_size: 1024, // 64ms chunks at 16kHz
            vad_settings: VadSettings::default(),
            asr_settings: AsrSettings::default(),
            tts_settings: TtsSettings::default(),
            speaker_diarization: SpeakerDiarizationSettings::default(),
            audio_rx: Arc::new(Mutex::new(None)),
            audio_tx: None,
            transcription_tx: None,
        }
    }
}

impl Default for VadSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            silence_threshold: 0.3,
            min_speech_duration: 250, // 250ms
            speech_padding: 150, // 150ms
        }
    }
}

impl Default for AsrSettings {
    fn default() -> Self {
        Self {
            model_path: None, // Will be set when model is downloaded
            language: "en".to_string(),
            real_time: true,
            max_alternatives: 3,
        }
    }
}

impl Default for TtsSettings {
    fn default() -> Self {
        Self {
            model_path: None, // Will be set when model is downloaded
            voice_gender: "neutral".to_string(),
            speaking_rate: 1.0,
            pitch: 1.0,
        }
    }
}

impl Default for SpeakerDiarizationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            num_speakers: 2, // Default to 2 speakers
            min_speaker_duration: 1000, // 1 second minimum
        }
    }
}

impl VoiceEngine {
    /// Create a new voice engine instance
    pub fn new() -> Self {
        Self::default()
    }

    /// Initialize voice engine with configuration
    pub fn initialize(&mut self, config: VoiceSessionConfig) -> Result<()> {
        self.sample_rate = config.sample_rate;
        self.chunk_size = config.chunk_size;
        self.vad_settings = config.vad.clone();
        self.asr_settings = config.asr.clone();
        self.tts_settings = config.tts.clone();
        self.speaker_diarization = config.speaker_diarization.clone();
        
        // TODO: Initialize sherpa-rs components when models are available
        logger::log_info(&format!(
            "Voice engine initialized with sample_rate: {}, chunk_size: {}",
            self.sample_rate, self.chunk_size
        ));
        Ok(())
    }

    /// Start a new voice session
    pub fn start_session(&mut self, session_id: String) -> Result<VoiceSession> {
        if self.session_state != VoiceSessionState::Inactive {
            return Err(anyhow!("Voice session already active"));
        }

        let session = VoiceSession {
            id: session_id.clone(),
            created_at: chrono::Utc::now(),
            state: VoiceSessionState::Initializing,
            config: VoiceSessionConfig {
                sample_rate: self.sample_rate,
                chunk_size: self.chunk_size,
                vad: self.vad_settings.clone(),
                asr: self.asr_settings.clone(),
                tts: self.tts_settings.clone(),
                speaker_diarization: self.speaker_diarization.clone(),
            },
            transcriptions: Vec::new(),
            stats: VoiceSessionStats::default(),
        };

        self.session_id = Some(session_id.clone());
        self.session_state = VoiceSessionState::Listening;

        logger::log_info("Voice session started");
        Ok(session)
    }

    /// Stop current voice session
    pub fn stop_session(&mut self) -> Result<()> {
        match &self.session_state {
            VoiceSessionState::Inactive => {
                return Err(anyhow!("No active voice session to stop"));
            }
            _ => {
                self.session_id = None;
                self.session_state = VoiceSessionState::Inactive;
                logger::log_info("Voice session stopped");
                Ok(())
            }
        }
    }

    /// Get current session ID
    pub fn get_session_id(&self) -> Option<&String> {
        self.session_id.as_ref()
    }

    /// Get current session state
    pub fn get_session_state(&self) -> &VoiceSessionState {
        &self.session_state
    }

    /// Update VAD settings
    pub fn update_vad_settings(&mut self, settings: VadSettings) {
        self.vad_settings = settings;
        logger::log_info("VAD settings updated");
    }

    /// Update ASR settings
    pub fn update_asr_settings(&mut self, settings: AsrSettings) {
        self.asr_settings = settings;
        logger::log_info("ASR settings updated");
    }

    /// Get current TTS settings
    pub fn get_tts_settings(&self) -> TtsSettings {
        self.tts_settings.clone()
    }

    /// Update TTS settings
    pub fn update_tts_settings(&mut self, settings: TtsSettings) {
        self.tts_settings = settings;
        logger::log_info("TTS settings updated");
    }

    /// Initialize wake word detection
    pub fn initialize_wake_word_detection(&mut self, config: WakeWordSettings) -> Result<()> {
        logger::log_info("Initializing wake word detection");
        
        // Create wake word detector
        let detector = WakeWordDetector::new(config)?;
        self.wake_word_detector = Some(Arc::new(Mutex::new(detector)));
        
        logger::log_info(&format!(
            "Wake word detection initialized with {} wake words",
            config.wake_words.len()
        ));
        
        Ok(())
    }

    /// Stop wake word detection
    pub fn stop_wake_word_detection(&mut self) -> Result<()> {
        logger::log_info("Stopping wake word detection");
        
        // Stop background processing
        if let Some(detector) = self.wake_word_detector.take() {
            let mut detector_guard = detector.lock().map_err(|_| "Failed to lock wake word detector")?;
            detector_guard.stop();
        }
        
        logger::log_info("Wake word detection stopped");
        Ok(())
    }

    /// Process audio chunk for wake word detection
    pub fn process_wake_word_audio(&mut self, audio_data: &[f32]) -> Option<WakeWordEvent> {
        if let Some(detector) = &self.wake_word_detector {
            let mut detector_guard = detector.lock().map_err(|_| "Failed to lock wake word detector")?;
            detector_guard.process_audio_chunk(audio_data)
        } else {
            None
        }
    }

    /// Check if wake word detection is active
    pub fn is_wake_word_detection_active(&self) -> bool {
        self.wake_word_detector.is_some()
    }

    /// Update speaker diarization settings
    pub fn update_speaker_diarization_settings(&mut self, settings: SpeakerDiarizationSettings) {
        self.speaker_diarization = settings;
        logger::log_info("Speaker diarization settings updated");
    }

    /// Process audio chunk with streaming pipeline
    pub async fn process_audio_chunk(&mut self, audio_data: &[f32]) -> Result<Vec<TranscriptionResult>> {
        logger::log_debug(&format!("Processing audio chunk of {} samples", audio_data.len()));
        
        // Update session statistics
        // TODO: Track actual session stats when session is active
        
        // Send to processing pipeline if active
        if let Some(ref tx) = self.audio_tx {
            let audio_chunk = audio_data.to_vec();
            if let Err(_) = tx.try_send(audio_chunk) {
                logger::log_warn("Audio processing pipeline full, dropping chunk");
            }
        }
        
        // Return current transcriptions (non-blocking for now)
        // TODO: Return actual transcriptions from pipeline
        Ok(Vec::new())
    }

    /// Synthesize speech from text using sherpa-rs TTS
    pub async fn synthesize_speech(&mut self, text: &str) -> Result<Vec<u8>> {
        logger::log_info(&format!("Synthesizing speech for text: {}", text));
        
        // Check if TTS model is available
        if self.tts_settings.model_path.is_none() {
            return Err(anyhow!("TTS model not loaded. Please download a TTS model first."));
        }
        
        // TODO: Initialize sherpa-rs TTS engine when models are available
        // For now, return placeholder audio data (silence)
        logger::log_warn("TTS not yet implemented with sherpa-rs - returning placeholder audio");
        
        // Generate 1 second of silence audio (16kHz, 16-bit PCM)
        let sample_count = self.sample_rate as usize; // 1 second
        let mut audio_data = Vec::with_capacity(sample_count * 2); // 16-bit = 2 bytes
        
        // Generate silence (zero samples)
        for _ in 0..sample_count {
            audio_data.push(0);
            audio_data.push(0);
        }
        
        logger::log_info(&format!("Generated {} bytes of placeholder audio data", audio_data.len()));
        Ok(audio_data)
    }

    /// Get voice engine status
    pub fn get_status(&self) -> VoiceSessionStatus {
        VoiceSessionStatus {
            session_id: self.session_id.clone(),
            state: self.session_state.clone(),
            initialized: true, // Engine is initialized if this method can be called
            sample_rate: self.sample_rate,
            microphone_active: matches!(self.session_state, VoiceSessionState::Listening),
            last_transcription: None, // TODO: Track last transcription from pipeline
            stats: None, // TODO: Return actual session stats
        }
    }
}

impl Default for VoiceSessionConfig {
    fn default() -> Self {
        Self {
            sample_rate: 16000,
            chunk_size: 1024,
            vad: VadSettings::default(),
            asr: AsrSettings::default(),
            tts: TtsSettings::default(),
            speaker_diarization: SpeakerDiarizationSettings::default(),
        }
    }
}

impl Default for VoiceSessionStats {
    fn default() -> Self {
        Self {
            audio_bytes_processed: 0,
            speech_duration_ms: 0,
            speech_segments: 0,
            average_confidence: 0.0,
            average_latency_ms: 0.0,
        }
    }
}

/// Voice engine state for Tauri managed state
pub struct VoiceEngineState {
    pub engine: Arc<Mutex<VoiceEngine>>,
}

impl VoiceEngineState {
    pub fn new() -> Self {
        Self {
            engine: Arc::new(Mutex::new(VoiceEngine::new())),
        }
    }
}

/// Initialize voice engine with Tauri managed state
pub fn init_voice_engine() -> Result<VoiceEngineState> {
    let state = VoiceEngineState::new();
    let engine = state.engine.clone();
    
    // Initialize engine with default config
    let mut engine_guard = engine.try_lock().map_err(|_| anyhow!("Failed to lock voice engine"))?;
    engine_guard.initialize(VoiceSessionConfig::default())?;
    drop(engine_guard);
    
    logger::log_info("Voice engine initialized successfully");
    Ok(state)
}