use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "transcription_tasks")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
    pub status: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::transcription_segment::Entity")]
    TranscriptionSegment,
}

impl Related<super::transcription_segment::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::TranscriptionSegment.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    pub fn new(id: String) -> Self {
        let now = chrono::Utc::now();
        Self {
            id,
            created_at: now,
            updated_at: now,
            status: "processing".to_string(),
        }
    }
}
