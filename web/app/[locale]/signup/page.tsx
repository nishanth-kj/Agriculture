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

export default function SignUpPage() {
  const t = useTranslations('Signup')
  const { register } = useAuth()
  const [form, setForm] = useState({ name: '', email: '', password: '' })
  const [loading, setLoading] = useState(false)

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setForm({ ...form, [e.target.name]: e.target.value })
  }

  const handleSubmit = async () => {
    if (!form.name || !form.email || !form.password) {
      toast.error(t('fillAll'))
      return
    }
    setLoading(true)
    try {
      await register(form)
      toast.success(t('success'))
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : t('failed'))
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
            <Label htmlFor="signup-name">{t('name')}</Label>
            <Input id="signup-name" name="name" autoComplete="name" placeholder={t('namePlaceholder')} onChange={handleChange} />
          </div>
          <div className="space-y-2">
            <Label htmlFor="signup-email">{t('email')}</Label>
            <Input id="signup-email" name="email" type="email" autoComplete="email" placeholder="email@example.com" onChange={handleChange} />
          </div>
          <div className="space-y-2">
            <Label htmlFor="signup-password">{t('password')}</Label>
            <Input id="signup-password" name="password" type="password" autoComplete="new-password" placeholder="••••••••" onChange={handleChange} />
          </div>
          <Button className="w-full" onClick={handleSubmit} disabled={loading}>
            {loading ? t('submitting') : t('submit')}
          </Button>
          <p className="text-sm text-center text-muted-foreground">
            {t('haveAccount')}{' '}
            <Link href="/login" className="text-blue-600 hover:underline">{t('loginLink')}</Link>
          </p>
        </CardContent>
      </Card>
    </div>
  )
}
