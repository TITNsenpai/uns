package com.uns.core.data

import android.content.Context
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.map
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import java.io.IOException

private val Context.unsDataStore by preferencesDataStore(name = "uns_preferences")

class AppPreferences(private val context: Context) {
    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }
    private val stateKey = stringPreferencesKey("uns_state_json")

    val flow: Flow<UnsPreferences> = context.unsDataStore.data
        .catch { e -> if (e is IOException) emit(emptyPreferences()) else throw e }
        .map { prefs ->
            val raw = prefs[stateKey] ?: return@map UnsPreferences()
            runCatching { json.decodeFromString<UnsPreferences>(raw) }.getOrDefault(UnsPreferences())
        }

    suspend fun update(transform: (UnsPreferences) -> UnsPreferences) {
        context.unsDataStore.edit { prefs ->
            val current = prefs[stateKey]?.let { raw ->
                runCatching { json.decodeFromString<UnsPreferences>(raw) }.getOrNull()
            } ?: UnsPreferences()
            val updated = transform(current)
            prefs[stateKey] = json.encodeToString(updated)
        }
    }
}
