package com.bno.search.ui.screens

import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Category
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import com.bno.search.ui.components.BnoDetailSheet
import com.bno.search.ui.viewmodel.BnoViewModel

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun MainAppScreen(viewModel: BnoViewModel) {
    var selectedTab by remember { mutableIntStateOf(0) }
    val selectedRecord by viewModel.selectedRecord.collectAsState()
    val favorites by viewModel.favorites.collectAsState()

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("BNO Kereső (BNO-10)") },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primary,
                    titleContentColor = MaterialTheme.colorScheme.onPrimary
                )
            )
        },
        bottomBar = {
            NavigationBar {
                NavigationBarItem(
                    selected = selectedTab == 0,
                    onClick = { selectedTab = 0 },
                    icon = { Icon(Icons.Default.Search, contentDescription = "Keresés") },
                    label = { Text("Keresés") }
                )
                NavigationBarItem(
                    selected = selectedTab == 1,
                    onClick = { selectedTab = 1 },
                    icon = { Icon(Icons.Default.Favorite, contentDescription = "Kedvencek") },
                    label = { Text("Kedvencek") }
                )
                NavigationBarItem(
                    selected = selectedTab == 2,
                    onClick = { selectedTab = 2 },
                    icon = { Icon(Icons.Default.Category, contentDescription = "Főcsoportok") },
                    label = { Text("Főcsoportok") }
                )
            }
        }
    ) { innerPadding ->
        when (selectedTab) {
            0 -> SearchScreen(viewModel = viewModel, modifier = Modifier.padding(innerPadding))
            1 -> SearchScreen(viewModel = viewModel, modifier = Modifier.padding(innerPadding))
            2 -> SearchScreen(viewModel = viewModel, modifier = Modifier.padding(innerPadding))
        }

        // Részletes adatlap felugró ablak (Bottom Sheet)
        selectedRecord?.let { record ->
            BnoDetailSheet(
                record = record,
                isFavorite = favorites.contains(record.code),
                onFavoriteToggle = { viewModel.toggleFavorite(record.code) },
                onDismiss = { viewModel.selectRecord(null) }
            )
        }
    }
}
