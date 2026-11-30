/**
 * Rust-backed implementations of the legacy Next.js route handlers (P8, #43).
 * Each legacy `route.ts` delegates here when RUST_API_URL is set and keeps its old code
 * as the fallback, so the switch is per-deployment and instantly reversible.
 * Response shapes match what the existing pages render (see legacy.ts).
 */
import { NextRequest, NextResponse } from "next/server";

import { ApiProblem, type ApiClient } from "./client";
import {
  primaryFarmId,
  toLegacyFarmerDashboard,
  toLegacyPage,
  toLegacyPest,
  toLegacySoil,
  toLegacyUser,
  toLimitOffset,
  toSoilInput,
} from "./legacy";
import {
  clearAuthCookie,
  legacyError,
  legacyOk,
  rustAnonymousClient,
  rustClientFor,
  setAuthCookie,
} from "./proxy";

async function readJson(req: NextRequest): Promise<Record<string, unknown>> {
  try {
    const body: unknown = await req.json();
    return body && typeof body === "object" ? (body as Record<string, unknown>) : {};
  } catch {
    return {};
  }
}

async function farmOf(client: ApiClient): Promise<number> {
  const me = await client.me.get();
  const farmId = primaryFarmId(me);
  if (farmId === null) {
    throw new ApiProblem({ type: "about:blank", title: "Not Found", status: 404, detail: "you are not a member of any farm" });
  }
  return farmId;
}

function pendingProblem(what: string): ApiProblem {
  return new ApiProblem({
    type: "about:blank",
    title: "Accepted",
    status: 503,
    detail: `${what} is queued and will finish shortly; please try again in a moment`,
  });
}

// ---------- Auth ----------

export async function login(req: NextRequest): Promise<NextResponse> {
  try {
    const body = await readJson(req);
    const out = await rustAnonymousClient().auth.login({
      identifier: (body.identifier ?? body.email ?? body.username) as string | undefined,
      password: String(body.password ?? ""),
    });
    return setAuthCookie(legacyOk(toLegacyUser(out.user)), out.token, out.expires_in);
  } catch (err) {
    return legacyError(err);
  }
}

export async function register(req: NextRequest): Promise<NextResponse> {
  try {
    const body = await readJson(req);
    const out = await rustAnonymousClient().auth.register({
      name: String(body.name ?? ""),
      email: (body.email as string | undefined) || undefined,
      username: (body.username as string | undefined) || undefined,
      password: String(body.password ?? ""),
    });
    return setAuthCookie(legacyOk(toLegacyUser(out.user)), out.token, out.expires_in);
  } catch (err) {
    return legacyError(err);
  }
}

export async function logout(req: NextRequest): Promise<NextResponse> {
  try {
    await rustClientFor(req).auth.logout();
  } catch {
    // Already logged out / token expired: clearing the cookie is all that is left to do.
  }
  return clearAuthCookie(legacyOk(null));
}

export async function me(req: NextRequest): Promise<NextResponse> {
  try {
    return legacyOk(toLegacyUser(await rustClientFor(req).me.get()));
  } catch (err) {
    return legacyError(err);
  }
}

// ---------- Farmer ----------

/** Legacy single POST endpoint: list (pageNumber/size), delete (id) or create. */
export async function inventory(req: NextRequest): Promise<NextResponse> {
  try {
    const client = rustClientFor(req);
    const farmId = await farmOf(client);
    const body = await readJson(req);
    if (body.pageNumber !== undefined && body.size !== undefined) {
      const page = await client.inventory.list(farmId, toLimitOffset(Number(body.pageNumber), Number(body.size)));
      return legacyOk(toLegacyPage(page));
    }
    if (body.id !== undefined) {
      const id = Number(body.id);
      await client.inventory.remove(farmId, id);
      return legacyOk({ id });
    }
    const created = await client.inventory.create(farmId, {
      name: String(body.name ?? ""),
      quantity: Number(body.quantity ?? 0),
      location: String(body.location ?? ""),
      cost: Number(body.cost ?? 0),
      selling_price: Number(body.sellingPrice ?? body.selling_price ?? 0),
    });
    return legacyOk(created);
  } catch (err) {
    return legacyError(err);
  }
}

