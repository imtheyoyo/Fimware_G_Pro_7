package com.imtheyoyo.goprolabsqr

import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.google.zxing.common.BitMatrix
import android.graphics.Bitmap
import android.graphics.Color

/**
 * Logique métier GoPro Labs — portage Kotlin fidèle du Rust (labs.rs).
 *
 * Les commandes Labs sont une chaîne ASCII unique sans délimiteur ; chaque
 * groupe commence par une minuscule ou un caractère spécial. L'ordre compte.
 */
object Labs {

    /** Payload Labs fluide : enchaîne les commandes dans l'ordre. */
    class Payload {
        private val parts: MutableList<String> = mutableListOf()

        fun push(s: String): Payload {
            require(s.isNotEmpty()) { "payload vide" }
            parts.add(s)
            return this
        }

        /** Mode caméra : mV (video), mP (photo), mT (timelapse), mTW (timeWarp)... */
        fun mode(m: String): Payload = push("m$m")

        /** Résolution : r4 (4K 16:9), r4T (4:3), r1080, r27... */
        fun resolution(code: String): Payload = push("r$code")

        /** Fréquence d'images : p24, p30, p60, p120... */
        fun fps(fps: Int): Payload {
            val valid = setOf(24, 25, 30, 50, 60, 100, 120, 200, 240)
            require(fps in valid) { "fps non supporté : $fps" }
            return push("p$fps")
        }

        /** Compensation d'exposition EV : x0, x-.5, x1, x-2... */
        fun ev(ev: Double): Payload {
            val s = if (ev < 0.0) {
                val abs = -ev
                if (abs == abs.toLong().toDouble()) "x-${abs.toLong()}" else "x-${trimDec(abs)}"
            } else if (ev == 0.0) {
                "x0"
            } else {
                "x${trimDec(ev)}"
            }
            return push(s)
        }

        /** Action immédiate : !S start, !E end, !R repeat. */
        fun action(a: String): Payload {
            require(a.startsWith("!")) { "action sans '!' : $a" }
            return push(a)
        }

        /** Paramètre avancé : $BITR=150, $LEVL=6... */
        fun param(p: String): Payload {
            require(p.startsWith("$")) { "paramètre sans '$' : $p" }
            return push(p)
        }

        /** Construit la chaîne finale (aucun délimiteur, format officiel). */
        fun build(): String = parts.joinToString("")
    }

    /** Formate un double sans zéros inutiles : 0.5 -> ".5", 1.0 -> "1". */
    private fun trimDec(v: Double): String {
        val s = v.toString()
        return if (s.contains('.')) {
            val t = s.trimEnd('0').trimEnd('.')
            when {
                t.startsWith("0.") -> ".${t.substring(2)}"
                t.startsWith(".") -> t
                else -> t
            }
        } else s
    }

    /** Contraintes matérielles HERO7 Black : FPS disponibles par résolution. */
    object CameraConstraints {
        private val fpsByRes = mapOf(
            "4" to listOf(24, 25, 30, 50, 60),
            "4T" to listOf(24, 25, 30),
            "27" to listOf(24, 25, 30, 50, 60, 100, 120),
            "1080" to listOf(24, 25, 30, 50, 60, 100, 120, 200, 240),
            "960" to listOf(100, 120, 200, 240),
            "720" to listOf(60, 200, 240),
        )

        fun availableFps(res: String): List<Int> = fpsByRes[res] ?: emptyList()

        fun isValidCombo(res: String, fps: Int): Boolean = availableFps(res).contains(fps)

        fun validate(res: String, fps: Int): String? {
            if (isValidCombo(res, fps)) return null
            val available = availableFps(res).joinToString(", ")
            return "La HERO7 Black ne supporte pas $fps fps en résolution $res. FPS disponibles : $available"
        }
    }
}
