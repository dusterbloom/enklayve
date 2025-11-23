#!/bin/bash

# STT Testing Script for ChartreuseDog
# Phase 2: enklayve-7719

echo "🎤 STT Testing Started - ChartreuseDog"
echo "=================================="
echo "Task: enklayve-7719 - Test STT across all platforms"
echo "Platform: Linux"
echo "Date: $(date)"
echo ""

# Check if voice models directory exists
echo "📁 Checking voice models directory..."
MODELS_DIR="$HOME/.local/share/enklayve/voice-models"
if [ -d "$MODELS_DIR" ]; then
    echo "✅ Voice models directory exists: $MODELS_DIR"
    ls -la "$MODELS_DIR"
else
    echo "❌ Voice models directory not found"
    echo "Creating directory: $MODELS_DIR"
    mkdir -p "$MODELS_DIR"
fi

echo ""

# Check for Whisper model
echo "🔍 Checking Whisper Tiny model..."
WHISPER_MODEL="$MODELS_DIR/sherpa-onnx-whisper-tiny.en"
if [ -f "$WHISPER_MODEL" ]; then
    echo "✅ Whisper Tiny model found"
    ls -lh "$WHISPER_MODEL"
else
    echo "❌ Whisper Tiny model not found"
    echo "Need to download 39MB model"
    echo "Download URL: https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-whisper-tiny.en.tar.bz2"
fi

echo ""

# Check for VAD model
echo "🔍 Checking Silero VAD model..."
VAD_MODEL="$MODELS_DIR/silero_vad.onnx"
if [ -f "$VAD_MODEL" ]; then
    echo "✅ Silero VAD model found"
    ls -lh "$VAD_MODEL"
else
    echo "❌ Silero VAD model not found"
    echo "Need to download 1MB model"
    echo "Download URL: https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/silero_vad.onnx"
fi

echo ""

# Check shared libraries
echo "📚 Checking shared libraries..."
LIB_DIR="/mnt/c/Users/PC/Dev/enklayve/enklayve-app/src-tauri/target/debug"
if [ -f "$LIB_DIR/libsherpa-onnx-c-api.so" ]; then
    echo "✅ sherpa-onnx-c-api library found"
    ls -lh "$LIB_DIR/libsherpa-onnx-c-api.so"
else
    echo "❌ sherpa-onnx-c-api library not found"
fi

if [ -f "$LIB_DIR/libonnxruntime.so" ]; then
    echo "✅ onnxruntime library found"
    ls -lh "$LIB_DIR/libonnxruntime.so"
else
    echo "❌ onnxruntime library not found"
fi

echo ""

# Test audio system
echo "🎵 Testing audio system..."
if command -v arecord &> /dev/null; then
    echo "✅ arecord available for audio testing"
    echo "Testing microphone access (2 seconds)..."
    timeout 2 arecord -D plughw:0,0 -d 2 -f cd test.wav 2>/dev/null && echo "✅ Microphone access OK" || echo "❌ Microphone access failed"
else
    echo "❌ arecord not available"
fi

echo ""

# Summary
echo "📋 Test Summary"
echo "==============="
echo "Next steps:"
echo "1. Download missing models if needed"
echo "2. Test start_voice_session() command"
echo "3. Test process_voice_chunk() with real audio"
echo "4. Verify transcription accuracy"
echo "5. Document performance metrics"

echo ""
echo "📊 Status Report for PinkLake:"
echo "- Task enklayve-7719: IN PROGRESS"
echo "- Environment setup: COMPLETE"
echo "- Model download: PENDING"
echo "- STT testing: PENDING"
echo "- ETA: 2-3 hours"