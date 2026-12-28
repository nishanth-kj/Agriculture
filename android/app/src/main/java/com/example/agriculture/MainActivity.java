package com.example.agriculture;

import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.webkit.WebResourceRequest;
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
        
        // Only the AgriTech site runs inside the app; other links open in the browser.
        Uri site = Uri.parse(BuildConfig.WEB_BASE_URL);
        webView.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                Uri url = request.getUrl();
                if (String.valueOf(site.getScheme()).equals(url.getScheme())
                        && String.valueOf(site.getAuthority()).equals(url.getAuthority())) {
                    return false;
                }
                try {
                    startActivity(new Intent(Intent.ACTION_VIEW, url).addCategory(Intent.CATEGORY_BROWSABLE));
                } catch (ActivityNotFoundException ignored) {
                    // No app can open this link: stay on the current page.
                }
                return true;
            }
        });
        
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