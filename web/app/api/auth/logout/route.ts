import * as rust from '@/lib/api/v1/routes';
import { rustEnabled } from '@/lib/api/v1/proxy';
import { NextRequest } from 'next/server';
import { ApiResponse } from '@/lib/server';
import { AUTH } from '@/lib';

export async function POST(req: NextRequest) {
  if (rustEnabled()) return rust.logout(req);
  const response = ApiResponse(null).success();

  response.cookies.set(AUTH.COOKIE.NAME, '', {
    maxAge: 0,
    path: AUTH.COOKIE.PATH,
  });

  return response;
}

