package com.bno.search.ui.viewmodel

import android.app.Application
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.bno.search.data.dataset.DatasetLoader
import com.bno.search.data.model.AlgorithmKind
import com.bno.search.data.model.BnoRecord
import com.bno.search.data.model.SearchHit
import com.bno.search.data.model.SearchOptions
import com.bno.search.data.model.SearchResponse
import com.bno.search.data.prefs.CopiedItem
import com.bno.search.data.prefs.PersistedUiState
import com.bno.search.data.prefs.UiStateStore
import com.bno.search.engine.BnoSearchEngine
import com.bno.search.ui.theme.ThemePreset
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

enum class HomeTab {
    Favorites,
    Chapters,
    History,
}

sealed interface EngineState {
    data object Loading : EngineState
    data class Ready(val recordCount: Int, val chapters: List<String>, val buildTimeMs: Long) : EngineState
    data class Error(val message: String) : EngineState
}

data class BnoScreenState(
    val engineState: EngineState = EngineState.Loading,
    val persisted: PersistedUiState = PersistedUiState(),
    val query: String = "",
    val algorithm: AlgorithmKind = AlgorithmKind.HybridEnsemble,
    val selectedChapter: String = "",
    val filtersOpen: Boolean = false,
    val homeTab: HomeTab = HomeTab.Favorites,
    val lastResponse: SearchResponse? = null,
    val selectedHitIndex: Int = 0,
    val detailSheetHit: SearchHit? = null,
    val copiedKey: String? = null,
) {
    val isHome: Boolean get() = query.trim().isEmpty() && selectedChapter.trim().isEmpty()
    val hasActiveFilter: Boolean
        get() = selectedChapter.isNotEmpty() ||
            algorithm != AlgorithmKind.HybridEnsemble ||
            persisted.devMode
}

class BnoViewModel(application: Application) : AndroidViewModel(application) {
    private val store = UiStateStore(application)
    private var engine: BnoSearchEngine? = null
    private var searchJob: Job? = null
    private var copyResetJob: Job? = null

    private val _uiState = MutableStateFlow(BnoScreenState(persisted = store.load()))
    val uiState: StateFlow<BnoScreenState> = _uiState.asStateFlow()

    init {
        viewModelScope.launch {
            try {
                val built = withContext(Dispatchers.Default) {
                    val records = DatasetLoader.loadFromAssets(getApplication())
                    BnoSearchEngine.build(records)
                }
                engine = built
                migrateLegacyFavorites(built)
                _uiState.update {
                    it.copy(
                        engineState = EngineState.Ready(
                            recordCount = built.recordCount,
                            chapters = built.chapters,
                            buildTimeMs = built.buildTimeMs,
                        )
                    )
                }
                triggerSearch(immediate = true)
            } catch (e: Exception) {
                _uiState.update {
                    it.copy(engineState = EngineState.Error(e.message ?: "Ismeretlen betöltési hiba"))
                }
            }
        }
    }

    private fun migrateLegacyFavorites(eng: BnoSearchEngine) {
        val current = _uiState.value.persisted
        var changed = false
        val migrated = ArrayList<String>(current.favorites.size)
        for (code in current.favorites) {
            val canonical = eng.findByDisplayCode(code)?.displayCode ?: code
            if (canonical != code) changed = true
            if (migrated.none { it.equals(canonical, ignoreCase = true) }) {
                migrated.add(canonical)
            } else {
                changed = true
            }
        }
        if (changed) {
            updatePersisted { it.copy(favorites = migrated) }
        }
    }

    fun findByDisplayCode(code: String): BnoRecord? = engine?.findByDisplayCode(code)

    fun relatedInGroup(code3: String, excludeDisplayCode: String, limit: Int = 6): List<BnoRecord> =
        engine?.relatedInGroup(code3, excludeDisplayCode, limit) ?: emptyList()

    fun onQueryChange(newQuery: String) {
        _uiState.update { it.copy(query = newQuery) }
        triggerSearch(immediate = newQuery.isEmpty())
    }

    fun clearSearch() {
        val q = _uiState.value.query.trim()
        if (q.isNotEmpty()) {
            recordSearch(q)
        }
        _uiState.update {
            it.copy(
                query = "",
                selectedChapter = "",
                lastResponse = null,
                selectedHitIndex = 0,
                detailSheetHit = null,
            )
        }
    }

    fun runHistoryQuery(q: String) {
        _uiState.update {
            it.copy(
                query = q,
                selectedChapter = "",
                selectedHitIndex = 0,
            )
        }
        triggerSearch(immediate = true)
    }

    fun selectChapter(chapter: String) {
        _uiState.update { it.copy(selectedChapter = chapter, selectedHitIndex = 0) }
        triggerSearch(immediate = true)
    }

    fun selectAlgorithm(algorithm: AlgorithmKind) {
        _uiState.update { it.copy(algorithm = algorithm, selectedHitIndex = 0) }
        triggerSearch(immediate = true)
    }

    fun toggleFiltersOpen() {
        _uiState.update { it.copy(filtersOpen = !it.filtersOpen) }
    }

