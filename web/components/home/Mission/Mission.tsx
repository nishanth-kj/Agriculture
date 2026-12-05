"use client";
import React from 'react';
import { useTranslations } from 'next-intl';
import { FaLeaf, FaRobot, FaUsers, FaArrowRight } from 'react-icons/fa';

import { Link } from '@/i18n/navigation';

const PILLARS = [
    { key: 'sustainable', icon: FaLeaf, tone: 'bg-green-100 dark:bg-green-900/30 text-green-600 dark:text-green-400' },
    { key: 'ai', icon: FaRobot, tone: 'bg-blue-100 dark:bg-blue-900/30 text-blue-600 dark:text-blue-400' },
    { key: 'farmerFirst', icon: FaUsers, tone: 'bg-purple-100 dark:bg-purple-900/30 text-purple-600 dark:text-purple-400' },
] as const;

export default function Mission() {
    const t = useTranslations('Mission');
    return (
        <section id="about" className="min-h-[60vh] flex flex-col justify-center py-24 bg-gray-50 dark:bg-gray-900/50">
            <div className="container mx-auto px-6 lg:px-12">
                <div className="max-w-5xl mx-auto text-center mb-16 space-y-6">
                    <h2 className="text-3xl lg:text-4xl font-bold text-gray-900 dark:text-white">
                        {t('titleStart')} <span className="text-green-600">AgriTech</span>
                    </h2>

                    <div className="bg-white dark:bg-card p-8 rounded-2xl shadow-sm border border-gray-100 dark:border-gray-800">
                        <p className="text-lg text-gray-700 dark:text-gray-300 leading-relaxed md:px-8">
                            {t('bodyStart')}{' '}
                            <span className="font-semibold text-green-600 dark:text-green-400">{t('bodyHighlight')}</span>{' '}
                            {t('bodyEnd')}
                        </p>

                        <div className="mt-8 flex justify-center">
                            <Link href="/about" className="group inline-flex items-center px-6 py-2 bg-green-600 hover:bg-green-700 text-white font-medium text-lg rounded-full transition-all duration-300 shadow-lg hover:shadow-green-500/30 transform hover:-translate-y-1">
                                {t('learnMore')}
                                <FaArrowRight className="ml-3 group-hover:translate-x-1 transition-transform" />
                            </Link>
                        </div>
                    </div>
                </div>

                <div className="grid grid-cols-1 md:grid-cols-3 gap-10">
                    {PILLARS.map(({ key, icon: Icon, tone }) => (
                        <div key={key} className="text-center p-6 bg-white dark:bg-card rounded-xl shadow-sm hover:shadow-md transition-shadow">
                            <div className={`w-16 h-16 mx-auto rounded-full flex items-center justify-center text-2xl mb-4 ${tone}`}>
                                <Icon />
                            </div>
                            <h3 className="text-xl font-bold text-gray-900 dark:text-white mb-3">{t(`${key}.title`)}</h3>
                            <p className="text-gray-600 dark:text-gray-400 text-sm">{t(`${key}.body`)}</p>
                        </div>
                    ))}
                </div>
            </div>
        </section>
    );
}
