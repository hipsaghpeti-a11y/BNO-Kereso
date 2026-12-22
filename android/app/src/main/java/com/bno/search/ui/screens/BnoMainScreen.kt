package com.bno.search.ui.screens

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bno.search.ui.components.DetailPanelContent
import com.bno.search.ui.components.SearchBarSection
import com.bno.search.ui.components.StatusBar
import com.bno.search.ui.components.TopToolbar
import com.bno.search.ui.theme.BnoAppTheme
import com.bno.search.ui.theme.LocalBnoPalette
import com.bno.search.ui.theme.ThemePalette
import com.bno.search.ui.viewmodel.BnoViewModel
import com.bno.search.ui.viewmodel.EngineState

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun BnoMainScreen(viewModel: BnoViewModel) {
    val state by viewModel.uiState.collectAsState()
    val palette = ThemePalette.forPreset(state.persisted.themePreset, state.persisted.darkMode)

    // Vissza gomb: bezárja a szűrőket vagy törli az aktív keresést/fejezetszűrőt kilépés előtt
    BackHandler(enabled = state.filtersOpen || !state.isHome) {
        when {
            state.filtersOpen -> viewModel.toggleFiltersOpen()
            !state.isHome -> viewModel.clearSearch()
        }
    }

    BnoAppTheme(palette = palette) {
        val pal = LocalBnoPalette.current

        BoxWithConstraints(
            modifier = Modifier
                .fillMaxSize()
                .background(pal.bgSurface)
                .systemBarsPadding()
                .imePadding(),
        ) {
            val isWide = maxWidth >= 840.dp
            val chapters = (state.engineState as? EngineState.Ready)?.chapters ?: emptyList()

            Column(modifier = Modifier.fillMaxSize()) {
                // Felső fejléc + keresősáv
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(pal.bgSurface)
                        .padding(horizontal = 12.dp, vertical = 10.dp),
                ) {
                    TopToolbar(
                        activePreset = state.persisted.themePreset,
                        darkMode = state.persisted.darkMode,
                        onSelectPreset = viewModel::selectThemePreset,
                        onToggleDarkMode = viewModel::toggleDarkMode,
                    )
                    Spacer(Modifier.height(10.dp))
                    SearchBarSection(
                        query = state.query,
                        filtersOpen = state.filtersOpen,
                        hasActiveFilter = state.hasActiveFilter,
                        algorithm = state.algorithm,
                        selectedChapter = state.selectedChapter,
                        devMode = state.persisted.devMode,
                        chapters = chapters,
                        corrections = state.lastResponse?.corrections ?: emptyList(),
                        isWide = isWide,
                        onQueryChange = viewModel::onQueryChange,
                        onClearSearch = viewModel::clearSearch,
                        onToggleFilters = viewModel::toggleFiltersOpen,
                        onSelectChapter = viewModel::selectChapter,
                        onSelectAlgorithm = viewModel::selectAlgorithm,
                        onToggleDevMode = viewModel::toggleDevMode,
                    )
                }
                HorizontalDivider(color = pal.border)

                // Központi munkaterület (bgMain háttér kártyákkal)
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxWidth()
                        .background(pal.bgMain),
                ) {
                    when (val eng = state.engineState) {
                        EngineState.Loading -> {
                            Column(
                                modifier = Modifier
                                    .align(Alignment.Center)
                                    .padding(24.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
                            ) {
                                CircularProgressIndicator(color = pal.actionPrimary)
                                Spacer(Modifier.height(12.dp))
                                Text(
                                    text = "BNO-10 indexek építése (11 680 diagnózis)…",
                                    color = pal.textPrimary,
                                    fontWeight = FontWeight.SemiBold,
                                    fontSize = 14.sp,
                                    textAlign = TextAlign.Center,
                                )
                            }
                        }

                        is EngineState.Error -> {
                            Text(
                                text = "Betöltési hiba: ${eng.message}",
                                color = pal.dangerText,
                                fontWeight = FontWeight.SemiBold,
                                modifier = Modifier
                                    .align(Alignment.Center)
                                    .padding(24.dp),
                            )
                        }

                        is EngineState.Ready -> {
                            if (state.isHome) {
                                HomeView(
                                    persisted = state.persisted,
                                    homeTab = state.homeTab,
                                    chapters = eng.chapters,
                                    copiedKey = state.copiedKey,
                                    isWide = isWide,
                                    resolveCode = viewModel::findByDisplayCode,
                                    onSelectTab = viewModel::selectHomeTab,
                                    onCopy = viewModel::copyToClipboard,
                                    onOpenDetail = viewModel::openDetailForRecord,
                                    onToggleFavorite = viewModel::toggleFavorite,
                                    onSelectChapter = viewModel::selectChapter,
                                    onRunHistoryQuery = viewModel::runHistoryQuery,
                                    onRemoveRecentSearch = viewModel::removeRecentSearch,
                                    onClearHistory = viewModel::clearHistory,
                                )
                            } else {
                                val resp = state.lastResponse
                                if (resp != null) {
                                    ResultsView(
                                        hits = resp.hits,
                                        normalizedQuery = resp.normalizedQuery,
                                        selectedIndex = state.selectedHitIndex,
                                        persisted = state.persisted,
                                        copiedKey = state.copiedKey,
                                        isWide = isWide,
                                        relatedFor = { rec ->
                                            viewModel.relatedInGroup(rec.code3, rec.displayCode, 6)
                                        },
                                        onSelectHit = viewModel::selectHit,
                                        onToggleFavorite = viewModel::toggleFavorite,
                                        onCopy = viewModel::copyToClipboard,
                                        onOpenRelatedCode = viewModel::openRelatedCode,
                                    )
                                }
                            }
                        }
                    }
                }

                // Alsó státuszsáv
                StatusBar(
                    engineState = state.engineState,
                    lastResponse = state.lastResponse,
                    queryEmpty = state.query.trim().isEmpty(),
                    devMode = state.persisted.devMode,
                    isWide = isWide,
                )
            }

            // Részletező ModalBottomSheet álló / keskeny kijelzőn
            val sheetHit = state.detailSheetHit
            if (sheetHit != null && !isWide) {
                val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
                ModalBottomSheet(
                    onDismissRequest = viewModel::dismissDetailSheet,
                    sheetState = sheetState,
                    containerColor = pal.bgSurface,
                    contentColor = pal.textPrimary,
                ) {
                    DetailPanelContent(
                        hit = sheetHit,
                        isFavorite = state.persisted.isFavorite(sheetHit.record.displayCode),
                        copiedKey = state.copiedKey,
                        devMode = state.persisted.devMode,
                        relatedCodes = viewModel.relatedInGroup(
                            sheetHit.record.code3,
                            sheetHit.record.displayCode,
                            6,
                        ),
                        onToggleFavorite = viewModel::toggleFavorite,
                        onCopy = viewModel::copyToClipboard,
                        onOpenRelatedCode = viewModel::openRelatedCode,
                    )
                }
            }
        }
    }
}
