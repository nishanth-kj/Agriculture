import type { Metadata, Viewport } from "next";
import localFont from "next/font/local";
import { notFound } from "next/navigation";
import { hasLocale, NextIntlClientProvider } from "next-intl";
import { getTranslations, setRequestLocale } from "next-intl/server";

import "../globals.css";
import { Toaster } from "@/components/ui/sonner";
import NavBar from "@/components/home/NavBar/NavBar";
import ChatBotWidget from "@/components/common/ChatBotWidget/ChatBotWidget";
import { Providers } from "@/components/Providers";
import { routing, type Locale } from "@/i18n/routing";
import { alternatesFor, OG_LOCALE, SITE_URL } from "@/lib/seo";

const geistSans = localFont({
  src: "../fonts/GeistVF.woff",
  variable: "--font-geist-sans",
  weight: "100 900",
});

const geistMono = localFont({
  src: "../fonts/GeistMonoVF.woff",
  variable: "--font-geist-mono",
  weight: "100 900",
});

type Props = Readonly<{ children: React.ReactNode; params: Promise<{ locale: string }> }>;

export function generateStaticParams() {
  return routing.locales.map((locale) => ({ locale }));
}

export const viewport: Viewport = {
  themeColor: "#14532d",
  width: "device-width",
  initialScale: 1,
};

export async function generateMetadata({ params }: Omit<Props, "children">): Promise<Metadata> {
  const { locale } = await params;
  if (!hasLocale(routing.locales, locale)) return {};
  const t = await getTranslations({ locale, namespace: "Metadata" });
  const siteName = t("siteName");
  return {
    metadataBase: new URL(SITE_URL),
    applicationName: siteName,
    title: { default: t("title"), template: `%s | ${siteName}` },
    description: t("description"),
    keywords: t("keywords").split(",").map((k) => k.trim()),
    authors: [{ name: siteName }],
    creator: siteName,
    category: "agriculture",
    alternates: alternatesFor("/", locale),
    openGraph: {
      type: "website",
      siteName,
      title: t("title"),
      description: t("description"),
      locale: OG_LOCALE[locale],
      alternateLocale: routing.locales.filter((l) => l !== locale).map((l) => OG_LOCALE[l]),
      url: "/",
    },
    twitter: { card: "summary_large_image", title: t("title"), description: t("description") },
    robots: {
      index: true,
      follow: true,
      googleBot: { index: true, follow: true, "max-image-preview": "large", "max-snippet": -1 },
    },
    formatDetection: { telephone: false },
  };
}

export default async function LocaleLayout({ children, params }: Props) {
  const { locale } = await params;
  if (!hasLocale(routing.locales, locale)) notFound();
  setRequestLocale(locale);
  const t = await getTranslations({ locale, namespace: "Metadata" });

  // Structured data: the organisation and the web application (helps rich results).
  const jsonLd = {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "Organization",
        "@id": `${SITE_URL}/#organization`,
        name: t("siteName"),
        url: SITE_URL,
        logo: `${SITE_URL}/icon.svg`,
      },
      {
        "@type": "WebSite",
        "@id": `${SITE_URL}/#website`,
        name: t("siteName"),
        url: SITE_URL,
        inLanguage: routing.locales,
        publisher: { "@id": `${SITE_URL}/#organization` },
      },
      {
        "@type": "WebApplication",
        name: t("siteName"),
        url: SITE_URL,
        applicationCategory: "BusinessApplication",
        operatingSystem: "Web, Android",
        description: t("description"),
        inLanguage: locale,
        offers: { "@type": "Offer", price: "0", priceCurrency: "INR" },
      },
    ],
  };

  return (
    <html lang={locale as Locale} dir={["ar", "ur", "sd"].includes(locale) ? "rtl" : "ltr"} suppressHydrationWarning>
      <body className={`${geistSans.variable} ${geistMono.variable} antialiased`}>
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd).replace(/</g, "\\u003c") }}
        />
        <NextIntlClientProvider>
          <Providers>
            <Toaster position="top-right" />
            <NavBar />
            <div className="pt-16">{children}</div>
            <ChatBotWidget />
          </Providers>
        </NextIntlClientProvider>
      </body>
    </html>
  );
}
