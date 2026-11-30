/**
 * Typed client for the Rust API (/api/v1). Works in the browser (cookie auth via
 * `credentials: "include"`) and on the server (Bearer token, see proxy.ts).
 * Types come from schema.ts, which is generated from the API's OpenAPI document.
 */
import type {
  AddMemberRequest,
  AdminDashboardDto,
  AuthResponse,
  CreateFarmRequest,
  CreateInventoryRequest,
  CreateJobRequest,
  CreateScheduleRequest,
  FarmDashboardDto,
  FarmDto,
  InventoryItemDto,
  JobDto,
  JobTypeDto,
  LoginRequest,
  MeDto,
  MemberDto,
  NotificationDto,
  Page_CropPredictionDto,
  Page_InventoryItemDto,
  Page_JobDto,
  Page_NotificationDto,
  Page_SoilTestDto,
  ProblemDetails,
  RegisterRequest,
  ScheduleDto,
  UpdateInventoryRequest,
  UpdateScheduleRequest,
} from "./schema";

/** RFC 9457 problem returned by the API, raised as an Error. */
export class ApiProblem extends Error {
  readonly status: number;
  readonly type: string;
  readonly detail: string;

  constructor(problem: ProblemDetails) {
    super(problem.detail || problem.title);
    this.name = "ApiProblem";
    this.status = problem.status;
    this.type = problem.type;
    this.detail = problem.detail;
  }
}

export interface ApiClientOptions {
  /** e.g. "http://api:4000" on the server; "" (same origin) in the browser. */
  baseUrl?: string;
  /** Bearer token; omit in the browser to rely on the HttpOnly cookie. */
  token?: string;
  /** Forwarded for log correlation. */
  requestId?: string;
  fetchImpl?: typeof fetch;
}

export interface PageParams {
  limit?: number;
  offset?: number;
  search?: string;
}

type Method = "GET" | "POST" | "PATCH" | "DELETE";

function query(params?: object): string {
  if (!params) return "";
  const entries = Object.entries(params as Record<string, unknown>).filter(
    ([, v]) => v !== undefined && v !== null && v !== "",
  );
  if (entries.length === 0) return "";
  return "?" + new URLSearchParams(entries.map(([k, v]) => [k, String(v)])).toString();
}

