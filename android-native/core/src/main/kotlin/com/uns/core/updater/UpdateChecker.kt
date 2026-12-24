package com.uns.core.updater

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import okhttp3.OkHttpClient
import okhttp3.Request
import java.util.concurrent.TimeUnit

data class ReleaseUpdate(
    val tagName: String,
    val version: String,
    val downloadUrl: String,
    val htmlUrl: String,
)

object UpdateChecker {
    private val json = Json { ignoreUnknownKeys = true }
    private val http = OkHttpClient.Builder()
        .connectTimeout(8, TimeUnit.SECONDS)
        .readTimeout(10, TimeUnit.SECONDS)
        .build()

    suspend fun checkLatest(currentVersion: String, preferredAssetName: String): ReleaseUpdate? =
        withContext(Dispatchers.IO) {
            runCatching {
                val req = Request.Builder()
                    .url("https://api.github.com/repos/TITNsenpai/uns/releases/latest")
                    .header("User-Agent", "Uns-Android/$currentVersion")
                    .build()
                http.newCall(req).execute().use { resp ->
                    if (!resp.isSuccessful) return@withContext null
                    val body = resp.body?.string() ?: return@withContext null
                    val obj = json.parseToJsonElement(body).jsonObject
                    val tag = obj["tag_name"]?.jsonPrimitive?.content ?: return@withContext null
                    val cleanVer = tag.trimStart('v', 'V')
                    if (!isNewer(cleanVer, currentVersion)) return@withContext null
                    val html = obj["html_url"]?.jsonPrimitive?.content ?: "https://github.com/TITNsenpai/uns/releases/latest"
                    val assetUrl = obj["assets"]?.jsonArray?.firstOrNull {
                        it.jsonObject["name"]?.jsonPrimitive?.content == preferredAssetName
                    }?.jsonObject?.get("browser_download_url")?.jsonPrimitive?.content ?: html
                    ReleaseUpdate(tag, cleanVer, assetUrl, html)
                }
            }.getOrNull()
        }

    fun isNewer(remote: String, local: String): Boolean {
        val cleanRemote = remote.trimStart('v', 'V').substringBefore('-').substringBefore('+')
        val cleanLocal = local.trimStart('v', 'V').substringBefore('-').substringBefore('+')
        val r = cleanRemote.split(".").map { it.toIntOrNull() ?: 0 }
        val l = cleanLocal.split(".").map { it.toIntOrNull() ?: 0 }
        for (i in 0 until maxOf(r.size, l.size)) {
            val rv = r.getOrElse(i) { 0 }
            val lv = l.getOrElse(i) { 0 }
            if (rv != lv) return rv > lv
        }
        return false
    }
}
