package com.bno.search.data.dataset

import android.content.Context
import com.bno.search.data.model.BnoRecord
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.decodeFromStream
import java.io.BufferedInputStream
import java.io.InputStream
import java.util.zip.GZIPInputStream

object DatasetLoader {
    const val ASSET_NAME = "bno_dataset.json"

    private val json = Json {
        ignoreUnknownKeys = true
    }

    @OptIn(ExperimentalSerializationApi::class)
    fun loadFromStream(rawStream: InputStream, gzipped: Boolean = false): List<BnoRecord> {
        val stream = if (gzipped) {
            BufferedInputStream(GZIPInputStream(rawStream), 64 * 1024)
        } else {
            BufferedInputStream(rawStream, 64 * 1024)
        }
        return stream.use { json.decodeFromStream<List<BnoRecord>>(it) }
    }

    fun loadFromAssets(context: Context): List<BnoRecord> {
        return context.assets.open(ASSET_NAME).use { input ->
            loadFromStream(input, gzipped = false)
        }
    }
}
