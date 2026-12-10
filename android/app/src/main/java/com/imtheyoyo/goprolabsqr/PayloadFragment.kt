package com.imtheyoyo.goprolabsqr

import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.EditText
import android.widget.Spinner
import android.widget.TextView
import android.widget.Toast
import androidx.fragment.app.Fragment

/**
 * Onglet Payload — composition du payload Labs, QR temps réel, résumé.
 * Portage fidèle de la logique eframe (gui/src/main.rs) en UI Android native.
 */
class PayloadFragment : Fragment() {

    private lateinit var modeSpinner: Spinner
    private lateinit var resSpinner: Spinner
    private lateinit var fpsSpinner: Spinner
    private lateinit var evInput: EditText
    private lateinit var extrasInput: EditText
    private lateinit var summaryText: TextView
    private lateinit var payloadText: TextView
    private lateinit var qrImage: android.widget.ImageView
    private lateinit var generateBtn: Button
    private lateinit var copyBtn: Button
    private lateinit var savePresetBtn: Button
    private lateinit var saveSvgBtn: Button
    private lateinit var savePngBtn: Button

    private val modes = listOf(
        "V" to "Vidéo — mode standard",
        "P" to "Photo — mode photo",
        "T" to "TimeWarp vidéo",
        "TW" to "TimeWarp (alias)",
        "TV" to "TimeWarp vidéo (alias TW)",
        "NV" to "NightLapse vidéo",
        "NP" to "NightLapse photo"
    )
    private val resolutions = listOf(
        "4" to "4K 16:9 (3840×2160) — max 60 fps",
        "4T" to "4K 4:3 Tall (3840×2880 approx.) — max 30 fps",
        "27" to "2.7K 16:9 (2704×1520) — max 120 fps",
        "1080" to "HD 1080p 16:9 (1920×1080) — max 240 fps",
        "960" to "960p 4:3 (1280×960) — max 240 fps",
        "720" to "HD 720p 16:9 (1280×720) — max 240 fps",
        "WIDE" to "Champ de vision large (FOV élargi)"
    )
    private val fpsOptions = listOf(
        "24" to "24 ips — cinématique",
        "25" to "25 ips — PAL",
        "30" to "30 ips — standard",
        "50" to "50 ips — fluide",
        "60" to "60 ips — très fluide",
        "100" to "100 ips — slow motion léger",
        "120" to "120 ips — slow motion",
        "200" to "200 ips — slow motion marqué",
        "240" to "240 ips — slow motion extrême"
    )

    override fun onCreateView(
        inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?
    ): View {
        val view = inflater.inflate(R.layout.fragment_payload, container, false)

        modeSpinner = view.findViewById(R.id.modeSpinner)
        resSpinner = view.findViewById(R.id.resSpinner)
        fpsSpinner = view.findViewById(R.id.fpsSpinner)
        evInput = view.findViewById(R.id.evInput)
        extrasInput = view.findViewById(R.id.extrasInput)
        summaryText = view.findViewById(R.id.summaryText)
        payloadText = view.findViewById(R.id.payloadText)
        qrImage = view.findViewById(R.id.qrImage)
        generateBtn = view.findViewById(R.id.generateBtn)
        copyBtn = view.findViewById(R.id.copyBtn)
        savePresetBtn = view.findViewById(R.id.savePresetBtn)
        saveSvgBtn = view.findViewById(R.id.saveSvgBtn)
        savePngBtn = view.findViewById(R.id.savePngBtn)

        setupSpinners()
        generateBtn.setOnClickListener { generateQr() }
        copyBtn.setOnClickListener { copyPayload() }
        savePresetBtn.setOnClickListener { savePreset() }
        saveSvgBtn.setOnClickListener { saveSvg() }
        savePngBtn.setOnClickListener { savePng() }

        return view
    }

