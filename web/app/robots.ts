import type { MetadataRoute } from "next";

import { routing } from "@/i18n/routing";
import { localizedPath, SITE_URL } from "@/lib/seo";

/** Account pages, in every language, are not crawled. */
const PRIVATE_PATHS = ["/dashboard", "/profile"];

/** Public pages are crawlable; account pages and the API proxy are not. */
export default function robots(): MetadataRoute.Robots {
  return {
    rules: [
      {
        userAgent: "*",
        allow: "/",
        disallow: [
          "/api/",
          ...routing.locales.flatMap((locale) => PRIVATE_PATHS.map((p) => localizedPath(locale, p))),
        ],
      },
    ],
    sitemap: `${SITE_URL}/sitemap.xml`,
    host: SITE_URL,
  };
}
