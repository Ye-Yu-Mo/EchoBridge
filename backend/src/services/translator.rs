use anyhow::{Context, Result};
use serde::Deserialize;
use std::time::{SystemTime, UNIX_EPOCH};

const BAIDU_TRANSLATE_URL: &str = "https://fanyi-api.baidu.com/api/trans/vip/translate";
const MAX_CHUNK_BYTES: usize = 4500;

#[derive(Deserialize, Debug)]
struct BaiduTranslateResponse {
    from: Option<String>,
    to: Option<String>,
    trans_result: Option<Vec<TransResult>>,
    error_code: Option<String>,
    error_msg: Option<String>,
}

#[derive(Deserialize, Debug)]
struct TransResult {
    src: String,
    dst: String,
}

#[derive(Clone)]
pub struct TranslatorService {
    appid: String,
    secret: String,
    client: reqwest::Client,
}

impl TranslatorService {
    pub fn new(appid: String, secret: String) -> Self {
        Self {
            appid,
            secret,
            client: reqwest::Client::new(),
        }
    }

    /// Translate text from English to Chinese using Baidu API
    pub async fn translate(&self, text: &str) -> Result<String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Ok(String::new());
        }

        let chunks = Self::chunk_text(trimmed);
        let mut translated_chunks = Vec::with_capacity(chunks.len());

        for chunk in chunks {
            let translated = self.translate_chunk(&chunk).await?;
            translated_chunks.push(translated);
        }

        Ok(translated_chunks.join(" ").trim().to_string())
    }

    fn chunk_text(text: &str) -> Vec<String> {
        if text.len() <= MAX_CHUNK_BYTES {
            return vec![text.to_string()];
        }

        let mut chunks = Vec::new();
        let mut start = 0;

        while start < text.len() {
            let mut end = (start + MAX_CHUNK_BYTES).min(text.len());

            while end > start && !text.is_char_boundary(end) {
                end -= 1;
            }

            if end == start {
                end = (start + MAX_CHUNK_BYTES).min(text.len());
            }

            let chunk = text[start..end].trim();
            if !chunk.is_empty() {
                chunks.push(chunk.to_string());
            }

            start = end;

            while start < text.len() {
                if text.as_bytes()[start].is_ascii_whitespace() {
                    start += 1;
                } else {
                    break;
                }
            }
        }

        if chunks.is_empty() {
            chunks.push(text.to_string());
        }

        chunks
    }

    async fn translate_chunk(&self, text: &str) -> Result<String> {
        let salt = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis()
            .to_string();

        let sign_str = format!("{}{}{}{}", self.appid, text, salt, self.secret);
        let sign = format!("{:x}", md5::compute(sign_str.as_bytes()));

        let params = [
            ("q", text),
            ("from", "en"),
            ("to", "cht"),
            ("appid", self.appid.as_str()),
            ("salt", salt.as_str()),
            ("sign", sign.as_str()),
        ];

        tracing::debug!("Baidu translate chunk: {} bytes", text.len());

        let response = self
            .client
            .post(BAIDU_TRANSLATE_URL)
            .form(&params)
            .send()
            .await
            .context("Failed to send translation request to Baidu API")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Baidu API HTTP error: {} - {}", status, body);
        }

        let result: BaiduTranslateResponse = response
            .json()
            .await
            .context("Failed to parse Baidu API response")?;

        if let Some(error_code) = result.error_code {
            let error_msg = result
                .error_msg
                .unwrap_or_else(|| "Unknown error".to_string());
            anyhow::bail!("Baidu API error {}: {}", error_code, error_msg);
        }

        let translated = result
            .trans_result
            .and_then(|results| results.into_iter().next())
            .map(|r| r.dst)
            .ok_or_else(|| anyhow::anyhow!("No translation result in response"))?;

        Ok(translated)
    }
}
