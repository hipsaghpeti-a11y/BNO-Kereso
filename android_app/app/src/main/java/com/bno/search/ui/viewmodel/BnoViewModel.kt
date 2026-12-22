package com.bno.search.ui.viewmodel

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.bno.search.data.model.BnoRecord
import com.bno.search.data.repository.BnoRepository
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

class BnoViewModel(private val repository: BnoRepository) : ViewModel() {

    private val _searchQuery = MutableStateFlow("")
    val searchQuery: StateFlow<String> = _searchQuery.asStateFlow()

    private val _searchResults = MutableStateFlow<List<BnoRecord>>(emptyList())
    val searchResults: StateFlow<List<BnoRecord>> = _searchResults.asStateFlow()

    private val _isSearching = MutableStateFlow(false)
    val isSearching: StateFlow<Boolean> = _isSearching.asStateFlow()

    private val _selectedRecord = MutableStateFlow<BnoRecord?>(null)
    val selectedRecord: StateFlow<BnoRecord?> = _selectedRecord.asStateFlow()

    private val _chapters = MutableStateFlow<List<String>>(emptyList())
    val chapters: StateFlow<List<String>> = _chapters.asStateFlow()

    val favorites = repository.favorites
    val recentSearches = repository.recentSearches

    private var searchJob: Job? = null

    init {
        viewModelScope.launch {
            repository.searchEngine.initialize()
            _chapters.value = repository.searchEngine.getChapters()
        }
    }

    fun onQueryChange(newQuery: String) {
        _searchQuery.value = newQuery
        searchJob?.cancel()
        
        if (newQuery.trim().isEmpty()) {
            _searchResults.value = emptyList()
            _isSearching.value = false
            return
        }

        searchJob = viewModelScope.launch {
            _isSearching.value = true
            delay(100) // Gyors 100ms debounce
            val results = repository.searchEngine.search(newQuery)
            _searchResults.value = results
            _isSearching.value = false
            
            if (results.isNotEmpty()) {
                repository.addRecentSearch(newQuery)
            }
        }
    }

    fun clearQuery() {
        _searchQuery.value = ""
        _searchResults.value = emptyList()
        _isSearching.value = false
    }

    fun selectRecord(record: BnoRecord?) {
        _selectedRecord.value = record
    }

    fun toggleFavorite(code: String) {
        repository.toggleFavorite(code)
    }

    fun isFavorite(code: String): Boolean {
        return repository.isFavorite(code)
    }

    fun clearRecentSearches() {
        repository.clearRecentSearches()
    }
}
