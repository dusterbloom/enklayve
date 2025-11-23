import React, { useRef, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface VoiceInputProps {
  onTranscription: (text: string) => void;
  isRecording: boolean;
  isWhisperModelAvailable: boolean;
}

const VoiceInput: React.FC<VoiceInputProps> = ({
  onTranscription,
  isRecording,
  isWhisperModelAvailable,
}) => {
  const audioContextRef = useRef<AudioContext | null>(null);
  const audioWorkletNodeRef = useRef<AudioWorkletNode | null>(null);
  const mediaStreamRef = useRef<MediaStream | null>(null);

  useEffect(() => {
    const startAudioStream = async () => {
      if (!isWhisperModelAvailable) {
        console.warn('Whisper model not available. Cannot start audio stream.');
        return;
      }
      try {
        const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
        mediaStreamRef.current = stream;
        audioContextRef.current = new (window.AudioContext || (window as any).webkitAudioContext)({ sampleRate: 16000 });
        await audioContextRef.current.audioWorklet.addModule('/public/audio-processor.js'); // Use absolute path

        const source = audioContextRef.current.createMediaStreamSource(stream);
        const workletNode = new AudioWorkletNode(audioContextRef.current, 'audio-processor');

        workletNode.port.onmessage = (event) => {
          invoke('process_audio_chunk', { chunk: Array.from(event.data) })
            .then((transcription: any) => {
              if (transcription && transcription.text) {
                onTranscription(transcription.text);
              }
            })
            .catch(console.error);
        };

        source.connect(workletNode);
        workletNode.connect(audioContextRef.current.destination);
        audioWorkletNodeRef.current = workletNode;

      } catch (error) {
        console.error('Error starting recording:', error);
        alert('Could not start microphone. Please ensure permissions are granted.');
      }
    };

    const stopAudioStream = () => {
      if (mediaStreamRef.current) {
        mediaStreamRef.current.getTracks().forEach(track => track.stop());
      }
      if (audioContextRef.current) {
        audioContextRef.current.close();
        audioContextRef.current = null;
      }
      if (audioWorkletNodeRef.current) {
        audioWorkletNodeRef.current.disconnect();
        audioWorkletNodeRef.current = null;
      }
    };

    if (isRecording) {
      startAudioStream();
    } else {
      stopAudioStream();
    }

    return () => {
      stopAudioStream();
    };
  }, [isRecording, isWhisperModelAvailable, onTranscription]); // Depend on isRecording and isWhisperModelAvailable

  return null; // This component does not render any UI
};

export default VoiceInput;