import { useState, useRef, useCallback, useEffect } from 'react';
import { RecordingState } from '../types';

interface UseRecorderReturn {
  recordingState: RecordingState;
  startRecording: () => Promise<void>;
  stopRecording: () => void;
  error: string | null;
}

const getSupportedMimeType = (): string => {
  // 在某些环境（SSR/旧浏览器）MediaRecorder 不存在
  if (typeof window === 'undefined' || typeof (window as any).MediaRecorder === 'undefined') {
    console.warn('MediaRecorder not available in this environment.');
    return '';
  }

  // 某些浏览器不支持 isTypeSupported
  const canCheck =
    typeof (window as any).MediaRecorder?.isTypeSupported === 'function';

  const candidates = [
    'audio/webm;codecs=opus',
    'audio/webm',
    'audio/ogg;codecs=opus',
    'audio/mp4' // 注意：Safari 对 mp4 音频容器支持有限，通常推荐 webm/ogg
  ];

  if (!canCheck) {
    // 无法检测就交给浏览器默认
    console.warn('MediaRecorder.isTypeSupported is not available. Using default format.');
    return '';
  }

  for (const type of candidates) {
    try {
      if ((window as any).MediaRecorder.isTypeSupported(type)) {
        console.log('Using audio format:', type);
        return type;
      }
    } catch {
      // 忽略检测时异常，继续尝试下一个
    }
  }

  console.warn('No explicitly supported audio format found. Using default.');
  return '';
};

function promisifiedGetUserMedia(constraints: MediaStreamConstraints): Promise<MediaStream> {
  if (typeof window === 'undefined') {
    return Promise.reject(new Error('SSR: window is not available'));
  }

  const nav: any = navigator;

  if (nav?.mediaDevices?.getUserMedia) {
    return nav.mediaDevices.getUserMedia(constraints);
  }

  // 旧浏览器前缀兜底
  const legacy =
    nav.getUserMedia ||
    nav.webkitGetUserMedia ||
    nav.mozGetUserMedia ||
    nav.msGetUserMedia;

  if (legacy) {
    return new Promise<MediaStream>((resolve, reject) =>
      legacy.call(nav, constraints, resolve, reject)
    );
  }

  return Promise.reject(new Error('NotSupported: getUserMedia is not available'));
}

