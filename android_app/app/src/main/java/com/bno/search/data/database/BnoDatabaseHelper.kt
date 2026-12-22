package com.bno.search.data.database

import android.content.Context
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteOpenHelper
import com.bno.search.data.model.BnoRecord
import org.json.JSONArray
import java.io.File
import java.io.FileOutputStream
import java.io.InputStream
import java.io.OutputStream

class BnoDatabaseHelper(private val context: Context) : SQLiteOpenHelper(context, DATABASE_NAME, null, DATABASE_VERSION) {

    companion object {
        const val DATABASE_NAME = "bno.db"
        const val DATABASE_VERSION = 1
        private const val DB_PATH_SUFFIX = "databases"
    }

    private val dbPath: String = context.applicationInfo.dataDir + "/" + DB_PATH_SUFFIX + "/" + DATABASE_NAME

    init {
        copyDatabaseIfNeeded()
    }

    private fun copyDatabaseIfNeeded() {
        val dbFile = File(dbPath)
        if (!dbFile.exists()) {
            dbFile.parentFile?.mkdirs()
            try {
                context.assets.open(DATABASE_NAME).use { input ->
                    FileOutputStream(dbFile).use { output ->
                        val buffer = ByteArray(8192)
                        var length: Int
                        while (input.read(buffer).also { length = it } > 0) {
                            output.write(buffer, 0, length)
                        }
                        output.flush()
                    }
                }
            } catch (e: Exception) {
                e.printStackTrace()
            }
        }
    }

    override fun onCreate(db: SQLiteDatabase?) {}

    override fun onUpgrade(db: SQLiteDatabase?, oldVersion: Int, newVersion: Int) {}

    fun getAllRecords(): List<BnoRecord> {
        val list = mutableListOf<BnoRecord>()
        val db = readableDatabase
        val cursor = db.rawQuery(
            "SELECT id, code, display_code, code3, official_name, chapter, block, latin_name, synonyms_json FROM bno_records",
            null
        )
        if (cursor.moveToFirst()) {
            do {
                val id = cursor.getLong(0)
                val code = cursor.getString(1)
                val displayCode = cursor.getString(2)
                val code3 = cursor.getString(3)
                val officialName = cursor.getString(4)
                val chapter = cursor.getString(5) ?: ""
                val block = cursor.getString(6) ?: ""
                val latinName = cursor.getString(7) ?: ""
                val synJson = cursor.getString(8) ?: "[]"
                
                val synList = mutableListOf<String>()
                try {
                    val arr = JSONArray(synJson)
                    for (i in 0 until arr.length()) {
                        synList.add(arr.getString(i))
                    }
                } catch (e: Exception) {
                    // ignore
                }

                list.add(
                    BnoRecord(
                        id = id,
                        code = code,
                        displayCode = displayCode,
                        code3 = code3,
                        officialName = officialName,
                        chapter = chapter,
                        block = block,
                        latinName = latinName,
                        synonyms = synList
                    )
                )
            } while (cursor.moveToNext())
        }
        cursor.close()
        return list
    }

    fun searchFts(query: String, limit: Int = 30): List<Long> {
        val rowIds = mutableListOf<Long>()
        val db = readableDatabase
        val tokens = query.trim().split(Regex("\\s+")).filter { it.isNotBlank() }
        if (tokens.isEmpty()) return rowIds
        
        val ftsQuery = tokens.joinToString(" AND ") { "\"$it\"*"}
        try {
            val cursor = db.rawQuery(
                "SELECT rowid FROM bno_fts WHERE bno_fts MATCH ? ORDER BY rank LIMIT ?",
                arrayOf(ftsQuery, limit.toString())
            )
            while (cursor.moveToNext()) {
                rowIds.add(cursor.getLong(0))
            }
            cursor.close()
        } catch (e: Exception) {
            // ignore
        }
        return rowIds
    }
}
