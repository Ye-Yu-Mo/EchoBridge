use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskStatus {
    Processing,
    Completed,
    Failed,
}

impl TaskStatus {
    pub fn as_str(&self) -> &str {
        match self {
            TaskStatus::Processing => "processing",
            TaskStatus::Completed => "completed",
            TaskStatus::Failed => "failed",
        }
    }
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionTask {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub status: TaskStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionSegment {
    pub id: String,
    pub task_id: String,
    pub sequence: i32,
    pub original_text: String,
    pub translated_text: String,
    pub start_time: Option<f64>,
    pub end_time: Option<f64>,
    pub created_at: DateTime<Utc>,
}

impl TranscriptionTask {
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            created_at: now,
            updated_at: now,
            status: TaskStatus::Processing,
        }
    }
}

impl TranscriptionSegment {
    pub fn new(task_id: String, sequence: i32, original: String, translated: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            task_id,
            sequence,
            original_text: original,
            translated_text: translated,
            start_time: None,
            end_time: None,
            created_at: Utc::now(),
        }
    }
}

impl TryFrom<String> for TaskStatus {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "processing" => Ok(TaskStatus::Processing),
            "completed" => Ok(TaskStatus::Completed),
            "failed" => Ok(TaskStatus::Failed),
            _ => Err(format!("Invalid status: {}", value)),
        }
    }
}
