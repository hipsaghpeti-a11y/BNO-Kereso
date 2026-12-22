package com.bno.search.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Star
import androidx.compose.material.icons.rounded.StarBorder
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bno.search.data.model.BnoRecord
import com.bno.search.data.prefs.PersistedUiState
import com.bno.search.ui.components.CodeBadge
import com.bno.search.ui.components.FavoriteStarButton
import com.bno.search.ui.components.PillActionButton
import com.bno.search.ui.theme.LocalBnoPalette
import com.bno.search.ui.viewmodel.HomeTab

@Composable
fun HomeView(
    persisted: PersistedUiState,
    homeTab: HomeTab,
    chapters: List<String>,
    copiedKey: String?,
    isWide: Boolean,
    resolveCode: (String) -> BnoRecord?,
    onSelectTab: (HomeTab) -> Unit,
    onCopy: (text: String, displayName: String) -> Unit,
    onOpenDetail: (BnoRecord) -> Unit,
    onToggleFavorite: (String) -> Unit,
    onSelectChapter: (String) -> Unit,
    onRunHistoryQuery: (String) -> Unit,
    onRemoveRecentSearch: (String) -> Unit,
    onClearHistory: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current

    Column(modifier = modifier.fillMaxSize()) {
        // 3 füles kezdőlap: Gyorselérés | BNO Főcsoportok | Előzmények
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 12.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val favLabel = if (isWide) {
                "Gyorselérés (${persisted.favorites.size})"
            } else {
                "Gyors (${persisted.favorites.size})"
            }
            HomeTabButton(
                label = favLabel,
                icon = Icons.Rounded.Star,
                active = homeTab == HomeTab.Favorites,
                onClick = { onSelectTab(HomeTab.Favorites) },
            )

            HomeTabButton(
                label = if (isWide) "BNO Főcsoportok" else "Főcsoportok",
                icon = Icons.Rounded.Folder,
                active = homeTab == HomeTab.Chapters,
                onClick = { onSelectTab(HomeTab.Chapters) },
            )

            val histCount = persisted.historyCount
            val histLabel = if (histCount > 0) "Előzmények ($histCount)" else "Előzmények"
            HomeTabButton(
                label = histLabel,
                icon = Icons.Rounded.History,
                active = homeTab == HomeTab.History,
                onClick = { onSelectTab(HomeTab.History) },
            )
        }

        HorizontalDivider(color = pal.border)

        when (homeTab) {
            HomeTab.Favorites -> FavoritesTabContent(
                favorites = persisted.favorites,
                copiedKey = copiedKey,
                isWide = isWide,
                resolveCode = resolveCode,
                onCopy = onCopy,
                onOpenDetail = onOpenDetail,
                onToggleFavorite = onToggleFavorite,
            )
            HomeTab.Chapters -> ChaptersTabContent(
                chapters = chapters,
                isWide = isWide,
                onSelectChapter = onSelectChapter,
            )
            HomeTab.History -> HistoryTabContent(
                persisted = persisted,
                copiedKey = copiedKey,
                onCopy = onCopy,
                onRunHistoryQuery = onRunHistoryQuery,
                onRemoveRecentSearch = onRemoveRecentSearch,
                onClearHistory = onClearHistory,
            )
        }
    }
}

