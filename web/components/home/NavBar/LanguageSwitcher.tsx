'use client'

import { useTransition } from 'react'
import { useLocale, useTranslations } from 'next-intl'
import { Globe } from 'lucide-react'

import { Select, SelectContent, SelectItem, SelectTrigger } from '@/components/ui/select'
import { usePathname, useRouter } from '@/i18n/navigation'
import { LOCALE_NAMES, routing, type Locale } from '@/i18n/routing'
import { cn } from '@/lib/utils'

/** Language picker: a compact globe button with a scrollable list of languages in their own script. */
export default function LanguageSwitcher({ className, full = false }: { className?: string; full?: boolean }) {
    const t = useTranslations('Nav')
    const locale = useLocale() as Locale
    const pathname = usePathname()
    const router = useRouter()
    const [isPending, startTransition] = useTransition()

    const change = (next: string) =>
        startTransition(() => router.replace(pathname, { locale: next as Locale }))

    return (
        <Select value={locale} onValueChange={change} disabled={isPending}>
            <SelectTrigger
                aria-label={t('language')}
                className={cn(
                    'h-9 gap-2 rounded-full border-gray-200 bg-transparent px-3 text-sm font-medium shadow-none',
                    'text-gray-700 hover:bg-gray-100 focus:ring-green-500/40',
                    'dark:border-gray-700 dark:text-gray-200 dark:hover:bg-gray-800',
                    full ? 'w-full justify-between' : 'w-auto',
                    className,
                )}
            >
                {/* A div, not a span: the trigger line-clamps span children, which breaks the row. */}
                <div className="flex items-center gap-2">
                    <Globe className="h-4 w-4 shrink-0" aria-hidden />
                    <div className={full ? "" : "uppercase"}>{full ? LOCALE_NAMES[locale] : locale}</div>
                </div>
            </SelectTrigger>
            <SelectContent align="end" className="max-h-80">
                {routing.locales.map((l) => (
                    <SelectItem key={l} value={l} lang={l}>
                        <span className="flex w-full items-center justify-between gap-6">
                            <span>{LOCALE_NAMES[l]}</span>
                            <span className="text-xs uppercase text-muted-foreground">{l}</span>
                        </span>
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    )
}
