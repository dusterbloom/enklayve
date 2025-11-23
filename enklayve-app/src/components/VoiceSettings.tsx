import React, { useEffect } from 'react';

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

interface VoiceSettingsProps {
  voiceModels: VoiceModel[];
  downloadProgress: { [key: string]: number };
  isDownloading: boolean;
  activeDownloads: Set<string>;
  onDownloadModel: (modelType: string) => void;
  onDeleteModel: (modelType: string) => void;
  onLoadModels: () => void;
}

const VoiceSettings: React.FC<VoiceSettingsProps> = ({
  voiceModels,
  downloadProgress,
  isDownloading,
  activeDownloads,
  onDownloadModel,
  onDeleteModel,
  onLoadModels,
}) => {
  useEffect(() => {
    onLoadModels();
  }, []);

  return (
    <div className="voice-settings-section">
      <div className="voice-models-grid">
        {voiceModels.map((model) => (
          <div key={model.model_type} className="voice-model-card">
            <div className="model-card-header">
              <h4 className="model-name">{model.name}</h4>
              <span className={`model-card-status ${model.is_available ? 'available' : 'unavailable'}`}>
                {model.is_available ? '✅ Available' : '❌ Not Downloaded'}
              </span>
            </div>
            <p className="model-card-description">{model.description}</p>
            <div className="model-card-meta">
                <span>Size: {model.size_mb.toFixed(1)} MB</span>
            </div>
            <div className="model-card-actions">
              {!model.is_available && (
                <button
                  onClick={() => onDownloadModel(model.model_type)}
                  disabled={activeDownloads.has(model.model_type) || isDownloading}
                  className="download-button"
                >
                  {activeDownloads.has(model.model_type)
                    ? `Downloading... ${downloadProgress[model.model_type] !== undefined ? downloadProgress[model.model_type].toFixed(1) : 0}%`
                    : 'Download'}
                </button>
              )}
              {model.is_available && (
                <button
                  onClick={() => onDeleteModel(model.model_type)}
                  className="delete-button"
                >
                  Delete
                </button>
              )}
            </div>
            {activeDownloads.has(model.model_type) && downloadProgress[model.model_type] !== undefined && (
              <div className="model-card-progress">
                <div
                  className="model-card-progress-fill"
                  style={{ width: `${downloadProgress[model.model_type]}%` }}
                />
              </div>
            )}
          </div>
        ))}
      </div>
      {voiceModels.some(m => !m.is_available) && (
        <p className="voice-warning">
          Download the required voice models to enable full voice functionality.
        </p>
      )}
    </div>
  );
};

export default VoiceSettings;
