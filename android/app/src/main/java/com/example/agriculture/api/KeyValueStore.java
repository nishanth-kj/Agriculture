package com.example.agriculture.api;

import java.util.HashMap;
import java.util.Map;

/** Persistence used for the session token and the offline queue. */
public interface KeyValueStore {
    String get(String key);

    void put(String key, String value);

    void remove(String key);

    /** In-memory store for tests. */
    final class Memory implements KeyValueStore {
        private final Map<String, String> map = new HashMap<>();

        @Override
        public synchronized String get(String key) {
            return map.get(key);
        }

        @Override
        public synchronized void put(String key, String value) {
            map.put(key, value);
        }

        @Override
        public synchronized void remove(String key) {
            map.remove(key);
        }
    }
}