export const useRecorder = (onDataAvailable: (blob: Blob) => void): UseRecorderReturn => {
  const [recordingState, setRecordingState] = useState<RecordingState>(RecordingState.Idle);
  const [error, setError] = useState<string | null>(null);

  const mediaRecorderRef = useRef<MediaRecorder | null>(null);
  const streamRef = useRef<MediaStream | null>(null);
  const activeRef = useRef<boolean>(false);

  // 分段时长：3s。可按需调整
  const SEGMENT_MS = 3000;

  const stopTracks = useCallback(() => {
    if (streamRef.current) {
      try {
        streamRef.current.getTracks().forEach((t) => t.stop());
      } catch {}
      streamRef.current = null;
    }
  }, []);

  const stopRecording = useCallback(() => {
    activeRef.current = false;

    try {
      if (mediaRecorderRef.current && mediaRecorderRef.current.state === 'recording') {
        mediaRecorderRef.current.stop();
      }
    } catch (e) {
      console.warn('MediaRecorder stop error:', e);
    } finally {
      mediaRecorderRef.current = null;
    }

    stopTracks();
    setRecordingState(RecordingState.Idle);
    console.log('Recording stopped');
  }, [stopTracks]);

  const startRecording = useCallback(async () => {
    try {
      setError(null);

      // 1) 环境/特性检测
      if (typeof window === 'undefined') {
        throw new Error('当前在服务端环境（SSR），无法访问麦克风。');
      }
      if (!window.isSecureContext) {
        throw new Error('需要在安全上下文（HTTPS 或 localhost）下使用麦克风。');
      }
      if (typeof (window as any).MediaRecorder === 'undefined') {
        throw new Error('当前环境不支持 MediaRecorder。请更换浏览器或升级版本。');
      }

      // 2) 约束（注意：部分移动端/内核会忽略 sampleRate/channelCount）
      const constraints: MediaStreamConstraints = {
        audio: {
          // ideal 提示型参数，更兼容一些环境
          channelCount: { ideal: 1 } as any,
          sampleRate: { ideal: 16000 } as any
        } as any,
        // video: false
      };

      // 3) 获取流（带兼容兜底）
      const stream = await promisifiedGetUserMedia(constraints);
      streamRef.current = stream;

      // 4) 选择合适的容器类型（可为空，让浏览器挑默认）
      const mimeType = getSupportedMimeType();
      const options = mimeType ? { mimeType } : undefined;

      // 5) 进入录音中状态
      activeRef.current = true;
      setRecordingState(RecordingState.Recording);

      const startSegment = () => {
        if (!activeRef.current || !streamRef.current) return;

        let mr: MediaRecorder;
        try {
          mr = new MediaRecorder(streamRef.current, options);
        } catch (e: any) {
          console.error('Create MediaRecorder failed:', e);
          setError(e?.message || '无法创建 MediaRecorder');
          activeRef.current = false;
          setRecordingState(RecordingState.Idle);
          stopTracks();
          return;
        }

        mr.ondataavailable = (event: BlobEvent) => {
          try {
            if (event.data && event.data.size > 0) {
              console.log('Audio segment:', event.data.size, 'bytes');
              onDataAvailable(event.data);
            }
          } catch (e) {
            console.error('onDataAvailable handler error:', e);
          }
        };

        mr.onerror = (event: any) => {
          console.error('MediaRecorder error:', event);
          setError('录音过程中发生错误');
          activeRef.current = false;
          setRecordingState(RecordingState.Idle);
          stopTracks();
        };

        mr.onstop = () => {
          if (activeRef.current) {
            // 立刻开始下一段
            setTimeout(startSegment, 0);
          } else {
            setRecordingState(RecordingState.Idle);
          }
        };

        mediaRecorderRef.current = mr;

        try {
          mr.start();
        } catch (e) {
          console.error('MediaRecorder start failed:', e);
          setError('无法开始录音');
          activeRef.current = false;
          setRecordingState(RecordingState.Idle);
          stopTracks();
          return;
        }

        // 固定分段，确保每段都有新容器头，便于后端转码/转写
        setTimeout(() => {
          if (mr.state === 'recording') {
            try {
              mr.stop();
            } catch (e) {
              console.warn('Segment stop failed:', e);
            }
          }
        }, SEGMENT_MS);
      };

      console.log('Recording started (segmented)');
      startSegment();
    } catch (err: any) {
      console.error('Failed to start recording:', err);

      const msg =
        err?.message ||
        err?.name ||
        'Failed to access microphone';

      // 常见错误映射
      if (/NotAllowedError|Permission/i.test(msg)) {
        setError('麦克风权限已被拒绝，请在浏览器/系统设置中启用。');
      } else if (/NotFoundError|DeviceNotFound/i.test(msg)) {
        setError('未检测到可用的麦克风设备。');
      } else if (/Insecure|secure context|HTTPS/i.test(msg)) {
        setError('需要在 HTTPS 或 localhost 下访问页面才能使用麦克风。');
      } else if (/NotSupported|MediaRecorder.*undefined/i.test(msg)) {
        setError('当前浏览器/内核不支持录音功能，请更换浏览器或使用系统浏览器打开。');
      } else {
        setError(msg);
      }

      setRecordingState(RecordingState.Idle);
      stopTracks();
    }
  }, [onDataAvailable, stopTracks]);

  // 组件卸载时确保资源释放
  useEffect(() => {
    return () => {
      try {
        activeRef.current = false;
        if (mediaRecorderRef.current && mediaRecorderRef.current.state === 'recording') {
          mediaRecorderRef.current.stop();
        }
      } catch {}
      stopTracks();
    };
  }, [stopTracks]);

  return {
    recordingState,
    startRecording,
    stopRecording,
    error
  };
};
