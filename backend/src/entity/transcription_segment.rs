use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "transcription_segments")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub task_id: String,
    pub sequence: i32,
    pub original_text: String,
    pub translated_text: String,
    pub start_time: Option<f64>,
    pub end_time: Option<f64>,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::transcription_task::Entity",
        from = "Column::TaskId",
        to = "super::transcription_task::Column::Id"
    )]
    TranscriptionTask,
}

impl Related<super::transcription_task::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::TranscriptionTask.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    pub fn new(task_id: String, sequence: i32, original: String, translated: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            task_id,
            sequence,
            original_text: original,
            translated_text: translated,
            start_time: None,
            end_time: None,
            created_at: chrono::Utc::now(),
        }
    }
}
