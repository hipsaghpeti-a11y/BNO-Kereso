package com.bno.search

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import com.bno.search.ui.screens.BnoMainScreen
import com.bno.search.ui.viewmodel.BnoViewModel

class MainActivity : ComponentActivity() {
    private val viewModel: BnoViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            BnoMainScreen(viewModel = viewModel)
        }
    }
}
