package com.uns.core.data

import android.content.Context
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.io.FileOutputStream
import java.util.concurrent.TimeUnit

data class DownloadTaskState(
    val key: String,
    val reciterId: String,
    val surah: Int,
    val progress: Float,
    val downloadedBytes: Long,
    val totalBytes: Long,
    val status: String, // downloading | error | done
)

class OfflineStorage(private val context: Context, private val scope: CoroutineScope) {
    private val http = OkHttpClient.Builder()
        .connectTimeout(12, TimeUnit.SECONDS)
        .readTimeout(30, TimeUnit.SECONDS)
        .build()

    private val jobs = HashMap<String, Job>()

    private val _active = MutableStateFlow<Map<String, DownloadTaskState>>(emptyMap())
    val active: StateFlow<Map<String, DownloadTaskState>> = _active.asStateFlow()

    private val _cachedRevision = MutableStateFlow(0)
    val cachedRevision: StateFlow<Int> = _cachedRevision.asStateFlow()

    private fun rootDir(): File = File(context.filesDir, "audio_cache").also { it.mkdirs() }

    private fun sanitize(id: String): String = id.replace(Regex("[^a-zA-Z0-9_-]"), "")

    fun localSurahFile(reciterId: String, surah: Int): File =
        File(File(rootDir(), sanitize(reciterId)), "%03d.mp3".format(surah.coerceIn(1, 114)))

    fun isCached(reciterId: String, surah: Int): Boolean {
        val f = localSurahFile(reciterId, surah)
        return f.exists() && f.length() > 1024L
    }

    fun cachedSurahs(reciterId: String): Set<Int> {
        val dir = File(rootDir(), sanitize(reciterId))
        if (!dir.exists()) return emptySet()
        return dir.listFiles().orEmpty()
            .filter { it.isFile && it.extension == "mp3" && it.length() > 1024L }
            .mapNotNull { it.nameWithoutExtension.toIntOrNull()?.takeIf { n -> n in 1..114 } }
            .toSet()
    }

    fun totalUsedBytes(): Long = rootDir().walkTopDown()
        .filter { it.isFile }
        .sumOf { it.length() }

    fun deleteSurah(reciterId: String, surah: Int) {
        localSurahFile(reciterId, surah).delete()
        _cachedRevision.value++
    }

    fun deleteReciterCache(reciterId: String) {
        File(rootDir(), sanitize(reciterId)).deleteRecursively()
        _cachedRevision.value++
    }

    fun clearAll() {
        rootDir().deleteRecursively()
        rootDir().mkdirs()
        _cachedRevision.value++
    }

    fun cancel(reciterId: String, surah: Int) {
        val key = "${reciterId}:$surah"
        jobs.remove(key)?.cancel()
        _active.value = _active.value - key
    }

    fun downloadSurah(reciter: Reciter, surah: Int) {
        val key = "${reciter.id}:$surah"
        if (jobs.containsKey(key)) return
        val urls = MultiPlatformCatalog.buildSurahUrls(reciter, surah).filter { MultiPlatformCatalog.isAllowedAudioUrl(it) }
        if (urls.isEmpty()) return

        val job = scope.launch(Dispatchers.IO) {
            val target = localSurahFile(reciter.id, surah)
            target.parentFile?.mkdirs()
            val part = File(target.parentFile, "${target.name}.part")
            var succeeded = false

            for (url in urls) {
                try {
                    _active.value = _active.value + (key to DownloadTaskState(key, reciter.id, surah, 0f, 0L, 0L, "downloading"))
                    val req = Request.Builder().url(url).build()
                    http.newCall(req).execute().use { resp ->
                        if (!resp.isSuccessful) return@use
                        val body = resp.body ?: return@use
                        val total = body.contentLength().coerceAtLeast(0L)
                        var copied = 0L
                        body.byteStream().use { input ->
                            FileOutputStream(part).use { out ->
                                val buf = ByteArray(16 * 1024)
                                var lastEmit = 0L
                                while (true) {
                                    val n = input.read(buf)
                                    if (n < 0) break
                                    out.write(buf, 0, n)
                                    copied += n
                                    val now = System.currentTimeMillis()
                                    if (now - lastEmit > 180L) {
                                        lastEmit = now
                                        val pct = if (total > 0L) (copied.toFloat() / total.toFloat()).coerceIn(0f, 1f) else 0f
                                        _active.value = _active.value + (key to DownloadTaskState(key, reciter.id, surah, pct, copied, total, "downloading"))
                                    }
                                }
                            }
                        }
                        if (copied > 1024L && part.renameTo(target)) {
                            succeeded = true
                            _cachedRevision.value++
                            _active.value = _active.value - key
                        }
                    }
                    if (succeeded) break
                } catch (ce: CancellationException) {
                    part.delete()
                    _active.value = _active.value - key
                    throw ce
                } catch (_: Exception) {
                    part.delete()
                }
            }
            if (!succeeded) {
                part.delete()
                _active.value = _active.value + (key to DownloadTaskState(key, reciter.id, surah, 0f, 0L, 0L, "error"))
            }
            jobs.remove(key)
        }
        jobs[key] = job
    }
}
