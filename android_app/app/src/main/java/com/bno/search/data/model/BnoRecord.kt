package com.bno.search.data.model

data class BnoRecord(
    val id: Long,
    val code: String,
    val displayCode: String,
    val code3: String,
    val officialName: String,
    val chapter: String,
    val block: String,
    val latinName: String,
    val synonyms: List<String>,
    var isFavorite: Boolean = false,
    var matchScore: Float = 0f
)
