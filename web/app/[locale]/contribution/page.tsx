import { getTranslations, setRequestLocale } from 'next-intl/server';
import { FaBook, FaBug, FaCheckCircle, FaCode, FaGithub, FaLightbulb, FaUsers } from 'react-icons/fa';

import { Link } from '@/i18n/navigation';
import type { Locale } from '@/i18n/routing';

const REPO = 'https://github.com/nishanth-kj/agriculture';
const STEPS = ['fork', 'clone', 'branch', 'change', 'commit', 'pr'] as const;
const STANDARDS = ['clean', 'style', 'comments', 'types', 'lint'] as const;
const PR_TIPS = ['focused', 'description', 'issues', 'feedback', 'docs'] as const;

const code = (chunks: React.ReactNode) => (
    <code className="bg-gray-200 dark:bg-gray-800 px-1 rounded">{chunks}</code>
);

export default async function ContributionPage({ params }: { params: Promise<{ locale: Locale }> }) {
    const { locale } = await params;
    setRequestLocale(locale);
    const t = await getTranslations('Contribution');

    return (
        <div className="container mx-auto px-6 py-12 max-w-6xl">
            <div className="text-center mb-12">
                <h1 className="text-4xl font-bold text-green-800 dark:text-green-500 mb-4">{t('title')}</h1>
                <p className="text-lg text-gray-600 dark:text-gray-300 max-w-3xl mx-auto">{t('intro')}</p>
            </div>

            <div className="grid md:grid-cols-3 gap-6 mb-16">
                <div className="border border-gray-200 dark:border-gray-700 p-6 rounded-xl shadow-sm hover:shadow-md transition bg-white dark:bg-gray-900">
                    <FaCode className="text-4xl text-green-600 mb-4" />
                    <h2 className="text-xl font-bold mb-2 text-gray-900 dark:text-white">{t('codeTitle')}</h2>
                    <p className="text-gray-600 dark:text-gray-400 mb-4">{t('codeBody')}</p>
                    <a href={REPO} target="_blank" rel="noopener noreferrer" className="text-green-600 font-semibold hover:underline flex items-center">
                        <FaGithub className="mr-2" /> {t('viewRepo')} →
                    </a>
                </div>
                <div className="border border-gray-200 dark:border-gray-700 p-6 rounded-xl shadow-sm hover:shadow-md transition bg-white dark:bg-gray-900">
                    <FaBug className="text-4xl text-red-600 mb-4" />
                    <h2 className="text-xl font-bold mb-2 text-gray-900 dark:text-white">{t('issuesTitle')}</h2>
                    <p className="text-gray-600 dark:text-gray-400 mb-4">{t('issuesBody')}</p>
                    <a href={`${REPO}/issues`} target="_blank" rel="noopener noreferrer" className="text-green-600 font-semibold hover:underline">
                        {t('openIssue')} →
                    </a>
                </div>
                <div className="border border-gray-200 dark:border-gray-700 p-6 rounded-xl shadow-sm hover:shadow-md transition bg-white dark:bg-gray-900">
                    <FaBook className="text-4xl text-blue-600 mb-4" />
                    <h2 className="text-xl font-bold mb-2 text-gray-900 dark:text-white">{t('docsTitle')}</h2>
                    <p className="text-gray-600 dark:text-gray-400 mb-4">{t('docsBody')}</p>
                    <Link href="/docs" className="text-green-600 font-semibold hover:underline flex items-center">
                        <FaBook className="mr-2" /> {t('readDocs')} →
                    </Link>
                </div>
            </div>

            <div className="bg-gray-50 dark:bg-gray-900/50 p-8 rounded-xl border border-gray-100 dark:border-gray-800 mb-12">
                <h2 className="text-2xl font-bold text-gray-800 dark:text-gray-100 mb-6">{t('gettingStarted')}</h2>
                <ol className="space-y-4 text-gray-700 dark:text-gray-300">
                    {STEPS.map((step, i) => (
                        <li key={step} className="flex items-start">
                            <span className="bg-green-100 dark:bg-green-900/30 text-green-800 dark:text-green-400 px-3 py-1 rounded-full text-sm font-bold mr-4 shrink-0">{i + 1}</span>
                            <div>
                                <p className="font-semibold mb-1">{t(`steps.${step}.title`)}</p>
                                <p className="text-sm text-gray-600 dark:text-gray-400">{t.rich(`steps.${step}.body`, { code })}</p>
                            </div>
                        </li>
                    ))}
                </ol>
            </div>

            <div className="grid md:grid-cols-2 gap-8 mb-12">
                {[
                    { key: 'standards', icon: <FaCheckCircle className="text-2xl text-green-600 mr-3" />, items: STANDARDS },
                    { key: 'prTips', icon: <FaLightbulb className="text-2xl text-yellow-600 mr-3" />, items: PR_TIPS },
                ].map(({ key, icon, items }) => (
                    <div key={key} className="border border-gray-200 dark:border-gray-700 rounded-xl p-6 bg-white dark:bg-gray-900">
                        <div className="flex items-center mb-4">
                            {icon}
                            <h3 className="text-xl font-bold text-gray-900 dark:text-white">{t(`${key}.title`)}</h3>
                        </div>
                        <ul className="space-y-2 text-gray-700 dark:text-gray-300">
                            {items.map((item) => (
                                <li key={item} className="flex items-start">
                                    <span className="text-green-600 mr-2">•</span>
                                    <span>{t(`${key}.${item}`)}</span>
                                </li>
                            ))}
                        </ul>
                    </div>
                ))}
            </div>

            <div className="bg-gradient-to-r from-green-50 to-blue-50 dark:from-green-900/20 dark:to-blue-900/20 p-8 rounded-xl border border-green-200 dark:border-green-800">
                <div className="flex items-center mb-4">
                    <FaUsers className="text-3xl text-green-600 mr-3" />
                    <h3 className="text-2xl font-bold text-gray-900 dark:text-white">{t('communityTitle')}</h3>
                </div>
                <p className="text-gray-700 dark:text-gray-300 mb-4">{t('communityBody')}</p>
                <div className="flex flex-wrap gap-4">
                    <a href={`${REPO}/discussions`} target="_blank" rel="noopener noreferrer" className="inline-flex items-center px-4 py-2 bg-green-600 text-white font-medium rounded-lg hover:bg-green-700 transition-colors">
                        <FaGithub className="mr-2" /> {t('discussions')}
                    </a>
                    <a href={`${REPO}/issues`} target="_blank" rel="noopener noreferrer" className="inline-flex items-center px-4 py-2 bg-white dark:bg-gray-800 border border-gray-300 dark:border-gray-700 text-gray-700 dark:text-gray-200 font-medium rounded-lg hover:bg-gray-50 dark:hover:bg-gray-700 transition-colors">
                        {t('viewIssues')}
                    </a>
                </div>
            </div>
        </div>
    );
}