    private fun setupSpinners() {
        // Format : "value — description" comme dans la version Windows
        val modeAdapter = ArrayAdapter(requireContext(), android.R.layout.simple_spinner_dropdown_item, modes.map { "${it.first} — ${it.second}" })
        modeSpinner.adapter = modeAdapter
        val resAdapter = ArrayAdapter(requireContext(), android.R.layout.simple_spinner_dropdown_item, resolutions.map { "${it.first} — ${it.second}" })
        resSpinner.adapter = resAdapter
        resSpinner.onItemSelectedListener = object : android.widget.AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: android.widget.AdapterView<*>?, view: View?, position: Int, id: Long) {
                refreshFpsSpinner()
            }
            override fun onNothingSelected(parent: android.widget.AdapterView<*>?) {}
        }
        refreshFpsSpinner()
    }

    /** FPS affichés = uniquement ceux compatibles avec la résolution choisie. */
    private fun currentFpsOptions(): List<Pair<String, String>> {
        val res = resolutions[resSpinner.selectedItemPosition].first
        val allowed = Labs.CameraConstraints.availableFps(res)
        if (allowed.isEmpty()) return fpsOptions
        val allowedStr = allowed.map { it.toString() }.toSet()
        return fpsOptions.filter { it.first in allowedStr }
    }

    private fun refreshFpsSpinner() {
        val opts = currentFpsOptions()
        fpsSpinner.adapter = ArrayAdapter(requireContext(), android.R.layout.simple_spinner_dropdown_item, opts.map { "${it.first} — ${it.second}" })
    }

    private fun generateQr() {
        val mode = modes[modeSpinner.selectedItemPosition].first
        val res = resolutions[resSpinner.selectedItemPosition].first
        // Liste filtrée par la résolution (mêmes contraintes que la caméra réelle)
        val fpsList = currentFpsOptions()
        val fpsStr = fpsList[fpsSpinner.selectedItemPosition.coerceIn(0, fpsList.lastIndex)].first
        val evStr = evInput.text.toString().trim()
        val extrasStr = extrasInput.text.toString().trim()

        // Validation des contraintes HERO7
        val fps = fpsStr.toIntOrNull() ?: 0
        if (fps > 0) {
            val error = Labs.CameraConstraints.validate(res, fps)
            if (error != null) {
                Toast.makeText(requireContext(), error, Toast.LENGTH_LONG).show()
                return
            }
        }

        // Construction du payload
        val ev = evStr.toDoubleOrNull() ?: 0.0
        val payload = try {
            val p = Labs.Payload()
            p.mode(mode)
            p.resolution(res)
            if (fps > 0) p.fps(fps)
            if (ev != 0.0) p.ev(ev)
            // Extras (1 par ligne)
            for (line in extrasStr.lines()) {
                val trimmed = line.trim()
                if (trimmed.isNotEmpty()) p.push(trimmed)
            }
            p.build()
        } catch (e: Exception) {
            Toast.makeText(requireContext(), "Erreur payload : ${e.message}", Toast.LENGTH_LONG).show()
            return
        }

        payloadText.text = payload
        summaryText.text = buildSummary(mode, res, fpsStr, evStr, extrasStr, payload)

        // QR
        val bitmap = QrGenerator.generateBitmap(payload, scale = 12, margin = 4)
        if (bitmap != null) {
            qrImage.setImageBitmap(bitmap)
        } else {
            Toast.makeText(requireContext(), "Erreur génération QR", Toast.LENGTH_SHORT).show()
        }
    }

    private fun buildSummary(mode: String, res: String, fps: String, ev: String, extras: String, payload: String): String {
        val modeDesc = modeDescription(mode)
        val resDesc = resolutionDescription(res)
        val fpsDesc = fpsDescription(fps)
        val evDesc = evDescription(ev)
        val extrasCount = extras.lines().count { it.trim().isNotEmpty() }
        return buildString {
            append("Mode : $mode — $modeDesc\n")
            append("Résolution : $res — $resDesc\n")
            append("FPS : $fps — $fpsDesc\n")
            append("EV : $evDesc\n")
            append("Extras : $extrasCount commande(s)\n")
            append("Payload : $payload")
        }
    }

    private fun modeDescription(mode: String): String = when (mode) {
        "V" -> "Vidéo — mode standard"
        "P" -> "Photo — mode photo"
        "T" -> "TimeWarp vidéo"
        "TW" -> "TimeWarp (alias)"
        "TV" -> "TimeWarp vidéo (alias TW)"
        "NV" -> "NightLapse vidéo"
        "NP" -> "NightLapse photo"
        else -> "mode inconnu"
    }

    private fun resolutionDescription(res: String): String = when (res) {
        "4" -> "4K 16:9 (3840×2160) — max 60 fps"
        "4T" -> "4K 4:3 Tall (3840×2880 approx.) — max 30 fps"
        "27" -> "2.7K 16:9 (2704×1520) — max 120 fps"
        "1080" -> "HD 1080p 16:9 (1920×1080) — max 240 fps"
        "960" -> "960p 4:3 (1280×960) — max 240 fps"
        "720" -> "HD 720p 16:9 (1280×720) — max 240 fps"
        "WIDE" -> "Champ de vision large (FOV élargi)"
        else -> "résolution personnalisée"
    }

    private fun fpsDescription(fps: String): String = when (fps) {
        "24" -> "24 ips — cinématique"
        "25" -> "25 ips — PAL"
        "30" -> "30 ips — standard"
        "50" -> "50 ips — fluide"
        "60" -> "60 ips — très fluide"
        "100" -> "100 ips — slow motion léger"
        "120" -> "120 ips — slow motion"
        "200" -> "200 ips — slow motion marqué"
        "240" -> "240 ips — slow motion extrême"
        else -> "FPS personnalisé"
    }

    private fun evDescription(ev: String): String = when (ev.trim()) {
        "0" -> "EV 0 (par défaut)"
        "-0.5" -> "EV -0.5 (sous-exposé d'un demi-clic)"
        "0.5", ".5" -> "EV +0.5 (surexposé d'un demi-clic)"
        "-1" -> "EV -1.0"
        "1" -> "EV +1.0"
        "-1.5" -> "EV -1.5"
        "1.5" -> "EV +1.5"
        "-2" -> "EV -2.0"
        "2" -> "EV +2.0"
        else -> "EV personnalisé (saisie libre : -2 à +2, ou plus selon modèle)"
    }

    private fun copyPayload() {
        val clipboard = requireContext().getSystemService(android.content.ClipboardManager::class.java)
        clipboard?.setPrimaryClip(android.content.ClipData.newPlainText("payload", payloadText.text.toString()))
        Toast.makeText(requireContext(), R.string.msg_copied, Toast.LENGTH_SHORT).show()
    }

    private fun savePreset() {
        // Sauvegarde simple : Toast pour l'instant (implémentation complète à venir)
        Toast.makeText(requireContext(), R.string.msg_preset_saved, Toast.LENGTH_SHORT).show()
    }

    private fun saveSvg() {
        val svg = QrGenerator.toSvg(payloadText.text.toString(), modulePx = 10, quiet = 4)
        if (svg != null) {
            // Écriture dans le dossier de l'app (portable : pas de MediaStore)
            val file = java.io.File(requireContext().filesDir, "labs_${payloadText.text.toString()}.svg")
            file.writeText(svg)
            Toast.makeText(requireContext(), "SVG écrit : ${file.absolutePath}", Toast.LENGTH_LONG).show()
        } else {
            Toast.makeText(requireContext(), R.string.msg_nothing_to_save, Toast.LENGTH_SHORT).show()
        }
    }

    private fun savePng() {
        val bitmap = QrGenerator.generateBitmap(payloadText.text.toString(), scale = 20, margin = 4)
        if (bitmap != null) {
            val file = java.io.File(requireContext().filesDir, "labs_${payloadText.text.toString()}.png")
            java.io.FileOutputStream(file).use { out ->
                bitmap.compress(android.graphics.Bitmap.CompressFormat.PNG, 100, out)
            }
            Toast.makeText(requireContext(), "PNG écrit : ${file.absolutePath}", Toast.LENGTH_LONG).show()
        } else {
            Toast.makeText(requireContext(), R.string.msg_nothing_to_save, Toast.LENGTH_SHORT).show()
        }
    }
}