@Composable
private fun HomeTabButton(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    active: Boolean,
    onClick: () -> Unit,
) {
    val pal = LocalBnoPalette.current
    PillActionButton(
        label = label,
        icon = icon,
        bg = if (active) pal.toggleActiveBg else Color.Transparent,
        border = if (active) pal.toggleActiveBorder else Color.Transparent,
        fg = if (active) pal.toggleActiveFg else pal.textSecondary,
        strong = active,
        height = 34.dp,
        onClick = onClick,
    )
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun FavoritesTabContent(
    favorites: List<String>,
    copiedKey: String?,
    isWide: Boolean,
    resolveCode: (String) -> BnoRecord?,
    onCopy: (text: String, displayName: String) -> Unit,
    onOpenDetail: (BnoRecord) -> Unit,
    onToggleFavorite: (String) -> Unit,
) {
    val pal = LocalBnoPalette.current
    val haptic = LocalHapticFeedback.current

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 12.dp),
    ) {
        Spacer(Modifier.height(10.dp))
        Text(
            text = "KITŰZÖTT GYAKORI DIAGNÓZISOK",
            color = pal.textMuted,
            fontSize = 11.sp,
            fontWeight = FontWeight.Bold,
        )
        Spacer(Modifier.height(8.dp))

        if (favorites.isEmpty()) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(10.dp),
                color = pal.bgSurface,
                border = BorderStroke(1.dp, pal.border),
            ) {
                Row(
                    modifier = Modifier.padding(16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.StarBorder,
                        contentDescription = null,
                        tint = pal.starInactive,
                        modifier = Modifier.size(20.dp),
                    )
                    Text(
                        text = "Még nincs kitűzött kedvenc BNO kód. Keresés után a csillag ikonnal tűzhetsz ki tételeket.",
                        color = pal.textSecondary,
                        fontSize = 13.sp,
                    )
                }
            }
        } else {
            LazyVerticalGrid(
                columns = GridCells.Fixed(if (isWide) 2 else 1),
                verticalArrangement = Arrangement.spacedBy(8.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                contentPadding = PaddingValues(bottom = 16.dp),
                modifier = Modifier.fillMaxSize(),
            ) {
                items(favorites, key = { it }) { rawKey ->
                    val rec = resolveCode(rawKey)
                    val displayCode = rec?.displayCode ?: rawKey
                    val title = rec?.officialName ?: "Ismeretlen BNO kód"
                    val latin = rec?.latinName ?: ""
                    val isCopied = copiedKey == displayCode
                    val shape = RoundedCornerShape(10.dp)

                    Surface(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(shape)
                            .combinedClickable(
                                onClick = {
                                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                    onCopy(displayCode, title)
                                },
                                onLongClick = {
                                    if (rec != null) onOpenDetail(rec)
                                },
                            ),
                        shape = shape,
                        color = pal.bgSurface,
                        border = BorderStroke(
                            1.dp,
                            if (isCopied) pal.success else pal.border,
                        ),
                    ) {
                        Column(modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp)) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                CodeBadge(code = displayCode)
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    text = title,
                                    color = pal.textPrimary,
                                    fontWeight = FontWeight.SemiBold,
                                    fontSize = 13.5.sp,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(1f),
                                )
                                Spacer(Modifier.width(4.dp))
                                Icon(
                                    imageVector = if (isCopied) Icons.Rounded.Check else Icons.Rounded.ContentCopy,
                                    contentDescription = if (isCopied) "Másolva" else "Másolás",
                                    tint = if (isCopied) pal.success else pal.textMuted,
                                    modifier = Modifier.size(16.dp),
                                )
                                FavoriteStarButton(
                                    isFavorite = true,
                                    onClick = { onToggleFavorite(rawKey) },
                                    size = 32.dp,
                                )
                            }
                            if (latin.isNotEmpty()) {
                                Spacer(Modifier.height(3.dp))
                                Text(
                                    text = latin,
                                    color = pal.textMuted,
                                    fontStyle = FontStyle.Italic,
                                    fontSize = 12.sp,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ChaptersTabContent(
    chapters: List<String>,
    isWide: Boolean,
    onSelectChapter: (String) -> Unit,
) {
    val pal = LocalBnoPalette.current
    LazyVerticalGrid(
        columns = GridCells.Fixed(if (isWide) 2 else 1),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        contentPadding = PaddingValues(12.dp),
        modifier = Modifier.fillMaxSize(),
    ) {
        items(chapters, key = { it }) { ch ->
            val shape = RoundedCornerShape(10.dp)
            Surface(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(shape)
                    .clickable { onSelectChapter(ch) },
                shape = shape,
                color = pal.bgSurface,
                border = BorderStroke(1.dp, pal.border),
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Folder,
                        contentDescription = null,
                        tint = pal.actionText,
                        modifier = Modifier.size(18.dp),
                    )
                    Text(
                        text = ch,
                        color = pal.textPrimary,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 13.5.sp,
                    )
                }
            }
        }
    }
}

@Composable
private fun HistoryTabContent(
    persisted: PersistedUiState,
    copiedKey: String?,
    onCopy: (text: String, displayName: String) -> Unit,
    onRunHistoryQuery: (String) -> Unit,
    onRemoveRecentSearch: (String) -> Unit,
    onClearHistory: () -> Unit,
) {
    val pal = LocalBnoPalette.current
    val haptic = LocalHapticFeedback.current
    val hasAny = persisted.recentCopied.isNotEmpty() || persisted.recentSearches.isNotEmpty()

    if (!hasAny) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .padding(16.dp),
            contentAlignment = Alignment.TopCenter,
        ) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(10.dp),
                color = pal.bgSurface,
                border = BorderStroke(1.dp, pal.border),
            ) {
                Column(
                    modifier = Modifier.padding(20.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Icon(
                        imageVector = Icons.Rounded.History,
                        contentDescription = null,
                        tint = pal.textMuted,
                        modifier = Modifier.size(28.dp),
                    )
                    Spacer(Modifier.height(8.dp))
                    Text(
                        text = "Még nincsenek előzmények",
                        color = pal.textPrimary,
                        fontWeight = FontWeight.Bold,
                        fontSize = 14.5.sp,
                    )
                    Spacer(Modifier.height(4.dp))
                    Text(
                        text = "A legutóbb másolt BNO kódok és a korábbi kereséseid automatikusan itt jelennek meg.",
                        color = pal.textSecondary,
                        fontSize = 12.5.sp,
                        textAlign = TextAlign.Center,
                    )
                }
            }
        }
        return
    }

    LazyColumn(
        contentPadding = PaddingValues(12.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
        modifier = Modifier.fillMaxSize(),
    ) {
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(
                    text = "ELŐZMÉNYEK",
                    color = pal.textMuted,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                )
                PillActionButton(
                    label = "Előzmények törlése",
                    icon = Icons.Rounded.DeleteOutline,
                    bg = Color.Transparent,
                    border = pal.border,
                    fg = pal.dangerText,
                    height = 30.dp,
                    onClick = onClearHistory,
                )
            }
        }

        if (persisted.recentCopied.isNotEmpty()) {
            item {
                Spacer(Modifier.height(4.dp))
                Text(
                    text = "LEGUTÓBB MÁSOLT KÓDOK",
                    color = pal.textSecondary,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
            items(persisted.recentCopied, key = { "copied_${it.code}" }) { item ->
                val isCopied = copiedKey == item.code
                val shape = RoundedCornerShape(10.dp)
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(shape)
                        .clickable {
                            haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                            onCopy(item.code, item.name)
                        },
                    shape = shape,
                    color = pal.bgSurface,
                    border = BorderStroke(1.dp, if (isCopied) pal.success else pal.border),
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 9.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CodeBadge(code = item.code)
                        Spacer(Modifier.width(8.dp))
                        Text(
                            text = item.name,
                            color = pal.textPrimary,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 13.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        Spacer(Modifier.width(8.dp))
                        Icon(
                            imageVector = if (isCopied) Icons.Rounded.Check else Icons.Rounded.ContentCopy,
                            contentDescription = null,
                            tint = if (isCopied) pal.success else pal.actionText,
                            modifier = Modifier.size(15.dp),
                        )
                        Spacer(Modifier.width(4.dp))
                        Text(
                            text = if (isCopied) "Másolva" else "Másolás",
                            color = if (isCopied) pal.success else pal.actionText,
                            fontWeight = if (isCopied) FontWeight.Bold else FontWeight.Medium,
                            fontSize = 12.sp,
                        )
                    }
                }
            }
        }

        if (persisted.recentSearches.isNotEmpty()) {
            item {
                Spacer(Modifier.height(8.dp))
                Text(
                    text = "KERESÉSI ELŐZMÉNYEK",
                    color = pal.textSecondary,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
            items(persisted.recentSearches, key = { "search_$it" }) { q ->
                val shape = RoundedCornerShape(9.dp)
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(shape)
                        .clickable { onRunHistoryQuery(q) },
                    shape = shape,
                    color = pal.bgSurface,
                    border = BorderStroke(1.dp, pal.border),
                ) {
                    Row(
                        modifier = Modifier.padding(start = 12.dp, end = 6.dp, top = 6.dp, bottom = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Search,
                            contentDescription = null,
                            tint = pal.textMuted,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(Modifier.width(8.dp))
                        Text(
                            text = q,
                            color = pal.textPrimary,
                            fontSize = 13.5.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        Box(
                            modifier = Modifier
                                .size(32.dp)
                                .clip(RoundedCornerShape(6.dp))
                                .clickable { onRemoveRecentSearch(q) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Close,
                                contentDescription = "Eltávolítás az előzményekből",
                                tint = pal.textMuted,
                                modifier = Modifier.size(15.dp),
                            )
                        }
                    }
                }
            }
        }
    }
}
