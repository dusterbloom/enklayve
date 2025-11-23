import React, { useState, useRef, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

interface VoiceModel {
  model_type: string;
  name: string;
  path: string;
  size_bytes: number;
  size_mb: number;
  description: string;
  download_url: string;
  is_available: boolean;
}

interface VoiceInputProps {
  onTranscription: (text: string) => void;
  onRecordingStatusChange: (isRecording: boolean) => void;
}

const VoiceInput: React.FC<VoiceInputProps> = ({ onTranscription, onRecordingStatusChange }) => {
  const [isRecording, setIsRecording] = useState(false);
  const [voiceModels, setVoiceModels] = useState<VoiceModel[]>([]);
  const [downloadProgress, setDownloadProgress] = useState<{[key: string]: number}>({});
  const [isDownloading, setIsDownloading] = useState(false);
  const mediaRecorderRef = useRef<MediaRecorder | null>(null);
  const audioContextRef = useRef<AudioContext | null>(null);
  const audioProcessorRef = useRef<AudioWorkletNode | ScriptProcessorNode | null>(null);

  // Load voice models on component mount
  useEffect(() => {
    loadVoiceModels();
    
    // Listen for download progress updates
    const unlisten = listen('voice-model-download-progress', (event) => {
      const progress = event.payload as any;
      setDownloadProgress(prev => ({
        ...prev,
        [progress.model_name]: progress.percentage
      }));
    });

    return () => {
      unlisten.then(fn => fn());
    };
  }, []);

  const loadVoiceModels = async () => {
    try {
      const models = await invoke<VoiceModel[]>('get_voice_models');
      setVoiceModels(models);
    } catch (error) {
      console.error('Failed to load voice models:', error);
    }
  };

  const downloadVoiceModel = async (modelType: string) => {
    try {
      setIsDownloading(true);
      await invoke('download_voice_model', { modelType });
      await loadVoiceModels(); // Refresh models after download
    } catch (error) {
      console.error('Failed to download voice model:', error);
      alert(`Failed to download voice model: ${error}`);
    } finally {
      setIsDownloading(false);
    }
  };

  const deleteVoiceModel = async (modelType: string) => {
    if (!confirm('Are you sure you want to delete this voice model?')) {
      return;
    }

    try {
      await invoke('delete_voice_model', { modelType });
      await loadVoiceModels(); // Refresh models after deletion
    } catch (error) {
      console.error('Failed to delete voice model:', error);
      alert(`Failed to delete voice model: ${error}`);
    }
  };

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
        invoke('process_audio_chunk', { chunk: Array.from(pcm16) })
          .then((transcription: any) => {
            if (transcription && transcription.text) {
              onTranscription(transcription.text);
            }
          })
          .catch(console.error);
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
    <div className="voice-input-container">
      <div className="voice-models-section">
        <h4>Voice Models</h4>
        <div className="voice-models-list">
          {voiceModels.map((model) => (
            <div key={model.model_type} className="voice-model-item">
              <div className="model-info">
                <span className="model-name">{model.name}</span>
                <span className="model-size">{model.size_mb.toFixed(1)} MB</span>
                <span className={`model-status ${model.is_available ? 'available' : 'unavailable'}`}>
                  {model.is_available ? '✅ Available' : '❌ Not Downloaded'}
                </span>
              </div>
              <div className="model-actions">
                {!model.is_available && (
                  <button
                    onClick={() => downloadVoiceModel(model.model_type)}
                    disabled={isDownloading}
                    className="download-button"
                  >
                    {downloadProgress[model.name] !== undefined 
                      ? `Downloading... ${downloadProgress[model.name].toFixed(1)}%`
                      : 'Download'
                    }
                  </button>
                )}
                {model.is_available && (
                  <button
                    onClick={() => deleteVoiceModel(model.model_type)}
                    className="delete-button"
                  >
                    Delete
                  </button>
                )}
              </div>
              {downloadProgress[model.name] !== undefined && (
                <div className="progress-bar">
                  <div 
                    className="progress-fill" 
                    style={{ width: `${downloadProgress[model.name]}%` }}
                  />
                </div>
              )}
            </div>
          ))}
        </div>
      </div>

      <div className="voice-recording-section">
        <button
          className={`voice-input-button ${isRecording ? 'recording' : ''}`}
          onClick={isRecording ? stopRecording : startRecording}
          title={isRecording ? 'Stop Recording' : 'Start Voice Input'}
          disabled={!voiceModels.some(m => m.model_type === 'Whisper' && m.is_available)}
        >
          {isRecording ? '🔴 Stop' : '🎤 Voice'}
        </button>
        {!voiceModels.some(m => m.model_type === 'Whisper' && m.is_available) && (
          <p className="voice-warning">
            Please download the Whisper model to use voice input
          </p>
        )}
      </div>
    </div>
  );
};

export default VoiceInput;