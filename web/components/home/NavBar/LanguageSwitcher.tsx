'use client'

import { useLocale, useTranslations } from 'next-intl'
import { FaGlobe } from 'react-icons/fa'

import { usePathname, useRouter } from '@/i18n/navigation'
import { LOCALE_NAMES, routing, type Locale } from '@/i18n/routing'

/** Switches the page to another language, keeping the current path. */
export default function LanguageSwitcher({ className = '' }: { className?: string }) {
    const t = useTranslations('Nav')
    const locale = useLocale() as Locale
    const pathname = usePathname()
    const router = useRouter()

    return (
        <label className={`flex items-center gap-2 text-sm text-gray-700 dark:text-gray-300 ${className}`}>
            <FaGlobe aria-hidden className="h-4 w-4" />
            <span className="sr-only">{t('language')}</span>
            <select
                value={locale}
                onChange={(e) => router.replace(pathname, { locale: e.target.value as Locale })}
                className="bg-transparent outline-none cursor-pointer"
                aria-label={t('language')}
            >
                {routing.locales.map((l) => (
                    <option key={l} value={l} className="text-black">
                        {LOCALE_NAMES[l]}
                    </option>
                ))}
            </select>
        </label>
    )
}
