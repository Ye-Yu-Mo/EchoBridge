-- Transcription tasks table
CREATE TABLE IF NOT EXISTS transcription_tasks (
    id TEXT PRIMARY KEY NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    status TEXT NOT NULL CHECK(status IN ('processing', 'completed', 'failed'))
);

-- Transcription segments table
CREATE TABLE IF NOT EXISTS transcription_segments (
    id TEXT PRIMARY KEY NOT NULL,
    task_id TEXT NOT NULL,
    sequence INTEGER NOT NULL,
    original_text TEXT NOT NULL,
    translated_text TEXT NOT NULL,
    start_time REAL,
    end_time REAL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (task_id) REFERENCES transcription_tasks(id) ON DELETE CASCADE
);

-- Index for faster queries
CREATE INDEX IF NOT EXISTS idx_segments_task_id ON transcription_segments(task_id);
CREATE INDEX IF NOT EXISTS idx_segments_sequence ON transcription_segments(task_id, sequence);
CREATE INDEX IF NOT EXISTS idx_tasks_status ON transcription_tasks(status);
CREATE INDEX IF NOT EXISTS idx_tasks_created ON transcription_tasks(created_at DESC);
