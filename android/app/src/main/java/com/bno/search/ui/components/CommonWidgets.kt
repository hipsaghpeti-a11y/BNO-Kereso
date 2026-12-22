package com.bno.search.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.Star
import androidx.compose.material.icons.rounded.StarBorder
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bno.search.ui.theme.LocalBnoPalette

@Composable
fun CodeBadge(
    code: String,
    large: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current
    val shape = RoundedCornerShape(6.dp)
    Box(
        modifier = modifier
            .clip(shape)
            .background(pal.badgeBg)
            .border(1.dp, pal.badgeBorder, shape)
            .padding(
                horizontal = if (large) 10.dp else 8.dp,
                vertical = if (large) 4.dp else 3.dp,
            ),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = code,
            fontFamily = FontFamily.Monospace,
            fontWeight = FontWeight.Bold,
            fontSize = if (large) 14.5.sp else 12.5.sp,
            color = pal.badgeText,
            maxLines = 1,
        )
    }
}

@Composable
fun FavoriteStarButton(
    isFavorite: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    size: Dp = 36.dp,
) {
    val pal = LocalBnoPalette.current
    val haptic = LocalHapticFeedback.current
    val shape = RoundedCornerShape(8.dp)
    Box(
        modifier = modifier
            .size(size)
            .clip(shape)
            .clickable {
                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                onClick()
            },
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            imageVector = if (isFavorite) Icons.Rounded.Star else Icons.Rounded.StarBorder,
            contentDescription = if (isFavorite) "Eltávolítás a gyorselérésből" else "Kitűzés a gyorselérésbe",
            tint = if (isFavorite) pal.starActive else pal.starInactive,
            modifier = Modifier.size(20.dp),
        )
    }
}

@Composable
fun PillActionButton(
    label: String,
    icon: ImageVector?,
    bg: Color,
    border: Color,
    fg: Color,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    height: Dp = 34.dp,
    strong: Boolean = false,
) {
    val shape = RoundedCornerShape(8.dp)
    Surface(
        modifier = modifier
            .height(height)
            .clip(shape)
            .clickable(onClick = onClick),
        shape = shape,
        color = bg,
        border = if (border == Color.Transparent) null else BorderStroke(1.dp, border),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = if (label.isEmpty()) 8.dp else 11.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.Center,
        ) {
            if (icon != null) {
                Icon(
                    imageVector = icon,
                    contentDescription = label.ifEmpty { null },
                    tint = fg,
                    modifier = Modifier.size(16.dp),
                )
                if (label.isNotEmpty()) {
                    Spacer(Modifier.width(5.dp))
                }
            }
            if (label.isNotEmpty()) {
                Text(
                    text = label,
                    color = fg,
                    fontSize = 12.5.sp,
                    fontWeight = if (strong) FontWeight.SemiBold else FontWeight.Medium,
                    maxLines = 1,
                )
            }
        }
    }
}

@Composable
fun CopyCodeButton(
    copied: Boolean,
    selected: Boolean = false,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val pal = LocalBnoPalette.current
    val haptic = LocalHapticFeedback.current
    val bg = when {
        copied -> pal.success
        selected -> pal.badgeBg
        else -> pal.btnSecBg
    }
    val border = when {
        copied -> Color.Transparent
        selected -> pal.badgeBorder
        else -> pal.border
    }
    val fg = when {
        copied -> Color.White
        selected -> pal.actionText
        else -> pal.textSecondary
    }
    PillActionButton(
        label = if (copied) "Másolva" else "Másolás",
        icon = if (copied) Icons.Rounded.Check else Icons.Rounded.ContentCopy,
        bg = bg,
        border = border,
        fg = fg,
        strong = copied || selected,
        height = 34.dp,
        modifier = modifier,
        onClick = {
            haptic.performHapticFeedback(HapticFeedbackType.LongPress)
            onClick()
        },
    )
}
