/** Response headers for every page. The Rust API sets its own on /api/v1. */
export const SECURITY_HEADERS = [
  { key: "X-Content-Type-Options", value: "nosniff" },
  { key: "X-Frame-Options", value: "DENY" },
  { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
  // The farmer dashboard asks for the location to show local weather.
  { key: "Permissions-Policy", value: "camera=(), microphone=(), geolocation=(self)" },
  // Scripts and styles are not restricted: prerendered Next.js pages contain inline ones.
  {
    key: "Content-Security-Policy",
    value: "base-uri 'self'; form-action 'self'; frame-ancestors 'none'; object-src 'none'",
  },
];
