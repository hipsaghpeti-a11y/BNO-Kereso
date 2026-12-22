package com.bno.search.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.Description
import androidx.compose.material.icons.rounded.Terminal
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
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bno.search.data.model.BnoRecord
import com.bno.search.data.model.SearchHit
import com.bno.search.ui.theme.LocalBnoPalette
import java.util.Locale

/**
 * Részletező nézet (1:1 bno_search/src/gui/views.rs render_detail_sidebar):
 * telefonon ModalBottomSheet-ben, tableten/fekvő nézetben jobb oldali rögzített panelként.
 */
@Composable
fun DetailPanelContent(
    hit: SearchHit,
    isFavorite: Boolean,
    copiedKey: String?,
    devMode: Boolean,
    relatedCodes: List<BnoRecord>,
    onToggleFavorite: (String) -> Unit,
    onCopy: (text: String, displayName: String) -> Unit,
    onOpenRelatedCode: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current
    val haptic = LocalHapticFeedback.current
    val rec = hit.record
    val isCopied = copiedKey == rec.displayCode
    val codeAndName = "${rec.displayCode} - ${rec.officialName}"
    val isBothCopied = copiedKey == codeAndName

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 12.dp),
    ) {
        // Fejléc sor: nagy BNO kód + NEAK kód + Kedvenc csillag
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            CodeBadge(code = rec.displayCode, large = true)
            Spacer(Modifier.weight(1f))
            Text(
                text = "NEAK: ${rec.code}",
                fontFamily = FontFamily.Monospace,
                fontSize = 12.sp,
                color = pal.textMuted,
            )
            Spacer(Modifier.width(4.dp))
            FavoriteStarButton(
                isFavorite = isFavorite,
                onClick = { onToggleFavorite(rec.displayCode) },
            )
        }

        Spacer(Modifier.height(10.dp))

        Text(
            text = rec.officialName,
            color = pal.textPrimary,
            fontWeight = FontWeight.Bold,
            fontSize = 16.sp,
            lineHeight = 22.sp,
        )

        if (rec.latinName.isNotEmpty()) {
            Spacer(Modifier.height(4.dp))
            Text(
                text = rec.latinName,
                color = pal.textMuted,
                fontStyle = FontStyle.Italic,
                fontSize = 13.5.sp,
            )
        }

        Spacer(Modifier.height(14.dp))

        // Két fő CTA gomb: "Kód másolása" + "Kód + Név"
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            PillActionButton(
                label = if (isCopied) "Másolva" else "Kód másolása",
                icon = if (isCopied) Icons.Rounded.Check else Icons.Rounded.ContentCopy,
                bg = if (isCopied) pal.success else pal.actionPrimary,
                border = Color.Transparent,
                fg = Color.White,
                strong = true,
                height = 40.dp,
                modifier = Modifier.weight(1f),
                onClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                    onCopy(rec.displayCode, rec.officialName)
                },
            )

            PillActionButton(
                label = if (isBothCopied) "Másolva" else "Kód + Név",
                icon = if (isBothCopied) Icons.Rounded.Check else Icons.Rounded.Description,
                bg = if (isBothCopied) pal.success else pal.btnSecBg,
                border = if (isBothCopied) Color.Transparent else pal.border,
                fg = if (isBothCopied) Color.White else pal.textPrimary,
                strong = true,
                height = 40.dp,
                modifier = Modifier.weight(1f),
                onClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                    onCopy(codeAndName, rec.officialName)
                },
            )
        }

        Spacer(Modifier.height(14.dp))
        HorizontalDivider(color = pal.border)
        Spacer(Modifier.height(10.dp))

        if (rec.desc3.isNotEmpty()) {
            Text(
                text = "3-JEGYŰ CSOPORT (${rec.code3})",
                color = pal.textMuted,
                fontSize = 11.sp,
                fontWeight = FontWeight.Bold,
            )
            Spacer(Modifier.height(2.dp))
            Text(
                text = rec.desc3,
                color = pal.textPrimary,
                fontSize = 13.5.sp,
            )
            Spacer(Modifier.height(10.dp))
        }

        if (rec.chapter.isNotEmpty() || rec.block.isNotEmpty()) {
            Text(
                text = "BNO BLOKK ÉS FŐCSOPORT",
                color = pal.textMuted,
                fontSize = 11.sp,
                fontWeight = FontWeight.Bold,
            )
            if (rec.block.isNotEmpty()) {
                Spacer(Modifier.height(2.dp))
                Text(
                    text = rec.block,
                    color = pal.textPrimary,
                    fontSize = 13.5.sp,
                )
            }
            if (rec.chapter.isNotEmpty()) {
                Spacer(Modifier.height(2.dp))
                Text(
                    text = rec.chapter,
                    color = pal.textSecondary,
                    fontSize = 12.5.sp,
                )
            }
        }

        // Kapcsolódó kódok ugyanabból a 3-jegyű csoportból
        if (relatedCodes.isNotEmpty()) {
            Spacer(Modifier.height(12.dp))
            HorizontalDivider(color = pal.border)
            Spacer(Modifier.height(10.dp))
            Text(
                text = "KAPCSOLÓDÓ KÓDOK (${rec.code3})",
                color = pal.textMuted,
                fontSize = 11.sp,
                fontWeight = FontWeight.Bold,
            )
            Spacer(Modifier.height(6.dp))
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                for (rel in relatedCodes) {
                    val relCopied = copiedKey == rel.displayCode
                    val rowShape = RoundedCornerShape(8.dp)
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(rowShape)
                            .background(pal.bgSubtle)
                            .border(
                                1.dp,
                                if (relCopied) pal.success else pal.border,
                                rowShape,
                            )
                            .clickable { onOpenRelatedCode(rel.displayCode) }
                            .padding(horizontal = 10.dp, vertical = 7.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = rel.displayCode,
                            fontFamily = FontFamily.Monospace,
                            fontWeight = FontWeight.Bold,
                            fontSize = 12.5.sp,
                            color = pal.badgeText,
                        )
                        Spacer(Modifier.width(8.dp))
                        Text(
                            text = rel.officialName,
                            color = pal.textPrimary,
                            fontSize = 12.5.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        Spacer(Modifier.width(6.dp))
                        Box(
                            modifier = Modifier
                                .size(30.dp)
                                .clip(RoundedCornerShape(6.dp))
                                .clickable {
                                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                    onCopy(rel.displayCode, rel.officialName)
                                },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = if (relCopied) Icons.Rounded.Check else Icons.Rounded.ContentCopy,
                                contentDescription = "Kód másolása",
                                tint = if (relCopied) pal.success else pal.textMuted,
                                modifier = Modifier.size(16.dp),
                            )
                        }
                    }
                }
            }
        }

        // Fejlesztői mód: relevancia pontszámok
        if (devMode && hit.reasons.isNotEmpty()) {
            Spacer(Modifier.height(12.dp))
            HorizontalDivider(color = pal.border)
            Spacer(Modifier.height(10.dp))
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                Icon(
                    imageVector = Icons.Rounded.Terminal,
                    contentDescription = null,
                    tint = pal.textMuted,
                    modifier = Modifier.size(14.dp),
                )
                Text(
                    text = String.format(Locale.US, "RELEVANCIA (%.1f pt)", hit.score),
                    color = pal.textMuted,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
            Spacer(Modifier.height(4.dp))
            for (r in hit.reasons.take(4)) {
                Text(
                    text = String.format(Locale.US, "• %s (+%.1f): %s", r.signal, r.contribution, r.detail),
                    color = pal.actionText,
                    fontSize = 12.sp,
                )
            }
        }

        Spacer(Modifier.height(16.dp))
    }
}

@Composable
fun DetailSidebarCard(
    hit: SearchHit,
    isFavorite: Boolean,
    copiedKey: String?,
    devMode: Boolean,
    relatedCodes: List<BnoRecord>,
    onToggleFavorite: (String) -> Unit,
    onCopy: (text: String, displayName: String) -> Unit,
    onOpenRelatedCode: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(12.dp),
        color = pal.bgSurface,
        border = BorderStroke(1.dp, pal.border),
    ) {
        DetailPanelContent(
            hit = hit,
            isFavorite = isFavorite,
            copiedKey = copiedKey,
            devMode = devMode,
            relatedCodes = relatedCodes,
            onToggleFavorite = onToggleFavorite,
            onCopy = onCopy,
            onOpenRelatedCode = onOpenRelatedCode,
        )
    }
}
