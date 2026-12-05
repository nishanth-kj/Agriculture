import { getTranslations, setRequestLocale } from 'next-intl/server';
import { FaCode, FaCodeBranch, FaGithub, FaInfoCircle, FaRust, FaTerminal } from 'react-icons/fa';

import { Link } from '@/i18n/navigation';
import type { Locale } from '@/i18n/routing';

const REPO = 'https://github.com/nishanth-kj/agriculture';

/** Public API examples; the full reference is the API's Swagger UI at /api/v1/docs. */
const ENDPOINTS = [
    {
        key: 'login',
        method: 'POST',
        path: '/api/v1/auth/login',
        body: `{ "identifier": "farmer", "password": "••••••••" }`,
    },
    {
        key: 'inventory',
        method: 'GET',
        path: '/api/v1/farms/{farm_id}/inventory?limit=20',
        body: '',
    },
    {
        key: 'jobs',
        method: 'POST',
        path: '/api/v1/jobs?wait=true',
        body: `{
  "job_type": "soil_fertility",
  "farm_id": 1,
  "input": { "N": 250, "P": 10, "K": 300, "pH": 7.2, "EC": 0.5, "OC": 0.6,
             "S": 12, "Zn": 0.4, "Fe": 4.5, "Cu": 1.1, "Mn": 6.5, "B": 0.6 }
}`,
    },
] as const;

const NAV = [
    { group: 'navGettingStarted', items: [['introduction', 'navIntroduction'], ['installation', 'navInstallation'], ['contributing', 'navContributing']] },
    { group: 'navReference', items: [['api', 'navApi']] },
] as const;

