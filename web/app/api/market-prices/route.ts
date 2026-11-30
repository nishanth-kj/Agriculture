import { NextResponse } from 'next/server';

/**
 * Server-side proxy for data.gov.in mandi prices (SEC-04). The API key stays on the
 * server (DATA_GOV_API_KEY) instead of being shipped to browsers as NEXT_PUBLIC_*.
 * Responses are cached for 15 minutes to stay within the provider's rate limits.
 */
const RESOURCE = 'https://api.data.gov.in/resource/9ef84268-d588-465a-a308-a864a43d0070';

export const revalidate = 900;

export async function GET() {
  const key = process.env.DATA_GOV_API_KEY;
  if (!key) {
    return NextResponse.json({ records: [], error: 'market prices are not configured' }, { status: 503 });
  }
  try {
    // Route-level `revalidate` caches this handler output for 15 minutes.
    const res = await fetch(`${RESOURCE}?api-key=${encodeURIComponent(key)}&format=json&limit=10`);
    if (!res.ok) {
      return NextResponse.json({ records: [], error: `upstream returned ${res.status}` }, { status: 502 });
    }
    const data = (await res.json()) as { records?: Array<Record<string, string>> };
    const records = (data.records ?? []).map((entry) => ({
      commodity: entry['commodity'],
      value: parseFloat(entry['modal_price'] || entry['min_price'] || '0'),
      state: entry['state'],
      market: entry['market'],
      variety: entry['variety'],
      arrival_date: entry['arrival_date'],
    }));
    return NextResponse.json({ records });
  } catch {
    return NextResponse.json({ records: [], error: 'market prices are unavailable' }, { status: 502 });
  }
}
