"use client";
import React from 'react';
import Image from "next/image";
import { useTranslations } from "next-intl";

import IMG from "@/assets/famer.png";
import { Link } from "@/i18n/navigation";

export default function HeroPage() {
  const t = useTranslations("Hero");
  return (
    <section className="relative bg-background min-h-[calc(100vh-64px)] flex items-center overflow-hidden">
      <div className="container mx-auto px-6 lg:px-12 grid grid-cols-1 lg:grid-cols-2 items-center justify-center py-12 lg:py-0 relative z-10">
        <div className="flex justify-center mb-12 lg:mb-0 order-1">
          <div className="relative w-full max-w-[320px] md:max-w-[400px] aspect-square">
            <Image
              src={IMG}
              alt={t("imageAlt")}
              fill
              sizes="(min-width: 768px) 400px, 320px"
              className="rounded-3xl shadow-2xl object-cover ring-8 ring-background dark:ring-gray-800"
              priority
            />
          </div>
        </div>

        <div className="text-center lg:text-left order-2">
          <h1 className="text-4xl lg:text-6xl font-extrabold text-primary leading-tight">
            {t("titleStart")} <span className="text-secondary">{t("titleHighlight")}</span>
          </h1>
          <p className="mt-4 text-muted-foreground text-lg">{t("subtitle")}</p>
          <div className="mt-6 flex justify-center lg:justify-start space-x-4">
            <Link
              href="/signup"
              className="px-6 py-3 bg-primary text-primary-foreground text-lg font-medium rounded hover:opacity-90 transition"
            >
              {t("getStarted")}
            </Link>
            <Link
              href="/about"
              className="px-6 py-3 border border-secondary text-secondary text-lg font-medium rounded hover:bg-secondary/10 transition"
            >
              {t("learnMore")}
            </Link>
          </div>
        </div>
      </div>

      <div className="absolute top-0 left-0 w-1/3 h-1/3 bg-primary/20 rounded-full mix-blend-multiply filter blur-3xl opacity-50 dark:opacity-20 animate-blob"></div>
      <div className="absolute bottom-0 right-0 w-1/3 h-1/3 bg-secondary/20 rounded-full mix-blend-multiply filter blur-3xl opacity-50 dark:opacity-20 animate-blob animation-delay-2000"></div>
    </section>
  );
}
