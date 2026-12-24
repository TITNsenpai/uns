package com.uns.core.share

import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.text.Layout
import android.text.StaticLayout
import android.text.TextDirectionHeuristics
import android.text.TextPaint
import androidx.core.content.FileProvider
import com.uns.core.data.QuranRepository
import com.uns.core.data.toArabicDigits
import java.io.File
import java.io.FileOutputStream
import java.util.Locale

enum class ShareCardStyle(val id: Int, val label: String) {
    LIQUID_NIGHT(0, "زجاج ليلي"),
    ANDALUS_PARCHMENT(1, "رق أندلسي"),
    EMERALD_CALM(2, "زمردي هادئ"),
}

object ShareCardExporter {
    fun renderBitmap(
        context: Context,
        surahName: String,
        surahNumber: Int,
        ayahNumber: Int,
        ayahText: String,
        style: ShareCardStyle,
    ): Bitmap {
        val sz = 1080
        val bmp = Bitmap.createBitmap(sz, sz, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bmp)

        val (bgCol, frameCol, rimCol, inkCol, goldCol) = when (style) {
            ShareCardStyle.ANDALUS_PARCHMENT -> listOf(
                Color.rgb(240, 227, 199), Color.rgb(250, 242, 222),
                Color.rgb(184, 135, 54), Color.rgb(46, 31, 15), Color.rgb(163, 112, 36),
            )
            ShareCardStyle.EMERALD_CALM -> listOf(
                Color.rgb(8, 31, 26), Color.rgb(15, 48, 38),
                Color.rgb(87, 214, 163), Color.rgb(240, 252, 247), Color.rgb(242, 204, 107),
            )
            ShareCardStyle.LIQUID_NIGHT -> listOf(
                Color.rgb(10, 20, 38), Color.rgb(23, 38, 61),
                Color.argb(135, 122, 214, 252), Color.rgb(250, 252, 255), Color.rgb(242, 199, 107),
            )
        }

        val amiri = runCatching { Typeface.createFromAsset(context.assets, "fonts/AmiriQuran-Regular.ttf") }.getOrDefault(Typeface.SERIF)
        val cairo = runCatching { Typeface.createFromAsset(context.assets, "fonts/Cairo-Variable.ttf") }.getOrDefault(Typeface.SANS_SERIF)

        canvas.drawColor(bgCol)
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        paint.color = frameCol
        canvas.drawRoundRect(RectF(56f, 56f, 1024f, 1024f), 52f, 52f, paint)
        paint.style = Paint.Style.STROKE
        paint.strokeWidth = 3f
        paint.color = rimCol
        canvas.drawRoundRect(RectF(56f, 56f, 1024f, 1024f), 52f, 52f, paint)
        paint.strokeWidth = 1.5f
        paint.color = Color.argb(110, Color.red(goldCol), Color.green(goldCol), Color.blue(goldCol))
        canvas.drawRoundRect(RectF(82f, 82f, 998f, 998f), 38f, 38f, paint)

        // Header pill sized dynamically to fit long Surah titles
        val headerTp = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
            color = goldCol
            typeface = cairo
            textSize = 30f
            textAlign = Paint.Align.CENTER
        }
        val refLine = "${QuranRepository.cleanSurahTitle(surahName)}  •  آية ${toArabicDigits(ayahNumber)}"
        val pillW = (headerTp.measureText(refLine) + 72f).coerceIn(420f, 820f)
        val pillL = (sz - pillW) * 0.5f
        val pillR = pillL + pillW
        paint.style = Paint.Style.FILL
        paint.color = Color.argb(32, Color.red(goldCol), Color.green(goldCol), Color.blue(goldCol))
        canvas.drawRoundRect(RectF(pillL, 128f, pillR, 194f), 33f, 33f, paint)
        paint.style = Paint.Style.STROKE
        paint.strokeWidth = 2f
        paint.color = Color.argb(145, Color.red(goldCol), Color.green(goldCol), Color.blue(goldCol))
        canvas.drawRoundRect(RectF(pillL, 128f, pillR, 194f), 33f, 33f, paint)
        canvas.drawText(refLine, 540f, 171f, headerTp)

