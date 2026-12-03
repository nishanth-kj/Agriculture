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
  env: {
    // Allow explicit NEXT_PUBLIC_API_URL override; fall back to API_URL or localhost
    NEXT_PUBLIC_API_URL:
      process.env.NEXT_PUBLIC_API_URL ||
      (process.env.API_URL ? `${process.env.API_URL}` : 'http://localhost:8000/'),
  },
};

export default nextConfig;
