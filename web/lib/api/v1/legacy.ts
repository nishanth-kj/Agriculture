/**
 * Pure mappers from Rust API responses to the shapes the existing pages already render,
 * so route handlers can switch to Rust (strangler, ADR-0008) without touching UI code.
 * Self-contained (no imports) so it can be unit-tested with `node --test`.
 */

export interface RustMe {
  id: number;
  username: string;
  name: string;
  email?: string | null;
  role: string;
  farms: Array<{ farm_id: number; farm_name: string; role: string }>;
}

export interface LegacyUser {
  id: number;
  email: string | null;
  name: string;
  username: string;
  role: string;
}

export function toLegacyUser(me: RustMe): LegacyUser {
  return { id: me.id, email: me.email ?? null, name: me.name, username: me.username, role: me.role };
}

/** The farm a legacy (single-farm) page acts on: the first farm the user can manage. */
export function primaryFarmId(me: RustMe): number | null {
  const preferred = me.farms.find((f) => f.role === "farm_owner" || f.role === "farm_manager");
  return (preferred ?? me.farms[0])?.farm_id ?? null;
}

export interface RustInventoryItem {
  id: number;
  name: string;
  quantity: number;
  location: string;
  cost: string;
  selling_price: string;
  created_at: number;
  updated_at: number;
}

export interface LegacyStock {
  id: number;
  name: string;
  quantity: number;
  location: string;
  cost: string;
  sellingPrice: string;
  createdAt: number;
  updatedAt: number;
}

export function toLegacyStock(i: RustInventoryItem): LegacyStock {
  return {
    id: i.id,
    name: i.name,
    quantity: i.quantity,
    location: i.location,
    cost: i.cost,
    sellingPrice: i.selling_price,
    createdAt: i.created_at,
    updatedAt: i.updated_at,
  };
}

/** Legacy pagination is 1-based `pageNumber` + `size`; Rust uses `limit` + `offset`. */
export function toLimitOffset(pageNumber: number, size: number): { limit: number; offset: number } {
  const limit = Math.min(Math.max(Math.trunc(size) || 10, 1), 100);
  const page = Math.max(Math.trunc(pageNumber) || 1, 1);
  return { limit, offset: (page - 1) * limit };
}

export function toLegacyPage(
  page: { items: RustInventoryItem[]; total: number; limit: number; offset: number },
): { items: LegacyStock[]; pagination: { page: number; size: number; total: number; totalPages: number } } {
  return {
    items: page.items.map(toLegacyStock),
    pagination: {
      page: Math.floor(page.offset / page.limit) + 1,
      size: page.limit,
      total: page.total,
      totalPages: Math.ceil(page.total / page.limit),
    },
  };
}

export interface RustFarmDashboard {
  inventory_items: number;
  inventory_revenue: string;
  inventory_cost: string;
  inventory_profit: string;
  members: number;
}

export function toLegacyFarmerDashboard(d: RustFarmDashboard) {
  return {
    revenue: Number(d.inventory_revenue),
    cost: Number(d.inventory_cost),
    profit: Number(d.inventory_profit),
    inventoryCount: d.inventory_items,
    labourCount: Math.max(d.members - 1, 0),
  };
}

/** Soil form fields as the legacy page posts them. */
export const SOIL_FIELDS = ["N", "P", "K", "pH", "EC", "OC", "S", "Zn", "Fe", "Cu", "Mn", "B"] as const;

export function toSoilInput(body: Record<string, unknown>): Record<string, number> | null {
  const out: Record<string, number> = {};
  for (const f of SOIL_FIELDS) {
    const v = Number(body[f]);
    if (body[f] === undefined || body[f] === null || body[f] === "" || !Number.isFinite(v)) return null;
    out[f] = v;
  }
  return out;
}

export type SoilField = (typeof SOIL_FIELDS)[number];

export interface RustSoilTest {
  id: number;
  parameters: Record<SoilField, number>;
  fertility_class: string;
  confidence: number;
  created_at: number;
}

/** Legacy soil record: lower-case parameter columns + fertilityClass/confidence. */
export function toLegacySoil(t: RustSoilTest) {
  const p = t.parameters;
  return {
    id: t.id,
    n: p.N, p: p.P, k: p.K, ph: p.pH, ec: p.EC, oc: p.OC, s: p.S, zn: p.Zn, fe: p.Fe, cu: p.Cu, mn: p.Mn, b: p.B,
    fertilityClass: t.fertility_class,
    fertility_class: t.fertility_class,
    confidence: t.confidence,
    createdAt: t.created_at,
  };
}

/** Pest result: Rust/Django snake_case → the camelCase PestPredictionResponse. */
export function toLegacyPest(output: Record<string, unknown>) {
  const list = (v: unknown): string[] => (Array.isArray(v) ? v.map(String) : []);
  return {
    prediction: String(output.prediction ?? "Unknown Pest"),
    confidenceLevel: String(output.confidence_level ?? "Low"),
    preventionMethods: list(output.prevention_methods),
    treatmentOptions: list(output.treatment_options),
  };
}
