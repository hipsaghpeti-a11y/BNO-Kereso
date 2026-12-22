package com.bno.search.data.repository

import android.content.Context
import android.content.SharedPreferences
import com.bno.search.data.database.BnoDatabaseHelper
import com.bno.search.data.model.BnoRecord
import com.bno.search.data.search.BnoSearchEngine
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

class BnoRepository(context: Context) {

    private val dbHelper = BnoDatabaseHelper(context)
    val searchEngine = BnoSearchEngine(dbHelper)

    private val prefs: SharedPreferences = context.getSharedPreferences("bno_prefs", Context.MODE_PRIVATE)

    private val _favorites = MutableStateFlow<Set<String>>(loadFavorites())
    val favorites: StateFlow<Set<String>> = _favorites.asStateFlow()

    private val _recentSearches = MutableStateFlow<List<String>>(loadRecentSearches())
    val recentSearches: StateFlow<List<String>> = _recentSearches.asStateFlow()

    private fun loadFavorites(): Set<String> {
        return prefs.getStringSet("favorite_codes", emptySet()) ?: emptySet()
    }

    private fun loadRecentSearches(): List<String> {
        val raw = prefs.getString("recent_searches", "") ?: ""
        return if (raw.isBlank()) emptyList() else raw.split("|||")
    }

    fun toggleFavorite(code: String) {
        val current = _favorites.value.toMutableSet()
        if (current.contains(code)) {
            current.remove(code)
        } else {
            current.add(code)
        }
        prefs.edit().putStringSet("favorite_codes", current).apply()
        _favorites.value = current
    }

    fun isFavorite(code: String): Boolean {
        return _favorites.value.contains(code)
    }

    fun addRecentSearch(query: String) {
        val trimmed = query.trim()
        if (trimmed.length < 2) return
        val current = _recentSearches.value.toMutableList()
        current.remove(trimmed)
        current.add(0, trimmed)
        val trimmedList = current.take(10)
        prefs.edit().putString("recent_searches", trimmedList.joinToString("|||")).apply()
        _recentSearches.value = trimmedList
    }

    fun clearRecentSearches() {
        prefs.edit().remove("recent_searches").apply()
        _recentSearches.value = emptyList()
    }
}