export function createApiClient(options: ApiClientOptions = {}) {
  const base = (options.baseUrl ?? "").replace(/\/$/, "");
  const doFetch = options.fetchImpl ?? fetch;

  async function request<T>(
    method: Method,
    path: string,
    body?: unknown,
    headers: Record<string, string> = {},
  ): Promise<T> {
    const h: Record<string, string> = { Accept: "application/json", ...headers };
    if (body !== undefined) h["Content-Type"] = "application/json";
    if (options.token) h["Authorization"] = `Bearer ${options.token}`;
    if (options.requestId) h["X-Request-Id"] = options.requestId;
    const res = await doFetch(`${base}/api/v1${path}`, {
      method,
      headers: h,
      body: body === undefined ? undefined : JSON.stringify(body),
      credentials: options.token ? "omit" : "include",
      cache: "no-store",
    });
    if (res.status === 204) return undefined as T;
    const text = await res.text();
    const data: unknown = text ? JSON.parse(text) : undefined;
    if (!res.ok) {
      const p = (data ?? {}) as Partial<ProblemDetails>;
      throw new ApiProblem({
        type: p.type ?? "about:blank",
        title: p.title ?? res.statusText,
        status: p.status ?? res.status,
        detail: p.detail ?? res.statusText,
      });
    }
    return data as T;
  }

  return {
    request,
    auth: {
      register: (body: RegisterRequest) => request<AuthResponse>("POST", "/auth/register", body),
      login: (body: LoginRequest) => request<AuthResponse>("POST", "/auth/login", body),
      logout: () => request<void>("POST", "/auth/logout"),
    },
    me: {
      get: () => request<MeDto>("GET", "/me"),
      notifications: (p?: PageParams) => request<Page_NotificationDto>("GET", `/me/notifications${query(p)}`),
      markRead: (id: number) => request<NotificationDto>("POST", `/me/notifications/${id}/read`),
    },
    farms: {
      list: () => request<FarmDto[]>("GET", "/farms"),
      create: (body: CreateFarmRequest) => request<FarmDto>("POST", "/farms", body),
      get: (farmId: number) => request<FarmDto>("GET", `/farms/${farmId}`),
      dashboard: (farmId: number) => request<FarmDashboardDto>("GET", `/farms/${farmId}/dashboard`),
      members: (farmId: number) => request<MemberDto[]>("GET", `/farms/${farmId}/members`),
      addMember: (farmId: number, body: AddMemberRequest) =>
        request<MemberDto>("POST", `/farms/${farmId}/members`, body),
      removeMember: (farmId: number, userId: number) =>
        request<void>("DELETE", `/farms/${farmId}/members/${userId}`),
    },
    inventory: {
      list: (farmId: number, p?: PageParams) =>
        request<Page_InventoryItemDto>("GET", `/farms/${farmId}/inventory${query(p)}`),
      create: (farmId: number, body: CreateInventoryRequest) =>
        request<InventoryItemDto>("POST", `/farms/${farmId}/inventory`, body),
      update: (farmId: number, id: number, body: UpdateInventoryRequest) =>
        request<InventoryItemDto>("PATCH", `/farms/${farmId}/inventory/${id}`, body),
      remove: (farmId: number, id: number) => request<void>("DELETE", `/farms/${farmId}/inventory/${id}`),
    },
    insights: {
      soilTests: (farmId: number, p?: PageParams) =>
        request<Page_SoilTestDto>("GET", `/farms/${farmId}/soil-tests${query(p)}`),
      cropPredictions: (farmId: number, p?: PageParams) =>
        request<Page_CropPredictionDto>("GET", `/farms/${farmId}/crop-predictions${query(p)}`),
    },
    jobs: {
      types: () => request<JobTypeDto[]>("GET", "/jobs/types"),
      /** `wait: true` asks the API to run the job inline; a 202 still means "queued". */
      create: (body: CreateJobRequest, opts: { wait?: boolean; idempotencyKey?: string } = {}) =>
        request<JobDto>(
          "POST",
          `/jobs${opts.wait ? "?wait=true" : ""}`,
          body,
          opts.idempotencyKey ? { "Idempotency-Key": opts.idempotencyKey } : {},
        ),
      get: (id: string) => request<JobDto>("GET", `/jobs/${id}`),
      list: (farmId: number, p: PageParams & { status?: string } = {}) =>
        request<Page_JobDto>("GET", `/jobs${query({ farm_id: farmId, ...p })}`),
      cancel: (id: string) => request<JobDto>("POST", `/jobs/${id}/cancel`),
    },
    schedules: {
      list: (farmId: number) => request<ScheduleDto[]>("GET", `/farms/${farmId}/schedules`),
      create: (farmId: number, body: CreateScheduleRequest) =>
        request<ScheduleDto>("POST", `/farms/${farmId}/schedules`, body),
      update: (farmId: number, id: string, body: UpdateScheduleRequest) =>
        request<ScheduleDto>("PATCH", `/farms/${farmId}/schedules/${id}`, body),
      remove: (farmId: number, id: string) => request<void>("DELETE", `/farms/${farmId}/schedules/${id}`),
    },
    admin: {
      dashboard: () => request<AdminDashboardDto>("GET", "/admin/dashboard"),
    },
  };
}

export type ApiClient = ReturnType<typeof createApiClient>;

export const TERMINAL_JOB_STATUSES = ["COMPLETED", "FAILED", "DEAD", "CANCELLED"] as const;

export function isTerminal(job: Pick<JobDto, "status">): boolean {
  return (TERMINAL_JOB_STATUSES as readonly string[]).includes(job.status);
}

/**
 * Submits a job with `wait=true` and, if it was queued instead (202), polls until it
 * finishes or `timeoutMs` passes. Returns the latest job state either way.
 */
export async function runJob(
  client: ApiClient,
  body: CreateJobRequest,
  { timeoutMs = 30_000, intervalMs = 1_000, idempotencyKey }: { timeoutMs?: number; intervalMs?: number; idempotencyKey?: string } = {},
): Promise<JobDto> {
  let job = await client.jobs.create(body, { wait: true, idempotencyKey });
  const deadline = Date.now() + timeoutMs;
  while (!isTerminal(job) && Date.now() < deadline) {
    await new Promise((r) => setTimeout(r, intervalMs));
    job = await client.jobs.get(job.id);
  }
  return job;
}
