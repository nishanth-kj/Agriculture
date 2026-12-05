'use client'

import { useState } from 'react'
import { useTranslations } from 'next-intl'
import { toast } from 'sonner'

import { Button } from '@/components/ui/button'
import { Card, CardContent } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { useAuth } from '@/context/AuthContext'
import { Link } from '@/i18n/navigation'

export default function LoginPage() {
  const t = useTranslations('Login')
  const { login } = useAuth()
  const [form, setForm] = useState({ identifier: '', password: '' })
  const [loading, setLoading] = useState(false)

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setForm({ ...form, [e.target.name]: e.target.value })
  }

  const handleLogin = async (e: React.FormEvent) => {
    e.preventDefault()
    const identifier = form.identifier.trim()
    if (!identifier || !form.password) {
      toast.error(t('fillAll'))
      return
    }
    setLoading(true)
    try {
      // The API accepts an email address or a username as the identifier.
      await login({ identifier, password: form.password })
      toast.success(t('success'))
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : t('invalidCredentials'))
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="flex items-center justify-center h-screen px-4">
      <Card className="w-full max-w-sm p-4">
        <CardContent className="pt-6">
          <form onSubmit={handleLogin} className="space-y-4">
            <h1 className="text-xl font-bold text-center">{t('title')}</h1>

            <div className="space-y-2">
              <Label htmlFor="login-identifier">{t('email')} / {t('username')}</Label>
              <Input
                id="login-identifier"
                name="identifier"
                autoComplete="username"
                placeholder="email@example.com"
                value={form.identifier}
                onChange={handleChange}
              />
            </div>

            <div className="space-y-2">
              <Label htmlFor="login-password">{t('password')}</Label>
              <Input
                id="login-password"
                name="password"
                type="password"
                autoComplete="current-password"
                placeholder="••••••••"
                value={form.password}
                onChange={handleChange}
              />
            </div>

            <Button type="submit" className="w-full" disabled={loading}>
              {loading ? t('submitting') : t('submit')}
            </Button>

            <p className="text-sm text-center text-muted-foreground">
              {t('noAccount')}{' '}
              <Link href="/signup" className="text-blue-600 hover:underline">{t('signupLink')}</Link>
            </p>
          </form>
        </CardContent>
      </Card>
    </div>
  )
}
