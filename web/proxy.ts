import { NextRequest, NextResponse } from 'next/server';
import createIntlMiddleware from 'next-intl/middleware';

import { routing } from '@/i18n/routing';
import { AUTH } from '@/lib/constants/auth';

const intl = createIntlMiddleware(routing);

const protectedRoutes = ['/dashboard', '/profile', '/stocks'];
const authRoutes = ['/login', '/signup'];

/** Longest a login page waits for the API. */
const SESSION_CHECK_TIMEOUT_MS = 3000;

/**
 * Asks the Rust API (the only authority on tokens) about the session. Only a 401 means it
 * ended; an API that is down, slow or failing says nothing about it.
 */
async function checkSession(token: string): Promise<'valid' | 'ended' | 'unknown'> {
  const base = process.env.RUST_API_URL?.trim().replace(/\/$/, '');
  if (!base) return 'unknown';
  try {
    const res = await fetch(`${base}/api/v1/me`, {
      headers: { Authorization: `Bearer ${token}` },
      cache: 'no-store',
      signal: AbortSignal.timeout(SESSION_CHECK_TIMEOUT_MS),
    });
    if (res.ok) return 'valid';
    return res.status === 401 ? 'ended' : 'unknown';
  } catch {
    return 'unknown';
  }
}

/** Splits `/hi/dashboard` into the locale prefix (`/hi`) and the page path (`/dashboard`). */
function splitLocale(pathname: string): { prefix: string; path: string } {
  const locale = routing.locales.find((l) => pathname === `/${l}` || pathname.startsWith(`/${l}/`));
  if (!locale) return { prefix: '', path: pathname };
  const prefix = locale === routing.defaultLocale ? '' : `/${locale}`;
  return { prefix, path: pathname.slice(locale.length + 1) || '/' };
}

export async function proxy(req: NextRequest) {
  const token = req.cookies.get(AUTH.COOKIE.NAME)?.value;
  const { prefix, path } = splitLocale(req.nextUrl.pathname);

  // 1. Protected pages need a session cookie; the API rejects invalid tokens on each call.
  if (protectedRoutes.some((route) => path.startsWith(route)) && !token) {
    return NextResponse.redirect(new URL(`${prefix}/login`, req.url));
  }

  // 2. Signed-in users skip login/signup; a stale cookie is cleared instead.
  if (authRoutes.some((route) => path.startsWith(route)) && token) {
    const session = await checkSession(token);
    if (session === 'valid') {
      return NextResponse.redirect(new URL(`${prefix}/dashboard`, req.url));
    }
    const res = intl(req);
    if (session === 'unknown') return res;
    res.cookies.set(AUTH.COOKIE.NAME, '', { maxAge: 0, path: AUTH.COOKIE.PATH });
    return res;
  }

  // 3. Language routing: English without a prefix, other languages under /hi, /kn.
  return intl(req);
}

export const config = {
  // Every page, but not /api, Next.js internals or files with an extension
  // (robots.txt, sitemap.xml, images, ...).
  matcher: ['/((?!api|_next|_vercel|.*\\..*).*)'],
};
