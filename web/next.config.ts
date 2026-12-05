import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  output: "standalone",
  serverExternalPackages: ['pg', 'bcryptjs', 'jsonwebtoken'],
  images: {
    remotePatterns: [
      {
        protocol: "https",
        hostname: "avatars.githubusercontent.com",
      },
    ],
  },
  // The Rust API owns all data and CRUD. The browser calls /api/v1/* on this origin and
  // Next.js forwards it to the API, so the auth cookie stays first-party.
  async rewrites() {
    const rustApi = (process.env.RUST_API_URL || "http://localhost:4000").replace(/\/$/, "");
    return [{ source: "/api/v1/:path*", destination: `${rustApi}/api/v1/:path*` }];
  },
  env: {
    // Allow explicit NEXT_PUBLIC_API_URL override; fall back to API_URL or localhost
    NEXT_PUBLIC_API_URL:
      process.env.NEXT_PUBLIC_API_URL ||
      (process.env.API_URL ? `${process.env.API_URL}` : 'http://localhost:8000/'),
  },
};

export default nextConfig;
