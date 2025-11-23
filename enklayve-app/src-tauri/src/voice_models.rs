use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager};
use crate::downloads::{ModelDownloader, DownloadProgress};
use crate::logger;

/// Voice model types for speech processing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VoiceModelType {
    /// Whisper speech-to-text model
    Whisper,
    /// Silero Voice Activity Detection model
    Vad,
    /// VITS text-to-speech model
    Tts,
    /// NeMo speaker identification model
    SpeakerId,
}

/// Voice model information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceModelInfo {
    /// Model type
    pub model_type: VoiceModelType,
    /// Model name
    pub name: String,
    /// Model file path
    pub path: String,
    /// Model size in bytes
    pub size_bytes: u64,
    /// Model size in MB
    pub size_mb: f64,
    /// Model description
    pub description: String,
    /// Download URL
    pub download_url: String,
    /// Whether model is downloaded and valid
    pub is_available: bool,
}

/// Voice model download manager
pub struct VoiceModelManager {
    downloader: ModelDownloader,
}

impl VoiceModelManager {
    /// Create new voice model manager
    pub fn new() -> Result<Self> {
        Ok(Self {
            downloader: ModelDownloader::new()?,
        })
    }

    /// Get voice models directory
    pub fn get_voice_models_directory(app_handle: &AppHandle) -> Result<PathBuf> {
        let app_data_dir = app_handle.path().app_data_dir()
            .map_err(|e| anyhow!("Failed to get app data directory: {}", e))?;
        Ok(app_data_dir.join("voice-models"))
    }

    /// Get information about all available voice models
    pub fn get_available_models() -> Vec<VoiceModelInfo> {
        vec![
            // Whisper Tiny - STT
            VoiceModelInfo {
                model_type: VoiceModelType::Whisper,
                name: "whisper-tiny".to_string(),
                path: "sherpa-onnx-whisper-tiny.en".to_string(),
                size_bytes: 39_000_000, // ~39MB
                size_mb: 39.0,
                description: "Whisper Tiny model for speech-to-text recognition".to_string(),
                download_url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-whisper-tiny.en.tar.bz2".to_string(),
                is_available: false,
            },
            
            // Silero VAD - Voice Activity Detection
            VoiceModelInfo {
                model_type: VoiceModelType::Vad,
                name: "silero-vad".to_string(),
                path: "silero_vad.onnx".to_string(),
                size_bytes: 1_000_000, // ~1MB
                size_mb: 1.0,
                description: "Silero VAD model for voice activity detection".to_string(),
                download_url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/silero_vad.onnx".to_string(),
                is_available: false,
            },
            
            // VITS LJSpeech - TTS
            VoiceModelInfo {
                model_type: VoiceModelType::Tts,
                name: "vits-ljspeech".to_string(),
                path: "vits-ljspeech".to_string(),
                size_bytes: 109_000_000, // ~109MB
                size_mb: 109.0,
                description: "VITS LJSpeech model for text-to-speech synthesis".to_string(),
                download_url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-ljs.tar.bz2".to_string(),
                is_available: false,
            },
            
            // NeMo - Speaker Identification
            VoiceModelInfo {
                model_type: VoiceModelType::SpeakerId,
                name: "nemo-speaker-id".to_string(),
                path: "nemo_en_speakerverification_speakernet.onnx".to_string(),
                size_bytes: 70_000_000, // ~70MB
                size_mb: 70.0,
                description: "NeMo model for speaker identification".to_string(),
                download_url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-recongition-models/nemo_en_speakerverification_speakernet.onnx".to_string(),
                is_available: false,
            },
        ]
    }

    /// Get information about a specific voice model
    pub fn get_voice_model_info(model_type: VoiceModelType) -> Option<VoiceModelInfo> {
        Self::get_available_models()
            .into_iter()
            .find(|model| model.model_type == model_type)
    }

    /// Check if a voice model is downloaded and available
    pub fn is_voice_model_available(model_type: &VoiceModelType, app_handle: &AppHandle) -> Result<bool> {
        let models_dir = Self::get_voice_models_directory(app_handle)?;
        let model_info = Self::get_voice_model_info(model_type.clone())
            .ok_or_else(|| anyhow!("Failed to get model info for {:?}", model_type))?;
        
        let model_path = models_dir.join(&model_info.path);
        
        if model_path.exists() {
            // Check file size is reasonable (not corrupted)
            if let Ok(metadata) = std::fs::metadata(&model_path) {
                let file_size = metadata.len();
                // Allow some tolerance for file size differences
                let is_valid_size = file_size >= (model_info.size_bytes * 90 / 100); // At least 90% of expected size
                
                if is_valid_size {
                    logger::log_info(&format!(
                        "Voice model {} is available: {:.1} MB",
                        model_info.name,
                        model_info.size_mb
                    ));
                    return Ok(true);
                } else {
                    logger::log_warn(&format!(
                        "Voice model {} file size too small: {} MB (expected: {} MB)",
                        model_info.name,
                        file_size as f64 / 1_048_576.0,
                        model_info.size_mb
                    ));
                    return Ok(false);
                }
            } else {
                logger::log_debug(&format!(
                    "Voice model {} not found: {}",
                    model_info.name,
                    model_path.display()
                ));
                return Ok(false);
            }
        } else {
            logger::log_debug(&format!(
                "Voice model {} not found: {}",
                model_info.name,
                model_path.display()
            ));
            Ok(false)
        }
    }

