package com.example.agriculture.api;

import com.example.agriculture.constants.JobStatus;
import com.example.agriculture.constants.JobType;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.IOException;
import java.util.HashMap;
import java.util.Map;

/**
 * Native client for the Rust API (/api/v1, #43). Uses Bearer tokens (the web client uses
 * the HttpOnly cookie). Contract: docs/architecture and GET /api/v1/openapi.json.
 *
 * Blocking calls; run them off the main thread.
 */
public class AgriApiClient {
    private static final String TOKEN_KEY = "auth.token";

    private final String baseUrl;
    private final HttpTransport http;
    private final KeyValueStore store;

    public AgriApiClient(String baseUrl, HttpTransport http, KeyValueStore store) {
        this.baseUrl = baseUrl.endsWith("/") ? baseUrl.substring(0, baseUrl.length() - 1) : baseUrl;
        this.http = http;
        this.store = store;
    }

    public boolean isLoggedIn() {
        return store.get(TOKEN_KEY) != null;
    }

    // ---------- auth ----------

    /** Logs in and stores the token. Returns the user (`/me` shape incl. `farms`). */
    public JSONObject login(String identifier, String password) throws IOException, ApiError {
        JSONObject body = new JSONObject();
        put(body, "identifier", identifier);
        put(body, "password", password);
        JSONObject res = object(request("POST", "/auth/login", body.toString(), null));
        store.put(TOKEN_KEY, res.optString("token"));
        return res.optJSONObject("user");
    }

    /** Revokes the token on the server (best effort) and forgets it locally. */
    public void logout() {
        try {
            request("POST", "/auth/logout", null, null);
        } catch (IOException | ApiError ignored) {
            // Offline or already expired: the local token is discarded either way.
        } finally {
            store.remove(TOKEN_KEY);
        }
    }

    public JSONObject me() throws IOException, ApiError {
        return object(request("GET", "/me", null, null));
    }

    // ---------- farm data ----------

    public JSONObject listInventory(int farmId, int limit, int offset) throws IOException, ApiError {
        return object(request("GET", "/farms/" + farmId + "/inventory?limit=" + limit + "&offset=" + offset, null, null));
    }

    public JSONObject farmDashboard(int farmId) throws IOException, ApiError {
        return object(request("GET", "/farms/" + farmId + "/dashboard", null, null));
    }

    // ---------- jobs ----------

    /**
     * Submits an AI job. With {@code waitInline} the API tries to return the finished result
     * ({@link JobStatus#COMPLETED} / {@link JobStatus#FAILED}); a pending job must be polled with
     * {@link #getJob}.
     */
    public JSONObject submitJob(JobType jobType, int farmId, JSONObject input, boolean waitInline, String idempotencyKey)
            throws IOException, ApiError {
        JSONObject body = new JSONObject();
        put(body, "job_type", jobType.code());
        put(body, "farm_id", farmId);
        put(body, "input", input);
        return object(request("POST", "/jobs" + (waitInline ? "?wait=true" : ""), body.toString(), idempotencyKey));
    }

    public JSONObject getJob(String id) throws IOException, ApiError {
        return object(request("GET", "/jobs/" + id, null, null));
    }

    public static boolean isTerminal(JSONObject job) {
        JobStatus s = JobStatus.fromCode(job.optInt("status"));
        return s == JobStatus.COMPLETED || s == JobStatus.FAILED || s == JobStatus.DEAD || s == JobStatus.CANCELLED;
    }

    // ---------- plumbing ----------

    /** Sends one request; returns the response body. Used directly by {@link OfflineQueue}. */
    public String request(String method, String path, String body, String idempotencyKey) throws IOException, ApiError {
        Map<String, String> headers = new HashMap<>();
        headers.put("Accept", "application/json");
        if (body != null) headers.put("Content-Type", "application/json");
        String token = store.get(TOKEN_KEY);
        if (token != null && !token.isEmpty()) headers.put("Authorization", "Bearer " + token);
        if (idempotencyKey != null) headers.put("Idempotency-Key", idempotencyKey);
        HttpTransport.Response r = http.send(method, baseUrl + "/api/v1" + path, headers, body);
        if (r.status == 401) store.remove(TOKEN_KEY);
        if (r.status >= 400) throw ApiError.from(r.status, r.body);
        return r.body;
    }

    private static JSONObject object(String body) throws ApiError {
        try {
            JSONObject envelope = new JSONObject(body == null || body.isEmpty() ? "{}" : body);
            if (envelope.has("status") && envelope.has("data")) {
                if (envelope.optInt("status", 0) != 1) {
                    throw ApiError.from(502, body);
                }
                JSONObject data = envelope.optJSONObject("data");
                return data != null ? data : new JSONObject();
            }
            return envelope;
        } catch (JSONException e) {
            throw new ApiError(502, "INVALID_JSON", "invalid JSON from API", null);
        }
    }

    static JSONArray array(String body) throws ApiError {
        try {
            return new JSONArray(body);
        } catch (JSONException e) {
            throw new ApiError(502, "INVALID_JSON", "invalid JSON from API", null);
        }
    }

    private static void put(JSONObject o, String k, Object v) {
        try {
            o.put(k, v);
        } catch (JSONException e) {
            throw new IllegalArgumentException(e);
        }
    }
}
