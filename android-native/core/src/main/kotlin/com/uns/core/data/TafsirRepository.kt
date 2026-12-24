package com.uns.core.data

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.util.concurrent.TimeUnit

class TafsirRepository(private val context: Context) {
    private val json = Json { ignoreUnknownKeys = true }
    private val http = OkHttpClient.Builder()
        .connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(15, TimeUnit.SECONDS)
        .build()

    private val memory = HashMap<Int, Map<Int, String>>()

    private fun cacheFile(surah: Int): File =
        File(File(context.filesDir, "tafsir_cache").also { it.mkdirs() }, "%03d.json".format(surah))

    suspend fun getAyahTafsir(surah: Int, ayah: Int): String? = withContext(Dispatchers.IO) {
        val map = getSurahTafsir(surah) ?: return@withContext null
        map[ayah]
    }

    private fun getSurahTafsir(surah: Int): Map<Int, String>? {
        memory[surah]?.let { return it }
        val file = cacheFile(surah)
        val raw = if (file.exists()) {
            file.readText()
        } else {
            val req = Request.Builder()
                .url("https://api.alquran.cloud/v1/surah/$surah/ar.muyassar")
                .build()
            val fetched = runCatching {
                http.newCall(req).execute().use { r -> if (r.isSuccessful) r.body?.string() else null }
            }.getOrNull() ?: return null
            runCatching { file.writeText(fetched) }
            fetched
        }
        val parsed = runCatching {
            val ayahs = json.parseToJsonElement(raw).jsonObject["data"]?.jsonObject?.get("ayahs")?.jsonArray
                ?: return@runCatching emptyMap<Int, String>()
            val out = HashMap<Int, String>()
            for (el in ayahs) {
                val obj = el.jsonObject
                val n = obj["numberInSurah"]?.jsonPrimitive?.intOrNull ?: continue
                val txt = obj["text"]?.jsonPrimitive?.content ?: continue
                out[n] = txt
            }
            out
        }.getOrNull() ?: return null
        if (parsed.isNotEmpty()) memory[surah] = parsed
        return parsed
    }
}
