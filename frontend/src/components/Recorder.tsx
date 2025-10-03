import { RecordingState, ConnectionState } from '../types';

interface RecorderProps {
  recordingState: RecordingState;
  connectionState: ConnectionState;
  onStart: () => void;
  onStop: () => void;
  error: string | null;
}

export const Recorder = ({
  recordingState,
  connectionState,
  onStart,
  onStop,
  error,
}: RecorderProps) => {
  const isRecording = recordingState === RecordingState.Recording;
  const isConnected = connectionState === ConnectionState.Connected;
  const canRecord = isConnected && recordingState === RecordingState.Idle;

  const getStatusText = () => {
    if (connectionState === ConnectionState.Connecting) return '連線中...';
    if (connectionState === ConnectionState.Error) return '連線錯誤';
    if (!isConnected) return '未連線';
    if (isRecording) return '錄音中...';
    return '準備就緒';
  };

  const getStatusColor = () => {
    if (connectionState === ConnectionState.Error) return 'text-red-600';
    if (!isConnected) return 'text-gray-600';
    if (isRecording) return 'text-red-600';
    return 'text-green-600';
  };

  return (
    <div className="flex flex-col items-center gap-6 p-8">
      <div className="flex items-center gap-3">
        <div
          className={`h-3 w-3 rounded-full ${
            isRecording ? 'animate-pulse bg-red-600' : 'bg-gray-400'
          }`}
        />
        <span className={`text-lg font-medium ${getStatusColor()}`}>
          {getStatusText()}
        </span>
      </div>

      {error && (
        <div className="rounded-lg bg-red-50 p-4 text-red-800">
          {error}
        </div>
      )}

      <div className="flex gap-4">
        <button
          onClick={onStart}
          disabled={!canRecord}
          className="rounded-lg bg-blue-600 px-8 py-3 text-white font-medium
                     disabled:bg-gray-400 disabled:cursor-not-allowed
                     hover:bg-blue-700 transition-colors"
        >
          開始錄音
        </button>

        <button
          onClick={onStop}
          disabled={!isRecording}
          className="rounded-lg bg-red-600 px-8 py-3 text-white font-medium
                     disabled:bg-gray-400 disabled:cursor-not-allowed
                     hover:bg-red-700 transition-colors"
        >
          停止錄音
        </button>
      </div>
    </div>
  );
};
