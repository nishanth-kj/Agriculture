// Run with: npm test   (node --test with type stripping; no extra dependencies)
import assert from "node:assert/strict";
import { test } from "node:test";

import {
  primaryFarmId,
  toLegacyFarmerDashboard,
  toLegacyPage,
  toLegacyPest,
  toLegacySoil,
  toLimitOffset,
  toSoilInput,
} from "./legacy.ts";

test("page number/size map to limit/offset and back", () => {
  assert.deepEqual(toLimitOffset(3, 10), { limit: 10, offset: 20 });
  assert.deepEqual(toLimitOffset(0, 1000), { limit: 100, offset: 0 });
  const page = toLegacyPage({
    items: [{ id: 1, name: "Urea", quantity: 2, location: "Shed", cost: "1.00", selling_price: "2.00", created_at: 1, updated_at: 2 }],
    total: 21,
    limit: 10,
    offset: 20,
  });
  assert.equal(page.pagination.page, 3);
  assert.equal(page.pagination.totalPages, 3);
  assert.equal(page.items[0].sellingPrice, "2.00");
});

test("primary farm prefers a farm the user manages", () => {
  const me = {
    id: 1, username: "a", name: "A", role: "FARMER",
    farms: [
      { farm_id: 5, farm_name: "x", role: "field_worker" },
      { farm_id: 9, farm_name: "y", role: "farm_owner" },
    ],
  };
  assert.equal(primaryFarmId(me), 9);
  assert.equal(primaryFarmId({ ...me, farms: [] }), null);
});

test("dashboard keeps the legacy field names", () => {
  const d = toLegacyFarmerDashboard({ inventory_items: 3, inventory_revenue: "118.00", inventory_cost: "78.00", inventory_profit: "40.00", members: 3 });
  assert.deepEqual(d, { revenue: 118, cost: 78, profit: 40, inventoryCount: 3, labourCount: 2 });
});

test("soil input requires all 12 numeric fields", () => {
  const full = { N: 1, P: 2, K: 3, pH: 6.5, EC: 0.5, OC: 0.7, S: 10, Zn: 0.8, Fe: 1.5, Cu: 0.9, Mn: 0.6, B: "0.4" };
  assert.equal(toSoilInput(full)?.B, 0.4);
  assert.equal(toSoilInput({ ...full, pH: "abc" }), null);
  assert.equal(toSoilInput({ N: 1 }), null);
  const legacy = toLegacySoil({ id: 1, parameters: { ...full, B: 0.4 }, fertility_class: "Fertile", confidence: 0.9, created_at: 1 });
  assert.equal(legacy.ph, 6.5);
  assert.equal(legacy.fertilityClass, "Fertile");
});

test("pest output is camelCased with safe defaults", () => {
  assert.deepEqual(toLegacyPest({ prediction: "Stem borer", confidence_level: "High", prevention_methods: ["a"], treatment_options: "bad" }), {
    prediction: "Stem borer",
    confidenceLevel: "High",
    preventionMethods: ["a"],
    treatmentOptions: [],
  });
});
