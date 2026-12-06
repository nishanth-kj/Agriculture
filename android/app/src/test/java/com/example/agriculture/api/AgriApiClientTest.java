package com.example.agriculture.api;

import com.example.agriculture.constants.JobType;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertTrue;
import static org.junit.Assert.fail;

import org.json.JSONObject;
import org.junit.Test;

import java.io.IOException;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.List;
import java.util.Map;

public class AgriApiClientTest {

    /** Scripted transport: each call pops the next response, or throws when offline. */
    static final class FakeHttp implements HttpTransport {
        final Deque<Object> script = new ArrayDeque<>();
        final List<String> calls = new ArrayList<>();
        final List<Map<String, String>> headers = new ArrayList<>();

        FakeHttp then(int status, String body) {
            script.add(new Response(status, body));
            return this;
        }

        FakeHttp offline() {
            script.add(new IOException("no network"));
            return this;
        }

        @Override
        public Response send(String method, String url, Map<String, String> h, String body) throws IOException {
            calls.add(method + " " + url);
            headers.add(h);
            Object next = script.poll();
            if (next instanceof IOException) throw (IOException) next;
            if (next == null) throw new AssertionError("unexpected call " + method + " " + url);
            return (Response) next;
        }
    }

    private static final String LOGIN_OK =
            "{\"status\":1,\"data\":{\"token\":\"t1\",\"token_type\":\"Bearer\",\"expires_in\":60,\"user\":{\"id\":7,\"farms\":[{\"farm_id\":3,\"farm_name\":\"F\",\"role\":\"farm_owner\"}]}},\"error\":null}";

    @Test
    public void loginStoresTokenAndSendsItAsBearer() throws Exception {
        FakeHttp http = new FakeHttp().then(200, LOGIN_OK).then(200, "{\"status\":1,\"data\":{\"farm_id\":3},\"error\":null}");
        KeyValueStore store = new KeyValueStore.Memory();
        AgriApiClient c = new AgriApiClient("http://api.test/", http, store);

        JSONObject user = c.login("asha", "secret-pass");
        assertEquals(3, user.getJSONArray("farms").getJSONObject(0).getInt("farm_id"));
        assertTrue(c.isLoggedIn());

        c.farmDashboard(3);
        assertEquals("GET http://api.test/api/v1/farms/3/dashboard", http.calls.get(1));
        assertEquals("Bearer t1", http.headers.get(1).get("Authorization"));
    }

    @Test
    public void errorEnvelopeIsRaisedAnd401ClearsToken() throws Exception {
        FakeHttp http = new FakeHttp()
                .then(200, LOGIN_OK)
                .then(404, "{\"status\":0,\"data\":null,\"error\":{\"errorCode\":\"NOT_FOUND\",\"errorMessage\":\"The requested resource was not found\",\"field\":{\"resource\":\"farm\"}}}")
                .then(401, "{\"status\":0,\"data\":null,\"error\":{\"errorCode\":\"UNAUTHORIZED\",\"errorMessage\":\"Authentication is required\",\"field\":null}}");
        KeyValueStore store = new KeyValueStore.Memory();
        AgriApiClient c = new AgriApiClient("http://api.test", http, store);
        c.login("asha", "secret-pass");
        try {
            c.farmDashboard(99);
            fail("expected ApiError");
        } catch (ApiError e) {
            assertEquals(404, e.status);
            assertEquals("NOT_FOUND", e.errorCode);
            assertEquals("The requested resource was not found", e.detail);
            assertFalse(e.isRetryable());
        }
        try {
            c.me();
            fail("expected 401");
        } catch (ApiError e) {
            assertEquals(401, e.status);
            assertEquals("UNAUTHORIZED", e.errorCode);
        }
        assertFalse("token dropped after 401", c.isLoggedIn());
    }

    @Test
    public void jobSubmissionSendsIdempotencyKeyAndWaitFlag() throws Exception {
        FakeHttp http = new FakeHttp().then(200, "{\"status\":1,\"data\":{\"id\":\"j1\",\"status\":3},\"error\":null}");
        AgriApiClient c = new AgriApiClient("http://api.test", http, new KeyValueStore.Memory());
        JSONObject job = c.submitJob(JobType.SOIL_FERTILITY, 3, new JSONObject().put("N", 1), true, "key-1");
        assertTrue(AgriApiClient.isTerminal(job));
        assertEquals("POST http://api.test/api/v1/jobs?wait=true", http.calls.get(0));
        assertEquals("key-1", http.headers.get(0).get("Idempotency-Key"));
    }

    @Test
    public void offlineQueueReplaysWithTheSameKeyAndSkipsPermanentFailures() throws Exception {
        KeyValueStore store = new KeyValueStore.Memory();
        OfflineQueue q = new OfflineQueue(store);
        String k1 = q.enqueue("POST", "/jobs", "{\"job_type\":1}");
        q.enqueue("POST", "/farms/3/inventory", "{\"name\":\"\"}");
        q.enqueue("POST", "/farms/3/inventory", "{\"name\":\"Urea\"}");

        // 1st flush: offline -> nothing sent, all kept.
        FakeHttp http = new FakeHttp().offline();
        AgriApiClient c = new AgriApiClient("http://api.test", http, store);
        OfflineQueue.FlushResult r = q.flush(c);
        assertEquals(0, r.sent);
        assertEquals(3, r.remaining);

        // 2nd flush: 503 (retryable) on the first op -> stop, keep order.
        http.then(503, "{\"status\":0,\"data\":null,\"error\":{\"errorCode\":\"SERVICE_UNAVAILABLE\",\"errorMessage\":\"The service is temporarily unavailable\",\"field\":{\"detail\":\"busy\"}}}");
        r = q.flush(c);
        assertEquals(3, r.remaining);

        // 3rd flush: ok, 400 (dropped to failed), ok.
        http.then(202, "{\"status\":1,\"data\":{},\"error\":null}")
                .then(400, "{\"status\":0,\"data\":null,\"error\":{\"errorCode\":\"VALIDATION_ERROR\",\"errorMessage\":\"The request is not valid\",\"field\":{\"detail\":\"bad\"}}}")
                .then(201, "{\"status\":1,\"data\":{},\"error\":null}");
        r = q.flush(c);
        assertEquals(2, r.sent);
        assertEquals(1, r.failed);
        assertEquals(0, r.remaining);
        assertEquals(1, q.failed().size());

        // Every attempt of op 1 carried the same Idempotency-Key.
        int withK1 = 0;
        for (Map<String, String> h : http.headers) if (k1.equals(h.get("Idempotency-Key"))) withK1++;
        assertEquals(3, withK1);
        assertNotNull(store.get("offline.queue"));
    }
}
