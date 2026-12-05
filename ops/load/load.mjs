#!/usr/bin/env node
// Dependency-free load test for the Rust API (#45). Registers one user, then runs a
// read/write mix with N concurrent virtual users for D seconds and reports throughput,
// latency percentiles and errors. Fails (exit 1) if p95 or the error rate exceed budgets.
//
//   node ops/load/load.mjs [baseUrl=http://localhost:4000] [vus=20] [seconds=20]
//   P95_BUDGET_MS=300 ERROR_BUDGET=0.01 node ops/load/load.mjs ...

const [base = "http://localhost:4000", vusArg = "20", secondsArg = "20"] = process.argv.slice(2);
const VUS = Number(vusArg);
const SECONDS = Number(secondsArg);
const P95_BUDGET = Number(process.env.P95_BUDGET_MS ?? 300);
const ERROR_BUDGET = Number(process.env.ERROR_BUDGET ?? 0.01);

async function call(method, path, token, body, headers = {}) {
  const t0 = performance.now();
  const res = await fetch(base + path, {
    method,
    headers: {
      "content-type": "application/json",
      ...(token ? { authorization: `Bearer ${token}` } : {}),
      ...headers,
    },
    body: body ? JSON.stringify(body) : undefined,
  });
  const text = await res.text();
  return { status: res.status, ms: performance.now() - t0, body: text };
}

const user = `load${Date.now()}`;
const reg = await call("POST", "/api/v1/auth/register", null, { name: "Load", username: user, password: "load-test-pass-1" });
if (reg.status !== 201) throw new Error(`register failed: ${reg.status} ${reg.body}`);
const { token, user: me } = JSON.parse(reg.body);
const farm = me.farms[0].farm_id;

// Weighted scenario mix (reads dominate, like real usage).
const scenarios = [
  { name: "GET /me", weight: 3, run: () => call("GET", "/api/v1/me", token) },
  { name: "GET inventory", weight: 4, run: () => call("GET", `/api/v1/farms/${farm}/inventory?limit=20`, token) },
  { name: "GET dashboard", weight: 2, run: () => call("GET", `/api/v1/farms/${farm}/dashboard`, token) },
  {
    name: "POST inventory",
    weight: 1,
    run: () => call("POST", `/api/v1/farms/${farm}/inventory`, token, { name: "Load item", quantity: 1, location: "Shed", cost: 1, selling_price: 2 }),
  },
  {
    name: "POST job (async)",
    weight: 1,
    run: () => call("POST", "/api/v1/jobs", token, { job_type: "reminder", farm_id: farm, input: { title: "load" } }),
  },
];
const bag = scenarios.flatMap((s) => Array(s.weight).fill(s));

const samples = new Map(scenarios.map((s) => [s.name, []]));
let errors = 0;
let total = 0;
const deadline = Date.now() + SECONDS * 1000;

async function vu() {
  while (Date.now() < deadline) {
    const s = bag[Math.floor(Math.random() * bag.length)];
    try {
      const r = await s.run();
      total++;
      samples.get(s.name).push(r.ms);
      if (r.status >= 400) errors++;
    } catch {
      total++;
      errors++;
    }
  }
}

const started = performance.now();
await Promise.all(Array.from({ length: VUS }, vu));
const elapsed = (performance.now() - started) / 1000;

const pct = (arr, p) => {
  if (arr.length === 0) return 0;
  const s = [...arr].sort((a, b) => a - b);
  return s[Math.min(s.length - 1, Math.floor((p / 100) * s.length))];
};
const all = [...samples.values()].flat();
console.log(`vus=${VUS} duration=${elapsed.toFixed(1)}s requests=${total} rps=${(total / elapsed).toFixed(1)} errors=${errors}`);
for (const [name, arr] of samples) {
  console.log(`  ${name.padEnd(18)} n=${String(arr.length).padStart(5)} p50=${pct(arr, 50).toFixed(1)}ms p95=${pct(arr, 95).toFixed(1)}ms p99=${pct(arr, 99).toFixed(1)}ms`);
}
const p95 = pct(all, 95);
const errorRate = total ? errors / total : 1;
console.log(`overall p95=${p95.toFixed(1)}ms (budget ${P95_BUDGET}ms) error_rate=${(errorRate * 100).toFixed(2)}% (budget ${ERROR_BUDGET * 100}%)`);
if (p95 > P95_BUDGET || errorRate > ERROR_BUDGET) process.exit(1);
