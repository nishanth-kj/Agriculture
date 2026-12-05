package com.example.agriculture;

import android.os.Bundle;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import androidx.activity.EdgeToEdge;
import androidx.appcompat.app.AppCompatActivity;
import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
import androidx.core.view.WindowInsetsCompat;

import com.example.agriculture.api.AgriApiClient;
import com.example.agriculture.api.HttpTransport;
import com.example.agriculture.api.KeyValueStore;
import com.example.agriculture.api.OfflineQueue;
import com.example.agriculture.api.SharedPrefsStore;

import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public class MainActivity extends AppCompatActivity {

    private WebView webView;
    private AgriApiClient api;
    private OfflineQueue outbox;
    private final ExecutorService background = Executors.newSingleThreadExecutor();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        EdgeToEdge.enable(this);
        setContentView(R.layout.activity_main);
        
        ViewCompat.setOnApplyWindowInsetsListener(findViewById(R.id.main), (v, insets) -> {
            Insets systemBars = insets.getInsets(WindowInsetsCompat.Type.systemBars());
            v.setPadding(systemBars.left, systemBars.top, systemBars.right, systemBars.bottom);
            return insets;
        });

        webView = findViewById(R.id.webview);
        WebSettings webSettings = webView.getSettings();
        webSettings.setJavaScriptEnabled(true);
        webSettings.setDomStorageEnabled(true);
        
        webView.setWebViewClient(new WebViewClient());
        
        // Screens are still the web app; data calls from native code go through AgriApiClient.
        webView.loadUrl(BuildConfig.WEB_BASE_URL);

        KeyValueStore store = new SharedPrefsStore(this);
        api = new AgriApiClient(BuildConfig.API_BASE_URL, new HttpTransport.UrlConnection(15_000), store);
        outbox = new OfflineQueue(store);
    }

    @Override
    protected void onResume() {
        super.onResume();
        // Deliver writes queued while offline; Idempotency-Keys make retries safe.
        if (api.isLoggedIn() && !outbox.pending().isEmpty()) {
            background.execute(() -> outbox.flush(api));
        }
    }

    @Override
    protected void onDestroy() {
        background.shutdown();
        super.onDestroy();
    }

    @Override
    public void onBackPressed() {
        if (webView.canGoBack()) {
            webView.goBack();
        } else {
            super.onBackPressed();
        }
    }
}