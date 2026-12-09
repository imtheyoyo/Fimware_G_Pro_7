package com.imtheyoyo.goprolabsqr

import org.json.JSONArray
import org.json.JSONObject

/**
 * Catalogue des paramètres GoPro Labs — portage Kotlin du Rust (catalog.rs).
 * Charge les catalogues JSON embarqués (assets) et fournit les stats duales.
 */
object CatalogLoader {

    data class Setting(
        val mode: String,
        val path: String,
        val id: Long,
        val displayName: String,
        val options: List<Option>
    )

    data class Option(val name: String, val value: String)

    data class Catalog(
        val source: String,
        val verifiedForHero7: Boolean,
        val settings: List<Setting>
    )

    /** Charge un catalogue JSON depuis les assets. */
    fun loadFromAssets(context: android.content.Context, assetName: String): Catalog {
        return context.assets.open(assetName).bufferedReader().use { reader ->
            val json = JSONObject(reader.readText())
            val settingsArray = json.getJSONArray("settings")
            val settings = mutableListOf<Setting>()
            for (i in 0 until settingsArray.length()) {
                val s = settingsArray.getJSONObject(i)
                val optionsArray = s.optJSONArray("options") ?: JSONArray()
                val options = mutableListOf<Option>()
                for (j in 0 until optionsArray.length()) {
                    val o = optionsArray.getJSONObject(j)
                    options.add(Option(o.optString("name", ""), o.optString("value", "")))
                }
                settings.add(
                    Setting(
                        mode = s.optString("mode", ""),
                        path = s.optString("path", ""),
                        id = s.optLong("id", 0),
                        displayName = s.optString("display_name", ""),
                        options = options
                    )
                )
            }
            Catalog(
                source = json.optString("source", ""),
                verifiedForHero7 = json.optBoolean("verified_for_hero7", false),
                settings = settings
            )
        }
    }

    /** Stats duales (v2/v3) : (nb v2, nb v3, communs, v2-only, v3-only). */
    fun dualStats(v2: Catalog, v3: Catalog): Quintuple {
        val map = mutableMapOf<Triple<String, String, Long>, Pair<Boolean, Boolean>>()
        for ((catalog, isV3) in listOf(Pair(v2, false), Pair(v3, true))) {
            for (s in catalog.settings) {
                val key = Triple(s.mode, s.path, s.id)
                val entry = map.getOrPut(key) { Pair(false, false) }
                map[key] = if (isV3) Pair(entry.first, true) else Pair(true, entry.second)
            }
        }
        var commun = 0
        var v2Only = 0
        var v3Only = 0
        for ((_, presence) in map) {
            when {
                presence.first && presence.second -> commun++
                presence.first -> v2Only++
                presence.second -> v3Only++
            }
        }
        return Quintuple(v2.settings.size, v3.settings.size, commun, v2Only, v3Only)
    }

    data class Quintuple(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int)
}