export default async function DocsPage({ params }: { params: Promise<{ locale: Locale }> }) {
    const { locale } = await params;
    setRequestLocale(locale);
    const t = await getTranslations('Docs');
    const linkClass = 'block px-2 py-1.5 text-sm text-gray-600 dark:text-gray-400 hover:text-green-600 dark:hover:text-green-400 hover:bg-green-50 dark:hover:bg-green-900/30 rounded-md transition font-medium';

    return (
        <div className="flex flex-col lg:flex-row min-h-screen container mx-auto px-4 lg:px-6 py-12 gap-10 dark:bg-background">
            <aside className="w-full lg:w-64 flex-shrink-0 hidden lg:block">
                <div className="sticky top-24 space-y-8">
                    {NAV.map(({ group, items }) => (
                        <div key={group}>
                            <h2 className="font-bold text-gray-900 dark:text-gray-100 mb-4 px-2">{t(group)}</h2>
                            <nav className="space-y-1">
                                {items.map(([anchor, label]) => (
                                    <a key={anchor} href={`#${anchor}`} className={linkClass}>{t(label)}</a>
                                ))}
                            </nav>
                        </div>
                    ))}
                    <div>
                        <h2 className="font-bold text-gray-900 dark:text-gray-100 mb-4 px-2">{t('navResources')}</h2>
                        <nav className="space-y-1">
                            <a href={REPO} target="_blank" rel="noopener noreferrer" className={`${linkClass} flex items-center`}>
                                <FaGithub className="mr-2" /> {t('repo')}
                            </a>
                            <a href={`${REPO}/issues`} target="_blank" rel="noopener noreferrer" className={`${linkClass} flex items-center`}>
                                <FaInfoCircle className="mr-2" /> {t('support')}
                            </a>
                        </nav>
                    </div>
                </div>
            </aside>

            <main className="flex-1 max-w-4xl w-full">
                <section id="introduction" className="mb-12 lg:mb-16 scroll-mt-28">
                    <h1 className="text-3xl lg:text-4xl font-bold text-gray-900 dark:text-white mb-6">{t('title')}</h1>
                    <p className="text-lg lg:text-xl text-gray-600 dark:text-gray-300 leading-relaxed mb-8">{t('intro')}</p>
                    <div className="bg-blue-50 dark:bg-blue-900/20 border border-blue-100 dark:border-blue-900/50 rounded-xl p-6 flex items-start">
                        <FaCode className="text-blue-600 dark:text-blue-400 text-xl mt-1 mr-4 flex-shrink-0" />
                        <div>
                            <h2 className="font-bold text-blue-900 dark:text-blue-200 mb-2">{t('architectureTitle')}</h2>
                            <p className="text-blue-800 dark:text-blue-300 text-sm">{t('architectureBody')}</p>
                        </div>
                    </div>
                </section>

                <section id="installation" className="mb-12 lg:mb-16 scroll-mt-28">
                    <h2 className="text-2xl font-bold text-gray-900 dark:text-white mb-6 border-b pb-2 flex items-center">
                        <FaTerminal className="mr-3 text-gray-500" /> {t('installTitle')}
                    </h2>
                    <p className="text-gray-600 dark:text-gray-300 mb-4">{t('installBody')}</p>
                    <pre className="bg-gray-900 text-gray-100 rounded-xl p-6 font-mono text-sm overflow-x-auto shadow-lg">{`git clone ${REPO}.git
cd agriculture

# API (http://localhost:8080)
cd api && cp .env.example .env && cargo run

# AI service (http://localhost:8000, internal)
cd ai && cp .env.example .env && uv sync && uv run python manage.py runserver

# Web (http://localhost:3000)
cd web && cp .env.example .env.local && npm install && npm run dev`}</pre>
                </section>

                <section id="api" className="mb-16 scroll-mt-28">
                    <h2 className="text-2xl font-bold text-gray-900 dark:text-white mb-6 border-b pb-2 flex items-center">
                        <FaRust className="mr-3 text-orange-600" /> {t('apiTitle')}
                    </h2>
                    <p className="text-sm text-gray-600 dark:text-gray-300 mb-6">
                        {t.rich('apiBody', { code: (chunks) => <code className="bg-gray-100 dark:bg-gray-800 px-1 rounded">{chunks}</code> })}
                    </p>
                    <div className="space-y-6">
                        {ENDPOINTS.map((e) => (
                            <div key={e.key} className="border border-gray-200 dark:border-gray-700 rounded-xl overflow-hidden">
                                <div className="bg-gray-50 dark:bg-gray-900 px-6 py-4 border-b border-gray-200 dark:border-gray-700 flex items-center gap-4">
                                    <span className="bg-green-100 text-green-700 px-3 py-1 rounded-md text-sm font-bold font-mono">{e.method}</span>
                                    <code className="text-gray-800 dark:text-gray-200 font-mono font-medium break-all">{e.path}</code>
                                </div>
                                <div className="p-6">
                                    <p className="text-sm text-gray-600 dark:text-gray-300">{t(`endpoints.${e.key}`)}</p>
                                    {e.body && (
                                        <pre className="mt-4 bg-gray-50 dark:bg-gray-900 p-4 rounded-lg text-xs font-mono text-gray-700 dark:text-gray-300 overflow-x-auto">{e.body}</pre>
                                    )}
                                </div>
                            </div>
                        ))}
                    </div>
                </section>

                <section id="contributing" className="mb-16 scroll-mt-28">
                    <h2 className="text-2xl font-bold text-gray-900 dark:text-white mb-6 border-b pb-2 flex items-center">
                        <FaCodeBranch className="mr-3 text-green-600" /> {t('contributingTitle')}
                    </h2>
                    <div className="bg-gradient-to-r from-green-50 to-blue-50 dark:from-green-900/20 dark:to-blue-900/20 p-8 rounded-xl border border-green-200 dark:border-green-800">
                        <p className="text-gray-700 dark:text-gray-300 mb-6 text-lg">{t('contributingBody')}</p>
                        <div className="flex flex-col sm:flex-row gap-4">
                            <Link href="/contribution" className="inline-flex items-center justify-center px-6 py-3 bg-green-600 text-white font-medium rounded-lg hover:bg-green-700 transition-colors shadow-md">
                                <FaCodeBranch className="mr-2" /> {t('contributionGuide')}
                            </Link>
                            <a href={REPO} target="_blank" rel="noopener noreferrer" className="inline-flex items-center justify-center px-6 py-3 bg-white dark:bg-gray-800 border border-gray-300 dark:border-gray-700 text-gray-700 dark:text-gray-200 font-medium rounded-lg hover:bg-gray-50 dark:hover:bg-gray-700 transition-colors">
                                <FaGithub className="mr-2" /> {t('repo')}
                            </a>
                        </div>
                    </div>
                </section>
            </main>
        </div>
    );
}
