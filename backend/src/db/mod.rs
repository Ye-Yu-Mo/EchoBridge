use sea_orm::{Database, DatabaseConnection, DbErr, Schema};

pub async fn create_connection(database_url: &str) -> Result<DatabaseConnection, DbErr> {
    Database::connect(database_url).await
}

pub async fn run_migrations(db: &DatabaseConnection) -> Result<(), DbErr> {
    use sea_orm::sea_query::{ColumnDef, ForeignKey, ForeignKeyAction, Index, Table};
    use sea_orm::{ConnectionTrait, DbBackend};

    // Create transcription_tasks table
    let tasks_table = Table::create()
        .table(crate::entity::transcription_task::Entity)
        .if_not_exists()
        .col(
            ColumnDef::new(crate::entity::transcription_task::Column::Id)
                .string()
                .not_null()
                .primary_key(),
        )
        .col(
            ColumnDef::new(crate::entity::transcription_task::Column::CreatedAt)
                .timestamp()
                .not_null(),
        )
        .col(
            ColumnDef::new(crate::entity::transcription_task::Column::UpdatedAt)
                .timestamp()
                .not_null(),
        )
        .col(
            ColumnDef::new(crate::entity::transcription_task::Column::Status)
                .string()
                .not_null(),
        )
        .to_owned();

    db.execute(db.get_database_backend().build(&tasks_table))
        .await?;

    // Create transcription_segments table
    let segments_table = Table::create()
        .table(crate::entity::transcription_segment::Entity)
        .if_not_exists()
        .col(
            ColumnDef::new(crate::entity::transcription_segment::Column::Id)
                .string()
                .not_null()
                .primary_key(),
        )
        .col(
            ColumnDef::new(crate::entity::transcription_segment::Column::TaskId)
                .string()
                .not_null(),
        )
        .col(
            ColumnDef::new(crate::entity::transcription_segment::Column::Sequence)
                .integer()
                .not_null(),
        )
        .col(
            ColumnDef::new(crate::entity::transcription_segment::Column::OriginalText)
                .string()
                .not_null(),
        )
        .col(
            ColumnDef::new(crate::entity::transcription_segment::Column::TranslatedText)
                .string()
                .not_null(),
        )
        .col(ColumnDef::new(crate::entity::transcription_segment::Column::StartTime).double())
        .col(ColumnDef::new(crate::entity::transcription_segment::Column::EndTime).double())
        .col(
            ColumnDef::new(crate::entity::transcription_segment::Column::CreatedAt)
                .timestamp()
                .not_null(),
        )
        .foreign_key(
            ForeignKey::create()
                .from(
                    crate::entity::transcription_segment::Entity,
                    crate::entity::transcription_segment::Column::TaskId,
                )
                .to(
                    crate::entity::transcription_task::Entity,
                    crate::entity::transcription_task::Column::Id,
                )
                .on_delete(ForeignKeyAction::Cascade),
        )
        .to_owned();

    db.execute(db.get_database_backend().build(&segments_table))
        .await?;

    // Create indexes
    let idx_segments_task_id = Index::create()
        .if_not_exists()
        .name("idx_segments_task_id")
        .table(crate::entity::transcription_segment::Entity)
        .col(crate::entity::transcription_segment::Column::TaskId)
        .to_owned();

    db.execute(db.get_database_backend().build(&idx_segments_task_id))
        .await?;

    Ok(())
}
