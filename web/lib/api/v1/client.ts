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
  CropPredictionDto,
  FarmDashboardDto,
  FarmDto,
  InventoryItemDto,
  JobDto,
  JobTypeDto,
  LoginRequest,
  MeDto,
  MemberDto,
  NotificationDto,
  ApiErrorDetail,
  RegisterRequest,
  ScheduleDto,
  SoilTestDto,
  UpdateInventoryRequest,
  UpdateScheduleRequest,
} from "./schema";

/** One page of a list endpoint. */
export interface Page<T> {
  items: T[];
  total: number;
  limit: number;
  offset: number;
}

/** The `{ status, data, error }` envelope every API response uses (`status` is 1 or 0). */
export interface ApiResponse<T> {
  status: number;
  data: T | null;
  error: ApiErrorDetail | null;
}

/**
 * Failure returned by the API (`{ status: 0, data: null, error }`), raised as an Error.
 * `status` is the HTTP status; `errorCode`, `errorMessage` and `field` come from `error`.
 */
export class ApiError extends Error {
  readonly status: number;
  readonly errorCode: string;
  readonly errorMessage: string;
  readonly field: Record<string, unknown> | null;

  constructor(status: number, error: ApiErrorDetail) {
    super(ApiError.describe(error));
    this.name = "ApiError";
    this.status = status;
    this.errorCode = error.errorCode;
    this.errorMessage = error.errorMessage;
    this.field = error.field ?? null;
  }

  /** The most specific message: `field.detail` when the API sent one, else `errorMessage`. */
  get detail(): string {
    return ApiError.describe(this);
  }

  /** Builds an error raised by this client itself (not by the API). */
  static local(status: number, errorCode: string, detail: string): ApiError {
    return new ApiError(status, {
      errorCode,
      errorMessage: detail,
      field: { detail },
    });
  }

  private static describe(
    e: Pick<ApiErrorDetail, "errorMessage" | "field">,
  ): string {
    const detail = e.field?.["detail"];
    return typeof detail === "string" && detail ? detail : e.errorMessage;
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
  return (
    "?" +
    new URLSearchParams(entries.map(([k, v]) => [k, String(v)])).toString()
  );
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
    const h: Record<string, string> = {
      Accept: "application/json",
      ...headers,
    };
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
    // Every response is `{ status, data, error }`: status 1 = success (return `data`),
    // status 0 = failure (throw `error`).
    const text = await res.text();
    let envelope: Partial<ApiResponse<T>> | undefined;
    try {
      envelope = text
        ? (JSON.parse(text) as Partial<ApiResponse<T>>)
        : undefined;
    } catch {
      envelope = undefined;
    }
    if (res.ok && envelope?.status === 1) {
      return envelope.data as T;
    }
    throw new ApiError(
      res.status,
      envelope?.error ?? {
        errorCode: `HTTP_${res.status}`,
        errorMessage: res.statusText || "Unexpected response from the API",
        field: null,
      },
    );
  }

