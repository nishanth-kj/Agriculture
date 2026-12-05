/**
 * Client-safe Library barrel
 * Everything here is client-safe: the web app has no server-side data access.
 */

// API client (Rust API, /api/v1)
export * from "@/lib/api-client";

// Shared constants (pure data — no Node.js APIs)
export * from "@/lib/constants/auth";
export * from "@/lib/constants/crops";
export * from "@/lib/constants/crop-suggestions";
export * from "@/lib/constants/growth-stages";
export * from "@/lib/constants/http";
export * from "@/lib/constants/role";
export * from "@/lib/constants/seasons";
export * from "@/lib/constants/states";
export * from "@/lib/constants/status";
export * from "@/lib/constants/weather-options";

// Shared utilities & enums
export * from "@/lib/enum/base-enum";
export * from "@/lib/enum/enum-item.type";
export * from "@/lib/utils";
export * from "@/lib/models/pagination.model";
