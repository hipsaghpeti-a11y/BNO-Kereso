package com.bno.search.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowForward
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CheckboxDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bno.search.data.model.AlgorithmKind
import com.bno.search.ui.theme.LocalBnoPalette

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SearchBarSection(
    query: String,
    filtersOpen: Boolean,
    hasActiveFilter: Boolean,
    algorithm: AlgorithmKind,
    selectedChapter: String,
    devMode: Boolean,
    chapters: List<String>,
    corrections: List<Pair<String, String>>,
    isWide: Boolean,
    onQueryChange: (String) -> Unit,
    onClearSearch: () -> Unit,
    onToggleFilters: () -> Unit,
    onSelectChapter: (String) -> Unit,
    onSelectAlgorithm: (AlgorithmKind) -> Unit,
    onToggleDevMode: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current
    val focusManager = LocalFocusManager.current
    var isFocused by remember { mutableStateOf(false) }

    Column(modifier = modifier.fillMaxWidth()) {
        // Keresőmező + Szűrők gomb
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val boxShape = RoundedCornerShape(8.dp)
            Row(
                modifier = Modifier
                    .weight(1f)
                    .height(42.dp)
                    .clip(boxShape)
                    .background(pal.bgSubtle)
                    .border(
                        width = if (isFocused) 1.5.dp else 1.dp,
                        color = if (isFocused) pal.borderFocus else pal.border,
                        shape = boxShape,
                    )
                    .padding(horizontal = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    imageVector = Icons.Rounded.Search,
                    contentDescription = "Keresés",
                    tint = if (isFocused) pal.actionText else pal.textMuted,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(Modifier.width(8.dp))
                Box(
                    modifier = Modifier.weight(1f),
                    contentAlignment = Alignment.CenterStart,
                ) {
                    if (query.isEmpty()) {
                        Text(
                            text = if (isWide) {
                                "Keresés BNO kódra, diagnózisra, tünetre vagy latin névre…"
                            } else {
                                "BNO kód vagy diagnózis…"
                            },
                            color = pal.textMuted,
                            fontSize = 14.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    BasicTextField(
                        value = query,
                        onValueChange = onQueryChange,
                        singleLine = true,
                        textStyle = TextStyle(
                            color = pal.textPrimary,
                            fontSize = 14.5.sp,
                        ),
                        cursorBrush = SolidColor(pal.borderFocus),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                        keyboardActions = KeyboardActions(
                            onSearch = { focusManager.clearFocus() },
                        ),
                        modifier = Modifier
                            .fillMaxWidth()
                            .onFocusChanged { isFocused = it.isFocused },
                    )
                }
                if (query.isNotEmpty()) {
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(RoundedCornerShape(6.dp))
                            .clickable(onClick = onClearSearch),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "Keresés törlése",
                            tint = pal.textMuted,
                            modifier = Modifier.size(16.dp),
                        )
                    }
                }
            }

            val filterActive = filtersOpen || hasActiveFilter
            PillActionButton(
                label = if (isWide) "Szűrők" else "",
                icon = Icons.Rounded.Tune,
                bg = if (filterActive) pal.toggleActiveBg else pal.btnSecBg,
                border = if (filterActive) pal.toggleActiveBorder else pal.border,
                fg = if (filterActive) pal.toggleActiveFg else pal.textSecondary,
                strong = filterActive,
                height = 42.dp,
                onClick = onToggleFilters,
            )
        }

        // Lenyitható Szűrők panel (1:1 WIN app)
        AnimatedVisibility(visible = filtersOpen) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                // BNO főcsoport választó
                FilterDropdownField(
                    label = "BNO főcsoport",
                    selectedText = selectedChapter.ifEmpty { "Minden BNO főcsoport" },
                    items = listOf("" to "Minden BNO főcsoport") + chapters.map { it to it },
                    onSelect = onSelectChapter,
                )

                // Keresési algoritmus választó (mind a 12 algoritmus!)
                FilterDropdownField(
                    label = "Keresési mód",
                    selectedText = algorithm.displayName,
                    items = AlgorithmKind.ALL.map { it to it.displayName },
                    onSelect = onSelectAlgorithm,
                )

                // Fejlesztői mód kapcsoló
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(8.dp))
                        .clickable(onClick = onToggleDevMode)
                        .padding(vertical = 2.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Checkbox(
                        checked = devMode,
                        onCheckedChange = { onToggleDevMode() },
                        colors = CheckboxDefaults.colors(
                            checkedColor = pal.actionPrimary,
                            uncheckedColor = pal.textMuted,
                            checkmarkColor = pal.toggleActiveFg,
                        ),
                    )
                    Text(
                        text = "Fejlesztői mód (relevancia és időmérés)",
                        color = pal.textPrimary,
                        fontSize = 13.sp,
                    )
                }
            }
        }

        // Automatikus elírásjavítás sárga sáv
        if (corrections.isNotEmpty()) {
            Spacer(Modifier.height(6.dp))
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(6.dp))
                    .background(pal.warnBg)
                    .padding(horizontal = 10.dp, vertical = 5.dp),
            ) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                    verticalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.AutoAwesome,
                        contentDescription = null,
                        tint = pal.warnText,
                        modifier = Modifier
                            .size(14.dp)
                            .align(Alignment.CenterVertically),
                    )
                    Text(
                        text = "Automatikus elírásjavítás:",
                        color = pal.warnText,
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Bold,
                    )
                    corrections.forEachIndexed { idx, (from, to) ->
                        if (idx > 0) {
                            Text(",", color = pal.warnText, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                        }
                        Text(from, color = pal.warnText, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.ArrowForward,
                            contentDescription = "->",
                            tint = pal.warnText,
                            modifier = Modifier
                                .size(13.dp)
                                .align(Alignment.CenterVertically),
                        )
                        Text(to, color = pal.warnText, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                    }
                }
            }
        }

        // Aktív fejezetszűrő sáv
        if (selectedChapter.isNotEmpty()) {
            Spacer(Modifier.height(6.dp))
            val chipShape = RoundedCornerShape(6.dp)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(chipShape)
                    .background(pal.badgeBg)
                    .border(1.dp, pal.badgeBorder, chipShape)
                    .padding(horizontal = 10.dp, vertical = 5.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    imageVector = Icons.Rounded.Folder,
                    contentDescription = null,
                    tint = pal.badgeText,
                    modifier = Modifier.size(15.dp),
                )
                Spacer(Modifier.width(6.dp))
                Text(
                    text = "Szűrve: $selectedChapter",
                    color = pal.badgeText,
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                Box(
                    modifier = Modifier
                        .size(24.dp)
                        .clip(RoundedCornerShape(4.dp))
                        .clickable { onSelectChapter("") },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Close,
                        contentDescription = "Főcsoport-szűrő törlése",
                        tint = pal.badgeText,
                        modifier = Modifier.size(14.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun <T> FilterDropdownField(
    label: String,
    selectedText: String,
    items: List<Pair<T, String>>,
    onSelect: (T) -> Unit,
) {
    val pal = LocalBnoPalette.current
    var expanded by remember { mutableStateOf(false) }
    val shape = RoundedCornerShape(8.dp)

    Box(modifier = Modifier.fillMaxWidth()) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .clip(shape)
                .clickable { expanded = true },
            shape = shape,
            color = pal.bgSubtle,
            border = BorderStroke(1.dp, if (expanded) pal.borderFocus else pal.border),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 10.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = label,
                        color = pal.textMuted,
                        fontSize = 10.5.sp,
                        fontWeight = FontWeight.SemiBold,
                    )
                    Text(
                        text = selectedText,
                        color = pal.textPrimary,
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Medium,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Icon(
                    imageVector = Icons.Rounded.KeyboardArrowDown,
                    contentDescription = null,
                    tint = pal.textMuted,
                    modifier = Modifier.size(20.dp),
                )
            }
        }

        DropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
            modifier = Modifier
                .fillMaxWidth(0.92f)
                .background(pal.bgSurface),
        ) {
            for ((value, display) in items) {
                DropdownMenuItem(
                    text = {
                        Text(
                            text = display,
                            color = pal.textPrimary,
                            fontSize = 13.sp,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    },
                    onClick = {
                        onSelect(value)
                        expanded = false
                    },
                )
            }
        }
    }
}
