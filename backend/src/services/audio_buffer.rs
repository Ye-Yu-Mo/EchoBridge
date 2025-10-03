use std::path::PathBuf;
use tokio::fs;
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;

pub struct AudioBuffer {
    task_id: String,
    buffer: Vec<u8>,
    temp_dir: PathBuf,
    full_audio_path: PathBuf,
    chunk_counter: usize,
}

impl AudioBuffer {
    pub fn new(task_id: String) -> Self {
        let temp_dir = PathBuf::from("./tmp/audio");
        let full_audio_path = temp_dir.join(format!("{}_full.webm", task_id));

        Self {
            task_id,
            buffer: Vec::new(),
            temp_dir,
            full_audio_path,
            chunk_counter: 0,
        }
    }

    pub async fn append(&mut self, chunk: &[u8]) -> Result<(), std::io::Error> {
        self.buffer.extend_from_slice(chunk);

        // Save each chunk as individual file for later ffmpeg concat
        fs::create_dir_all(&self.temp_dir).await?;
        let chunk_path = self.temp_dir.join(format!(
            "{}_chunk_{:04}.webm",
            self.task_id, self.chunk_counter
        ));

        let mut file = fs::File::create(&chunk_path).await?;
        file.write_all(chunk).await?;
        file.flush().await?;

        let mut full_audio = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.full_audio_path)
            .await?;
        full_audio.write_all(chunk).await?;
        full_audio.flush().await?;

        self.chunk_counter += 1;

        Ok(())
    }

    pub fn task_id(&self) -> &str {
        &self.task_id
    }

    pub fn full_audio_path(&self) -> &PathBuf {
        &self.full_audio_path
    }

    pub fn size(&self) -> usize {
        self.buffer.len()
    }

    pub async fn save_to_file(&self) -> Result<PathBuf, std::io::Error> {
        fs::create_dir_all(&self.temp_dir).await?;

        // 保存为 webm 格式，因为浏览器 MediaRecorder 输出的是 WebM
        let file_path = self.temp_dir.join(format!("{}.webm", self.task_id));
        let mut file = fs::File::create(&file_path).await?;

        file.write_all(&self.buffer).await?;
        file.flush().await?;

        Ok(file_path)
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }
}

impl Drop for AudioBuffer {
    fn drop(&mut self) {
        let temp_file = self.temp_dir.join(format!("{}.webm", self.task_id));

        tokio::spawn(async move {
            if temp_file.exists() {
                let _ = fs::remove_file(&temp_file).await;
                tracing::debug!("Cleaned up temp audio file: {:?}", temp_file);
            }
            // Note: Keep full audio file for download, clean up manually after download or on startup
        });
    }
}
