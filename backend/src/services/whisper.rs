use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct TranscribeResponse {
    text: String,
}

#[derive(Clone)]
pub struct WhisperService {
    api_url: String,
    client: reqwest::Client,
}

impl WhisperService {
    pub fn new(api_url: String) -> Self {
        Self {
            api_url,
            client: reqwest::Client::new(),
        }
    }

    /// Transcribe audio file to text using Whisper HTTP API
    pub async fn transcribe(&self, audio_path: &Path) -> Result<String> {
        let file = tokio::fs::File::open(audio_path)
            .await
            .context("Failed to open audio file")?;

        let file_name = audio_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("audio.wav");

        let stream = tokio_util::io::ReaderStream::new(file);
        let body = reqwest::Body::wrap_stream(stream);

        let form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::stream(body).file_name(file_name.to_string()),
        );

        let response = self
            .client
            .post(format!("{}/transcribe", self.api_url))
            .multipart(form)
            .send()
            .await
            .context("Failed to send request to Whisper service")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Whisper API error {}: {}", status, error_text);
        }

        let result: TranscribeResponse = response
            .json()
            .await
            .context("Failed to parse Whisper response")?;

        Ok(result.text)
    }
}