export async function farmerDashboard(req: NextRequest): Promise<NextResponse> {
  try {
    const client = rustClientFor(req);
    const farmId = await farmOf(client);
    return legacyOk(toLegacyFarmerDashboard(await client.farms.dashboard(farmId)));
  } catch (err) {
    return legacyError(err);
  }
}

/** POST: analyse soil (a new soil test is stored each time; history is kept). */
export async function soilCreate(req: NextRequest): Promise<NextResponse> {
  try {
    const client = rustClientFor(req);
    const farmId = await farmOf(client);
    const input = toSoilInput(await readJson(req));
    if (!input) {
      throw new ApiProblem({ type: "about:blank", title: "Bad Request", status: 400, detail: "all 12 soil parameters must be numbers" });
    }
    const job = await client.jobs.create({ job_type: "soil_fertility", farm_id: farmId, input }, { wait: true });
    if (job.status !== "COMPLETED") {
      if (job.status === "FAILED" || job.status === "DEAD") {
        throw new ApiProblem({ type: "about:blank", title: "Bad Gateway", status: 502, detail: job.error ?? "soil analysis failed" });
      }
      throw pendingProblem("Soil analysis");
    }
    const result = (job.result ?? {}) as { output?: { fertility_class?: string; confidence?: number }; soil_test_id?: number };
    return legacyOk({
      id: result.soil_test_id,
      ...input,
      fertility_class: result.output?.fertility_class,
      fertilityClass: result.output?.fertility_class,
      confidence: result.output?.confidence,
      job_id: job.id,
    });
  } catch (err) {
    return legacyError(err);
  }
}

/** GET: the latest soil test of the caller's farm (or null). */
export async function soilLatest(req: NextRequest): Promise<NextResponse> {
  try {
    const client = rustClientFor(req);
    const farmId = await farmOf(client);
    const page = await client.insights.soilTests(farmId, { limit: 1 });
    const latest = page.items[0];
    return legacyOk(latest ? toLegacySoil(latest) : null);
  } catch (err) {
    return legacyError(err);
  }
}

// ---------- AI features (Gemini calls now happen in the Django service) ----------

export async function pestPrediction(
  req: NextRequest,
): Promise<NextResponse<ReturnType<typeof toLegacyPest> | { error: string }>> {
  try {
    const client = rustClientFor(req);
    const farmId = await farmOf(client);
    const b = await readJson(req);
    const symptoms = Array.isArray(b.observedSymptoms) ? b.observedSymptoms.map(String) : [];
    const job = await client.jobs.create(
      {
        job_type: "pest_diagnosis",
        farm_id: farmId,
        input: {
          message: String(b.message ?? ""),
          crop_type: String(b.cropType ?? ""),
          location: String(b.location ?? ""),
          observed_symptoms: symptoms,
          ...(b.growthStage ? { growth_stage: String(b.growthStage) } : {}),
          ...(b.weather ? { weather: String(b.weather) } : {}),
        },
      },
      { wait: true },
    );
    if (job.status !== "COMPLETED") {
      return NextResponse.json({ error: job.error ?? "Pest analysis is queued; please try again shortly." }, { status: 503 });
    }
    const output = ((job.result ?? {}) as { output?: Record<string, unknown> }).output ?? {};
    return NextResponse.json(toLegacyPest(output));
  } catch (err) {
    const status = err instanceof ApiProblem ? err.status : 502;
    const message = err instanceof ApiProblem ? err.detail : "Pest analysis is unavailable right now.";
    return NextResponse.json({ error: message }, { status });
  }
}

export async function chat(req: NextRequest): Promise<NextResponse<{ response: string } | { error: string }>> {
  try {
    const client = rustClientFor(req);
    const farmId = await farmOf(client);
    const b = await readJson(req);
    const job = await client.jobs.create(
      { job_type: "assistant_chat", farm_id: farmId, input: { message: String(b.message ?? "") } },
      { wait: true },
    );
    const reply = ((job.result ?? {}) as { output?: { reply?: string } }).output?.reply;
    if (job.status !== "COMPLETED" || !reply) {
      return NextResponse.json({ response: "I'm a bit busy right now. Please ask again in a moment." }, { status: 503 });
    }
    return NextResponse.json({ response: reply });
  } catch (err) {
    const status = err instanceof ApiProblem ? err.status : 502;
    return NextResponse.json(
      { error: err instanceof ApiProblem ? err.detail : "Chat is unavailable right now." },
      { status },
    );
  }
}