    /// Download a voice model
    pub async fn download_voice_model(
        &self,
        model_type: VoiceModelType,
        app_handle: &AppHandle,
        _progress_callback: impl Fn(DownloadProgress) + Send + Sync + 'static,
    ) -> Result<PathBuf> {
        let model_info = Self::get_voice_model_info(model_type.clone())
            .ok_or_else(|| anyhow!("Unknown voice model type: {:?}", model_type))?;
        
        // Check if model is already available
        if Self::is_voice_model_available(&model_type, app_handle)? {
            logger::log_info(&format!(
                "Voice model {} already available: {}",
                model_info.name,
                model_info.path
            ));
            let models_dir = Self::get_voice_models_directory(app_handle)?;
            return Ok(models_dir.join(&model_info.path));
        }

        logger::log_info(&format!(
            "Starting download: {} from {}",
            model_info.name,
            model_info.download_url
        ));

        // Create voice models directory if it doesn't exist
        let models_dir = Self::get_voice_models_directory(app_handle)?;
        std::fs::create_dir_all(&models_dir)?;

        // Use existing ModelDownloader with voice-specific progress callback
        let model_name_clone = model_info.name.clone();
        let model_type_clone = model_info.model_type.clone();
        let app_handle_clone = app_handle.clone();
        let progress_callback = move |progress: DownloadProgress| {
            // Use cloned values
            logger::log_info(&format!(
                "Voice model download progress: {} - {:.1}% ({:.2} MB/s)",
                model_name_clone,
                progress.percentage,
                progress.speed_mbps
            ));
            
            // Emit Tauri event for frontend
            let _ = app_handle_clone.emit(
                "voice-model-download-progress",
                serde_json::json!({
                    "model_type": model_type_clone,
                    "model_name": model_name_clone,
                    "progress": progress
                })
            );
        };

        // Download the model file
        let file_path = self.downloader.download_model(
            &model_info.download_url,
            &model_info.name,
            app_handle,
            progress_callback,
        ).await?;

        logger::log_info(&format!(
            "Voice model download completed: {} -> {}",
            model_info.name,
            file_path.display()
        ));

        // Extract archive if needed
        self.extract_tar_bz2(&file_path, &models_dir)?;

        // Return the actual model path (might be different after extraction)
        let model_path = models_dir.join(&model_info.path);
        Ok(model_path)
    }

    /// Extract .tar.bz2 archives with streaming to avoid memory corruption
    pub fn extract_tar_bz2(
        &self,
        file_path: &Path,
        models_dir: &Path,
    ) -> Result<()> {
        // Extract archive if it's a .tar.bz2 file
        if file_path.extension().and_then(|s| s.to_str()) == Some("bz2") {
            logger::log_info(&format!(
                "Extracting archive: {} to {}",
                file_path.display(),
                models_dir.display()
            ));
            
            // Open the .tar.bz2 file
            let file = std::fs::File::open(file_path)
                .map_err(|e| anyhow!("Failed to open archive file {}: {}", file_path.display(), e))?;
            let reader = std::io::BufReader::new(file);
            
            // Create BZip2 decompressor
            let decompressor = bzip2::bufread::BzDecoder::new(reader);
            let mut archive = tar::Archive::new(decompressor);
            
            // Extract with streaming to avoid memory corruption
            archive.unpack(models_dir)
                .map_err(|e| anyhow!("Failed to extract archive {}: {}", file_path.display(), e))?;
            
            logger::log_info(&format!("Successfully extracted archive: {}", file_path.display()));
            
            // Remove the archive file after successful extraction
            std::fs::remove_file(file_path)
                .map_err(|e| anyhow!("Failed to remove archive file: {}", e))?;
            
            Ok(())
        } else {
            // Not a .tar.bz2 file, just return success
            Ok(())
        }
    }

    /// Get all downloaded voice models
    pub fn get_downloaded_voice_models(app_handle: &AppHandle) -> Result<Vec<VoiceModelInfo>> {
        let models_dir = Self::get_voice_models_directory(app_handle)?;
        let mut downloaded_models = Vec::new();

        for model_info in Self::get_available_models() {
            let model_path = models_dir.join(&model_info.path);
            if model_path.exists() {
                if let Ok(metadata) = std::fs::metadata(&model_path) {
                    let file_size = metadata.len();
                    let is_valid_size = file_size >= (model_info.size_bytes * 90 / 100);
                    
                    if is_valid_size {
                        downloaded_models.push(VoiceModelInfo {
                            model_type: model_info.model_type.clone(),
                            name: model_info.name.clone(),
                            path: model_path.to_string_lossy().to_string(),
                            size_bytes: file_size,
                            size_mb: file_size as f64 / 1_048_576.0,
                            description: model_info.description.clone(),
                            download_url: model_info.download_url.clone(),
                            is_available: true,
                        });
                    }
                }
            }
        }

        Ok(downloaded_models)
    }

    /// Delete a voice model
    pub async fn delete_voice_model(
        &self,
        model_type: VoiceModelType,
        app_handle: &AppHandle,
    ) -> Result<()> {
        let model_info = Self::get_voice_model_info(model_type.clone())
            .ok_or_else(|| anyhow!("Unknown voice model type: {:?}", model_type))?;
        
        let models_dir = Self::get_voice_models_directory(app_handle)?;
        let model_path = models_dir.join(&model_info.path);
        
        if model_path.exists() {
            tokio::fs::remove_file(&model_path).await?;
            logger::log_info(&format!(
                "Voice model deleted: {}",
                model_info.name
            ));
            
            // Emit Tauri event for frontend
            let _ = app_handle.emit(
                "voice-model-deleted",
                serde_json::json!({
                    "model_type": model_type,
                    "model_name": model_info.name
                })
            );
        } else {
            logger::log_warn(&format!(
                "Voice model not found for deletion: {}",
                model_info.name
            ));
        }

        Ok(())
    }
}

impl Default for VoiceModelManager {
    fn default() -> Self {
        Self::new().unwrap()
    }
}