package com.imtheyoyo.goprolabsqr

import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.EditText
import android.widget.ListView
import android.widget.TextView
import androidx.fragment.app.Fragment

/**
 * Onglet Catalogue — exploration des paramètres avec filtre.
 * Portage de la logique eframe (gui/src/main.rs) en UI Android native.
 */
class CatalogFragment : Fragment() {

    private lateinit var filterInput: EditText
    private lateinit var reloadBtn: Button
    private lateinit var listView: ListView
    private lateinit var statsText: TextView

    private var allSettings: List<CatalogLoader.Setting> = emptyList()

    override fun onCreateView(
        inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?
    ): View {
        val view = inflater.inflate(R.layout.fragment_catalog, container, false)

        filterInput = view.findViewById(R.id.filterInput)
        reloadBtn = view.findViewById(R.id.reloadBtn)
        listView = view.findViewById(R.id.catalogList)
        statsText = view.findViewById(R.id.statsText)

        loadCatalog()
        reloadBtn.setOnClickListener { loadCatalog() }
        filterInput.addTextChangedListener(object : android.text.TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {
                filterList(s?.toString() ?: "")
            }
            override fun afterTextChanged(s: android.text.Editable?) {}
        })

        return view
    }

    private fun loadCatalog() {
        // Charge le catalogue principal (labs_catalog.json) depuis les assets
        val catalog = CatalogLoader.loadFromAssets(requireContext(), "labs_catalog.json")
        allSettings = catalog.settings
        filterList("")
        statsText.text = getString(R.string.msg_catalog_entries, allSettings.size)
    }

    private fun filterList(filter: String) {
        val filtered = if (filter.isBlank()) {
            allSettings
        } else {
            val f = filter.lowercase()
            allSettings.filter {
                it.mode.lowercase().contains(f) ||
                it.path.lowercase().contains(f) ||
                it.displayName.lowercase().contains(f)
            }
        }
        val adapter = ArrayAdapter(
            requireContext(),
            android.R.layout.simple_list_item_1,
            filtered.map { "[${it.mode}] ${it.path} (id ${it.id}) — ${it.displayName}" }
        )
        listView.adapter = adapter
    }
}
