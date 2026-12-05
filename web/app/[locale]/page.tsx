import type { Metadata } from "next";
import { getTranslations, setRequestLocale } from "next-intl/server";

import Hero from "@/components/home/Hero/Hero";
import Mission from "@/components/home/Mission/Mission";
import HowItWorks from "@/components/home/HowItWorks/HowItWorks";
import Footer from "@/components/home/Footer/Footer";
import type { Locale } from "@/i18n/routing";
import { pageMetadata } from "@/lib/seo";

type Props = { params: Promise<{ locale: Locale }> };

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Metadata" });
  return {
    ...pageMetadata(locale, "/", t("title"), t("description")),
    title: { absolute: t("title") },
  };
}

export default async function HomePage({ params }: Props) {
  const { locale } = await params;
  setRequestLocale(locale);
  return (
    <div className="flex flex-col min-h-screen">
      <Hero />
      <Mission />
      <HowItWorks />
      <Footer />
    </div>
  );
}
