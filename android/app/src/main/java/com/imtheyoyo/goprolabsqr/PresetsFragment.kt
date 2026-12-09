package com.imtheyoyo.goprolabsqr

import android.content.Context
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.ListView
import android.widget.TextView
import android.widget.Toast
import androidx.fragment.app.Fragment
import org.json.JSONArray
import org.json.JSONObject

/**
 * Onglet Presets — sauvegarde/chargement/suppression de presets.
 * Persiste dans un fichier JSON interne (portable : pas de MediaStore).
 */
class PresetsFragment : Fragment() {

    private lateinit var listView: ListView
    private lateinit var emptyText: TextView
    private lateinit var presets: MutableList<Preset> = mutableListOf()

    data class Preset(
        val name: String,
        val mode: String,
        val res: String,
        val fps: String,
        val ev: String,
        val extras: String
    )

    override fun onCreateView(
        inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?
    ): View {
        val view = inflater.inflate(R.layout.fragment_presets, container, false)

        listView = view.findViewById(R.id.presetsList)
        emptyText = view.findViewById(R.id.emptyText)

        loadPresets()
        updateUi()

        return view
    }

    private fun presetsFile(): java.io.File {
        return java.io.File(requireContext().filesDir, "presets.json")
    }

    private fun loadPresets() {
        val file = presetsFile()
        if (file.exists()) {
            try {
                val json = JSONArray(file.readText())
                presets.clear()
                for (i in 0 until json.length()) {
                    val o = json.getJSONObject(i)
                    presets.add(
                        Preset(
                            name = o.optString("name", ""),
                            mode = o.optString("mode", ""),
                            res = o.optString("res", ""),
                            fps = o.optString("fps", ""),
                            ev = o.optString("ev", ""),
                            extras = o.optString("extras", "")
                        )
                    )
                }
            } catch (e: Exception) {
                presets.clear()
            }
        }
    }

    private fun savePresets() {
        val json = JSONArray()
        for (p in presets) {
            val o = JSONObject()
            o.put("name", p.name)
            o.put("mode", p.mode)
            o.put("res", p.res)
            o.put("fps", p.fps)
            o.put("ev", p.ev)
            o.put("extras", p.extras)
            json.put(o)
        }
        presetsFile().writeText(json.toString())
    }

    private fun updateUi() {
        if (presets.isEmpty()) {
            emptyText.visibility = View.VISIBLE
            listView.visibility = View.GONE
        } else {
            emptyText.visibility = View.GONE
            listView.visibility = View.VISIBLE
            val adapter = ArrayAdapter(
                requireContext(),
                android.R.layout.simple_list_item_2,
                presets.map { "${it.name} — ${it.mode}/${it.res}/${it.fps}" }
            )
            listView.adapter = adapter
            listView.setOnItemClickListener { _, _, position, _ ->
                // Chargement du preset : pour l'instant, Toast (implémentation complète à venir)
                Toast.makeText(requireContext(), "Preset chargé : ${presets[position].name}", Toast.LENGTH_SHORT).show()
            }
        }
    }
}
