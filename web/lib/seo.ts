import type { Metadata } from "next";

import { routing, type Locale } from "@/i18n/routing";

/** Public origin of the site, e.g. https://agritech.example (used for canonical URLs). */
export const SITE_URL = (process.env.NEXT_PUBLIC_SITE_URL || "http://localhost:3000").replace(/\/$/, "");

/** Open Graph locale codes. */
export const OG_LOCALE: Record<Locale, string> = {
  en: "en_IN",
  hi: "hi_IN",
  kn: "kn_IN",
  ta: "ta_IN",
  te: "te_IN",
  ml: "ml_IN",
  mr: "mr_IN",
  gu: "gu_IN",
  pa: "pa_IN",
  bn: "bn_IN",
  or: "or_IN",
  as: "as_IN",
  ur: "ur_IN",
  ne: "ne_NP",
  kok: "kok_IN",
  mai: "mai_IN",
  sd: "sd_IN",
  es: "es_ES",
  fr: "fr_FR",
  pt: "pt_BR",
  de: "de_DE",
  it: "it_IT",
  ar: "ar_SA",
  ja: "ja_JP",
  ko: "ko_KR",
  zh: "zh_CN",
  id: "id_ID",
  ru: "ru_RU",
  tr: "tr_TR",
  vi: "vi_VN",
  th: "th_TH",
};

/** Path of `path` in `locale`: English has no prefix (`/about`), others do (`/hi/about`). */
export function localizedPath(locale: Locale, path: string): string {
  const clean = path === "/" ? "" : path;
  return locale === routing.defaultLocale ? clean || "/" : `/${locale}${clean}`;
}

/** Canonical URL plus hreflang alternates for every language (and x-default). */
export function alternatesFor(path: string, locale: Locale): Metadata["alternates"] {
  const languages: Record<string, string> = {};
  for (const l of routing.locales) languages[l] = localizedPath(l, path);
  languages["x-default"] = localizedPath(routing.defaultLocale, path);
  return { canonical: localizedPath(locale, path), languages };
}

/** Title, description, canonical, hreflang and Open Graph for one page in one language. */
export function pageMetadata(
  locale: Locale,
  path: string,
  title: string,
  description: string,
  { index = true }: { index?: boolean } = {},
): Metadata {
  return {
    title,
    description,
    alternates: alternatesFor(path, locale),
    openGraph: {
      title,
      description,
      url: localizedPath(locale, path),
      locale: OG_LOCALE[locale],
      type: "website",
    },
    twitter: { card: "summary_large_image", title, description },
    robots: index ? { index: true, follow: true } : { index: false, follow: false },
  };
}
