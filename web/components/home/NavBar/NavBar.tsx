'use client'

import { useState } from 'react'
import { useTranslations } from 'next-intl'
import { useTheme } from 'next-themes'
import { BookOpen, GitBranch, Home, Info, LayoutDashboard, LogOut, Menu, Moon, Sun, User, X } from 'lucide-react'
import { FaGithub } from 'react-icons/fa'

import { Avatar, AvatarFallback } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { useAuth } from '@/context/AuthContext'
import { Link, usePathname } from '@/i18n/navigation'
import { cn } from '@/lib/utils'
import LanguageSwitcher from './LanguageSwitcher'

const REPO = 'https://github.com/nishanth-kj/agriculture'

const LINKS = [
    { href: '/', key: 'home', icon: Home },
    { href: '/about', key: 'about', icon: Info },
    { href: '/docs', key: 'docs', icon: BookOpen },
    { href: '/contribution', key: 'contribute', icon: GitBranch },
] as const

const iconButton =
    'inline-flex h-9 w-9 items-center justify-center rounded-full text-gray-600 transition-colors hover:bg-gray-100 hover:text-gray-900 dark:text-gray-300 dark:hover:bg-gray-800 dark:hover:text-white'

function Logo() {
    return (
        <Link href="/" className="flex items-center gap-2 whitespace-nowrap" aria-label="AgriTech">
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img src="/icon.svg" alt="" width={32} height={32} className="h-8 w-8 rounded-lg" />
            <span className="text-lg font-bold tracking-tight text-gray-900 dark:text-white">AgriTech</span>
        </Link>
    )
}

