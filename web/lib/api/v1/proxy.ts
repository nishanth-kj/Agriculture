/**
 * Server-only helpers for the strangler proxy (ADR-0008, P8). When RUST_API_URL is set,
 * Next.js route handlers forward to the Rust API instead of querying PostgreSQL or calling
 * LLM providers themselves. Unset it to fall back to the legacy implementation.
 */
import { NextRequest, NextResponse } from "next/server";

import { AUTH } from "@/lib/constants/auth";
import { ApiProblem, createApiClient, type ApiClient } from "./client";

export function rustApiUrl(): string | null {
  const url = process.env.RUST_API_URL?.trim();
  return url ? url.replace(/\/$/, "") : null;
}

export function rustEnabled(): boolean {
  return rustApiUrl() !== null;
}

/** Client authenticated as the caller (token from the `token` cookie or Bearer header). */
export function rustClientFor(req: NextRequest): ApiClient {
  const bearer = req.headers.get("authorization")?.replace(/^Bearer\s+/i, "");
  const token = req.cookies.get(AUTH.COOKIE.NAME)?.value || bearer || undefined;
  return createApiClient({
    baseUrl: rustApiUrl() ?? "",
    token,
    requestId: req.headers.get("x-request-id") ?? undefined,
  });
}

/** Anonymous client (register/login). */
export function rustAnonymousClient(): ApiClient {
  return createApiClient({ baseUrl: rustApiUrl() ?? "" });
}

/** Legacy success envelope `{ status: 1, data, error: null }`. */
export function legacyOk(data: unknown, init?: ResponseInit): NextResponse {
  return NextResponse.json({ status: 1, data, error: null }, init);
}

/** Maps any error (usually an ApiProblem) to the legacy error envelope + HTTP status. */
export function legacyError(err: unknown): NextResponse {
  if (err instanceof ApiProblem) {
    return NextResponse.json(
      { status: 0, data: null, error: { code: err.status, message: err.detail, field: null } },
      { status: err.status },
    );
  }
  console.error("Rust API proxy error:", err);
  return NextResponse.json(
    { status: 0, data: null, error: { code: 502, message: "Upstream API unavailable", field: null } },
    { status: 502 },
  );
}

/** Sets the auth cookie exactly as the legacy routes do (same name, flags and lifetime). */
export function setAuthCookie(res: NextResponse, token: string, maxAgeSeconds?: number): NextResponse {
  res.cookies.set(AUTH.COOKIE.NAME, token, {
    httpOnly: true,
    secure: process.env.NODE_ENV === AUTH.COOKIE.SECURE_ENV,
    sameSite: AUTH.COOKIE.SAME_SITE,
    maxAge: maxAgeSeconds ?? AUTH.COOKIE.MAX_AGE,
    path: AUTH.COOKIE.PATH,
  });
  return res;
}

export function clearAuthCookie(res: NextResponse): NextResponse {
  res.cookies.set(AUTH.COOKIE.NAME, "", { maxAge: 0, path: AUTH.COOKIE.PATH });
  return res;
}
