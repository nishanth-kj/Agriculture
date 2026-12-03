import test from 'node:test';
import assert from 'node:assert/strict';
import {
  validateEnv,
  isEnvValidationSkipped,
  resetEnvCache,
  getGeminiApiKey,
} from '../lib/env.ts';

test('validateEnv accepts valid local development configuration', () => {
  resetEnvCache();
  const env = validateEnv({
    NODE_ENV: 'development',
    DATABASE_URL: 'postgresql://postgres:postgres@localhost:5432/agriculture',
    JWT_SECRET: 'test-dev-' + 'x'.repeat(12),
    API_URL: 'http://localhost:8000',
    RUST_API_URL: 'http://localhost:4000',
  });

  assert.equal(env.NODE_ENV, 'development');
  assert.equal(env.API_URL, 'http://localhost:8000');
});

test('validateEnv fails safely when DATABASE_URL is missing or invalid', () => {
  assert.throws(
    () =>
      validateEnv({
        NODE_ENV: 'development',
        JWT_SECRET: 'test-dev-' + 'x'.repeat(12),
      }),
    /DATABASE_URL/
  );

  assert.throws(
    () =>
      validateEnv({
        NODE_ENV: 'development',
        DATABASE_URL: 'mysql://localhost/db',
        JWT_SECRET: 'test-dev-' + 'x'.repeat(12),
      }),
    /postgres:\/\//
  );
});

test('validateEnv rejects weak or placeholder JWT_SECRET in production', () => {
  assert.throws(
    () =>
      validateEnv({
        NODE_ENV: 'production',
        APP_ENV: 'production',
        DATABASE_URL: 'postgresql://user:pass@postgres:5432/agriculture',
        JWT_SECRET: 'replace_with_a_strong_secret',
        API_URL: 'http://ai:8000',
      }),
    /placeholder/i
  );

  assert.throws(
    () =>
      validateEnv({
        NODE_ENV: 'production',
        APP_ENV: 'staging',
        DATABASE_URL: 'postgresql://user:pass@postgres:5432/agriculture',
        JWT_SECRET: 'too-short',
        API_URL: 'http://ai:8000',
      }),
    /at least 32 characters/
  );
});

test('validateEnv accepts strong production configuration', () => {
  const env = validateEnv({
    NODE_ENV: 'production',
    APP_ENV: 'production',
    DATABASE_URL: 'postgresql://user:pass@postgres:5432/agriculture',
    JWT_SECRET: 'test-prod-jwt-' + 'x'.repeat(24),
    API_URL: 'http://ai:8000',
  });

  assert.equal(env.APP_ENV, 'production');
});

test('isEnvValidationSkipped detects SKIP_ENV_VALIDATION flag', () => {
  assert.equal(isEnvValidationSkipped({ SKIP_ENV_VALIDATION: 'true' }), true);
  assert.equal(isEnvValidationSkipped({ SKIP_ENV_VALIDATION: '1' }), true);
  assert.equal(isEnvValidationSkipped({}), false);
});

test('getGeminiApiKey rejects missing or placeholder key', () => {
  const prev = process.env.GEMINI_API_KEY;
  try {
    process.env.GEMINI_API_KEY = 'replace_with_gemini_key';
    assert.throws(() => getGeminiApiKey(), /GEMINI_API_KEY/);

    const sampleKey = 'test-gemini-' + 'x'.repeat(24);
    process.env.GEMINI_API_KEY = sampleKey;
    assert.equal(getGeminiApiKey(), sampleKey);
  } finally {
    if (prev === undefined) {
      delete process.env.GEMINI_API_KEY;
    } else {
      process.env.GEMINI_API_KEY = prev;
    }
  }
});
