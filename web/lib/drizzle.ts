import 'dotenv/config';
import { drizzle, type NodePgDatabase } from "drizzle-orm/node-postgres";
import { Pool } from "pg";
import { getDatabaseUrl } from "./env";

let poolInstance: Pool | null = null;
let dbInstance: NodePgDatabase | null = null;

export function getPool(): Pool {
    if (!poolInstance) {
        poolInstance = new Pool({
            connectionString: getDatabaseUrl(),
            max: 10,
            idleTimeoutMillis: 30000,
            connectionTimeoutMillis: 5000,
        });
    }
    return poolInstance;
}

export function getDb(): NodePgDatabase {
    if (!dbInstance) {
        dbInstance = drizzle({ client: getPool() });
    }
    return dbInstance;
}

export async function checkDatabaseHealth(): Promise<{ ok: boolean; latencyMs: number; error?: string }> {
    const start = Date.now();
    try {
        await getPool().query('SELECT 1');
        return { ok: true, latencyMs: Date.now() - start };
    } catch (error: unknown) {
        return {
            ok: false,
            latencyMs: Date.now() - start,
            error: error instanceof Error ? error.message : 'Database connection error',
        };
    }
}

const db = new Proxy({} as NodePgDatabase, {
    get(_target, prop, receiver) {
        const instance = getDb();
        const value = Reflect.get(instance, prop, receiver);
        return typeof value === 'function' ? value.bind(instance) : value;
    },
});

export default db;
