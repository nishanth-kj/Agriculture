import { NextRequest, NextResponse } from 'next/server';
import { checkDatabaseHealth } from '@/lib/drizzle';

export const dynamic = 'force-dynamic';

export async function GET(req: NextRequest) {
  const ready = req.nextUrl.searchParams.get('ready') === '1';
  const basePayload = {
    service: 'web',
    timestamp: new Date().toISOString(),
  };

  if (!ready) {
    return NextResponse.json({ status: 'ok', ...basePayload }, { status: 200 });
  }

  const dbCheck = await checkDatabaseHealth();
  if (!dbCheck.ok) {
    return NextResponse.json(
      {
        status: 'degraded',
        ...basePayload,
        checks: {
          database: dbCheck,
        },
      },
      { status: 503 }
    );
  }

  return NextResponse.json(
    {
      status: 'ok',
      ...basePayload,
      checks: {
        database: dbCheck,
      },
    },
    { status: 200 }
  );
}

