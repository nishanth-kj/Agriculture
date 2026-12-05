package com.example.agriculture.api;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.Map;

/** Minimal HTTP abstraction so the client can be unit-tested without a network. */
public interface HttpTransport {

    final class Response {
        public final int status;
        public final String body;

        public Response(int status, String body) {
            this.status = status;
            this.body = body;
        }
    }

    /** Throws IOException only when the server could not be reached (offline, timeout). */
    Response send(String method, String url, Map<String, String> headers, String body) throws IOException;

    /** Default implementation on java.net (available on Android and the JVM). */
    final class UrlConnection implements HttpTransport {
        private final int timeoutMs;

        public UrlConnection(int timeoutMs) {
            this.timeoutMs = timeoutMs;
        }

        @Override
        public Response send(String method, String url, Map<String, String> headers, String body) throws IOException {
            HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
            try {
                // HttpURLConnection cannot send PATCH; add an OkHttp transport before using it.
                if ("PATCH".equals(method)) throw new UnsupportedOperationException("PATCH needs another HttpTransport");
                c.setRequestMethod(method);
                c.setConnectTimeout(timeoutMs);
                c.setReadTimeout(timeoutMs);
                for (Map.Entry<String, String> h : headers.entrySet()) c.setRequestProperty(h.getKey(), h.getValue());
                if (body != null) {
                    c.setDoOutput(true);
                    try (OutputStream out = c.getOutputStream()) {
                        out.write(body.getBytes(StandardCharsets.UTF_8));
                    }
                }
                int status = c.getResponseCode();
                InputStream in = status >= 400 ? c.getErrorStream() : c.getInputStream();
                return new Response(status, in == null ? "" : readAll(in));
            } finally {
                c.disconnect();
            }
        }

        private static String readAll(InputStream in) throws IOException {
            try (InputStream s = in; ByteArrayOutputStream buf = new ByteArrayOutputStream()) {
                byte[] chunk = new byte[8192];
                int n;
                while ((n = s.read(chunk)) != -1) buf.write(chunk, 0, n);
                return buf.toString("UTF-8");
            }
        }
    }
}
