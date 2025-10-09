use anyhow::{Context, Result};
use serde::Deserialize;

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
    pub async fn transcribe(&self, audio_data: Vec<u8>) -> Result<String> {
        let part = reqwest::multipart::Part::bytes(audio_data).file_name("audio.webm");
        let form = reqwest::multipart::Form::new().part("file", part);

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
