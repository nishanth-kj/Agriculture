import { z } from 'zod';

/**
 * Server environment of the web app. The Rust API owns all data, auth and AI calls, so the
 * web app needs only its URL; it holds no database URL, JWT secret or provider keys.
 */
const createEnvSchema = (isStrictProd: boolean) =>
  z.object({
    NODE_ENV: z.enum(['development', 'test', 'production']).default('development'),
    APP_ENV: z.enum(['local', 'development', 'staging', 'production', 'test']).optional(),
    RUST_API_URL: z
      .string({ error: 'RUST_API_URL is required' })
      .trim()
      .min(1, 'RUST_API_URL must not be empty')
      .refine((val) => /^https?:\/\//.test(val), 'RUST_API_URL must be a valid http(s) URL')
      .refine(
        (val) => !isStrictProd || !/^http:\/\/(localhost|127\.0\.0\.1)/.test(val),
        'RUST_API_URL cannot point at localhost in staging/production'
      ),
    DATA_GOV_API_KEY: z.string().trim().optional(),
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

  const parsed = createEnvSchema(isStrictProd).safeParse(rawEnv);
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
