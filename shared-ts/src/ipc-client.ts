/**
 * Typed IPC client for the HyprlandCypher daemon (loopback HTTP + SSE).
 * Works in the browser (Svelte UI) and in Bun/Node tooling.
 */

import { API_BASE, CLIENT_HEADER, CLIENT_HEADER_VALUE, DEFAULT_HOST, DEFAULT_PORT, validateCommand } from './protocol.ts';
import { sanitizeText } from './sanitize.ts';
import { validateCommandResponse, validateStateSnapshot } from './validate.ts';
import { EVENT_NAMES, type ApiResponse, type CommandName, type EventName, type StateSnapshot } from './types.ts';

export interface IpcClientOptions {
  baseUrl?: string;
  port?: number;
  host?: string;
  fetchImpl?: typeof fetch;
  timeoutMs?: number;
}

export type EventHandlers = Partial<Record<EventName, (data: unknown) => void>>;

export interface IpcClient {
  readonly baseUrl: string;
  getState(): Promise<StateSnapshot>;
  command<T = unknown>(name: CommandName, args?: Record<string, unknown>): Promise<ApiResponse<T>>;
  subscribe(handlers: EventHandlers): () => void;
  eventsUrl(): string;
}

const DEFAULT_TIMEOUT_MS = 4000;

export function createIpcClient(options: IpcClientOptions = {}): IpcClient {
  const host = options.host ?? DEFAULT_HOST;
  const port = options.port ?? DEFAULT_PORT;
  const baseUrl = (options.baseUrl ?? `http://${host}:${port}`).replace(/\/+$/, '');
  const timeoutMs = options.timeoutMs ?? DEFAULT_TIMEOUT_MS;
  const fetchImpl = options.fetchImpl ?? ((...args: Parameters<typeof fetch>) => fetch(...args));

  function eventsUrl(): string {
    return `${baseUrl}${API_BASE}/events`;
  }

  async function requestJson(path: string, init: RequestInit): Promise<{ status: number; body: unknown }> {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), timeoutMs);
    try {
      const response = await fetchImpl(`${baseUrl}${path}`, { ...init, signal: controller.signal, credentials: 'omit' });
      const text = await response.text();
      let body: unknown = null;
      try {
        body = text.length > 0 ? JSON.parse(text) : null;
      } catch {
        body = null;
      }
      return { status: response.status, body };
    } catch (error) {
      const message = error instanceof Error ? sanitizeText(error.message, 200) : 'Network error';
      throw new Error(message);
    } finally {
      clearTimeout(timer);
    }
  }

  async function command<T = unknown>(name: CommandName, args: Record<string, unknown> = {}): Promise<ApiResponse<T>> {
    const checked = validateCommand(name, args);
    if (!checked.ok) {
      return { ok: false, error: { code: checked.code, message: checked.message } };
    }
    try {
      const { body } = await requestJson(`${API_BASE}/command`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          [CLIENT_HEADER]: CLIENT_HEADER_VALUE,
        },
        body: JSON.stringify({ command: checked.command, args: checked.args }),
      });
      return validateCommandResponse(checked.command, body) as ApiResponse<T>;
    } catch (error) {
      const message = error instanceof Error ? sanitizeText(error.message, 200) : 'Network error';
      return { ok: false, error: { code: 'NETWORK', message } };
    }
  }

  async function getState(): Promise<StateSnapshot> {
    const result = await command<StateSnapshot>('state.get');
    if (!result.ok) throw new Error(result.error.message);
    return validateStateSnapshot(result.data);
  }

  function subscribe(handlers: EventHandlers): () => void {
    if (typeof EventSource === 'undefined') {
      return () => {};
    }
    const source = new EventSource(eventsUrl());
    const listeners: Array<{ name: EventName; fn: (event: Event) => void }> = [];
    for (const name of EVENT_NAMES) {
      const handler = handlers[name];
      if (!handler) continue;
      const fn = (event: Event) => {
        const message = event as MessageEvent<string>;
        if (typeof message.data !== 'string') return;
        try {
          const parsed: unknown = JSON.parse(message.data);
          handler(parsed);
        } catch {
          // Ignore malformed events: never pass raw text to the caller.
        }
      };
      source.addEventListener(name, fn);
      listeners.push({ name, fn });
    }
    return () => {
      for (const listener of listeners) {
        source.removeEventListener(listener.name, listener.fn);
      }
      source.close();
    };
  }

  return { baseUrl, getState, command, subscribe, eventsUrl };
}
