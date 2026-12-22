package com.bno.search.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bno.search.data.model.SearchResponse
import com.bno.search.ui.theme.LocalBnoPalette
import com.bno.search.ui.viewmodel.EngineState
import java.util.Locale

@Composable
fun StatusBar(
    engineState: EngineState,
    lastResponse: SearchResponse?,
    queryEmpty: Boolean,
    devMode: Boolean,
    isWide: Boolean,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current
    val readyCount = (engineState as? EngineState.Ready)?.recordCount

    androidx.compose.foundation.layout.Column(
        modifier = modifier
            .fillMaxWidth()
            .background(pal.bgSurface),
    ) {
        HorizontalDivider(color = pal.border)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (lastResponse != null && (!queryEmpty || lastResponse.hits.isNotEmpty())) {
                val msg = if (devMode) {
                    val ms = lastResponse.elapsedUs.toDouble() / 1000.0
                    if (isWide) {
                        String.format(
                            Locale.US,
                            "%d találat • %d µs (%.2f ms) • %d értékelt jelölt",
                            lastResponse.hits.size,
                            lastResponse.elapsedUs,
                            ms,
                            lastResponse.candidatesEvaluated,
                        )
                    } else {
                        String.format(
                            Locale.US,
                            "%d találat • %.2f ms • %d jelölt",
                            lastResponse.hits.size,
                            ms,
                            lastResponse.candidatesEvaluated,
                        )
                    }
                } else {
                    "${lastResponse.hits.size} találat"
                }
                Text(
                    text = msg,
                    color = pal.actionText,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 12.sp,
                )
            } else if (readyCount != null) {
                val formatted = String.format(Locale.US, "%,d", readyCount).replace(',', ' ')
                val msg = if (isWide) {
                    "$formatted hivatalos BNO-10 diagnózis • Készen áll az azonnali keresésre"
                } else {
                    "$formatted BNO • Kész"
                }
                Text(
                    text = msg,
                    color = pal.textMuted,
                    fontSize = 12.sp,
                )
            } else if (engineState is EngineState.Error) {
                Text(
                    text = "Betöltési hiba",
                    color = pal.dangerText,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 12.sp,
                )
            } else {
                Text(
                    text = "Indexek betöltése…",
                    color = pal.textMuted,
                    fontSize = 12.sp,
                )
            }
        }
    }
}
