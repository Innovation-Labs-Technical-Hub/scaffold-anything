import { z } from 'zod';

/** What a call needs from an answer. The `Response` of every platform has it. */
export interface Answer {
  ok: boolean;
  status: number;
  json(): Promise<unknown>;
}

/** Sends one request. Where to, and with which session, is up to the app. */
export type Send = (
  path: string,
  init: { method: string; headers?: Record<string, string>; body?: string; signal?: AbortSignal },
) => Promise<Answer>;

/** The service said no. `code` is stable; an app makes a sentence of it. */
export class Refused extends Error {
  override name = 'Refused';
  readonly status: number;
  readonly code: string;
  constructor(status: number, code: string) {
    super(`${status} ${code}`);
    this.status = status;
    this.code = code;
  }
}

interface Asked {
  method?: 'GET' | 'POST' | 'PATCH';
  body?: object;
  signal?: AbortSignal | undefined;
}

/**
 * Asks the service, and checks that the answer has the shape it promises. A
 * change is always JSON, also an empty one: no website can send that unnoticed,
 * and so the desktop app knows its own pages by it.
 */
export type Request = <Shape extends z.ZodType>(
  shape: Shape,
  path: string,
  asked?: Asked,
) => Promise<z.output<Shape>>;

export const requestThrough =
  (send: Send): Request =>
  async (shape, path, { method = 'GET', body, signal } = {}) => {
    const answer = await send(path, {
      method,
      ...(signal && { signal }),
      ...(method !== 'GET' && {
        body: JSON.stringify(body ?? {}),
        headers: { 'content-type': 'application/json' },
      }),
    });
    const content: unknown = await answer.json().catch(() => undefined);
    if (answer.ok) return shape.parse(content);
    const refusal = z.object({ code: z.string() }).safeParse(content);
    throw new Refused(answer.status, refusal.data?.code ?? 'unknown');
  };
