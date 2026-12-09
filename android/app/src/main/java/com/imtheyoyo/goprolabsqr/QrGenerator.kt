package com.imtheyoyo.goprolabsqr

import android.graphics.Bitmap
import android.graphics.Color
import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel

/**
 * Génération de QR Codes — portage Kotlin du Rust (qr.rs).
 * Utilise ZXing (même bibliothèque que le QR décodé sur navigateur).
 */
object QrGenerator {

    /** Génère un QR Code en Bitmap (module de [scale] px, marge [margin]). */
    fun generateBitmap(content: String, scale: Int = 12, margin: Int = 4): Bitmap? {
        return try {
            val hints = mapOf(EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.M)
            val writer = QRCodeWriter()
            val matrix = writer.encode(content, BarcodeFormat.QR_CODE, 0, 0, hints)
            val width = matrix.width
            val height = matrix.height
            val size = (width + 2 * margin) * scale
            val pixels = IntArray(size * size) { Color.WHITE }
            for (y in 0 until width) {
                for (x in 0 until width) {
                    if (matrix.get(x, y)) {
                        for (dy in 0 until scale) {
                            for (dx in 0 until scale) {
                                val px = (margin + x) * scale + dx
                                val py = (margin + y) * scale + dy
                                pixels[py * size + px] = Color.BLACK
                            }
                        }
                    }
                }
            }
            Bitmap.createBitmap(pixels, size, size, Bitmap.Config.ARGB_8888)
        } catch (e: Exception) {
            null
        }
    }

    /** Génère un SVG texte (portage fidèle du Rust qr::to_svg). */
    fun toSvg(content: String, modulePx: Int = 10, quiet: Int = 4): String? {
        return try {
            val hints = mapOf(EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.M)
            val writer = QRCodeWriter()
            val matrix = writer.encode(content, BarcodeFormat.QR_CODE, 0, 0, hints)
            val n = matrix.width + 2 * quiet
            val size = n * modulePx
            val sb = StringBuilder(size * 8)
            sb.append("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"$size\" height=\"$size\" viewBox=\"0 0 $n $n\">")
            sb.append("<rect width=\"$n\" height=\"$n\" fill=\"white\"/>")
            for (y in 0 until matrix.width) {
                for (x in 0 until matrix.width) {
                    if (matrix.get(x, y)) {
                        sb.append("<rect x=\"${x + quiet}\" y=\"${y + quiet}\" width=\"1\" height=\"1\" fill=\"black\"/>")
                    }
                }
            }
            sb.append("</svg>")
            sb.toString()
        } catch (e: Exception) {
            null
        }
    }
}