    fun selectHomeTab(tab: HomeTab) {
        _uiState.update { it.copy(homeTab = tab) }
    }

    fun toggleDevMode() {
        updatePersisted { it.copy(devMode = !it.devMode) }
    }

    fun toggleDarkMode() {
        updatePersisted { it.copy(darkMode = !it.darkMode) }
    }

    fun selectThemePreset(preset: ThemePreset) {
        updatePersisted { it.copy(themePreset = preset) }
    }

    fun selectHit(index: Int, openSheet: Boolean) {
        val hits = _uiState.value.lastResponse?.hits ?: return
        if (index !in hits.indices) return
        val q = _uiState.value.query.trim()
        if (q.isNotEmpty()) {
            recordSearch(q)
        }
        _uiState.update {
            it.copy(
                selectedHitIndex = index,
                detailSheetHit = if (openSheet) hits[index] else it.detailSheetHit,
            )
        }
    }

    fun openDetailForRecord(record: BnoRecord) {
        val hit = SearchHit(docId = -1, record = record, score = 100f, reasons = emptyList())
        _uiState.update { it.copy(detailSheetHit = hit) }
    }

    fun dismissDetailSheet() {
        _uiState.update { it.copy(detailSheetHit = null) }
    }

    fun openRelatedCode(code: String) {
        _uiState.update {
            it.copy(
                query = code,
                selectedChapter = "",
                detailSheetHit = null,
                selectedHitIndex = 0,
            )
        }
        triggerSearch(immediate = true)
    }

    fun toggleFavorite(code: String) {
        updatePersisted { state ->
            val exists = state.favorites.any { it.equals(code, ignoreCase = true) }
            val next = if (exists) {
                state.favorites.filterNot { it.equals(code, ignoreCase = true) }
            } else {
                state.favorites + code
            }
            state.copy(favorites = next)
        }
    }

    fun copyToClipboard(text: String, displayName: String) {
        val app = getApplication<Application>()
        val cm = app.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
        cm?.setPrimaryClip(ClipData.newPlainText("BNO-10", text))

        val q = _uiState.value.query.trim()
        if (q.isNotEmpty()) {
            recordSearch(q)
        }

        val shortCode = text.substringBefore(" - ")
        updatePersisted { state ->
            val filtered = state.recentCopied.filterNot { it.code == shortCode }
            val next = (listOf(CopiedItem(shortCode, displayName)) + filtered).take(15)
            state.copy(recentCopied = next)
        }

        _uiState.update { it.copy(copiedKey = text) }
        copyResetJob?.cancel()
        copyResetJob = viewModelScope.launch {
            delay(1800L)
            _uiState.update { if (it.copiedKey == text) it.copy(copiedKey = null) else it }
        }
    }

    fun removeRecentSearch(query: String) {
        updatePersisted { state ->
            state.copy(recentSearches = state.recentSearches.filterNot { it == query })
        }
    }

    fun clearHistory() {
        updatePersisted { state ->
            state.copy(recentCopied = emptyList(), recentSearches = emptyList())
        }
    }

    private fun recordSearch(raw: String) {
        val trimmed = raw.trim()
        if (trimmed.length < 2) return
        val lower = trimmed.lowercase()
        updatePersisted { state ->
            val filtered = state.recentSearches.filterNot { it.lowercase() == lower }
            val next = (listOf(trimmed) + filtered).take(15)
            state.copy(recentSearches = next)
        }
    }

    private fun updatePersisted(transform: (PersistedUiState) -> PersistedUiState) {
        var saved: PersistedUiState? = null
        _uiState.update {
            val next = transform(it.persisted)
            saved = next
            it.copy(persisted = next)
        }
        saved?.let { store.save(it) }
    }

    private fun triggerSearch(immediate: Boolean) {
        val eng = engine ?: return
        searchJob?.cancel()
        searchJob = viewModelScope.launch {
            if (!immediate) {
                delay(45L)
            }
            val snap = _uiState.value
            val trimmed = snap.query.trim()
            val chapter = snap.selectedChapter.trim()

            if (trimmed.isEmpty() && chapter.isEmpty()) {
                _uiState.update { it.copy(lastResponse = null, selectedHitIndex = 0) }
                return@launch
            }

            val response = withContext(Dispatchers.Default) {
                if (trimmed.isEmpty() && chapter.isNotEmpty()) {
                    val hits = eng.recordsInChapter(chapter, SEARCH_LIMIT)
                    SearchResponse(
                        query = "",
                        normalizedQuery = "",
                        algorithm = snap.algorithm,
                        elapsedUs = 0L,
                        candidatesEvaluated = hits.size,
                        corrections = emptyList(),
                        hits = hits,
                    )
                } else {
                    eng.search(
                        snap.query,
                        SearchOptions(
                            algorithm = snap.algorithm,
                            limit = SEARCH_LIMIT,
                            chapterFilter = chapter.ifEmpty { null },
                        ),
                    )
                }
            }

            _uiState.update { it.copy(lastResponse = response, selectedHitIndex = 0) }
        }
    }

    companion object {
        private const val SEARCH_LIMIT = 40
    }
}
