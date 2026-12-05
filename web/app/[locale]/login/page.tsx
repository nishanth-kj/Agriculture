'use client'

import { useState } from 'react'
import { useTranslations } from 'next-intl'
import { toast } from 'sonner'

import { Button } from '@/components/ui/button'
import { Card, CardContent } from '@/components/ui/card'
import { Checkbox } from '@/components/ui/checkbox'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { useAuth } from '@/context/AuthContext'
import { Link } from '@/i18n/navigation'

export default function LoginPage() {
  const t = useTranslations('Login')
  const { login } = useAuth()
  const [form, setForm] = useState({ email: '', password: '' })
  const [isWorker, setIsWorker] = useState(false)
  const [loading, setLoading] = useState(false)

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setForm({ ...form, [e.target.name]: e.target.value })
  }

  const handleLogin = async () => {
    if (!form.email || !form.password) {
      toast.error(t('fillAll'))
      return
    }
    const identity = form.email.trim()
    if (isWorker) {
      if (identity.includes('@') || identity.length < 3) {
        toast.error(t('invalidUsername'))
        return
      }
    } else if (!/^\S+@\S+\.\S+$/.test(identity)) {
      toast.error(t('invalidEmail'))
      return
    }

    setLoading(true)
    try {
      await login({ ...form })
      toast.success(t('success'))
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : t('invalidCredentials'))
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="flex items-center justify-center h-screen">
      <Card className="w-full max-w-sm p-4">
        <CardContent className="space-y-4">
          <h1 className="text-xl font-bold text-center">{t('title')}</h1>

          <div className="space-y-2">
            <Label htmlFor="login-identity">{isWorker ? t('username') : t('email')}</Label>
            <Input
              id="login-identity"
              name="email"
              type={isWorker ? 'text' : 'email'}
              autoComplete="username"
              placeholder={isWorker ? t('usernamePlaceholder') : 'email@example.com'}
              onChange={handleChange}
            />
          </div>

          <div className="space-y-2">
            <Label htmlFor="login-password">{t('password')}</Label>
            <Input id="login-password" name="password" type="password" autoComplete="current-password" placeholder="••••••••" onChange={handleChange} />
          </div>

          <div className="flex items-center space-x-2 py-2">
            <Checkbox id="worker-toggle" checked={isWorker} onCheckedChange={(checked) => setIsWorker(checked as boolean)} />
            <Label htmlFor="worker-toggle" className="text-sm cursor-pointer">{t('workerLogin')}</Label>
          </div>

          <Button className="w-full" onClick={handleLogin} disabled={loading}>
            {loading ? t('submitting') : t('submit')}
          </Button>

          <p className="text-sm text-center text-muted-foreground">
            {t('noAccount')}{' '}
            <Link href="/signup" className="text-blue-600 hover:underline">{t('signupLink')}</Link>
          </p>
        </CardContent>
      </Card>
    </div>
  )
}
