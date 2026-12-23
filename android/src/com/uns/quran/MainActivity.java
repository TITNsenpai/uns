package com.uns.quran;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.UiModeManager;
import android.content.Intent;
import android.content.res.AssetFileDescriptor;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.webkit.DownloadListener;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.ByteArrayInputStream;
import java.io.FilterInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;

public class MainActivity extends Activity {
    private static final String VIRTUAL_HOST = "uns.local";
    private WebView webView;
    private boolean isTv = false;
    private int safeTopDp = 0;
    private int safeBottomDp = 0;
    private int safeLeftDp = 0;
    private int safeRightDp = 0;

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

        if (isTv) {
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_FULLSCREEN);
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
            getWindow().setStatusBarColor(Color.parseColor("#08111C"));
            getWindow().setNavigationBarColor(Color.parseColor("#08111C"));
        }

        webView = new WebView(this);
        webView.setBackgroundColor(Color.parseColor("#08111C"));
        webView.setFocusable(true);
        webView.setFocusableInTouchMode(true);

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.KITKAT_WATCH) {
            webView.setOnApplyWindowInsetsListener(new View.OnApplyWindowInsetsListener() {
                @Override
                public WindowInsets onApplyWindowInsets(View v, WindowInsets insets) {
                    float density = Math.max(1f, getResources().getDisplayMetrics().density);
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                        Insets sys = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                        safeTopDp = Math.round(sys.top / density);
                        safeBottomDp = Math.round(sys.bottom / density);
                        safeLeftDp = Math.round(sys.left / density);
                        safeRightDp = Math.round(sys.right / density);
                    } else {
                        safeTopDp = Math.round(insets.getSystemWindowInsetTop() / density);
                        safeBottomDp = Math.round(insets.getSystemWindowInsetBottom() / density);
                        safeLeftDp = Math.round(insets.getSystemWindowInsetLeft() / density);
                        safeRightDp = Math.round(insets.getSystemWindowInsetRight() / density);
                    }
                    injectSafeAreaCss();
                    return insets;
                }
            });
        }

        webView.setDownloadListener(new DownloadListener() {
            @Override
            public void onDownloadStart(String url, String userAgent, String contentDisposition, String mimetype, long contentLength) {
                if (url == null || url.isEmpty()) return;
                try {
                    Uri parsed = Uri.parse(url);
                    String scheme = parsed.getScheme();
                    if ("https".equalsIgnoreCase(scheme) || "http".equalsIgnoreCase(scheme)) {
                        Intent intent = new Intent(Intent.ACTION_VIEW, parsed);
                        startActivity(intent);
                    }
                } catch (Exception ignored) {
                }
            }
        });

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
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                Uri uri = request != null ? request.getUrl() : null;
                if (uri == null) return false;
                String scheme = uri.getScheme();
                String host = uri.getHost();
                if (("http".equalsIgnoreCase(scheme) || "https".equalsIgnoreCase(scheme))
                        && (host == null || !VIRTUAL_HOST.equalsIgnoreCase(host))) {
                    try {
                        Intent intent = new Intent(Intent.ACTION_VIEW, uri);
                        startActivity(intent);
                        return true;
                    } catch (Exception ignored) {
                        return false;
                    }
                }
                return false;
            }

            @Override
            public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
                Uri uri = request != null ? request.getUrl() : null;
                if (uri != null && VIRTUAL_HOST.equalsIgnoreCase(uri.getHost())) {
                    return serveLocalAsset(request);
                }
                return super.shouldInterceptRequest(view, request);
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                super.onPageFinished(view, url);
                injectSafeAreaCss();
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

    private WebResourceResponse serveLocalAsset(WebResourceRequest request) {
        Uri uri = request.getUrl();
        String rawPath = uri != null ? uri.getPath() : null;
        String rel = (rawPath == null || rawPath.isEmpty() || "/".equals(rawPath))
                ? "index.html"
                : rawPath.replaceFirst("^/+", "");
        if (rel.isEmpty()) {
            rel = "index.html";
        }
        if (rel.contains("..") || rel.contains("\\")) {
            return makeErrorResponse(403, "Forbidden");
        }

        String mime = guessMime(rel);
        String encoding = isBinaryMime(mime) ? null : "utf-8";
        String lowerRel = rel.toLowerCase(Locale.US);
        boolean isAppShellFile = lowerRel.endsWith(".html")
                || lowerRel.endsWith(".htm")
                || lowerRel.endsWith(".js")
                || lowerRel.endsWith(".mjs")
                || lowerRel.endsWith(".css")
                || lowerRel.endsWith(".json");
        String cacheControl = isAppShellFile ? "no-cache" : "public, max-age=86400";

        String rangeHeader = null;
        Map<String, String> reqHeaders = request.getRequestHeaders();
        if (reqHeaders != null) {
            for (Map.Entry<String, String> entry : reqHeaders.entrySet()) {
                if ("range".equalsIgnoreCase(entry.getKey())) {
                    rangeHeader = entry.getValue();
                    break;
                }
            }
        }

        if (rangeHeader != null && rangeHeader.toLowerCase(Locale.US).startsWith("bytes=")) {
            AssetFileDescriptor afd = null;
            boolean handedToStream = false;
            try {
                afd = getAssets().openFd("www/" + rel);
                long total = afd.getLength();
                if (total > 0) {
                    String spec = rangeHeader.substring("bytes=".length()).trim();
                    int comma = spec.indexOf(',');
                    if (comma >= 0) {
                        spec = spec.substring(0, comma).trim();
                    }
                    int dash = spec.indexOf('-');
                    if (dash >= 0) {
                        String startPart = spec.substring(0, dash).trim();
                        String endPart = spec.substring(dash + 1).trim();
                        long start;
                        long end;
                        if (startPart.isEmpty()) {
                            long suffix = Long.parseLong(endPart);
                            start = Math.max(0L, total - suffix);
                            end = total - 1L;
                        } else {
                            start = Long.parseLong(startPart);
                            end = endPart.isEmpty() ? (total - 1L) : Math.min(Long.parseLong(endPart), total - 1L);
                        }
                        if (start < 0L || end < start || start >= total) {
                            Map<String, String> errHeaders = new HashMap<>();
                            errHeaders.put("Access-Control-Allow-Origin", "*");
                            errHeaders.put("Content-Range", "bytes */" + total);
                            return new WebResourceResponse(
                                    "text/plain",
                                    "utf-8",
                                    416,
                                    "Range Not Satisfiable",
                                    errHeaders,
                                    new ByteArrayInputStream(new byte[0])
                            );
                        }
                        long len = (end - start) + 1L;
                        InputStream is = afd.createInputStream();
                        handedToStream = true;
                        long remaining = start;
                        while (remaining > 0L) {
                            long skipped = is.skip(remaining);
                            if (skipped <= 0L) {
                                if (is.read() == -1) break;
                                remaining--;
                            } else {
                                remaining -= skipped;
                            }
                        }
                        Map<String, String> headers = new HashMap<>();
                        headers.put("Access-Control-Allow-Origin", "*");
                        headers.put("Accept-Ranges", "bytes");
                        headers.put("Cache-Control", cacheControl);
                        headers.put("Content-Length", String.valueOf(len));
                        headers.put("Content-Range", "bytes " + start + "-" + end + "/" + total);
                        return new WebResourceResponse(mime, encoding, 206, "Partial Content", headers, new BoundedInputStream(is, len));
                    }
                }
            } catch (IOException | NumberFormatException ignored) {
                // Fall through to full 200 OK stream if asset is compressed or Range header is non-standard
            } finally {
                if (afd != null && !handedToStream) {
                    try {
                        afd.close();
                    } catch (IOException ignored) {
                    }
                }
            }
        }

        try {
            InputStream stream = getAssets().open("www/" + rel);
            Map<String, String> headers = new HashMap<>();
            headers.put("Access-Control-Allow-Origin", "*");
            headers.put("Accept-Ranges", "bytes");
            headers.put("Cache-Control", cacheControl);
            return new WebResourceResponse(mime, encoding, 200, "OK", headers, stream);
        } catch (IOException e) {
            return makeErrorResponse(404, "Not Found");
        }
    }

    private static WebResourceResponse makeErrorResponse(int statusCode, String reason) {
        Map<String, String> headers = new HashMap<>();
        headers.put("Access-Control-Allow-Origin", "*");
        headers.put("Cache-Control", "no-store");
        byte[] body = (statusCode + " " + reason).getBytes(StandardCharsets.UTF_8);
        return new WebResourceResponse(
                "text/plain",
                "utf-8",
                statusCode,
                reason,
                headers,
                new ByteArrayInputStream(body)
        );
    }

    private static final class BoundedInputStream extends FilterInputStream {
        private long remaining;

        BoundedInputStream(InputStream in, long maxBytes) {
            super(in);
            this.remaining = Math.max(0L, maxBytes);
        }

        @Override
        public int read() throws IOException {
            if (remaining <= 0L) return -1;
            int b = super.read();
            if (b >= 0) remaining--;
            return b;
        }

        @Override
        public int read(byte[] b, int off, int len) throws IOException {
            if (remaining <= 0L) return -1;
            int toRead = (int) Math.min(len, remaining);
            int n = super.read(b, off, toRead);
            if (n > 0) remaining -= n;
            return n;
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

    private void injectSafeAreaCss() {
        if (webView == null) return;
        String js = String.format(
            Locale.US,
            "(function(){var s=document.documentElement.style;s.setProperty('--android-safe-top','%dpx');s.setProperty('--android-safe-bottom','%dpx');s.setProperty('--android-safe-left','%dpx');s.setProperty('--android-safe-right','%dpx');})();",
            safeTopDp, safeBottomDp, safeLeftDp, safeRightDp
        );
        webView.evaluateJavascript(js, null);
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (webView != null) webView.onResume();
    }

    @Override
    protected void onPause() {
        // Do NOT call webView.onPause() so Quran recitation continues cleanly when switching apps or locking screen.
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
