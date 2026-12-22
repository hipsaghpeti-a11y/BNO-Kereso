package com.bno.search.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bno.search.data.model.BnoRecord
import com.bno.search.data.model.SearchHit
import com.bno.search.data.prefs.PersistedUiState
import com.bno.search.engine.text.TextNormalize
import com.bno.search.ui.components.CodeBadge
import com.bno.search.ui.components.CopyCodeButton
import com.bno.search.ui.components.DetailSidebarCard
import com.bno.search.ui.components.FavoriteStarButton
import com.bno.search.ui.theme.LocalBnoPalette
import java.util.Locale

@Composable
fun ResultsView(
    hits: List<SearchHit>,
    normalizedQuery: String,
    selectedIndex: Int,
    persisted: PersistedUiState,
    copiedKey: String?,
    isWide: Boolean,
    relatedFor: (BnoRecord) -> List<BnoRecord>,
    onSelectHit: (index: Int, openSheet: Boolean) -> Unit,
    onToggleFavorite: (String) -> Unit,
    onCopy: (text: String, displayName: String) -> Unit,
    onOpenRelatedCode: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current

    if (hits.isEmpty()) {
        Box(
            modifier = modifier
                .fillMaxSize()
                .padding(24.dp),
            contentAlignment = Alignment.Center,
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    text = "Nincs találat a megadott keresésre.",
                    color = pal.textPrimary,
                    fontWeight = FontWeight.Bold,
                    fontSize = 15.5.sp,
                    textAlign = TextAlign.Center,
                )
                Spacer(Modifier.height(6.dp))
                Text(
                    text = "Próbálj rövidebb szótövet vagy kapcsold ki a főcsoport-szűrőt.",
                    color = pal.textSecondary,
                    fontSize = 13.sp,
                    textAlign = TextAlign.Center,
                )
            }
        }
        return
    }

    val safeIndex = selectedIndex.coerceIn(0, hits.lastIndex)
    val queryTokens = remember(normalizedQuery) { TextNormalize.tokenize(normalizedQuery) }

    if (isWide) {
        // Széles / Tablet Master-Detail kétoszlopos elrendezés (1:1 WIN Wide mód)
        Row(
            modifier = modifier
                .fillMaxSize()
                .padding(horizontal = 12.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            HitList(
                hits = hits,
                normalizedQuery = normalizedQuery,
                queryTokens = queryTokens,
                selectedIndex = safeIndex,
                persisted = persisted,
                copiedKey = copiedKey,
                isWide = true,
                onSelectHit = { idx -> onSelectHit(idx, false) },
                onToggleFavorite = onToggleFavorite,
                onCopy = onCopy,
                modifier = Modifier
                    .weight(1f)
                    .fillMaxHeight(),
            )

            val selectedHit = hits[safeIndex]
            DetailSidebarCard(
                hit = selectedHit,
                isFavorite = persisted.isFavorite(selectedHit.record.displayCode),
                copiedKey = copiedKey,
                devMode = persisted.devMode,
                relatedCodes = relatedFor(selectedHit.record),
                onToggleFavorite = onToggleFavorite,
                onCopy = onCopy,
                onOpenRelatedCode = onOpenRelatedCode,
                modifier = Modifier
                    .width(340.dp)
                    .fillMaxHeight(),
            )
        }
    } else {
        HitList(
            hits = hits,
            normalizedQuery = normalizedQuery,
            queryTokens = queryTokens,
            selectedIndex = safeIndex,
            persisted = persisted,
            copiedKey = copiedKey,
            isWide = false,
            onSelectHit = { idx -> onSelectHit(idx, true) },
            onToggleFavorite = onToggleFavorite,
            onCopy = onCopy,
            modifier = modifier.fillMaxSize(),
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun HitList(
    hits: List<SearchHit>,
    normalizedQuery: String,
    queryTokens: List<String>,
    selectedIndex: Int,
    persisted: PersistedUiState,
    copiedKey: String?,
    isWide: Boolean,
    onSelectHit: (Int) -> Unit,
    onToggleFavorite: (String) -> Unit,
    onCopy: (text: String, displayName: String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current

    LazyColumn(
        modifier = modifier,
        contentPadding = PaddingValues(
            horizontal = if (isWide) 0.dp else 12.dp,
            vertical = if (isWide) 0.dp else 10.dp,
        ),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        itemsIndexed(
            items = hits,
            key = { idx, hit -> "${hit.record.code}_$idx" },
        ) { idx, hit ->
            val rec = hit.record
            val isSel = isWide && idx == selectedIndex
            val isCopied = copiedKey == rec.displayCode
            val isFav = persisted.isFavorite(rec.displayCode)
            val shape = RoundedCornerShape(10.dp)

            Surface(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(shape)
                    .clickable { onSelectHit(idx) },
                shape = shape,
                color = pal.bgSurface,
                border = BorderStroke(
                    width = if (isSel) 1.8.dp else 1.dp,
                    color = if (isSel) pal.borderFocus else pal.border,
                ),
            ) {
                Column(modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp)) {
                    // Felső sor: Kód badge + Csillag + Másolás gomb
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CodeBadge(code = rec.displayCode, large = true)
                        Spacer(Modifier.weight(1f))
                        FavoriteStarButton(
                            isFavorite = isFav,
                            onClick = { onToggleFavorite(rec.displayCode) },
                            size = 34.dp,
                        )
                        Spacer(Modifier.width(4.dp))
                        CopyCodeButton(
                            copied = isCopied,
                            selected = isSel,
                            onClick = { onCopy(rec.displayCode, rec.officialName) },
                        )
                    }

                    Spacer(Modifier.height(6.dp))

                    // Hivatalos név + Latin név
                    Text(
                        text = rec.officialName,
                        color = pal.textPrimary,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 14.5.sp,
                        lineHeight = 20.sp,
                    )
                    if (rec.latinName.isNotEmpty()) {
                        Spacer(Modifier.height(2.dp))
                        Text(
                            text = rec.latinName,
                            color = pal.textMuted,
                            fontStyle = FontStyle.Italic,
                            fontSize = 12.5.sp,
                        )
                    }

                    // Szinonima pillek (találatra illeszkedők előre rendezve és kiemelve — 1:1 WIN app)
                    if (rec.synonyms.isNotEmpty()) {
                        Spacer(Modifier.height(7.dp))
                        val ordered = remember(rec.synonyms, normalizedQuery) {
                            rec.synonyms
                                .map { s ->
                                    s to TextNormalize.synonymMatchesQuery(s, normalizedQuery, queryTokens)
                                }
                                .sortedBy { !it.second }
                        }
                        val maxPills = 6
                        val extra = (ordered.size - maxPills).coerceAtLeast(0)
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(5.dp),
                            verticalArrangement = Arrangement.spacedBy(5.dp),
                        ) {
                            for ((syn, matched) in ordered.take(maxPills)) {
                                val pillShape = RoundedCornerShape(5.dp)
                                Box(
                                    modifier = Modifier
                                        .clip(pillShape)
                                        .background(if (matched) pal.synBg else pal.pillBg)
                                        .border(
                                            1.dp,
                                            if (matched) pal.synBorder else pal.pillBorder,
                                            pillShape,
                                        )
                                        .padding(horizontal = 7.dp, vertical = 2.dp),
                                ) {
                                    Text(
                                        text = syn,
                                        color = if (matched) pal.synText else pal.pillText,
                                        fontSize = 11.5.sp,
                                        fontWeight = if (matched) FontWeight.Bold else FontWeight.Normal,
                                    )
                                }
                            }
                            if (extra > 0) {
                                Text(
                                    text = "+$extra",
                                    color = pal.textMuted,
                                    fontSize = 11.5.sp,
                                    modifier = Modifier
                                        .align(Alignment.CenterVertically)
                                        .padding(start = 2.dp),
                                )
                            }
                        }
                    }

                    // Fejlesztői mód: algoritmus-pontszámok
                    if (persisted.devMode && hit.reasons.isNotEmpty()) {
                        Spacer(Modifier.height(6.dp))
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                            verticalArrangement = Arrangement.spacedBy(2.dp),
                        ) {
                            for (r in hit.reasons.take(4)) {
                                Text(
                                    text = String.format(
                                        Locale.US,
                                        "[%s +%.1f: %s]",
                                        r.signal,
                                        r.contribution,
                                        r.detail,
                                    ),
                                    color = pal.actionText,
                                    fontSize = 11.sp,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
