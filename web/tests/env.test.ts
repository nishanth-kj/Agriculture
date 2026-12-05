import test from 'node:test';
import assert from 'node:assert/strict';
import { validateEnv, isEnvValidationSkipped, resetEnvCache } from '../lib/env.ts';

test('validateEnv accepts a local development configuration', () => {
  resetEnvCache();
  const env = validateEnv({ NODE_ENV: 'development', RUST_API_URL: 'http://localhost:8080' });
  assert.equal(env.NODE_ENV, 'development');
  assert.equal(env.RUST_API_URL, 'http://localhost:8080');
});

test('validateEnv requires RUST_API_URL, the only backend', () => {
  assert.throws(() => validateEnv({ NODE_ENV: 'development' }), /RUST_API_URL/);
  assert.throws(
    () => validateEnv({ NODE_ENV: 'development', RUST_API_URL: 'api:8080' }),
    /valid http\(s\) URL/
  );
});

test('validateEnv rejects a localhost API in production', () => {
  assert.throws(
    () =>
      validateEnv({
        NODE_ENV: 'production',
        APP_ENV: 'production',
        RUST_API_URL: 'http://localhost:8080',
      }),
    /localhost/
  );
});

test('validateEnv accepts a production configuration', () => {
  const env = validateEnv({
    NODE_ENV: 'production',
    APP_ENV: 'production',
    RUST_API_URL: 'http://api:8080',
  });
  assert.equal(env.APP_ENV, 'production');
});

test('validateEnv no longer needs DATABASE_URL or JWT_SECRET', () => {
  const env = validateEnv({ NODE_ENV: 'test', RUST_API_URL: 'http://api:8080' });
  assert.equal('DATABASE_URL' in env, false);
  assert.equal('JWT_SECRET' in env, false);
});

test('isEnvValidationSkipped detects SKIP_ENV_VALIDATION flag', () => {
  assert.equal(isEnvValidationSkipped({ SKIP_ENV_VALIDATION: 'true' }), true);
  assert.equal(isEnvValidationSkipped({ SKIP_ENV_VALIDATION: '1' }), true);
  assert.equal(isEnvValidationSkipped({}), false);
});
