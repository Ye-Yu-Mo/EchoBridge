export interface TranscriptionSegment {
  sequence: number;
  original: string;
  translated: string;
  timestamp: number;
}

export interface TranscriptionSession {
  taskId: string;
  segments: TranscriptionSegment[];
  completedAt: number;
}

export interface WebSocketMessage {
  task_id?: string;
  status?: string;
  error?: string;
  original_text?: string;
  translated_text?: string;
  sequence?: number;
}

export const RecordingState = {
  Idle: 'idle',
  Recording: 'recording',
  Processing: 'processing',
} as const;

export type RecordingState = typeof RecordingState[keyof typeof RecordingState];

export const ConnectionState = {
  Disconnected: 'disconnected',
  Connecting: 'connecting',
  Connected: 'connected',
  Error: 'error',
} as const;

export type ConnectionState = typeof ConnectionState[keyof typeof ConnectionState];
