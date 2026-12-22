package com.bno.search.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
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
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.LightMode
import androidx.compose.material3.DropdownMenu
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bno.search.R
import com.bno.search.ui.theme.LocalBnoPalette
import com.bno.search.ui.theme.ThemePalette
import com.bno.search.ui.theme.ThemePreset

@Composable
fun TopToolbar(
    activePreset: ThemePreset,
    darkMode: Boolean,
    onSelectPreset: (ThemePreset) -> Unit,
    onToggleDarkMode: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current
    var themeMenuExpanded by remember { mutableStateOf(false) }

    Row(
        modifier = modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        // Bal oldal: logo.png + BNO-10 Kereső cím
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Image(
                painter = painterResource(id = R.drawable.ic_app_logo),
                contentDescription = "BNO-10 Kereső logó",
                modifier = Modifier
                    .size(28.dp)
                    .clip(RoundedCornerShape(6.dp)),
            )
            Text(
                text = "BNO-10 Kereső",
                color = pal.textPrimary,
                fontWeight = FontWeight.Bold,
                fontSize = 16.sp,
            )
        }

        // Jobb oldal: Színtéma választó + Világos/Sötét mód váltó
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Box {
                val btnShape = RoundedCornerShape(8.dp)
                Surface(
                    modifier = Modifier
                        .height(34.dp)
                        .clip(btnShape)
                        .clickable { themeMenuExpanded = true },
                    shape = btnShape,
                    color = if (themeMenuExpanded) pal.btnSecHover else pal.btnSecBg,
                    border = BorderStroke(
                        1.dp,
                        if (themeMenuExpanded) pal.borderFocus else pal.border,
                    ),
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(11.dp)
                                .clip(CircleShape)
                                .background(activePreset.swatchColor(darkMode))
                                .border(1.dp, Color.White.copy(alpha = 0.4f), CircleShape),
                        )
                        Text(
                            text = activePreset.displayName,
                            color = pal.textPrimary,
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                    }
                }

                DropdownMenu(
                    expanded = themeMenuExpanded,
                    onDismissRequest = { themeMenuExpanded = false },
                    modifier = Modifier
                        .width(248.dp)
                        .background(pal.bgSurface),
                ) {
                    Text(
                        text = if (darkMode) "SZÍNTÉMA (SÖTÉT MÓD)" else "SZÍNTÉMA (VILÁGOS MÓD)",
                        color = pal.textMuted,
                        fontSize = 11.sp,
                        fontWeight = FontWeight.Bold,
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                    )
                    for (preset in ThemePreset.ALL) {
                        val isSelected = preset == activePreset
                        val previewPal = ThemePalette.forPreset(preset, darkMode)
                        val rowShape = RoundedCornerShape(8.dp)
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 6.dp, vertical = 2.dp)
                                .clip(rowShape)
                                .background(if (isSelected) pal.badgeBg else Color.Transparent)
                                .then(
                                    if (isSelected) Modifier.border(1.dp, pal.badgeBorder, rowShape)
                                    else Modifier
                                )
                                .clickable {
                                    onSelectPreset(preset)
                                    themeMenuExpanded = false
                                }
                                .padding(horizontal = 10.dp, vertical = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            // Két apró előnézeti színkör (főszín + sikerszín — 1:1 WIN app!)
                            Box(modifier = Modifier.width(26.dp).height(18.dp)) {
                                Box(
                                    modifier = Modifier
                                        .size(13.dp)
                                        .align(Alignment.CenterStart)
                                        .clip(CircleShape)
                                        .background(previewPal.actionPrimary),
                                )
                                Box(
                                    modifier = Modifier
                                        .size(9.dp)
                                        .align(Alignment.BottomEnd)
                                        .offset(x = (-3).dp)
                                        .clip(CircleShape)
                                        .background(previewPal.success)
                                        .border(1.dp, pal.bgSurface, CircleShape),
                                )
                            }
                            Spacer(Modifier.width(8.dp))
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = preset.displayName,
                                    color = if (isSelected) pal.badgeText else pal.textPrimary,
                                    fontWeight = FontWeight.SemiBold,
                                    fontSize = 13.sp,
                                )
                                Text(
                                    text = preset.description,
                                    color = pal.textMuted,
                                    fontSize = 11.sp,
                                    maxLines = 1,
                                )
                            }
                            if (isSelected) {
                                Icon(
                                    imageVector = Icons.Rounded.Check,
                                    contentDescription = "Aktív",
                                    tint = pal.badgeText,
                                    modifier = Modifier.size(16.dp),
                                )
                            }
                        }
                    }
                }
            }

            // Világos / Sötét téma váltó gomb
            PillActionButton(
                label = "",
                icon = if (darkMode) Icons.Rounded.LightMode else Icons.Rounded.DarkMode,
                bg = pal.btnSecBg,
                border = pal.border,
                fg = pal.textSecondary,
                height = 34.dp,
                onClick = onToggleDarkMode,
            )
        }
    }
}