export default function NavBar() {
    const t = useTranslations('Nav')
    const { user, logout } = useAuth()
    const { setTheme, resolvedTheme } = useTheme()
    const pathname = usePathname()
    const [open, setOpen] = useState(false)

    const isActive = (href: string) => (href === '/' ? pathname === '/' : pathname.startsWith(href))
    const toggleTheme = () => setTheme(resolvedTheme === 'dark' ? 'light' : 'dark')
    const initial = user?.name?.[0]?.toUpperCase() ?? 'U'

    const themeButton = (
        <button onClick={toggleTheme} className={iconButton} aria-label={t('toggleTheme')}>
            <Sun className="hidden h-[18px] w-[18px] text-yellow-400 dark:block" />
            <Moon className="block h-[18px] w-[18px] dark:hidden" />
        </button>
    )

    return (
        <header className="fixed top-0 z-50 w-full border-b border-gray-200/70 bg-white/80 backdrop-blur-md dark:border-gray-800 dark:bg-gray-950/80">
            {/* Desktop: logo | links centred in the remaining space | actions (never overlap). */}
            <nav className="container mx-auto flex h-16 items-center gap-4 px-4 sm:px-6 xl:grid xl:grid-cols-[auto_minmax(0,1fr)_auto] lg:px-8" aria-label="Main">
                <div className="flex items-center justify-self-start">
                    <Logo />
                </div>

                {/* Desktop links */}
                <ul className="hidden items-center gap-1 justify-self-center xl:flex">
                    {LINKS.map(({ href, key, icon: Icon }) => (
                        <li key={href}>
                            <Link
                                href={href}
                                aria-current={isActive(href) ? 'page' : undefined}
                                className={cn(
                                    'flex items-center gap-2 whitespace-nowrap rounded-full px-3 py-2 text-sm font-medium transition-colors',
                                    isActive(href)
                                        ? 'bg-green-50 text-green-700 dark:bg-green-900/30 dark:text-green-400'
                                        : 'text-gray-600 hover:bg-gray-100 hover:text-gray-900 dark:text-gray-300 dark:hover:bg-gray-800 dark:hover:text-white',
                                )}
                            >
                                <Icon className="hidden h-4 w-4 2xl:block" aria-hidden />
                                {t(key)}
                            </Link>
                        </li>
                    ))}
                </ul>

                {/* Desktop actions */}
                <div className="hidden items-center gap-2 justify-self-end xl:flex">
                    {themeButton}
                    <a href={REPO} target="_blank" rel="noopener noreferrer" className={iconButton} aria-label="GitHub">
                        <FaGithub className="h-[18px] w-[18px]" />
                    </a>
                    <span className="mx-1 h-6 w-px bg-gray-200 dark:bg-gray-700" aria-hidden />

                    {user ? (
                        <Popover>
                            <PopoverTrigger asChild>
                                <button className="rounded-full ring-offset-2 transition focus:outline-none focus-visible:ring-2 focus-visible:ring-green-500" aria-label={t('profile')}>
                                    <Avatar className="h-9 w-9 border border-gray-200 dark:border-gray-700">
                                        <AvatarFallback className="bg-green-100 font-semibold text-green-700 dark:bg-green-900/40 dark:text-green-300">
                                            {initial}
                                        </AvatarFallback>
                                    </Avatar>
                                </button>
                            </PopoverTrigger>
                            <PopoverContent className="mt-2 w-60 p-2" align="end">
                                <div className="border-b border-gray-100 px-3 py-2 dark:border-gray-800">
                                    <p className="truncate font-semibold text-gray-900 dark:text-gray-100">{user.name}</p>
                                    <p className="truncate text-xs text-gray-500 dark:text-gray-400">{user.email ?? user.username}</p>
                                </div>
                                <div className="mt-1 space-y-0.5">
                                    <Link href="/dashboard" className="flex items-center gap-2 rounded-md px-3 py-2 text-sm text-gray-700 hover:bg-gray-100 dark:text-gray-200 dark:hover:bg-gray-800">
                                        <LayoutDashboard className="h-4 w-4" /> {t('dashboard')}
                                    </Link>
                                    <Link href="/profile" className="flex items-center gap-2 rounded-md px-3 py-2 text-sm text-gray-700 hover:bg-gray-100 dark:text-gray-200 dark:hover:bg-gray-800">
                                        <User className="h-4 w-4" /> {t('profileSettings')}
                                    </Link>
                                </div>
                                <div className="mt-1 border-t border-gray-100 pt-1 dark:border-gray-800">
                                    <button
                                        onClick={logout}
                                        className="flex w-full items-center gap-2 rounded-md px-3 py-2 text-sm text-red-600 hover:bg-red-50 dark:hover:bg-red-900/20"
                                    >
                                        <LogOut className="h-4 w-4" /> {t('logout')}
                                    </button>
                                </div>
                            </PopoverContent>
                        </Popover>
                    ) : (
                        <div className="flex items-center gap-2">
                            <Link
                                href="/login"
                                className="whitespace-nowrap rounded-full px-4 py-2 text-sm font-medium text-gray-700 transition-colors hover:bg-gray-100 dark:text-gray-200 dark:hover:bg-gray-800"
                            >
                                {t('login')}
                            </Link>
                            <Link
                                href="/signup"
                                className="whitespace-nowrap rounded-full bg-green-600 px-4 py-2 text-sm font-medium text-white shadow-sm transition-colors hover:bg-green-700"
                            >
                                {t('signup')}
                            </Link>
                        </div>
                    )}
                    <LanguageSwitcher />
                </div>

                {/* Mobile actions */}
                <div className="ml-auto flex items-center gap-1 xl:hidden">
                    {themeButton}
                    <button onClick={() => setOpen((o) => !o)} className={iconButton} aria-label={t('menu')} aria-expanded={open}>
                        {open ? <X className="h-5 w-5" /> : <Menu className="h-5 w-5" />}
                    </button>
                </div>
            </nav>

            {/* Mobile menu */}
            {open && (
                <div className="border-t border-gray-200 bg-white px-4 pb-6 pt-4 shadow-lg dark:border-gray-800 dark:bg-gray-950 xl:hidden">
                    {user && (
                        <div className="mb-4 flex items-center gap-3 rounded-xl bg-gray-50 p-3 dark:bg-gray-900">
                            <Avatar className="h-10 w-10">
                                <AvatarFallback className="bg-green-600 text-white">{initial}</AvatarFallback>
                            </Avatar>
                            <div className="min-w-0">
                                <p className="truncate font-semibold text-gray-900 dark:text-white">{user.name}</p>
                                <p className="truncate text-xs text-gray-500 dark:text-gray-400">{user.email ?? user.username}</p>
                            </div>
                        </div>
                    )}

                    <ul className="space-y-1">
                        {LINKS.map(({ href, key, icon: Icon }) => (
                            <li key={href}>
                                <Link
                                    href={href}
                                    onClick={() => setOpen(false)}
                                    aria-current={isActive(href) ? 'page' : undefined}
                                    className={cn(
                                        'flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium',
                                        isActive(href)
                                            ? 'bg-green-50 text-green-700 dark:bg-green-900/30 dark:text-green-400'
                                            : 'text-gray-700 hover:bg-gray-100 dark:text-gray-200 dark:hover:bg-gray-800',
                                    )}
                                >
                                    <Icon className="h-4 w-4" aria-hidden /> {t(key)}
                                </Link>
                            </li>
                        ))}
                        {user && (
                            <>
                                <li>
                                    <Link href="/dashboard" onClick={() => setOpen(false)} className="flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium text-gray-700 hover:bg-gray-100 dark:text-gray-200 dark:hover:bg-gray-800">
                                        <LayoutDashboard className="h-4 w-4" /> {t('dashboard')}
                                    </Link>
                                </li>
                                <li>
                                    <Link href="/profile" onClick={() => setOpen(false)} className="flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium text-gray-700 hover:bg-gray-100 dark:text-gray-200 dark:hover:bg-gray-800">
                                        <User className="h-4 w-4" /> {t('profile')}
                                    </Link>
                                </li>
                            </>
                        )}
                    </ul>

                    <div className="mt-4 flex items-center gap-2 border-t border-gray-200 pt-4 dark:border-gray-800">
                        <LanguageSwitcher full className="flex-1" />
                        <a href={REPO} target="_blank" rel="noopener noreferrer" className={iconButton} aria-label="GitHub">
                            <FaGithub className="h-[18px] w-[18px]" />
                        </a>
                    </div>

                    <div className="mt-4">
                        {user ? (
                            <Button
                                variant="outline"
                                className="w-full justify-center gap-2 border-red-200 text-red-600 hover:bg-red-50 hover:text-red-700 dark:border-red-900/50 dark:hover:bg-red-900/20"
                                onClick={() => {
                                    setOpen(false)
                                    logout()
                                }}
                            >
                                <LogOut className="h-4 w-4" /> {t('logout')}
                            </Button>
                        ) : (
                            <div className="grid grid-cols-2 gap-3">
                                <Link
                                    href="/login"
                                    onClick={() => setOpen(false)}
                                    className="rounded-lg border border-gray-200 py-2.5 text-center text-sm font-medium text-gray-900 hover:bg-gray-50 dark:border-gray-700 dark:text-gray-100 dark:hover:bg-gray-800"
                                >
                                    {t('login')}
                                </Link>
                                <Link
                                    href="/signup"
                                    onClick={() => setOpen(false)}
                                    className="rounded-lg bg-green-600 py-2.5 text-center text-sm font-medium text-white shadow-sm hover:bg-green-700"
                                >
                                    {t('signup')}
                                </Link>
                            </div>
                        )}
                    </div>
                </div>
            )}
        </header>
    )
}
