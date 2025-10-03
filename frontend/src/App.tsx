import { useState, useCallback, useEffect, useRef } from 'react';
import { Recorder } from './components/Recorder';
import { TranscriptList } from './components/TranscriptList';
import { useWebSocket } from './hooks/useWebSocket';
import { useRecorder } from './hooks/useRecorder';
import type {
  TranscriptionSegment,
  TranscriptionSession,
  WebSocketMessage,
} from './types';
import { RecordingState } from './types';

function App() {
  const [segments, setSegments] = useState<TranscriptionSegment[]>([]);
  const segmentsRef = useRef<TranscriptionSegment[]>([]);
  const [history, setHistory] = useState<TranscriptionSession[]>([]);
  const startRef = useRef<(() => Promise<void>) | null>(null);
  const stopRef = useRef<(() => void) | null>(null);
  const recordingStateRef = useRef<RecordingState>(RecordingState.Idle);

  const handleMessage = useCallback(
    (msg: WebSocketMessage) => {
      if (msg.status === 'ready') {
        setSegments([]);
        return;
      }

      if (msg.status === 'completed' && msg.task_id) {
        setHistory((prev) => {
          const snapshot = segmentsRef.current.map((segment) => ({ ...segment }));
          const entry: TranscriptionSession = {
            taskId: msg.task_id!,
            completedAt: Date.now(),
            segments: snapshot,
          };
          const withoutDuplicate = prev.filter(
            (session) => session.taskId !== msg.task_id
          );
          return [entry, ...withoutDuplicate].slice(0, 5);
        });
        return;
      }

      // Segment payload
      if (
        msg.original_text &&
        msg.translated_text &&
        typeof msg.sequence === 'number'
      ) {
        setSegments((prev) => {
          const next = [
            ...prev,
            {
              sequence: msg.sequence as number,
              original: msg.original_text!,
              translated: msg.translated_text!,
              timestamp: Date.now(),
            },
          ];
          segmentsRef.current = next;
          return next;
        });
      }

      // No-op for reset; backend processes each chunk immediately now
    },
    []
  );

  const { connectionState, taskId, sendAudio, sendEnd, connect } =
    useWebSocket(handleMessage);

  const { recordingState, startRecording, stopRecording, error } = useRecorder(
    sendAudio
  );

  useEffect(() => {
    startRef.current = startRecording;
    stopRef.current = stopRecording;
  }, [startRecording, stopRecording]);

  useEffect(() => {
    recordingStateRef.current = recordingState;
  }, [recordingState]);

  useEffect(() => {
    segmentsRef.current = segments;
  }, [segments]);

  useEffect(() => {
    try {
      const cached = localStorage.getItem('echobridge-history');
      if (cached) {
        const parsed = JSON.parse(cached) as TranscriptionSession[];
        if (Array.isArray(parsed)) {
          setHistory(parsed.slice(0, 5));
        }
      }
    } catch (err) {
      console.warn('Failed to restore transcription history:', err);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    try {
      if (history.length === 0) {
        localStorage.removeItem('echobridge-history');
      } else {
        localStorage.setItem('echobridge-history', JSON.stringify(history));
      }
    } catch (err) {
      console.warn('Failed to persist transcription history:', err);
    }
  }, [history]);

  useEffect(() => {
    connect();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []); // Only connect once on mount

  const handleStart = useCallback(async () => {
    await startRecording();
  }, [startRecording]);

  const handleStop = useCallback(() => {
    stopRecording();
    sendEnd();
  }, [stopRecording, sendEnd]);

  const handleDownload = useCallback(
    (format: 'txt' | 'docx' | 'audio', targetTaskId?: string) => {
      const resolvedId = targetTaskId ?? taskId;
      if (!resolvedId) return;

      const apiUrl = import.meta.env.VITE_API_URL || 'http://localhost:20000';
      const url = `${apiUrl}/download/${resolvedId}/${format}`;
      window.open(url, '_blank');
    },
    [taskId]
  );

  return (
    <div className="min-h-screen bg-gray-50">
      <div className="container mx-auto py-8">
        <header className="text-center mb-8">
          <h1 className="text-4xl font-bold text-gray-900 mb-2">
            EchoBridge
          </h1>
          <p className="text-gray-600">
            即時語音轉錄與翻譯
          </p>
        </header>

        <Recorder
          recordingState={recordingState}
          connectionState={connectionState}
          onStart={handleStart}
          onStop={handleStop}
          error={error}
        />

        <TranscriptList
          segments={segments}
          taskId={taskId}
          onDownload={handleDownload}
          history={history}
        />
      </div>
    </div>
  );
}

export default App;
