import 'dotenv/config';
import { validateEnv } from '../lib/env';

try {
  const env = validateEnv(process.env);
  console.log(
    `[web] Environment validation passed (NODE_ENV=${env.NODE_ENV}, APP_ENV=${env.APP_ENV ?? 'unset'})`
  );
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exit(1);
}
