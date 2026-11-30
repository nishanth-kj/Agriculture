package com.example.agriculture.api;

import org.json.JSONException;
import org.json.JSONObject;

/** RFC 9457 problem returned by the Rust API (application/problem+json). */
public class ApiProblem extends Exception {
    public final int status;
    public final String type;
    public final String detail;

    public ApiProblem(int status, String type, String detail) {
        super(detail);
        this.status = status;
        this.type = type;
        this.detail = detail;
    }

    /** Server errors and throttling may succeed later; client errors will not. */
    public boolean isRetryable() {
        return status >= 500 || status == 408 || status == 429;
    }

    static ApiProblem from(int status, String body) {
        try {
            JSONObject o = new JSONObject(body == null || body.isEmpty() ? "{}" : body);
            return new ApiProblem(
                    o.optInt("status", status),
                    o.optString("type", "about:blank"),
                    o.optString("detail", "HTTP " + status));
        } catch (JSONException e) {
            return new ApiProblem(status, "about:blank", "HTTP " + status);
        }
    }
}
