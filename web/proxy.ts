import { NextRequest, NextResponse } from 'next/server';

import { AUTH } from '@/lib/constants/auth';

const protectedRoutes = ['/dashboard', '/profile', '/stocks'];
const authRoutes = ['/login', '/signup'];

/** Asks the Rust API (the only authority on tokens) whether the session is still valid. */
async function sessionIsValid(token: string): Promise<boolean> {
  const base = process.env.RUST_API_URL?.trim().replace(/\/$/, '');
  if (!base) return false;
  try {
    const res = await fetch(`${base}/api/v1/me`, {
      headers: { Authorization: `Bearer ${token}` },
      cache: 'no-store',
    });
    return res.ok;
  } catch {
    return false;
  }
}

export async function proxy(req: NextRequest) {
  const token = req.cookies.get(AUTH.COOKIE.NAME)?.value;
  const { pathname } = req.nextUrl;

  // 1. Protected pages need a session cookie; the API rejects invalid tokens on each call.
  if (protectedRoutes.some((route) => pathname.startsWith(route)) && !token) {
    return NextResponse.redirect(new URL('/login', req.url));
  }

  // 2. Signed-in users skip login/signup; a stale cookie is cleared instead.
  if (authRoutes.some((route) => pathname.startsWith(route)) && token) {
    if (await sessionIsValid(token)) {
      return NextResponse.redirect(new URL('/dashboard', req.url));
    }
    const res = NextResponse.next();
    res.cookies.set(AUTH.COOKIE.NAME, '', { maxAge: 0, path: AUTH.COOKIE.PATH });
    return res;
  }

  return NextResponse.next();
}

export const config = {
  matcher: [
    /*
     * Match all request paths except for the ones starting with:
     * - api (API routes)
     * - _next/static (static files)
     * - _next/image (image optimization files)
     * - favicon.ico (favicon file)
     */
    '/((?!api|_next/static|_next/image|favicon.ico).*)',
  ],
};
