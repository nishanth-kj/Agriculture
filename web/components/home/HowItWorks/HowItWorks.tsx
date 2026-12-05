"use client";
import React from 'react';
import { useTranslations } from 'next-intl';
import { FaBook, FaGithub } from 'react-icons/fa';

import { Link } from '@/i18n/navigation';

const FEATURES = [
    { key: 'crop', emoji: '🌱', tone: 'bg-green-100 dark:bg-green-900/30' },
    { key: 'soil', emoji: '🔬', tone: 'bg-blue-100 dark:bg-blue-900/30' },
    { key: 'pest', emoji: '🐞', tone: 'bg-red-100 dark:bg-red-900/30' },
] as const;

export default function HowItWorks() {
    const t = useTranslations('HowItWorks');
    return (
        <section className="min-h-[80vh] flex flex-col justify-center items-center py-24 bg-muted/30 dark:bg-gray-900/20">
            <div className="container mx-auto px-6 lg:px-12">
                <div className="text-center mb-12">
                    <h2 className="text-3xl font-bold text-foreground dark:text-white">{t('title')}</h2>
                    <p className="text-muted-foreground dark:text-gray-300 mt-2 max-w-2xl mx-auto">{t('subtitle')}</p>
                </div>

                <div className="grid grid-cols-1 md:grid-cols-3 gap-8">
                    {FEATURES.map(({ key, emoji, tone }) => (
                        <div key={key} className="bg-card dark:bg-card p-6 rounded-2xl shadow-sm border border-border dark:border-gray-800 hover:shadow-md transition-shadow text-center flex flex-col justify-center h-full">
                            <div className={`h-12 w-12 rounded-full flex items-center justify-center mb-4 mx-auto font-bold text-xl ${tone}`} aria-hidden>
                                {emoji}
                            </div>
                            <h3 className="text-xl font-semibold mb-2 dark:text-white">{t(`${key}.title`)}</h3>
                            <p className="text-muted-foreground dark:text-gray-400 text-sm">{t(`${key}.body`)}</p>
                        </div>
                    ))}
                </div>

                <div className="flex flex-col sm:flex-row justify-center items-center gap-4 mt-16">
                    <Link href="/docs" className="inline-flex items-center px-8 py-3 bg-green-600 text-white font-semibold rounded-full hover:bg-green-700 transition-colors shadow-sm hover:shadow-md">
                        <FaBook className="mr-2" />
                        {t('readDocs')}
                    </Link>
                    <a href="https://github.com/nishanth-kj/agriculture" target="_blank" rel="noopener noreferrer" className="inline-flex items-center px-8 py-3 bg-gray-900 dark:bg-gray-800 text-white font-semibold rounded-full hover:bg-gray-800 dark:hover:bg-gray-700 transition-colors shadow-sm hover:shadow-md">
                        <FaGithub className="mr-2" />
                        GitHub
                    </a>
                </div>
            </div>
        </section>
    );
}
