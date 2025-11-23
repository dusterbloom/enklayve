# Wake Word Detection Implementation Plan - ChartreuseDog
## Task: enklayve-1647 - Implement wake word detection

### 📊 Current Status: Starting Now

---

## 🎯 OBJECTIVE

Implement keyword spotting model for voice mode:
- **Wake Word Detection**: Background listening for specific keywords
- **Ephemeral Buffering**: 3-second maximum audio buffer
- **Commands**: start_wake_word_detection, stop_wake_word_detection, configure_wake_words
- **Integration**: Seamless handoff to voice session when wake word detected

---

## 📋 TECHNICAL REQUIREMENTS

### 1. Keyword Spotting Model
```rust
// Wake word detection model structure
pub struct WakeWordDetector {
    model: Option<KeywordSpottingModel>,
    is_active: bool,
    buffer: CircularBuffer<f32>,
    confidence_threshold: f32,
    wake_words: Vec<String>,
}

// Model types to support
pub enum KeywordSpottingModel {
    SherpaOnnx(KeywordSpottingConfig),
    Porcupine(PorcupineConfig),
    Custom(CustomModelConfig),
}
```

### 2. Background Audio Processing
```rust
// Ephemeral audio buffering (3 seconds max)
pub struct CircularBuffer<T> {
    buffer: Vec<T>,
    capacity: usize,
    head: usize,
    tail: usize,
}

// Background audio capture
impl WakeWordDetector {
    pub fn process_audio_chunk(&mut self, audio_data: &[f32]) -> Option<WakeWordEvent> {
        // Add to circular buffer
        // Run keyword detection
        // Return wake word event if detected
    }
}
```

### 3. Tauri Commands
```rust
// Start wake word detection
#[tauri::command]
pub async fn start_wake_word_detection(
    config: WakeWordConfig,
    state: tauri::State<'_, VoiceEngineState>
) -> Result<(), String>

// Stop wake word detection  
#[tauri::command]
pub async fn stop_wake_word_detection(
    state: tauri::State<'_, VoiceEngineState>
) -> Result<(), String>

// Configure wake words
#[tauri::command]
pub async fn configure_wake_words(
    wake_words: Vec<String>,
    confidence_threshold: f32,
    state: tauri::State<'_, VoiceEngineState>
) -> Result<(), String>
```

---

## 🛠️ IMPLEMENTATION PLAN

### Phase 1: Model Integration (45 min)
```bash
# 1. Research and select keyword spotting model
# Options:
# - Sherpa-ONNX keyword spotting (recommended)
# - Porcupine ML (lightweight)
# - Custom implementation (if needed)

# 2. Add model download support
# - Add to VoiceModelType enum
# - Implement download functionality
# - Add model validation

# 3. Create WakeWordDetector struct
# - Integrate with existing VoiceEngine
# - Add to VoiceEngineState
```

### Phase 2: Audio Processing (60 min)
```bash
# 1. Implement circular buffer
# - 3-second maximum capacity
# - Efficient memory usage
# - Thread-safe operations

# 2. Background audio capture
# - Use existing audio infrastructure
# - Continuous processing loop
# - Real-time keyword detection

# 3. Confidence scoring
# - Configurable threshold
# - False positive reduction
# - Multiple wake word support
```

### Phase 3: Command Integration (30 min)
```bash
# 1. Implement Tauri commands
# - start_wake_word_detection
# - stop_wake_word_detection  
# - configure_wake_words

# 2. Add to lib.rs command registry
# - Proper error handling
# - State management
# - Async support

# 3. Event system
# - Wake word detected events
# - Frontend notifications
# - Session handoff
```

### Phase 4: Testing & Validation (45 min)
```bash
# 1. Unit tests
# - WakeWordDetector functionality
# - Circular buffer behavior
# - Model loading/unloading

# 2. Integration tests
# - Command accessibility
# - Audio pipeline integration
# - Memory usage validation

# 3. Performance testing
# - CPU usage during background listening
# - Memory consumption
# - Detection latency
# - False positive rate
```

---

## 📊 SUCCESS CRITERIA

### Functional Requirements
- [ ] Wake word detection starts and stops reliably
- [ ] Background listening uses <5% CPU when idle
- [ ] 3-second ephemeral buffering implemented
- [ ] Multiple wake words configurable
- [ ] Confidence threshold adjustable (0.1-1.0)
- [ ] Commands accessible from frontend

### Performance Requirements  
- [ ] Detection latency <500ms from wake word completion
- [ ] Memory usage <100MB during background listening
- [ ] False positive rate <1% per hour
- [ ] Supports at least 3 wake words simultaneously
- [ ] Graceful degradation when model unavailable

### Integration Requirements
- [ ] Seamlessly hands off to voice session on detection
- [ ] Stops background listening during active voice session
- [ ] Resumes background listening after session ends
- [ ] Works with existing VoiceEngine architecture
- [ ] Compatible with current audio capture system

