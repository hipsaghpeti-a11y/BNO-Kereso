package com.bno.search

import androidx.compose.ui.graphics.Color
import com.bno.search.ui.theme.ThemePalette
import com.bno.search.ui.theme.ThemePreset
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow

/**
 * 1:1 port a bno_search/src/gui/theme.rs WCAG AA kontraszt-tesztjéről mind a 8 palettára.
 */
class ThemeContrastTest {
    private fun lin(v: Double): Double =
        if (v <= 0.04045) v / 12.92 else ((v + 0.055) / 1.055).pow(2.4)

    private fun relativeLuminance(c: Color): Double =
        0.2126 * lin(c.red.toDouble()) + 0.7152 * lin(c.green.toDouble()) + 0.0722 * lin(c.blue.toDouble())

    private fun contrastRatio(fg: Color, bg: Color): Double {
        val l1 = relativeLuminance(fg)
        val l2 = relativeLuminance(bg)
        return (max(l1, l2) + 0.05) / (min(l1, l2) + 0.05)
    }

    @Test
    fun allThemePalettesMeetWcagAA() {
        for (preset in ThemePreset.ALL) {
            for (dark in listOf(false, true)) {
                val p = ThemePalette.forPreset(preset, dark)
                val label = "$preset (${if (dark) "dark" else "light"})"
                val checks = listOf(
                    Triple("textPrimary/bgSurface", p.textPrimary, p.bgSurface),
                    Triple("textPrimary/bgMain", p.textPrimary, p.bgMain),
                    Triple("textSecondary/bgSurface", p.textSecondary, p.bgSurface),
                    Triple("textMuted/bgSurface", p.textMuted, p.bgSurface),
                    Triple("badgeText/badgeBg", p.badgeText, p.badgeBg),
                    Triple("ctaWhite/actionPrimary", Color.White, p.actionPrimary),
                    Triple("ctaWhite/actionPrimaryHover", Color.White, p.actionPrimaryHover),
                    Triple("actionText/bgSurface", p.actionText, p.bgSurface),
                    Triple("synText/synBg", p.synText, p.synBg),
                    Triple("pillText/pillBg", p.pillText, p.pillBg),
                    Triple("success/bgSurface", p.success, p.bgSurface),
                )
                for ((pair, fg, bg) in checks) {
                    val cr = contrastRatio(fg, bg)
                    assertTrue(
                        "WCAG AA fail in $label for $pair: ${"%.2f".format(cr)}:1 (< 4.5:1)",
                        cr >= 4.5,
                    )
                }
            }
        }
    }
}
