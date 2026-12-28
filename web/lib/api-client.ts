/**
 * HTTP client for the Rust API (`/api/v1`), the only backend of the web app.
 *
 * Components call it directly with the endpoint path, e.g.
 *   const page = await apiClient.get<Page<Item>>(`/farms/${farmId}/inventory?limit=10`);
 *   await apiClient.post("/auth/login", { email, password });
 *
 * - Paths are relative to `/api/v1`; Next.js forwards them to the API (next.config.ts),
 *   so the auth cookie is sent automatically.
 * - Every response is `{ status, data, error }`: `data` is returned on success, and an
 *   `ApiClientError` carrying the API's message is thrown on failure.
 * - A 401 outside the auth pages sends the browser to /login.
 */

import { routing } from "@/i18n/routing";
import { loginPathFor } from "@/lib/login-path";

export const API_BASE_PATH = "/api/v1";

type Method = "GET" | "POST" | "PUT" | "PATCH" | "DELETE";

interface Envelope<T> {
  status: number;
  data: T | null;
  error: { errorCode?: string; errorMessage?: string; field?: { detail?: unknown } | null } | null;
}

/** A failed API call: HTTP status, the API's stable error code and its message. */
export class ApiClientError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
  ) {
    super(message);
    this.name = "ApiClientError";
  }
}

function redirectToLogin(path: string): boolean {
  if (typeof window === "undefined") return false;
  if (path.startsWith("/auth/") || path === "/me") return false;
  const login = loginPathFor(window.location.pathname, routing.locales);
  if (!login) return false;
  window.location.href = login;
  return true;
}

async function request<T>(method: Method, path: string, body?: unknown): Promise<T> {
  const url = `${API_BASE_PATH}${path.startsWith("/") ? path : `/${path}`}`;
  const response = await fetch(url, {
    method,
    headers: {
      Accept: "application/json",
      ...(body !== undefined ? { "Content-Type": "application/json" } : {}),
    },
    body: body === undefined ? undefined : JSON.stringify(body),
    credentials: "include",
    cache: "no-store",
  });

  if (response.status === 401 && redirectToLogin(path)) {
    throw new ApiClientError(401, "UNAUTHORIZED", "Please log in again");
  }

  let envelope: Envelope<T> | null = null;
  try {
    envelope = (await response.json()) as Envelope<T>;
  } catch {
    envelope = null;
  }

  if (response.ok && envelope?.status === 1) {
    return envelope.data as T;
  }

  const err = envelope?.error;
  const detail = err?.field?.detail;
  throw new ApiClientError(
    response.status,
    err?.errorCode ?? "HTTP_ERROR",
    (typeof detail === "string" && detail) ||
      err?.errorMessage ||
      `Request failed: ${response.status} ${response.statusText}`,
  );
}

export const apiClient = {
  get: <T = unknown>(path: string) => request<T>("GET", path),
  post: <T = unknown>(path: string, body?: unknown) => request<T>("POST", path, body ?? {}),
  put: <T = unknown>(path: string, body?: unknown) => request<T>("PUT", path, body ?? {}),
  patch: <T = unknown>(path: string, body?: unknown) => request<T>("PATCH", path, body ?? {}),
  delete: <T = unknown>(path: string) => request<T>("DELETE", path),
};

/** One page of a list endpoint. */
export interface Page<T> {
  items: T[];
  total: number;
  limit: number;
  offset: number;
}
