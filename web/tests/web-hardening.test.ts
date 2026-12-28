import test from 'node:test';
import assert from 'node:assert/strict';
import { loginPathFor } from '../lib/login-path.ts';
import { SECURITY_HEADERS } from '../lib/security-headers.ts';

const locales = ['en', 'hi', 'kn'];

test('an expired session goes to the login page of the same language', () => {
  assert.equal(loginPathFor('/dashboard/farmer', locales), '/login');
  assert.equal(loginPathFor('/hi/dashboard/farmer', locales), '/hi/login');
});

test('public pages stay open in every language', () => {
  for (const path of ['/', '/hi', '/hi/', '/login', '/kn/signup']) assert.equal(loginPathFor(path, locales), null, path);
});

test('pages cannot be framed and location stays available to the dashboard', () => {
  const headers = new Map(SECURITY_HEADERS.map(({ key, value }) => [key, value]));
  assert.equal(headers.get('X-Frame-Options'), 'DENY');
  assert.match(headers.get('Content-Security-Policy') ?? '', /frame-ancestors 'none'/);
  assert.match(headers.get('Permissions-Policy') ?? '', /geolocation=\(self\)/);
});
