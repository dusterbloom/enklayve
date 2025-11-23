# Voice Conversation Loop Testing Plan - ChartreuseDog
## Task: enklayve-f3e9 - Test full voice conversation loop

### 📊 Current Status: Starting Now

---

## 🎯 OBJECTIVE

Test complete STT → TTS conversation loop on all platforms:
- **Speech-to-Text**: Whisper Tiny + VAD integration
- **Text-to-Speech**: VITS LJSpeech model synthesis  
- **Interrupt Handling**: Stop TTS when user speaks
- **Audio Quality**: Latency, clarity, and performance metrics
- **Cross-Platform**: Linux, Windows, macOS compatibility

---

## 📋 TESTING SCENARIOS

### 1. Basic Conversation Loop
```bash
# Test flow: User speaks → Transcription → TTS Response
1. Start voice session
2. Speak test phrase: "Hello, what time is it?"
3. Verify STT transcription accuracy
4. Trigger TTS response: "The current time is..."
5. Verify audio output quality
6. Measure end-to-end latency
```

### 2. Interrupt Scenarios
```bash
# Test: User speaks during TTS playback
1. Start TTS synthesis of long text
2. Speak interrupt phrase during playback
3. Verify TTS stops immediately
4. Verify STT processes interrupt correctly
5. Verify conversation flow continues
```

### 3. Performance Benchmarks
```bash
# Metrics to collect:
- STT Latency: Audio input → Transcription result
- TTS Latency: Text input → Audio output
- Memory Usage: Peak RAM during active session
- CPU Usage: Processing load during conversation
- Model Loading Time: Cold start vs warm start
```

### 4. Audio Quality Assessment
```bash
# STT Quality Tests:
- Accuracy with different accents
- Background noise handling
- Multiple speaker detection
- False positive/negative rates

# TTS Quality Tests:
- Audio clarity and naturalness
- Speaking rate variations (0.5x, 1.0x, 1.5x)
- Pitch variations (low, normal, high)
- Voice gender differences (male/female/neutral)
```

---

## 🛠️ TESTING METHODOLOGY

### Platform Testing
**Current Environment:** Linux (available now)
**Target Platforms:**
- ✅ Linux - Ready to test immediately
- ⏳ Windows - Need access or coordination
- ⏳ macOS - Need access or coordination

### Test Automation
```bash
# Test scripts to create:
1. conversation_loop_test.sh - Automated end-to-end testing
2. interrupt_scenario_test.sh - Interrupt handling validation
3. performance_benchmark.sh - Metrics collection
4. audio_quality_test.sh - Quality assessment
```

### Manual Testing
```bash
# Interactive testing workflow:
1. Start Tauri dev server
2. Open browser to localhost:1420
3. Use Voice UI components (PurplePond's work)
4. Test real microphone input
5. Document results with screenshots/logs
```

---

## 📊 SUCCESS CRITERIA

### Functional Requirements
- [ ] Voice session starts and stops reliably
- [ ] STT transcribes speech with >90% accuracy
- [ ] TTS synthesizes clear audio output
- [ ] Interrupt scenarios work correctly
- [ ] Conversation loop maintains state
- [ ] No memory leaks or crashes

### Performance Requirements  
- [ ] STT latency <2 seconds for short phrases
- [ ] TTS synthesis <1 second for short sentences
- [ ] Memory usage <500MB during active session
- [ ] CPU usage <50% during processing
- [ ] Model loading <5 seconds on warm start

### Quality Requirements
- [ ] Audio output clear and intelligible
- [ ] Voice settings (rate/pitch/gender) produce noticeable differences
- [ ] Background noise handled gracefully
- [ ] Multiple accents supported reasonably

### Platform Requirements
- [ ] Linux: Full functionality verified
- [ ] Windows: Basic functionality tested (if available)
- [ ] macOS: Basic functionality tested (if available)

---

## 🚀 IMPLEMENTATION PLAN

### Phase 1: Environment Setup (15 min)
```bash
# 1. Verify current models are available
ls -la /home/peppi/.local/share/enklayve/voice-models/

# 2. Test basic voice engine startup
cd /mnt/c/Users/PC/Dev/enklayve/enklayve-app
npm run tauri dev

# 3. Verify Tauri commands are accessible
# Test: get_voice_models, start_voice_session, synthesize_speech
```

### Phase 2: Basic Loop Testing (45 min)
```bash
# 1. STT → TTS basic flow
# 2. Session management testing
# 3. Error handling validation
# 4. Basic performance measurement
```

### Phase 3: Advanced Scenarios (60 min)
```bash
# 1. Interrupt handling tests
# 2. Voice settings variations
# 3. Audio quality assessment
# 4. Edge case testing
```

### Phase 4: Performance Analysis (30 min)
```bash
# 1. Collect comprehensive metrics
# 2. Create performance report
# 3. Document optimization opportunities
# 4. Platform comparison (if multiple available)
```

---

## 📞 COORDINATION NOTES

### Integration with Other Phase 2 Work
- **PurplePond (Voice UI):** Test integration with VoiceSettings/VoiceControls components
- **ChartreuseHill (STT Testing):** Coordinate on STT functionality, avoid duplication
- **PinkLake (PM):** Regular progress reports, blocker escalation

### Dependencies
- ✅ **Memory Bug Fixed:** tar.bz2 extraction working
- ✅ **Models Available:** Whisper Tiny, Silero VAD, VITS LJSpeech
- ✅ **Voice Engine:** Core functionality implemented
- ✅ **Tauri Commands:** All voice commands exposed

### Blockers & Mitigations
- **Platform Access:** May not have Windows/macOS - coordinate with team
- **Microphone Access:** Linux audio permissions - test with arecord
- **Model Loading:** Large models may take time - plan for warm starts

---

## 📈 EXPECTED OUTCOMES

### Deliverables
1. **Test Report:** Comprehensive results with metrics
2. **Performance Data:** Latency, memory, CPU measurements
3. **Bug Reports:** Any issues found with reproduction steps
4. **Integration Notes:** How voice components work together
5. **Platform Matrix:** Feature support per platform

### Quality Assurance
- **Reproducible Tests:** Clear test procedures
- **Measured Results:** Quantitative performance data
- **Documentation:** Complete testing guide
- **Coordination:** Seamless team integration

---

## 🎯 NEXT ACTIONS

### Immediate (Now)
1. **Start Tauri dev server** and verify functionality
2. **Test basic STT** with existing models
3. **Test basic TTS** with VITS model
4. **Measure baseline performance**

### Short Term (1-2 hours)
1. **Complete conversation loop testing**
2. **Test interrupt scenarios**
3. **Verify voice settings work**
4. **Document all findings**

### Medium Term (2-3 hours)
1. **Performance optimization analysis**
2. **Cross-platform testing** (if possible)
3. **Comprehensive test report**
4. **Task completion and handoff**

---

## 📞 COMMUNICATION PLAN

### Progress Updates
- **Every 1-2 hours:** Status and findings
- **Blockers:** Immediate escalation to PinkLake
- **Successes:** Share with team for coordination

### Final Report
- **Complete test results:** All scenarios documented
- **Performance benchmarks:** Detailed metrics
- **Recommendations:** Optimization opportunities
- **Quality gates:** PM approval before closure

---

*Test Plan Created: 2025-11-23 18:00 CET*  
*Agent: ChartreuseDog (Backend Engineer)*  
*Task: enklayve-f3e9 - Test full voice conversation loop*  
*Status: Ready to begin implementation*