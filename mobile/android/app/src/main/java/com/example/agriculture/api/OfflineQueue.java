package com.example.agriculture.api;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;

/**
 * Durable outbox for writes made while offline (#43). Each operation gets an
 * Idempotency-Key when it is queued and keeps it across retries, so replaying after a
 * lost response can never create a duplicate job or record on the server.
 *
 * flush() sends operations in order and stops at the first one that cannot be delivered
 * yet (no network, 5xx, 429). Operations the server rejects permanently (4xx) are moved
 * to the failed list so they do not block the queue.
 */
public class OfflineQueue {
    private static final String KEY = "offline.queue";
    private static final String FAILED_KEY = "offline.failed";

    public static final class Op {
        public final String method;
        public final String path;
        public final String body;
        public final String idempotencyKey;

        Op(String method, String path, String body, String idempotencyKey) {
            this.method = method;
            this.path = path;
            this.body = body;
            this.idempotencyKey = idempotencyKey;
        }

        JSONObject toJson() throws JSONException {
            return new JSONObject()
                    .put("method", method)
                    .put("path", path)
                    .put("body", body == null ? JSONObject.NULL : body)
                    .put("key", idempotencyKey);
        }

        static Op fromJson(JSONObject o) {
            return new Op(o.optString("method"), o.optString("path"),
                    o.isNull("body") ? null : o.optString("body"), o.optString("key"));
        }
    }

    public static final class FlushResult {
        public int sent;
        public int failed;
        public int remaining;
    }

    private final KeyValueStore store;

    public OfflineQueue(KeyValueStore store) {
        this.store = store;
    }

    /** Queues a write; returns its idempotency key. */
    public synchronized String enqueue(String method, String path, String body) {
        String key = UUID.randomUUID().toString();
        List<Op> ops = load(KEY);
        ops.add(new Op(method, path, body, key));
        save(KEY, ops);
        return key;
    }

    public synchronized List<Op> pending() {
        return load(KEY);
    }

    public synchronized List<Op> failed() {
        return load(FAILED_KEY);
    }

    public synchronized FlushResult flush(AgriApiClient client) {
        FlushResult r = new FlushResult();
        List<Op> ops = load(KEY);
        List<Op> failed = load(FAILED_KEY);
        while (!ops.isEmpty()) {
            Op op = ops.get(0);
            try {
                client.request(op.method, op.path, op.body, op.idempotencyKey);
                r.sent++;
            } catch (IOException offline) {
                break;
            } catch (ApiProblem p) {
                if (p.isRetryable()) break;
                failed.add(op);
                r.failed++;
            }
            ops.remove(0);
            save(KEY, ops);
        }
        save(FAILED_KEY, failed);
        r.remaining = ops.size();
        return r;
    }

    private List<Op> load(String key) {
        List<Op> out = new ArrayList<>();
        String raw = store.get(key);
        if (raw == null) return out;
        try {
            JSONArray a = new JSONArray(raw);
            for (int i = 0; i < a.length(); i++) out.add(Op.fromJson(a.getJSONObject(i)));
        } catch (JSONException e) {
            // Corrupt storage: start over rather than crash the app.
        }
        return out;
    }

    private void save(String key, List<Op> ops) {
        JSONArray a = new JSONArray();
        try {
            for (Op op : ops) a.put(op.toJson());
        } catch (JSONException e) {
            throw new IllegalStateException(e);
        }
        store.put(key, a.toString());
    }
}
