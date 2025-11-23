import React, { useState, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface VoiceInputProps {
  onTranscription: (text: string) => void;
  onRecordingStatusChange: (isRecording: boolean) => void;
}

const VoiceInput: React.FC<VoiceInputProps> = ({ onTranscription, onRecordingStatusChange }) => {
  const [isRecording, setIsRecording] = useState(false);
  const mediaRecorderRef = useRef<MediaRecorder | null>(null);
  const audioContextRef = useRef<AudioContext | null>(null);
  const audioProcessorRef = useRef<AudioWorkletNode | ScriptProcessorNode | null>(null);

  const startRecording = async () => {
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      audioContextRef.current = new (window.AudioContext || (window as any).webkitAudioContext)({ sampleRate: 16000 });
      const source = audioContextRef.current.createMediaStreamSource(stream);

      // Using ScriptProcessorNode for broader browser compatibility, though AudioWorkletNode is preferred for performance
      const scriptProcessor = audioContextRef.current.createScriptProcessor(4096, 1, 1);
      scriptProcessor.onaudioprocess = (event) => {
        const inputData = event.inputBuffer.getChannelData(0);
        // Convert Float32Array to Int16Array for Rust backend
        const pcm16 = new Int16Array(inputData.length);
        for (let i = 0; i < inputData.length; i++) {
          pcm16[i] = Math.max(-1, Math.min(1, inputData[i])) * 0x7FFF;
        }
        // Send PCM chunks to Rust backend (assuming a 'process_audio_chunk' command)
        invoke('process_audio_chunk', { chunk: Array.from(pcm16) }).catch(console.error);
      };

      source.connect(scriptProcessor);
      scriptProcessor.connect(audioContextRef.current.destination);
      audioProcessorRef.current = scriptProcessor;

      setIsRecording(true);
      onRecordingStatusChange(true);

      // Placeholder for real-time transcription from backend
      // listen('transcription-update', (event) => onTranscription(event.payload));

    } catch (error) {
      console.error('Error starting recording:', error);
      alert('Could not start microphone. Please ensure permissions are granted.');
    }
  };

  const stopRecording = () => {
    if (audioContextRef.current) {
      audioContextRef.current.close();
      audioContextRef.current = null;
    }
    if (audioProcessorRef.current) {
      audioProcessorRef.current.disconnect();
      audioProcessorRef.current = null;
    }
    if (mediaRecorderRef.current) {
      mediaRecorderRef.current.stop();
      mediaRecorderRef.current = null;
    }
    setIsRecording(false);
    onRecordingStatusChange(false);
  };

  return (
    <button
      className={`voice-input-button ${isRecording ? 'recording' : ''}`}
      onClick={isRecording ? stopRecording : startRecording}
      title={isRecording ? 'Stop Recording' : 'Start Voice Input'}
    >
      {isRecording ? '🔴 Stop' : '🎤 Voice'}
    </button>
  );
};

export default VoiceInput;