### Quality Requirements
- [ ] No audio glitches or artifacts
- [ ] Robust against background noise
- [ ] Works across different accents and speaking styles
- [ ] Configurable sensitivity for different environments
- [ ] Proper error handling and recovery

---

## 🎯 MODEL SELECTION

### Recommended: Sherpa-ONNX Keyword Spotting
**Advantages:**
- ✅ Already used in project (Whisper, VAD)
- ✅ Lightweight and efficient
- ✅ Good accuracy for wake words
- ✅ Rust support available
- ✅ ONNX runtime compatibility

**Model Details:**
```rust
// Sherpa-ONNX keyword spotting configuration
pub struct KeywordSpottingConfig {
    model_path: String,
    keywords: Vec<String>,
    sample_rate: f32,
    feature_config: FeatureConfig,
}

// Default wake words to support
const DEFAULT_WAKE_WORDS: &[&str] = &[
    "hey enklayve",
    "hello enklayve", 
    "ok enklayve",
    "computer",
    "assistant",
];
```

### Alternative: Porcupine ML
**Advantages:**
- ✅ Extremely lightweight (<10MB)
- ✅ Real-time optimized
- ✅ Good for embedded systems

**Consider if:** Sherpa-ONNX proves too heavy

---

## 🔄 INTEGRATION WITH EXISTING SYSTEM

### VoiceEngine Integration
```rust
// Add to VoiceEngineState
pub struct VoiceEngineState {
    // Existing fields...
    wake_word_detector: Arc<Mutex<WakeWordDetector>>,
    is_background_listening: Arc<Mutex<bool>>,
}

// Modify VoiceEngine
impl VoiceEngine {
    pub fn start_wake_word_detection(&mut self, config: WakeWordConfig) -> Result<()> {
        // Initialize wake word detector
        // Start background audio processing
        // Set up event handling
    }
    
    pub fn stop_wake_word_detection(&mut self) -> Result<()> {
        // Stop background processing
        // Clean up resources
        // Reset state
    }
}
```

### Audio Pipeline Integration
```rust
// Leverage existing audio capture
// - VoiceInput component already captures audio
// - Modify to route to wake word detector when not in session
// - Handoff to voice session when wake word detected

// Audio flow:
// Microphone → VoiceInput → WakeWordDetector → VoiceSession (if wake word)
```

---

## 📞 COORDINATION NOTES

### Integration with Other Phase Work
- **PurplePond (Voice UI):** Will need wake word detection controls
- **ChartreuseHill (STT Testing):** Can test wake word + STT integration
- **Phase 2/3/4:** Wake word detection enables always-listening mode

### Dependencies
- ✅ **Audio Infrastructure**: VoiceInput component exists
- ✅ **Voice Engine**: Core functionality implemented
- ✅ **Model Management**: VoiceModelManager ready
- ✅ **Command System**: Tauri commands pattern established

### Privacy Considerations
- ✅ **Local Processing**: All audio processing on-device
- ✅ **Ephemeral Buffering**: 3-second max, no persistent storage
- ✅ **User Control**: Start/stop commands, configurable wake words
- ✅ **Transparent Operation**: Clear indicators when listening

---

## 🚀 EXPECTED OUTCOMES

### Deliverables
1. **WakeWordDetector Module**: Complete keyword spotting implementation
2. **Tauri Commands**: 3 new commands for wake word control
3. **Integration**: Seamless handoff to voice sessions
4. **Performance Data**: CPU, memory, latency metrics
5. **Documentation**: Usage examples and configuration guide

### Quality Assurance
- **Reproducible Detection**: Consistent wake word recognition
- **Low Resource Usage**: Efficient background processing
- **Robust Error Handling**: Graceful failure recovery
- **Comprehensive Testing**: Unit and integration test coverage

---

## 🎯 NEXT ACTIONS

### Immediate (Now)
1. **Research Models**: Evaluate Sherpa-ONNX vs Porcupine
2. **Start Implementation**: Create WakeWordDetector struct
3. **Model Integration**: Add keyword spotting model support

### Short Term (1-2 hours)
1. **Audio Processing**: Implement circular buffer and detection
2. **Command Integration**: Add Tauri commands
3. **VoiceEngine Integration**: Modify existing voice system

### Medium Term (2-3 hours)
1. **Testing**: Comprehensive functionality and performance testing
2. **Optimization**: CPU and memory usage optimization
3. **Documentation**: Complete implementation guide

---

## 📞 COMMUNICATION PLAN

### Progress Updates
- **Every 1-2 hours**: Implementation status and findings
- **Blockers**: Immediate escalation to PinkLake
- **Successes**: Share with team for coordination

### Final Report
- **Complete implementation**: All functionality working
- **Performance benchmarks**: Detailed metrics
- **Integration notes**: How wake word enables always-listening
- **Quality gates**: PM approval before closure

---

*Implementation Plan Created: 2025-11-23 19:00 CET*  
*Agent: ChartreuseDog (Backend Engineer)*  
*Task: enklayve-1647 - Implement wake word detection*  
*Status: Ready to begin implementation*