  return {
    request,
    auth: {
      register: (body: RegisterRequest) =>
        request<AuthResponse>("POST", "/auth/register", body),
      login: (body: LoginRequest) =>
        request<AuthResponse>("POST", "/auth/login", body),
      logout: () => request<void>("POST", "/auth/logout"),
    },
    me: {
      get: () => request<MeDto>("GET", "/me"),
      notifications: (p?: PageParams) =>
        request<Page<NotificationDto>>("GET", `/me/notifications${query(p)}`),
      markRead: (id: number) =>
        request<NotificationDto>("POST", `/me/notifications/${id}/read`),
    },
    farms: {
      list: () => request<FarmDto[]>("GET", "/farms"),
      create: (body: CreateFarmRequest) =>
        request<FarmDto>("POST", "/farms", body),
      get: (farmId: number) => request<FarmDto>("GET", `/farms/${farmId}`),
      dashboard: (farmId: number) =>
        request<FarmDashboardDto>("GET", `/farms/${farmId}/dashboard`),
      members: (farmId: number) =>
        request<MemberDto[]>("GET", `/farms/${farmId}/members`),
      addMember: (farmId: number, body: AddMemberRequest) =>
        request<MemberDto>("POST", `/farms/${farmId}/members`, body),
      removeMember: (farmId: number, userId: number) =>
        request<void>("DELETE", `/farms/${farmId}/members/${userId}`),
    },
    inventory: {
      list: (farmId: number, p?: PageParams) =>
        request<Page<InventoryItemDto>>(
          "GET",
          `/farms/${farmId}/inventory${query(p)}`,
        ),
      create: (farmId: number, body: CreateInventoryRequest) =>
        request<InventoryItemDto>("POST", `/farms/${farmId}/inventory`, body),
      update: (farmId: number, id: number, body: UpdateInventoryRequest) =>
        request<InventoryItemDto>(
          "PATCH",
          `/farms/${farmId}/inventory/${id}`,
          body,
        ),
      remove: (farmId: number, id: number) =>
        request<void>("DELETE", `/farms/${farmId}/inventory/${id}`),
    },
    insights: {
      soilTests: (farmId: number, p?: PageParams) =>
        request<Page<SoilTestDto>>(
          "GET",
          `/farms/${farmId}/soil-tests${query(p)}`,
        ),
      cropPredictions: (farmId: number, p?: PageParams) =>
        request<Page<CropPredictionDto>>(
          "GET",
          `/farms/${farmId}/crop-predictions${query(p)}`,
        ),
    },
    jobs: {
      types: () => request<JobTypeDto[]>("GET", "/jobs/types"),
      /** `wait: true` asks the API to run the job inline; a 202 still means "queued". */
      create: (
        body: CreateJobRequest,
        opts: { wait?: boolean; idempotencyKey?: string } = {},
      ) =>
        request<JobDto>(
          "POST",
          `/jobs${opts.wait ? "?wait=true" : ""}`,
          body,
          opts.idempotencyKey ? { "Idempotency-Key": opts.idempotencyKey } : {},
        ),
      get: (id: string) => request<JobDto>("GET", `/jobs/${id}`),
      list: (farmId: number, p: PageParams & { status?: string } = {}) =>
        request<Page<JobDto>>(
          "GET",
          `/jobs${query({ farm_id: farmId, ...p })}`,
        ),
      cancel: (id: string) => request<JobDto>("POST", `/jobs/${id}/cancel`),
    },
    schedules: {
      list: (farmId: number) =>
        request<ScheduleDto[]>("GET", `/farms/${farmId}/schedules`),
      create: (farmId: number, body: CreateScheduleRequest) =>
        request<ScheduleDto>("POST", `/farms/${farmId}/schedules`, body),
      update: (farmId: number, id: string, body: UpdateScheduleRequest) =>
        request<ScheduleDto>("PATCH", `/farms/${farmId}/schedules/${id}`, body),
      remove: (farmId: number, id: string) =>
        request<void>("DELETE", `/farms/${farmId}/schedules/${id}`),
    },
    admin: {
      dashboard: () => request<AdminDashboardDto>("GET", "/admin/dashboard"),
    },
  };
}

export type ApiClient = ReturnType<typeof createApiClient>;

export const TERMINAL_JOB_STATUSES = [
  "COMPLETED",
  "FAILED",
  "DEAD",
  "CANCELLED",
] as const;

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
  {
    timeoutMs = 30_000,
    intervalMs = 1_000,
    idempotencyKey,
  }: { timeoutMs?: number; intervalMs?: number; idempotencyKey?: string } = {},
): Promise<JobDto> {
  let job = await client.jobs.create(body, { wait: true, idempotencyKey });
  const deadline = Date.now() + timeoutMs;
  while (!isTerminal(job) && Date.now() < deadline) {
    await new Promise((r) => setTimeout(r, intervalMs));
    job = await client.jobs.get(job.id);
  }
  return job;
}
