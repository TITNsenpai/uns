package com.uns.quran;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.UiModeManager;
import android.content.res.Configuration;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.KeyEvent;
import android.view.WindowManager;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.IOException;
import java.io.InputStream;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;

public class MainActivity extends Activity {
    private static final String VIRTUAL_HOST = "uns.local";
    private WebView webView;
    private boolean isTv = false;

    @SuppressLint("SetJavaScriptEnabled")
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        UiModeManager uiModeManager = (UiModeManager) getSystemService(UI_MODE_SERVICE);
        if (uiModeManager != null) {
            isTv = uiModeManager.getCurrentModeType() == Configuration.UI_MODE_TYPE_TELEVISION;
        }
        if (!isTv && getPackageManager() != null) {
            isTv = getPackageManager().hasSystemFeature("android.software.leanback")
                    && !getPackageManager().hasSystemFeature("android.hardware.touchscreen");
        }

        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
            getWindow().setStatusBarColor(Color.parseColor("#08111C"));
            getWindow().setNavigationBarColor(Color.parseColor("#08111C"));
        }

        webView = new WebView(this);
        webView.setBackgroundColor(Color.parseColor("#08111C"));
        webView.setFocusable(true);
        webView.setFocusableInTouchMode(true);

        WebSettings settings = webView.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setDatabaseEnabled(true);
        settings.setAllowFileAccess(true);
        settings.setAllowContentAccess(true);
        settings.setMediaPlaybackRequiresUserGesture(false);
        settings.setLoadWithOverviewMode(true);
        settings.setUseWideViewPort(true);
        settings.setTextZoom(100);
        settings.setSupportZoom(false);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
            settings.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        }

        webView.setWebChromeClient(new WebChromeClient());
        webView.setWebViewClient(new WebViewClient() {
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
                Uri uri = request.getUrl();
                if (uri != null && VIRTUAL_HOST.equalsIgnoreCase(uri.getHost())) {
                    return serveLocalAsset(uri.getPath());
                }
                return super.shouldInterceptRequest(view, request);
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                super.onPageFinished(view, url);
                if (isTv) {
                    view.evaluateJavascript(
                        "window.__UNS_ANDROID_TV__ = true; document.documentElement.dataset.platform = 'tv'; document.documentElement.dataset.deviceClass = 'tv'; window.__unsRefreshDeviceClass && window.__unsRefreshDeviceClass();",
                        null
                    );
                } else {
                    view.evaluateJavascript(
                        "window.__UNS_ANDROID_APP__ = true; window.__unsRefreshDeviceClass && window.__unsRefreshDeviceClass();",
                        null
                    );
                }
            }
        });

        setContentView(webView);
        String platformQuery = isTv ? "tv" : "android";
        webView.loadUrl("https://" + VIRTUAL_HOST + "/index.html?platform=" + platformQuery);
    }

    private WebResourceResponse serveLocalAsset(String rawPath) {
        String rel = (rawPath == null || rawPath.isEmpty() || "/".equals(rawPath))
                ? "index.html"
                : rawPath.replaceFirst("^/+", "");
        if (rel.contains("..")) {
            return null;
        }
        try {
            InputStream stream = getAssets().open("www/" + rel);
            String mime = guessMime(rel);
            String encoding = isBinaryMime(mime) ? null : "utf-8";
            Map<String, String> headers = new HashMap<>();
            headers.put("Access-Control-Allow-Origin", "*");
            headers.put("Cache-Control", "public, max-age=86400");
            return new WebResourceResponse(mime, encoding, 200, "OK", headers, stream);
        } catch (IOException e) {
            return null;
        }
    }

    private static boolean isBinaryMime(String mime) {
        return mime.startsWith("audio/")
                || mime.startsWith("image/")
                || mime.startsWith("font/")
                || "application/octet-stream".equals(mime);
    }

    private static String guessMime(String path) {
        String p = path.toLowerCase(Locale.US);
        if (p.endsWith(".html") || p.endsWith(".htm")) return "text/html";
        if (p.endsWith(".js") || p.endsWith(".mjs")) return "application/javascript";
        if (p.endsWith(".css")) return "text/css";
        if (p.endsWith(".json")) return "application/json";
        if (p.endsWith(".mp3")) return "audio/mpeg";
        if (p.endsWith(".wav")) return "audio/wav";
        if (p.endsWith(".ogg")) return "audio/ogg";
        if (p.endsWith(".png")) return "image/png";
        if (p.endsWith(".jpg") || p.endsWith(".jpeg")) return "image/jpeg";
        if (p.endsWith(".webp")) return "image/webp";
        if (p.endsWith(".svg")) return "image/svg+xml";
        if (p.endsWith(".woff2")) return "font/woff2";
        if (p.endsWith(".woff")) return "font/woff";
        if (p.endsWith(".ttf")) return "font/ttf";
        return "application/octet-stream";
    }

    private void sendKeyToWeb(final String keyName, final Runnable onNotConsumed) {
        if (webView == null) {
            if (onNotConsumed != null) onNotConsumed.run();
            return;
        }
        String escaped = keyName.replace("'", "");
        webView.evaluateJavascript(
            "(function(){ return window.__unsAndroidKey ? Boolean(window.__unsAndroidKey('" + escaped + "')) : false; })()",
            new ValueCallback<String>() {
                @Override
                public void onReceiveValue(String value) {
                    if (!"true".equals(value) && onNotConsumed != null) {
                        onNotConsumed.run();
                    }
                }
            }
        );
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        if (event.getAction() == KeyEvent.ACTION_DOWN) {
            int code = event.getKeyCode();
            if (code == KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE
                    || code == KeyEvent.KEYCODE_MEDIA_PLAY
                    || code == KeyEvent.KEYCODE_MEDIA_PAUSE) {
                sendKeyToWeb("MEDIA_PLAY_PAUSE", null);
                return true;
            }
            if (code == KeyEvent.KEYCODE_MEDIA_NEXT || code == KeyEvent.KEYCODE_CHANNEL_UP) {
                sendKeyToWeb("MEDIA_NEXT", null);
                return true;
            }
            if (code == KeyEvent.KEYCODE_MEDIA_PREVIOUS || code == KeyEvent.KEYCODE_CHANNEL_DOWN) {
                sendKeyToWeb("MEDIA_PREV", null);
                return true;
            }
            if (isTv) {
                if (code == KeyEvent.KEYCODE_DPAD_LEFT) { sendKeyToWeb("ArrowLeft", null); return true; }
                if (code == KeyEvent.KEYCODE_DPAD_RIGHT) { sendKeyToWeb("ArrowRight", null); return true; }
                if (code == KeyEvent.KEYCODE_DPAD_UP) { sendKeyToWeb("ArrowUp", null); return true; }
                if (code == KeyEvent.KEYCODE_DPAD_DOWN) { sendKeyToWeb("ArrowDown", null); return true; }
                if (code == KeyEvent.KEYCODE_DPAD_CENTER
                        || code == KeyEvent.KEYCODE_ENTER
                        || code == KeyEvent.KEYCODE_NUMPAD_ENTER) {
                    sendKeyToWeb("Enter", null);
                    return true;
                }
            }
        }
        return super.dispatchKeyEvent(event);
    }

    @Override
    public void onBackPressed() {
        sendKeyToWeb("BACK", new Runnable() {
            @Override
            public void run() {
                finish();
            }
        });
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (webView != null) webView.onResume();
    }

    @Override
    protected void onPause() {
        if (webView != null) webView.onPause();
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        if (webView != null) {
            webView.destroy();
            webView = null;
        }
        super.onDestroy();
    }
}
