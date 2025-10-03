import { useEffect, useRef, useState, useCallback } from 'react';
import { ConnectionState } from '../types';
import type { WebSocketMessage } from '../types';

const WS_URL = `${import.meta.env.VITE_WS_URL || 'ws://localhost:20000'}/ws/transcribe`;
const RECONNECT_DELAY = 3000; // 3 seconds

interface UseWebSocketReturn {
  connectionState: ConnectionState;
  taskId: string | null;
  sendAudio: (data: Blob) => void;
  sendEnd: () => void;
  sendText: (text: string) => void;
  connect: () => void;
  disconnect: () => void;
}

export const useWebSocket = (
  onMessage: (msg: WebSocketMessage) => void
): UseWebSocketReturn => {
  const [connectionState, setConnectionState] = useState<ConnectionState>(
    ConnectionState.Disconnected
  );
  const [taskId, setTaskId] = useState<string | null>(null);
  const wsRef = useRef<WebSocket | null>(null);
  const reconnectTimeoutRef = useRef<number | null>(null);
  const shouldReconnectRef = useRef(true);
  const onMessageRef = useRef(onMessage);

  // Keep onMessage ref up to date
  useEffect(() => {
    onMessageRef.current = onMessage;
  }, [onMessage]);

  const clearReconnectTimeout = useCallback(() => {
    if (reconnectTimeoutRef.current) {
      clearTimeout(reconnectTimeoutRef.current);
      reconnectTimeoutRef.current = null;
    }
  }, []);

  const connect = useCallback(() => {
    if (wsRef.current?.readyState === WebSocket.OPEN) return;

    clearReconnectTimeout();
    setConnectionState(ConnectionState.Connecting);

    const ws = new WebSocket(WS_URL);

    ws.onopen = () => {
      console.log('WebSocket connected');
      setConnectionState(ConnectionState.Connected);
    };

    ws.onmessage = (event) => {
      try {
        const msg: WebSocketMessage = JSON.parse(event.data);
        console.log('Received:', msg);

        if (msg.task_id) {
          setTaskId(msg.task_id);
        }

        onMessageRef.current(msg);
      } catch (e) {
        console.error('Failed to parse message:', e);
      }
    };

    ws.onerror = (error) => {
      console.error('WebSocket error:', error);
      setConnectionState(ConnectionState.Error);
    };

    ws.onclose = (event) => {
      console.log('WebSocket closed:', event.code, event.reason);
      setConnectionState(ConnectionState.Disconnected);
      wsRef.current = null;

      // Auto-reconnect on any closure unless manually disconnected
      if (shouldReconnectRef.current) {
        console.log(`Reconnecting in ${RECONNECT_DELAY}ms...`);
        reconnectTimeoutRef.current = window.setTimeout(() => {
          connect();
        }, RECONNECT_DELAY);
      }
    };

    wsRef.current = ws;
  }, [clearReconnectTimeout]);

  const disconnect = useCallback(() => {
    shouldReconnectRef.current = false;
    clearReconnectTimeout();
    if (wsRef.current) {
      wsRef.current.close(1000, 'Manual disconnect');
      wsRef.current = null;
    }
  }, [clearReconnectTimeout]);

  const sendAudio = useCallback((blob: Blob) => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      console.log('[WS] Sending audio blob:', blob.size, 'bytes');
      blob.arrayBuffer().then((buffer) => {
        wsRef.current?.send(buffer);
        console.log('[WS] Audio sent:', buffer.byteLength, 'bytes');
      });
    } else {
      console.warn('[WS] Cannot send audio, WebSocket not open. State:', wsRef.current?.readyState);
    }
  }, []);

  const sendEnd = useCallback(() => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      wsRef.current.send('end');
    }
  }, []);

  const sendText = useCallback((text: string) => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      wsRef.current.send(text);
    } else {
      console.warn('[WS] Cannot send text, WebSocket not open.');
    }
  }, []);

  useEffect(() => {
    return () => {
      shouldReconnectRef.current = false;
      clearReconnectTimeout();
      if (wsRef.current) {
        wsRef.current.close(1000, 'Component unmount');
      }
    };
  }, [clearReconnectTimeout]);

  return {
    connectionState,
    taskId,
    sendAudio,
    sendEnd,
    sendText,
    connect,
    disconnect,
  };
};
