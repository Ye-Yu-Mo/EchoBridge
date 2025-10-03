import { useState, useRef, useCallback } from 'react';
import { RecordingState } from '../types';

interface UseRecorderReturn {
  recordingState: RecordingState;
  startRecording: () => Promise<void>;
  stopRecording: () => void;
  error: string | null;
}

const getSupportedMimeType = (): string => {
  const types = [
    'audio/webm;codecs=opus',
    'audio/webm',
    'audio/mp4',
    'audio/ogg;codecs=opus',
  ];

  for (const type of types) {
    if (MediaRecorder.isTypeSupported(type)) {
      console.log('Using audio format:', type);
      return type;
    }
  }

  console.warn('No supported audio format found, using default');
  return '';
};

export const useRecorder = (
  onDataAvailable: (blob: Blob) => void
): UseRecorderReturn => {
  const [recordingState, setRecordingState] = useState<RecordingState>(
    RecordingState.Idle
  );
  const [error, setError] = useState<string | null>(null);
  const mediaRecorderRef = useRef<MediaRecorder | null>(null);
  const streamRef = useRef<MediaStream | null>(null);
  const activeRef = useRef(false);
  const SEGMENT_MS = 3000; // rotate every 3s for better transcription quality

  const startRecording = useCallback(async () => {
    try {
      setError(null);

      const stream = await navigator.mediaDevices.getUserMedia({
        audio: {
          channelCount: 1,
          sampleRate: 16000,
        },
      });

      streamRef.current = stream;

      const mimeType = getSupportedMimeType();
      const options = mimeType ? { mimeType } : undefined;

      activeRef.current = true;
      setRecordingState(RecordingState.Recording);

      const startSegment = () => {
        if (!activeRef.current || !streamRef.current) return;
        const mr = new MediaRecorder(streamRef.current, options);

        mr.ondataavailable = (event) => {
          if (event.data.size > 0) {
            console.log('Audio segment:', event.data.size, 'bytes');
            onDataAvailable(event.data);
          }
        };

        mr.onerror = (event) => {
          console.error('MediaRecorder error:', event);
          setError('Recording error occurred');
          activeRef.current = false;
          setRecordingState(RecordingState.Idle);
        };

        mr.onstop = () => {
          if (activeRef.current) {
            // Start next segment immediately
            setTimeout(startSegment, 0);
          } else {
            setRecordingState(RecordingState.Idle);
          }
        };

        mediaRecorderRef.current = mr;
        mr.start();
        // Stop after fixed duration to ensure fresh container header per segment
        setTimeout(() => {
          if (mr.state === 'recording') mr.stop();
        }, SEGMENT_MS);
      };

      console.log('Recording started (segmented)');
      startSegment();
    } catch (err) {
      console.error('Failed to start recording:', err);
      setError(
        err instanceof Error
          ? err.message
          : 'Failed to access microphone'
      );
      setRecordingState(RecordingState.Idle);
    }
  }, [onDataAvailable]);

  const stopRecording = useCallback(() => {
    activeRef.current = false;
    if (mediaRecorderRef.current && mediaRecorderRef.current.state === 'recording') {
      mediaRecorderRef.current.stop();
    }
    if (streamRef.current) {
      streamRef.current.getTracks().forEach((track) => track.stop());
      streamRef.current = null;
    }
    console.log('Recording stopped');
  }, []);

  return {
    recordingState,
    startRecording,
    stopRecording,
    error,
  };
};
