import React from 'react';

interface VoiceControlsProps {
  isRecording: boolean;
  onStartRecording: () => void;
  onStopRecording: () => void;
  transcription: string;
  onSpeak: (text: string) => void;
  // New props for the main chat input
  onAskQuestion: () => void;
  question: string;
  setQuestion: (text: string) => void;
  isLoading: boolean;
}

const VoiceControls: React.FC<VoiceControlsProps> = ({
  isRecording,
  onStartRecording,
  onStopRecording,
  transcription,
  onSpeak,
  onAskQuestion, // New prop
  question,      // New prop
  setQuestion,   // New prop
  isLoading,     // New prop
}) => {
  const [ttsInput, setTtsInput] = React.useState('');

  const handleSpeak = () => {
    if (ttsInput.trim()) {
      onSpeak(ttsInput);
      setTtsInput('');
    }
  };

  return (
    <div className="voice-controls-container">
      <div className="voice-controls-header">
        <h3>Voice Session</h3>
        <span className={`voice-session-status ${isRecording ? 'active' : 'inactive'}`}>
          {isRecording ? 'Active' : 'Inactive'}
        </span>
      </div>
      <div className="voice-session-buttons">
        <button
          onClick={onStartRecording}
          disabled={isRecording}
          className="start-button"
        >
          Start Session
        </button>
        <button
          onClick={onStopRecording}
          disabled={!isRecording}
          className="stop-button"
        >
          Stop Session
        </button>
      </div>
      <div className="voice-transcription-display">
        <p>{transcription || 'Transcription will appear here...'}</p>
      </div>
      <div className="tts-input-area">
        <input
          type="text"
          value={ttsInput}
          onChange={(e) => setTtsInput(e.target.value)}
          placeholder="Type text to speak..."
          disabled={isRecording} // Disable TTS input during recording
        />
        <button onClick={handleSpeak} disabled={!ttsInput.trim() || isRecording}>Speak</button> {/* Disable Speak button during recording */}
      </div>

      {/* New chat input area */}
      <div className="main-chat-input-area">
        <input
          type="text"
          placeholder="Ask a question..."
          value={question}
          onChange={(e) => setQuestion(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && onAskQuestion()}
          disabled={isLoading || isRecording} // Disable if loading or recording
          className="main-question-input"
        />
        <button onClick={onAskQuestion} disabled={isLoading || isRecording}>
          Ask
        </button>
      </div>
    </div>
  );
};

export default VoiceControls;
