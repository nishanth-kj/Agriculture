import type { Metadata } from "next";
import { getTranslations } from "next-intl/server";

import type { Locale } from "@/i18n/routing";
import { pageMetadata } from "@/lib/seo";

type Props = { params: Promise<{ locale: Locale }> };

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Profile" });
  return pageMetadata(locale, "/profile", t("metaTitle"), t("metaDescription"), { index: false });
}

export default function Layout({ children }: { children: React.ReactNode }) {
  return children;
}
