import { z } from 'zod';

const PLACEHOLDER_SECRETS = new Set([
  'replace_with_a_strong_secret',
  'replace-with-env-secret',
  'your_jwt_secret',
  'your-jwt-secret',
  'changeme',
  'secret',
  'dev-secret',
]);

const isPostgresUrl = (value: string) =>
  value.startsWith('postgres://') || value.startsWith('postgresql://');

const createEnvSchema = (isStrictProd: boolean) =>
  z.object({
    NODE_ENV: z.enum(['development', 'test', 'production']).default('development'),
    APP_ENV: z.enum(['local', 'development', 'staging', 'production', 'test']).optional(),
    DATABASE_URL: z
      .string({ required_error: 'DATABASE_URL is required' })
      .trim()
      .min(1, 'DATABASE_URL must not be empty')
      .refine(isPostgresUrl, 'DATABASE_URL must start with postgres:// or postgresql://'),
    JWT_SECRET: z
      .string({ required_error: 'JWT_SECRET is required' })
      .trim()
      .min(
        isStrictProd ? 32 : 16,
        isStrictProd
          ? 'JWT_SECRET must be at least 32 characters in staging/production'
          : 'JWT_SECRET must be at least 16 characters'
      )
      .refine(
        (val) => !isStrictProd || !PLACEHOLDER_SECRETS.has(val.toLowerCase()),
        'JWT_SECRET cannot use a placeholder value in staging/production'
      ),
    API_URL: z
      .string()
      .trim()
      .url('API_URL must be a valid URL')
      .default('http://localhost:8000'),
    RUST_API_URL: z
      .string()
      .trim()
      .optional()
      .refine(
        (val) => !val || /^https?:\/\//.test(val),
        'RUST_API_URL must be a valid http(s) URL'
      ),
    GEMINI_API_KEY: z.string().trim().optional(),
    DATA_GOV_API_KEY: z.string().trim().optional(),
    CORS_ALLOWED_ORIGINS: z.string().trim().optional(),
  });

export type WebEnv = z.infer<ReturnType<typeof createEnvSchema>>;

let cachedEnv: WebEnv | null = null;

export function isEnvValidationSkipped(env: Record<string, string | undefined> = process.env): boolean {
  return env.SKIP_ENV_VALIDATION === 'true' || env.SKIP_ENV_VALIDATION === '1';
}

export function validateEnv(rawEnv: Record<string, string | undefined> = process.env): WebEnv {
  const appEnv = rawEnv.APP_ENV?.toLowerCase();
  const nodeEnv = rawEnv.NODE_ENV?.toLowerCase();
  const isStrictProd =
    appEnv === 'production' ||
    appEnv === 'staging' ||
    (nodeEnv === 'production' && appEnv !== 'local' && appEnv !== 'test');

  const schema = createEnvSchema(isStrictProd);
  const parsed = schema.safeParse(rawEnv);

  if (!parsed.success) {
    const details = parsed.error.issues
      .map((issue) => `  - ${issue.path.join('.') || 'env'}: ${issue.message}`)
      .join('\n');
    throw new Error(`Environment validation failed:\n${details}`);
  }

  return parsed.data;
}

export function getEnv(): WebEnv {
  if (cachedEnv) {
    return cachedEnv;
  }
  cachedEnv = validateEnv(process.env);
  return cachedEnv;
}

export function resetEnvCache(): void {
  cachedEnv = null;
}

export function getJwtSecret(): string {
  return getEnv().JWT_SECRET;
}

export function getDatabaseUrl(): string {
  return getEnv().DATABASE_URL;
}

export function getGeminiApiKey(): string {
  const key = (process.env.GEMINI_API_KEY || '').trim();
  if (
    !key ||
    key === 'replace_with_gemini_key' ||
    key === 'your_gemini_api_key_here' ||
    key === 'your-gemini-key'
  ) {
    throw new Error('GEMINI_API_KEY is missing or set to a placeholder value');
  }
  return key;
}
