import { NextRequest, NextResponse } from 'next/server';
import createIntlMiddleware from 'next-intl/middleware';

import { routing } from '@/i18n/routing';
import { AUTH } from '@/lib/constants/auth';

const intl = createIntlMiddleware(routing);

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
    if (await sessionIsValid(token)) {
      return NextResponse.redirect(new URL(`${prefix}/dashboard`, req.url));
    }
    const res = intl(req);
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
