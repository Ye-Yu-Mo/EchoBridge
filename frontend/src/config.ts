const resolveBrowserOrigin = (): string | null => {
  if (typeof window === 'undefined') {
    return null;
  }
  return window.location.origin;
};

const defaultHttp = resolveBrowserOrigin() ?? 'http://localhost:20000';

const apiBase = (import.meta.env.VITE_API_URL as string | undefined)?.trim();
export const API_BASE_URL = apiBase && apiBase.length > 0 ? apiBase : defaultHttp;

const wsBase = (import.meta.env.VITE_WS_URL as string | undefined)?.trim();
export const WS_BASE_URL =
  wsBase && wsBase.length > 0
    ? wsBase
    : API_BASE_URL.replace(/^http(s?):\/\//, (_match, secure) =>
        secure ? 'wss://' : 'ws://'
      );
