package com.example.agriculture.api;

import android.content.Context;
import android.content.SharedPreferences;

/** KeyValueStore backed by app-private SharedPreferences (not readable by other apps). */
public final class SharedPrefsStore implements KeyValueStore {
    private final SharedPreferences prefs;

    public SharedPrefsStore(Context context) {
        this.prefs = context.getSharedPreferences("agri_api", Context.MODE_PRIVATE);
    }

    @Override
    public String get(String key) {
        return prefs.getString(key, null);
    }

    @Override
    public void put(String key, String value) {
        prefs.edit().putString(key, value).apply();
    }

    @Override
    public void remove(String key) {
        prefs.edit().remove(key).apply();
    }
}