        // Ayah body centered via auto-fit StaticLayout loop (safe for Ayat Al-Kursi 2:255 & Al-Dayn 2:282!)
        val verseFull = "$ayahText  ﴿${toArabicDigits(ayahNumber)}﴾"
        var vSize = 60f
        var layout: StaticLayout
        while (true) {
            val bodyTp = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
                color = inkCol
                typeface = amiri
                textSize = vSize
            }
            layout = StaticLayout.Builder.obtain(verseFull, 0, verseFull.length, bodyTp, 820)
                .setAlignment(Layout.Alignment.ALIGN_CENTER)
                .setTextDirection(TextDirectionHeuristics.RTL)
                .setLineSpacing(10f, 1.12f)
                .build()
            if (layout.height <= 620 || vSize <= 18f) break
            vSize = (vSize - 2f).coerceAtLeast(18f)
        }
        val bodyTop = 230f + ((620f - layout.height) * 0.5f).coerceAtLeast(0f)
        canvas.save()
        canvas.clipRect(110f, 220f, 970f, 870f)
        canvas.translate(130f, bodyTop)
        layout.draw(canvas)
        canvas.restore()

        val footerTp = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
            color = Color.argb(165, Color.red(inkCol), Color.green(inkCol), Color.blue(inkCol))
            typeface = cairo
            textSize = 23f
            textAlign = Paint.Align.CENTER
        }
        canvas.drawText("أُنس | Uns  •  القرآن الكريم بلا إعلانات  •  سورة ${toArabicDigits(surahNumber)}", 540f, 946f, footerTp)
        return bmp
    }

    fun saveToGallery(context: Context, bmp: Bitmap, surah: Int, ayah: Int): Boolean = runCatching {
        val filename = String.format(Locale.US, "uns_s%03d_a%03d.png", surah, ayah)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val values = ContentValues().apply {
                put(MediaStore.Images.Media.DISPLAY_NAME, filename)
                put(MediaStore.Images.Media.MIME_TYPE, "image/png")
                put(MediaStore.Images.Media.RELATIVE_PATH, Environment.DIRECTORY_PICTURES + "/Uns-Cards")
            }
            val uri = context.contentResolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values) ?: return false
            context.contentResolver.openOutputStream(uri)?.use { out ->
                bmp.compress(Bitmap.CompressFormat.PNG, 100, out)
            } ?: return false
        } else {
            val dir = File(context.getExternalFilesDir(Environment.DIRECTORY_PICTURES), "Uns-Cards").apply { mkdirs() }
            FileOutputStream(File(dir, filename)).use { out ->
                bmp.compress(Bitmap.CompressFormat.PNG, 100, out)
            }
        }
        true
    }.getOrDefault(false)

    fun shareBitmap(context: Context, bmp: Bitmap, surah: Int, ayah: Int, caption: String) {
        runCatching {
            val dir = File(context.cacheDir, "share_cards").apply { mkdirs() }
            val file = File(dir, String.format(Locale.US, "uns_s%03d_a%03d.png", surah, ayah))
            FileOutputStream(file).use { out -> bmp.compress(Bitmap.CompressFormat.PNG, 100, out) }
            val uri = FileProvider.getUriForFile(context, "${context.packageName}.fileprovider", file)
            val intent = Intent(Intent.ACTION_SEND).apply {
                type = "image/png"
                putExtra(Intent.EXTRA_STREAM, uri)
                putExtra(Intent.EXTRA_TEXT, caption)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            val chooser = Intent.createChooser(intent, "مشاركة بطاقة الآية").apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            context.startActivity(chooser)
        }
    }
}
