import { useTranslations } from 'next-intl';
import { FaGithub } from 'react-icons/fa';

import { Link } from '@/i18n/navigation';

export default function Footer() {
    const t = useTranslations('Footer');
    return (
        <footer className="bg-muted py-6 mt-auto border-t border-border">
            <div className="container mx-auto px-6 lg:px-12 flex flex-col md:flex-row justify-between items-center gap-6">
                <div className="flex flex-col md:flex-row items-center gap-4 md:gap-8 text-sm font-medium text-muted-foreground">
                    <span className="text-foreground font-bold">{t('copyright', { year: new Date().getFullYear() })}</span>
                    <nav className="flex gap-6" aria-label={t('label')}>
                        <Link href="/about" className="hover:text-primary transition-colors">{t('about')}</Link>
                        <Link href="/docs" className="hover:text-primary transition-colors">{t('docs')}</Link>
                        <Link href="/contribution" className="hover:text-primary transition-colors">{t('contribute')}</Link>
                        <Link href="/contact" className="hover:text-primary transition-colors">{t('contact')}</Link>
                    </nav>
                </div>

                <a
                    href="https://github.com/nishanth-kj/agriculture"
                    target="_blank"
                    rel="noopener noreferrer"
                    aria-label={t('github')}
                    className="text-muted-foreground hover:text-primary transition-colors"
                >
                    <FaGithub size={20} />
                </a>
            </div>
        </footer>
    );
}
