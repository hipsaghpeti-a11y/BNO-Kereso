package com.bno.search.data.prefs

import android.content.Context
import com.bno.search.ui.theme.ThemePreset
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json

@Serializable
data class CopiedItem(
    val code: String,
    val name: String,
)

@Serializable
data class PersistedUiState(
    val favorites: List<String> = DEFAULT_FAVORITES,
    val recentCopied: List<CopiedItem> = emptyList(),
    val recentSearches: List<String> = emptyList(),
    val themePreset: ThemePreset = ThemePreset.Med,
    val darkMode: Boolean = false,
    val devMode: Boolean = false,
) {
    val historyCount: Int get() = recentCopied.size + recentSearches.size

    fun isFavorite(code: String): Boolean =
        favorites.any { it.equals(code, ignoreCase = true) }

    companion object {
        val DEFAULT_FAVORITES = listOf("I10H0", "J06.90", "E11.90", "K35.90")
    }
}

/**
 * Állapotmegőrzés (1:1 bno_search/src/gui/persistence.rs):
 * kedvencek, max 15 másolt kód, max 15 keresés, színtéma, sötét mód, fejlesztői mód.
 */
class UiStateStore(context: Context) {
    private val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
    }

    fun load(): PersistedUiState {
        val raw = prefs.getString(KEY_STATE, null) ?: return PersistedUiState()
        return runCatching { json.decodeFromString<PersistedUiState>(raw) }
            .getOrDefault(PersistedUiState())
    }

    fun save(state: PersistedUiState) {
        runCatching {
            val encoded = json.encodeToString(state)
            prefs.edit().putString(KEY_STATE, encoded).apply()
        }
    }

    companion object {
        private const val PREFS_NAME = "bno_search_ui_state"
        private const val KEY_STATE = "ui_state_v1"
    }
}
