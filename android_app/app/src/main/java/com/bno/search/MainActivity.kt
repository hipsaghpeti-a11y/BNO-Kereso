package com.bno.search

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import com.bno.search.data.repository.BnoRepository
import com.bno.search.ui.screens.MainAppScreen
import com.bno.search.ui.theme.BnoSearchTheme
import com.bno.search.ui.viewmodel.BnoViewModel

class MainActivity : ComponentActivity() {

    private lateinit var viewModel: BnoViewModel

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val repository = BnoRepository(applicationContext)
        viewModel = ViewModelProvider(this, object : ViewModelProvider.Factory {
            override fun <T : ViewModel> create(modelClass: Class<T>): T {
                @Suppress("UNCHECKED_CAST")
                return BnoViewModel(repository) as T
            }
        })[BnoViewModel::class.java]

        setContent {
            BnoSearchTheme {
                MainAppScreen(viewModel = viewModel)
            }
        }
    }
}
