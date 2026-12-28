import type { NextConfig } from "next";
import createNextIntlPlugin from "next-intl/plugin";

import { SECURITY_HEADERS } from "./lib/security-headers";

const withNextIntl = createNextIntlPlugin("./i18n/request.ts");

const nextConfig: NextConfig = {
  output: "standalone",
  poweredByHeader: false,
  async headers() {
    return [{ source: "/((?!api/).*)", headers: SECURITY_HEADERS }];
  },
  images: {
    remotePatterns: [
      {
        protocol: "https",
        hostname: "avatars.githubusercontent.com",
      },
    ],
  },
  // The web app is UI only: the Rust API owns all data, auth and CRUD. The browser calls
  // /api/v1/* on this origin and Next.js forwards it to the API (RUST_API_URL, read at build
  // time), so the auth cookie stays first-party.
  async rewrites() {
    const rustApi = (process.env.RUST_API_URL || "http://localhost:8080").replace(/\/$/, "");
    return [{ source: "/api/v1/:path*", destination: `${rustApi}/api/v1/:path*` }];
  },
};

export default withNextIntl(nextConfig);
