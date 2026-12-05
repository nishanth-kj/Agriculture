'use client';

import { useEffect } from 'react';
import { useTranslations } from 'next-intl';
import { FaHistory, FaUser } from 'react-icons/fa';
import { toast } from 'sonner';

import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useAuth } from '@/context/AuthContext';
import { useRouter } from '@/i18n/navigation';

export default function ProfilePage() {
  const t = useTranslations('Profile');
  const { user, loading } = useAuth();
  const router = useRouter();

  useEffect(() => {
    if (!loading && !user) {
      toast.error(t('notLoggedIn'));
      router.push('/login');
    }
  }, [user, loading, router, t]);

  if (loading) {
    return (
      <div className="flex justify-center items-center min-h-screen" role="status" aria-label={t('loading')}>
        <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-green-500"></div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-50 dark:bg-background pt-24 px-4 pb-12">
      <div className="max-w-4xl mx-auto space-y-6">
        <Card className="border-none shadow-md bg-white dark:bg-card">
          <CardContent className="p-6 sm:p-8 flex flex-col sm:flex-row items-center gap-6">
            <Avatar className="h-24 w-24 border-4 border-green-100 dark:border-green-900/30">
              <AvatarFallback className="bg-green-600 text-white text-3xl font-bold">
                {user?.name ? user.name[0].toUpperCase() : <FaUser />}
              </AvatarFallback>
            </Avatar>
            <div className="text-center sm:text-left flex-1">
              <h1 className="text-3xl font-bold text-gray-900 dark:text-white mb-2">{user?.name}</h1>
              <p className="text-gray-500 dark:text-gray-400 flex items-center justify-center sm:justify-start gap-2 mb-4">
                <FaUser className="text-sm" /> {user?.email}
              </p>
              <Badge variant="outline" className="border-gray-300 text-gray-600 dark:border-gray-700 dark:text-gray-400 uppercase">
                {user?.role || t('defaultRole')}
              </Badge>
            </div>
          </CardContent>
        </Card>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <Card>
            <CardHeader>
              <CardTitle className="flex items-center gap-2">
                <FaHistory className="text-blue-500" /> {t('activityTitle')}
              </CardTitle>
              <CardDescription>{t('activityDescription')}</CardDescription>
            </CardHeader>
            <CardContent>
              <p className="text-center text-sm text-gray-500 py-4">{t('noActivity')}</p>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle className="flex items-center gap-2">
                <FaUser className="text-purple-500" /> {t('accountTitle')}
              </CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="flex justify-between items-center py-2 border-b dark:border-gray-700">
                <span className="text-sm text-gray-500">{t('username')}</span>
                <span className="font-medium">{user?.username}</span>
              </div>
              <div className="flex justify-between items-center py-2 border-b dark:border-gray-700">
                <span className="text-sm text-gray-500">{t('farms')}</span>
                <span className="font-medium">{user?.farms?.length ?? 0}</span>
              </div>
              <Button className="w-full mt-4" variant="secondary" onClick={() => router.push('/dashboard')}>
                {t('goToDashboard')}
              </Button>
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  );
}
