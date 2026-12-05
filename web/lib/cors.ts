import { NextRequest, NextResponse } from 'next/server'

/**
 * CORS for Next.js route handlers (SEC-06). Only origins listed in CORS_ALLOWED_ORIGINS
 * (comma-separated) are echoed back; a wildcard is never combined with credentials.
 */
function allowedOrigins(): string[] {
  return (process.env.CORS_ALLOWED_ORIGINS || 'http://localhost:3000')
    .split(',')
    .map((o) => o.trim())
    .filter(Boolean)
}

export function handleCors(req: NextRequest) {
  const origin = req.headers.get('origin')
  const headers: Record<string, string> = {
    'Access-Control-Allow-Methods': 'GET, POST, PUT, DELETE, OPTIONS',
    'Access-Control-Allow-Headers': 'Content-Type, Authorization',
    Vary: 'Origin',
  }
  if (origin && allowedOrigins().includes(origin)) {
    headers['Access-Control-Allow-Origin'] = origin
    headers['Access-Control-Allow-Credentials'] = 'true'
  }

  if (req.method === 'OPTIONS') {
    return new NextResponse(null, {
      status: 204,
      headers
    })
  }

  return headers
}
