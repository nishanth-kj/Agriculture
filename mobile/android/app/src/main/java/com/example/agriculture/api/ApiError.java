package com.example.agriculture.api;

import org.json.JSONException;
import org.json.JSONObject;

/**
 * Failure returned by the Rust API ({@code { status: 0, data: null, error }}).
 * {@code status} is the HTTP status; {@code errorCode}, {@code errorMessage}, and
 * {@code field} come from {@code error}.
 */
public class ApiError extends Exception {
    public final int status;
    public final String errorCode;
    public final String errorMessage;
    public final JSONObject field;
    public final String detail;

    public ApiError(int status, String errorCode, String errorMessage, JSONObject field) {
        super(describe(errorMessage, field));
        this.status = status;
        this.errorCode = errorCode;
        this.errorMessage = errorMessage;
        this.field = field;
        this.detail = describe(errorMessage, field);
    }

    /** Server errors and throttling may succeed later; client errors will not. */
    public boolean isRetryable() {
        return status >= 500 || status == 408 || status == 429;
    }

    static ApiError from(int status, String body) {
        try {
            JSONObject o = new JSONObject(body == null || body.isEmpty() ? "{}" : body);
            JSONObject err = o.optJSONObject("error");
            if (err != null) {
                String code = err.optString("errorCode", "HTTP_" + status);
                String msg = err.optString("errorMessage", "HTTP " + status);
                JSONObject field = err.optJSONObject("field");
                return new ApiError(status, code, msg, field);
            }
            return new ApiError(status, "HTTP_" + status, "HTTP " + status, null);
        } catch (JSONException e) {
            return new ApiError(status, "HTTP_" + status, "HTTP " + status, null);
        }
    }

    private static String describe(String errorMessage, JSONObject field) {
        if (field != null) {
            String d = field.optString("detail", "");
            if (!d.isEmpty()) return d;
        }
        return errorMessage;
    }
}
