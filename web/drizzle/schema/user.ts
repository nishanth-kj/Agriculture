import { pgTable, text, integer, bigint, customType, index, AnyPgColumn } from "drizzle-orm/pg-core";
import { sql } from "drizzle-orm";

// Custom bytea type for avatar
const bytea = customType<{ data: Buffer }>({
  dataType() {
    return "bytea";
  },
});

export const user = pgTable("user", {
  id: integer("user_id").primaryKey().generatedAlwaysAsIdentity(),
  username: text("username").notNull().unique(),
  email: text("email").unique(),
  name: text("name").notNull(),
  password: text("password").notNull(),
  phone: text("phone"),
  avatar: bytea("avatar"),
  parentUserId: integer("parent_user_id").references((): AnyPgColumn => user.id),
  status: integer("status").default(1).notNull(),
  createdBy: integer("created_by").references((): AnyPgColumn => user.id),
  createdAt: bigint("created_at", { mode: "number" }).default(sql`extract(epoch from now())::bigint`).notNull(),
  updatedBy: integer("updated_by").references((): AnyPgColumn => user.id),
  updatedAt: bigint("updated_at", { mode: "number" }).default(sql`extract(epoch from now())::bigint`).notNull().$onUpdate(() => Math.floor(Date.now() / 1000)),
}, (table) => ({
  parentUserIdIndex: index("parent_user_id_idx").on(table.parentUserId),
  statusIndex: index("user_status_idx").on(table.status),
}));
