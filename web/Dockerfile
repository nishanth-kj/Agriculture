# syntax=docker/dockerfile:1.7
# Next.js UI (standalone output). npm and the Next.js build cache are cache mounts, so
# rebuilds are fast; the runtime image holds only the standalone server and static assets.

# Debian (glibc) for native dependencies such as sharp.
FROM node:26-trixie-slim AS base
WORKDIR /app
ENV NEXT_TELEMETRY_DISABLED=1

# ---- dependencies -----------------------------------------------------------
FROM base AS deps
COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm \
    npm ci --ignore-scripts --no-audit --no-fund

# ---- development (docker compose --profile dev) -----------------------------
FROM deps AS dev
COPY . .
ENV NODE_ENV=development PORT=3000 HOSTNAME=0.0.0.0
EXPOSE 3000
CMD ["npm", "run", "dev"]

# ---- build ------------------------------------------------------------------
FROM base AS builder
COPY --from=deps /app/node_modules ./node_modules
COPY . .
# next.config.ts forwards /api/v1/* to the Rust API; rewrites are fixed at build time.
ARG RUST_API_URL=http://api:8080
# Public site URL for canonical URLs and the sitemap (inlined at build time).
ARG NEXT_PUBLIC_SITE_URL=http://localhost:3000
ENV RUST_API_URL=${RUST_API_URL} \
    NEXT_PUBLIC_SITE_URL=${NEXT_PUBLIC_SITE_URL} \
    SKIP_ENV_VALIDATION=true
RUN --mount=type=cache,target=/app/.next/cache \
    npm run build

# ---- runtime ----------------------------------------------------------------
FROM base AS runner
ENV NODE_ENV=production PORT=3000 HOSTNAME=0.0.0.0

RUN useradd --uid 1001 --user-group --no-create-home --shell /usr/sbin/nologin nextjs

COPY --from=builder --chown=nextjs:nextjs /app/public ./public
COPY --from=builder --chown=nextjs:nextjs /app/.next/standalone ./
COPY --from=builder --chown=nextjs:nextjs /app/.next/static ./.next/static

USER nextjs
EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD ["node", "-e", "fetch('http://127.0.0.1:' + (process.env.PORT || 3000) + '/').then(r => process.exit(r.ok ? 0 : 1)).catch(() => process.exit(1))"]

CMD ["node", "server.js"]
