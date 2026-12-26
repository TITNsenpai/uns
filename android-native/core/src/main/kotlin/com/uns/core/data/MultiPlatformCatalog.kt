package com.uns.core.data

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.util.Locale
import java.util.concurrent.TimeUnit

object MultiPlatformCatalog {
    private val json = Json { ignoreUnknownKeys = true }
    private val http = OkHttpClient.Builder()
        .connectTimeout(8, TimeUnit.SECONDS)
        .readTimeout(15, TimeUnit.SECONDS)
        .build()

    private const val CACHE_FILE = "reciters_catalog_v10.json"
    private val LEGACY_CACHE_FILES = listOf("reciters_catalog_v8.json", "reciters_catalog_v9.json")
    private const val MP3QURAN_V3 = "https://www.mp3quran.net/api/v3/reciters?language=ar"
    private const val MP3QURAN_TIMING_READS = "https://www.mp3quran.net/api/v3/ayat_timing/reads"
    private const val MP3QURAN_V4 = "https://api.mp3quran.net/v4/recitations"
    private const val ISLAMIC_NETWORK_INFO = "https://cdn.islamic.network/quran/info/by-surah/info.json"

    private val PORTRAIT_MAP: List<Pair<String, String>> = listOf(
        "الحصري" to "reciters/husary.jpg",
        "عبدالباسط" to "reciters/abdulbasit.jpg",
        "المنشاوي" to "reciters/minshawi.jpg",
        "مصطفى إسماعيل" to "reciters/mustafa.jpg",
        "الطبلاوي" to "reciters/tablawi.jpg",
        "البنا" to "reciters/banna.jpg",
        "رفعت" to "reciters/muhammad_refaat.jpg",
        "السديس" to "reciters/sudais.jpg",
        "الشريم" to "reciters/shuraim.jpg",
        "العفاسي" to "reciters/afasy.jpg",
        "المعيقلي" to "reciters/muaiqly.jpg",
        "الحذيفي" to "reciters/hudhaify.jpg",
        "علي جابر" to "reciters/alijaber.jpg",
        "محمد أيوب عاصف" to "reciters/qf_mohammad-ayyub-asif-gb.jpg",
        "محمد أيوب" to "reciters/ayyub.jpg",
        "الدوسري" to "reciters/dosari.jpg",
        "القطامي" to "reciters/qatami.jpg",
        "الغامدي" to "reciters/ghamdi.jpg",
        "العجمي" to "reciters/ajmi.jpg",
        "الجهني" to "reciters/juhany.jpg",
        "البدير" to "reciters/budair.jpg",
        "بليلة" to "reciters/baleela.jpg",
        "جبريل" to "reciters/jibreel.jpg",
        "المطرود" to "reciters/matrood.jpg",
        "الشاطري" to "reciters/shatri.jpg",
        "فارس عباد" to "reciters/abbad.jpg",
        "إدريس أبكر" to "reciters/abkar.jpg",
        "صوفي" to "reciters/sufi.jpg",
        "الكردي" to "reciters/kurdi.jpg",
        "هاني الرفاعي" to "reciters/hani_rifai.jpg",
        "اللحيدان" to "reciters/luhaidan.jpg",
        "بوخاطر" to "reciters/bukhatir.jpg",
        "بو خاطر" to "reciters/bukhatir.jpg",
        "الأخضر" to "reciters/akhdar.jpg",
        "الزين محمد" to "reciters/alzain.jpg",
        "الكلباني" to "reciters/kalbani.jpg",
        "بصفر" to "reciters/basfar.jpg",
        "المحيسني" to "reciters/muhaisny.jpg",
        "الصائغ" to "reciters/sayegh.jpg",
        "الصايغ" to "reciters/sayegh.jpg",
        "نبيل الرفاعي" to "reciters/nabil_rifai.jpg",
        "إسلام صبحي" to "reciters/qf_islam-sobhi-eg.jpg",
        "عبدالرحمن مسعد" to "reciters/qf_abdul-rahman-mossad-eg.jpg",
        "عمر هشام العربي" to "reciters/qf_omar-hisham-al-arabi-eg.jpg",
        "نورين محمد صديق" to "reciters/qf_noreen-muhammad-siddiq-sd.jpg",
        "أحمد النفيس" to "reciters/qf_ahmad-al-nufais-kw.jpg",
        "وديع" to "reciters/qf_wadi-al-yamani-ye.jpg",
        "خالد الجليل" to "reciters/qf_khalid-al-jileel-sa.jpg",
        "عبدالعزيز سحيم" to "reciters/qf_abdulaziz-al-sheim-dz.jpg",
        "هزاع البلوشي" to "reciters/hazza.jpg",
        "يونس اسويلص" to "reciters/qf_younes-souilass-ma.jpg",
        "يوسف الدغوش" to "reciters/qf_youssef-edghouch-ma.jpg",
        "أيمن رشدي سويد" to "reciters/qf_ayman-rushdi-suwaid-sy.jpg",
        "فاتح سفرجيك" to "reciters/qf_fatih-seferagic-us.jpg",
        "عمر بن ضياء الدين" to "reciters/qf_omar-bn-diaaaldeen-eg.jpg",
        "عبيدة موفق" to "reciters/qf_obaida-muafaq-iq.jpg",
        "عبدالرحمن الزواوي" to "reciters/qf_abdelrahman-el-zwawy-eg.jpg",
        "عبدالباسط قوبيلوف" to "reciters/qf_abdulbasit-qobilov-uz.jpg",
        "عبدالله البخاري" to "reciters/qf_abdullah-bukhari-in.jpg",
        "أحمد ماغوميدكاميلوف" to "reciters/qf_ahmad-magomedkamilov-ru-da.jpg",
        "أحمد كاسب" to "reciters/qf_ahmed-kaseb-eg.jpg",
        "علاء عقل" to "reciters/qf_alaa-aqel-eg.jpg",
        "عليجون فيض الله" to "reciters/qf_alijon-fayzulloh-uz.jpg",
        "أربي الشيشاني" to "reciters/qf_arbi-ash-shishani-ru-ce.jpg",
        "دانيور فايز" to "reciters/qf_doniyor-fayz-uz.jpg",
        "حاتم فريد الواعر" to "reciters/qf_hatem-fareed-al-waer-eg.jpg",
        "إخلاص صالح" to "reciters/qf_ihlas-salih-kz.jpg",
        "مهدي الشيشاني" to "reciters/qf_mahdi-ash-shishani-ru-ce.jpg",
        "محمدلائق أمينوف" to "reciters/qf_muhammadloiq-aminov-uz.jpg",
        "صراط الله راؤوبوف" to "reciters/qf_siratullo-raupov-tj.jpg",
        "إرغين كوماروف" to "reciters/qf_yergen-kumarov-kz.jpg",
        "إركنبيك شوكاي" to "reciters/qf_yerkinbek-shoqai-kz.jpg",
    )

    private val ISLAMIC_NETWORK_MAP: Map<String, Pair<String, String>> = mapOf(
        "ar.alafasy" to ("مشاري العفاسي" to "murattal"),
        "ar.misharyrashidalafasy" to ("مشاري العفاسي" to "murattal"),
        "ar.abdulbasitmurattal" to ("عبدالباسط عبدالصمد" to "murattal"),
        "ar.abdulbasitmujawwad" to ("عبدالباسط عبدالصمد" to "mujawwad"),
        "ar.muhammadsiddiqalminshawimujawwad" to ("محمد صديق المنشاوي" to "mujawwad"),
        "ar.mohamedtablawi" to ("محمد الطبلاوي" to "murattal"),
        "ar.saudalshuraim" to ("سعود الشريم" to "murattal"),
        "ar.nasseralqatami" to ("ناصر القطامي" to "murattal"),
        "ar.ahmedalajmi" to ("أحمد بن علي العجمي" to "murattal"),
        "ar.ahmadalnufais" to ("أحمد النفيس" to "murattal"),
        "ar.abdullahalmatrood" to ("عبدالله المطرود" to "murattal"),
        "ar.abdullahawadaljuhani" to ("عبدالله عواد الجهني" to "murattal"),
        "ar.abdullahbasfar" to ("عبدالله بصفر" to "murattal"),
        "ar.abdurrasheedsufisoosi" to ("عبدالرشيد صوفي" to "السوسي"),
        "ar.abdurrasheedsufishubahanasim" to ("عبدالرشيد صوفي" to "شعبة"),
    )

    fun resolvePortraitAsset(name: String): String? {
        val norm = normalizeName(name)
        return PORTRAIT_MAP.firstOrNull { (k, _) -> norm.contains(normalizeName(k)) }?.second
    }

    private fun normalizeName(raw: String): String =
        raw.trim()
            .replace("عبد الباسط", "عبدالباسط")
            .replace("عبد الصمد", "عبدالصمد")
            .replace("عبد الرحمن", "عبدالرحمن")
            .replace("عبد الله", "عبدالله")
            .replace("عبد الرشيد", "عبدالرشيد")
            .replace("عبد العزيز", "عبدالعزيز")
            .replace("عبد المحسن", "عبدالمحسن")
            .replace("عبد الباري", "عبدالباري")
            .replace("المعيقلى", "المعيقلي")
            .replace("الشاطرى", "الشاطري")
            .replace("مشاري بن راشد العفاسي", "مشاري العفاسي")
            .replace("مشاري راشد العفاسي", "مشاري العفاسي")
            .replace("أ", "ا").replace("إ", "ا").replace("آ", "ا").replace("ة", "ه").replace("ى", "ي")

    /**
     * Formats Surah MP3 URL across ALL supported hosting platforms:
     * - unpadded (`1.mp3`): Islamic Network, The-Quran-Project, Quran.com QDC
     * - padded (`001.mp3`): mp3quran, QuranicAudio, Archive.org
     */
    fun formatSurahUrl(serverOrTemplate: String, surah: Int): String {
        val trimmed = serverOrTemplate.trim()
        if (trimmed.isEmpty()) return ""
        val padded = String.format(Locale.US, "%03d", surah)
        if (trimmed.contains("{surah:03}")) return trimmed.replace("{surah:03}", padded)
        if (trimmed.contains("{surah}")) return trimmed.replace("{surah}", surah.toString())
        val base = if (trimmed.endsWith("/")) trimmed else "$trimmed/"
        val unpadded = base.contains("cdn.islamic.network/quran/audio-surah/") ||
            base.contains("The-Quran-Project/Quran-Audio-Chapters/") ||
            base.contains("download.quranicaudio.com/qdc/")
        return if (unpadded) "$base$surah.mp3" else "$base$padded.mp3"
    }

    fun buildSurahUrls(reciter: Reciter, surah: Int, localFile: File? = null): List<String> {
        val out = LinkedHashSet<String>()
        if (localFile != null && localFile.exists() && localFile.length() > 1024L) {
            out.add(localFile.toURI().toString())
        }
        reciter.qaFileMap[surah.toString()]?.let { file ->
            val base = if (reciter.server.endsWith("/")) reciter.server else "${reciter.server}/"
            out.add("$base$file")
        }
        if (!reciter.server.contains("media.quranify.pro")) {
            formatSurahUrl(reciter.server, surah).takeIf { it.isNotEmpty() }?.let(out::add)
        }
        for (fb in reciter.fallbackServers) {
            if (fb.contains("media.quranify.pro")) continue
            formatSurahUrl(fb, surah).takeIf { it.isNotEmpty() }?.let(out::add)
        }
        val qfSrv = reciter.qfServer
        val qfFile = reciter.qfFileMap[surah.toString()]
        if (!qfSrv.isNullOrBlank() && !qfFile.isNullOrBlank()) {
            val base = if (qfSrv.endsWith("/")) qfSrv else "$qfSrv/"
            out.add("$base$qfFile")
        }
        return out.toList()
    }

    fun isAllowedAudioUrl(url: String): Boolean {
        if (!url.startsWith("https://")) return false
        val uri = runCatching { java.net.URI(url) }.getOrNull() ?: return false
        val host = uri.host?.lowercase() ?: return false
        val path = uri.path ?: ""
        return host == "mp3quran.net" || host.endsWith(".mp3quran.net") ||
            host == "download.quranicaudio.com" || host == "mirrors.quranicaudio.com" ||
            host == "verses.quran.com" || host == "audio.qurancdn.com" ||
            host == "cdn.islamic.network" || host == "everyayah.com" || host.endsWith(".everyayah.com") ||
            host == "media.quranify.pro" ||
            host == "archive.org" || host.endsWith(".archive.org") ||
            (host == "raw.githubusercontent.com" && path.startsWith("/The-Quran-Project/Quran-Audio-Chapters/"))
    }

    fun fallbackReciters(): List<Reciter> {
        val all = (1..114).toList()
        fun r(
            id: String, name: String, style: String, rt: String, rtLabel: String,
            rw: String, server: String, fb: List<String>, tid: Long? = null, qc: Int? = null,
            surahs: List<Int> = all,
        ) = Reciter(
            id = id, name = name, style = style, readingType = rt, readingTypeLabel = rtLabel,
            riwaya = rw, server = server, fallbackServers = fb, surahs = surahs,
            timingId = tid, quranComId = qc, photoAsset = resolvePortraitAsset(name),
        )
        return listOf(
            r("118_118", "محمود خليل الحصري", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/mahmoud-husary/r1/",
                listOf("https://server13.mp3quran.net/husr/", "https://download.quranicaudio.com/qdc/khalil_al_husary/murattal/"),
                118, 6),
            r("123_123", "مشاري العفاسي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/mishary-alafasy/r1/",
                listOf("https://server8.mp3quran.net/afs/", "https://cdn.islamic.network/quran/audio-surah/128/ar.alafasy/", "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/1/"),
                123, 7),
            r("112_112", "محمد صديق المنشاوي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/muhammad-minshawi/r1/",
                listOf("https://server10.mp3quran.net/minsh/", "https://download.quranicaudio.com/qdc/siddiq_minshawi/murattal/"),
                112, 9),
            r("112_113", "محمد صديق المنشاوي", "حفص عن عاصم - المصحف المجود", "mujawwad", "المصحف المجود", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/muhammad-minshawi/r2/",
                listOf("https://cdn.islamic.network/quran/audio-surah/128/ar.muhammadsiddiqalminshawimujawwad/", "https://download.quranicaudio.com/qdc/siddiq_minshawi/mujawwad/"),
                null, 8),
            r("51_51", "عبدالباسط عبدالصمد", "حفص عن عاصم - المصحف المجود", "mujawwad", "المصحف المجود", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/abdulbasit-abdulsamad/r1/",
                listOf("https://server7.mp3quran.net/basit/Almusshaf-Al-Mojawwad/", "https://cdn.islamic.network/quran/audio-surah/128/ar.abdulbasitmujawwad/"),
                51, 1),
            r("51_53", "عبدالباسط عبدالصمد", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/abdulbasit-abdulsamad/r3/",
                listOf("https://server7.mp3quran.net/basit/", "https://cdn.islamic.network/quran/audio-surah/128/ar.abdulbasitmurattal/"),
                53, 2),
            r("92_92", "ياسر الدوسري", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/yasser-dosari/r1/",
                listOf("https://server11.mp3quran.net/yasser/", "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/4/"),
                92, 97),
            r("86_86", "ناصر القطامي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/nasser-qatami/r1/",
                listOf("https://server6.mp3quran.net/qtm/", "https://cdn.islamic.network/quran/audio-surah/128/ar.nasseralqatami/", "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/3/"),
                86, null),
            r("31_31", "سعود الشريم", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/saud-shuraim/r1/",
                listOf("https://server7.mp3quran.net/shur/", "https://cdn.islamic.network/quran/audio-surah/128/ar.saudalshuraim/"),
                31, 10),
            r("54_54", "عبدالرحمن السديس", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/abdulrahman-sudais/r1/",
                listOf("https://server11.mp3quran.net/sds/"),
                54, 3),
            r("102_102", "ماهر المعيقلي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/maher-muaiqly/r1/",
                listOf("https://server12.mp3quran.net/maher/"),
                null, null),
            r("12_12", "إدريس أبكر", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/idrees-abkar/r1/",
                listOf("https://server6.mp3quran.net/abkr/"),
                12, null),
            r("253_253", "إسلام صبحي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/islam-sobhi/r1/",
                emptyList(),
                null, null),
            r("30_30", "سعد الغامدي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/saad-ghamdi/r1/",
                emptyList(),
                30, null),
            r("4_4", "أبو بكر الشاطري", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/abubakr-shatri/r1/",
                listOf("https://server11.mp3quran.net/shatri/", "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/2/"),
                4, 4),
            r("89_89", "هاني الرفاعي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/hani-rifai/r1/",
                listOf("https://server8.mp3quran.net/hani/", "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/5/"),
                89, 5),
            r("106_106", "محمد الطبلاوي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://cdn.mp3quran.net/audio/muhammad-tablawi/r1/",
                listOf("https://cdn.islamic.network/quran/audio-surah/128/ar.mohamedtablawi/"),
                106, null),
            r("cur_omar_hisham", "عمر هشام العربي", "الترتيل الهادئ الخاشع", "murattal", "المصحف المرتل", "حفص عن عاصم",
                "https://archive.org/download/alfirdwsiy1433_gmail_116_201457447457577457472477245747457777/",
                listOf("https://archive.org/download/omar-hisham-al-arabi/"),
                surahs = listOf(1,12,14,16,17,18,19,20,22,25,32,36,40,44,49,50,51,52,53,54,55,56,58,59,61,62,66,67,68,69,70,71,72,73,75,76,77,78,79,80,81,82,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,109,110,111,112,113,114)),
        )
    }

    private fun fetchString(url: String): String? = runCatching {
        val req = Request.Builder().url(url).build()
        http.newCall(req).execute().use { resp ->
            if (resp.isSuccessful) resp.body?.string() else null
        }
    }.getOrNull()

    private fun classifyStyle(mName: String): Triple<String, String, String> {
        val rt = when {
            mName.contains("مجود") || mName.contains("المجود") -> "mujawwad"
            mName.contains("معلم") || mName.contains("المعلم") -> "muallim"
            mName.contains("تراويح") -> "taraweeh"
            mName.contains("نادرة") || mName.contains("1967") -> "special"
            else -> "murattal"
        }
        val rtLabel = when (rt) {
            "mujawwad" -> "المصحف المجود"
            "muallim" -> "المصحف المعلم"
            "taraweeh" -> "تراويح"
            "special" -> "تسجيلات نادرة"
            else -> "المصحف المرتل"
        }
        val riwaya = when {
            mName.contains("ورش") -> "ورش عن نافع"
            mName.contains("قالون") -> "قالون عن نافع"
            mName.contains("الدوري") -> "الدوري عن أبي عمرو"
            mName.contains("السوسي") -> "السوسي عن أبي عمرو"
            mName.contains("شعبة") -> "شعبة عن عاصم"
            mName.contains("خلف") -> "خلف عن حمزة"
            mName.contains("البزي") || mName.contains("قنبل") -> "البزي وقنبل عن ابن كثير"
            else -> "حفص عن عاصم"
        }
        return Triple(rt, rtLabel, riwaya)
    }

    private fun loadBundledQuranify(context: Context): List<Reciter> = runCatching {
        val raw = context.assets.open("data/quranify_catalog.json").bufferedReader(Charsets.UTF_8).use { it.readText() }
        val arr = json.parseToJsonElement(raw).jsonArray
        arr.mapNotNull { el ->
            val obj = el.jsonObject
            val id = obj["id"]?.jsonPrimitive?.content?.trim().orEmpty()
            val name = obj["name"]?.jsonPrimitive?.content?.trim().orEmpty()
            val serverRaw = obj["server"]?.jsonPrimitive?.content?.trim().orEmpty()
            if (id.isEmpty() || name.isEmpty() || !serverRaw.startsWith("https://media.quranify.pro/")) return@mapNotNull null
            val server = if (serverRaw.endsWith("/")) serverRaw else "$serverRaw/"
            val style = obj["style"]?.jsonPrimitive?.content?.trim().orEmpty().ifEmpty { "حفص عن عاصم - مرتل — Quranify" }
            val country = obj["country"]?.jsonPrimitive?.content?.trim().orEmpty()
            val mapObj = obj["qaFileMap"]?.jsonObject ?: return@mapNotNull null
            val fmap = HashMap<String, String>(mapObj.size)
            for ((k, v) in mapObj) {
                val fn = v.jsonPrimitive.content
                if (fn.endsWith(".mp3")) fmap[k] = fn
            }
            val surahs = obj["surahs"]?.jsonArray.orEmpty()
                .mapNotNull { it.jsonPrimitive.intOrNull?.takeIf { n -> n in 1..114 && fmap.containsKey(n.toString()) } }
                .distinct()
                .sorted()
            if (surahs.isEmpty()) return@mapNotNull null
            val (rt, rtLabel, riwaya) = classifyStyle(style)
            Reciter(
                id = id,
                name = name,
                style = style,
                readingType = rt,
                readingTypeLabel = rtLabel,
                riwaya = riwaya,
                era = "recent",
                eraLabel = if (country.isEmpty()) "Quranify.pro" else "Quranify • $country",
                server = server,
                fallbackServers = emptyList(),
                surahs = surahs,
                qaFileMap = fmap,
                photoAsset = resolvePortraitAsset(name),
            )
        }
    }.getOrDefault(emptyList())

    private fun mergeQuranify(
        results: MutableList<Reciter>,
        qfItems: List<Reciter>,
        nameMirrors: Map<Triple<String, String, String>, List<Pair<String, Set<Int>>>>,
    ) {
        for (qf in qfItems) {
            val qfNorm = normalizeName(qf.name)
            val covered = HashSet<Int>()
            for (i in results.indices) {
                val item = results[i]
                if (normalizeName(item.name) == qfNorm && item.readingType == qf.readingType && item.riwaya == qf.riwaya) {
                    covered.addAll(item.surahs)
                    if (item.qfServer == null) {
                        results[i] = item.copy(qfServer = qf.server, qfFileMap = qf.qaFileMap)
                    }
                }
            }
            val allCovered = qf.surahs.all { covered.contains(it) }
            if (!allCovered && results.none { it.id == qf.id }) {
                val fb = if (qf.readingType == "murattal" && qf.riwaya == "حفص عن عاصم") {
                    val qfSet = qf.surahs.toSet()
                    nameMirrors[Triple(qfNorm, qf.readingType, qf.riwaya)]
                        ?.filter { (u, cov) -> !u.contains("media.quranify.pro") && cov.containsAll(qfSet) }
                        ?.take(2)
                        ?.map { it.first }
                        .orEmpty()
                } else {
                    emptyList()
                }
                results.add(if (fb.isEmpty()) qf else qf.copy(fallbackServers = fb))
            }
        }
    }

    suspend fun loadOrFetchCatalog(context: Context): List<Reciter> = withContext(Dispatchers.IO) {
        for (oldName in LEGACY_CACHE_FILES) {
            val old = File(context.filesDir, oldName)
            if (old.exists()) runCatching { old.delete() }
        }
        val cache = File(context.filesDir, CACHE_FILE)
        val staleCached = if (cache.exists()) {
            runCatching { json.decodeFromString<List<Reciter>>(cache.readText()) }.getOrNull()?.takeIf { it.isNotEmpty() }
        } else {
            null
        }
        if (staleCached != null && staleCached.size >= 150 && System.currentTimeMillis() - cache.lastModified() < 7L * 86_400_000L) {
            return@withContext staleCached.distinctBy { it.id }
        }

        val qfBundled = loadBundledQuranify(context)
        val mp3Raw = fetchString(MP3QURAN_V3) ?: run {
            val base = (staleCached?.distinctBy { it.id } ?: fallbackReciters()).toMutableList()
            mergeQuranify(base, qfBundled, emptyMap())
            return@withContext base.distinctBy { it.id }
        }
        val readsRaw = fetchString(MP3QURAN_TIMING_READS)
        val v4Raw = fetchString(MP3QURAN_V4)
        val inRaw = fetchString(ISLAMIC_NETWORK_INFO)

        val timingMap = HashMap<String, Long>()
        if (readsRaw != null) {
            runCatching {
                for (el in json.parseToJsonElement(readsRaw).jsonArray) {
                    val obj = el.jsonObject
                    val id = obj["id"]?.jsonPrimitive?.longOrNull ?: continue
                    val folder = obj["folder_url"]?.jsonPrimitive?.content?.trimEnd('/') ?: continue
                    timingMap[folder] = id
                }
            }
        }

        val v4Mirrors = HashMap<String, MutableList<String>>()
        if (v4Raw != null) {
            runCatching {
                val arr = json.parseToJsonElement(v4Raw).jsonObject["data"]?.jsonArray ?: JsonArray(emptyList())
                for (el in arr) {
                    val obj = el.jsonObject
                    val rName = obj["reciter"]?.jsonObject?.get("name")?.jsonPrimitive?.content ?: continue
                    val base = obj["audio"]?.jsonObject?.get("base")?.jsonPrimitive?.content?.trim() ?: continue
                    if (base.startsWith("https://")) {
                        val norm = normalizeName(rName)
                        v4Mirrors.getOrPut(norm) { mutableListOf() }.let { list ->
                            val s = if (base.endsWith("/")) base else "$base/"
                            if (!list.contains(s)) list.add(s)
                        }
                    }
                }
            }
        }

        val inEditions = ArrayList<Pair<String, List<Int>>>()
        if (inRaw != null) {
            runCatching {
                val top = json.parseToJsonElement(inRaw).jsonArray.firstOrNull()?.jsonObject?.get("contents")?.jsonArray
                val dir128 = top?.firstOrNull {
                    it.jsonObject["type"]?.jsonPrimitive?.content == "directory" &&
                        it.jsonObject["name"]?.jsonPrimitive?.content == "128"
                }?.jsonObject?.get("contents")?.jsonArray
                for (ed in dir128.orEmpty()) {
                    val edObj = ed.jsonObject
                    val name = edObj["name"]?.jsonPrimitive?.content ?: continue
                    if (!name.startsWith("ar.") || name.contains("translation")) continue
                    val surs = edObj["contents"]?.jsonArray.orEmpty().mapNotNull { f ->
                        val fn = f.jsonObject["name"]?.jsonPrimitive?.content ?: return@mapNotNull null
                        if (!fn.endsWith(".mp3")) return@mapNotNull null
                        fn.removeSuffix(".mp3").toIntOrNull()?.takeIf { it in 1..114 }
                    }.distinct().sorted()
                    if (surs.size >= 10) inEditions.add(name to surs)
                }
            }
        }

        val results = ArrayList<Reciter>(460)
        val recitersArr = runCatching {
            json.parseToJsonElement(mp3Raw).jsonObject["reciters"]?.jsonArray
        }.getOrNull() ?: run {
            val base = (staleCached?.distinctBy { it.id } ?: fallbackReciters()).toMutableList()
            mergeQuranify(base, qfBundled, emptyMap())
            return@withContext base.distinctBy { it.id }
        }

        val nameMirrors = HashMap<Triple<String, String, String>, MutableList<Pair<String, Set<Int>>>>()
        for (el in recitersArr) {
            val rObj = el.jsonObject
            val name = rObj["name"]?.jsonPrimitive?.content?.trim() ?: continue
            val norm = normalizeName(name)
            for (mEl in rObj["moshaf"]?.jsonArray.orEmpty()) {
                val mObj = mEl.jsonObject
                val mName = mObj["name"]?.jsonPrimitive?.content?.trim().orEmpty()
                val srv = mObj["server"]?.jsonPrimitive?.content?.trim() ?: continue
                if (srv.startsWith("https://")) {
                    val (rt, _, riwaya) = classifyStyle(mName)
                    val surs = mObj["surah_list"]?.jsonPrimitive?.content.orEmpty()
                        .split(",")
                        .mapNotNull { it.trim().toIntOrNull()?.takeIf { n -> n in 1..114 } }
                        .toSet()
                    val s = if (srv.endsWith("/")) srv else "$srv/"
                    nameMirrors.getOrPut(Triple(norm, rt, riwaya)) { mutableListOf() }.let { list ->
                        if (list.none { it.first == s }) list.add(s to surs)
                    }
                }
            }
        }

        val fbById = fallbackReciters().associateBy { it.id }

        for (el in recitersArr) {
            val rObj = el.jsonObject
            val recId = rObj["id"]?.jsonPrimitive?.intOrNull ?: continue
            val name = rObj["name"]?.jsonPrimitive?.content?.trim() ?: continue
            val norm = normalizeName(name)
            for (mEl in rObj["moshaf"]?.jsonArray.orEmpty()) {
                val mObj = mEl.jsonObject
                val mId = mObj["id"]?.jsonPrimitive?.intOrNull ?: continue
                val mName = mObj["name"]?.jsonPrimitive?.content?.trim().orEmpty()
                val srv = mObj["server"]?.jsonPrimitive?.content?.trim() ?: continue
                if (!srv.startsWith("https://")) continue
                val surahs = mObj["surah_list"]?.jsonPrimitive?.content.orEmpty()
                    .split(",")
                    .mapNotNull { it.trim().toIntOrNull()?.takeIf { n -> n in 1..114 } }
                    .distinct()
                    .sorted()
                if (surahs.isEmpty()) continue
                val primary = if (srv.endsWith("/")) srv else "$srv/"
                val (rt, rtLabel, riwaya) = classifyStyle(mName)
                val fb = LinkedHashSet<String>()
                // Only attach v4 mirrors when reciter matches default Hafs Murattal to avoid cross-riwaya poisoning
                if (rt == "murattal" && riwaya == "حفص عن عاصم") {
                    v4Mirrors[norm]?.take(2)?.forEach { if (it != primary) fb.add(it) }
                }
                for ((ed, _) in inEditions) {
                    val mapHint = ISLAMIC_NETWORK_MAP[ed] ?: continue
                    if (normalizeName(mapHint.first) == norm && (mapHint.second == rt || (rt == "murattal" && riwaya.contains(mapHint.second)))) {
                        fb.add("https://cdn.islamic.network/quran/audio-surah/128/$ed/")
                    }
                }
                val surahSet = surahs.toSet()
                nameMirrors[Triple(norm, rt, riwaya)]
                    ?.filter { (u, cov) -> u != primary && cov.containsAll(surahSet) }
                    ?.take(2)
                    ?.forEach { (u, _) -> fb.add(u) }
                fbById["${recId}_$mId"]?.fallbackServers?.forEach { if (it != primary) fb.add(it) }

                results.add(
                    Reciter(
                        id = "${recId}_$mId",
                        name = name,
                        style = mName,
                        readingType = rt,
                        readingTypeLabel = rtLabel,
                        riwaya = riwaya,
                        server = primary,
                        fallbackServers = fb.toList(),
                        surahs = surahs,
                        timingId = timingMap[srv.trimEnd('/')] ?: fbById["${recId}_$mId"]?.timingId,
                        quranComId = fbById["${recId}_$mId"]?.quranComId,
                        photoAsset = resolvePortraitAsset(name),
                    )
                )
            }
        }

        // Merge verified Quranify.pro reciters & backup mirrors before Archive.org fallback
        mergeQuranify(results, qfBundled, nameMirrors)

        // Add curated Omar Hisham if existing entries do not already cover all of his surahs
        fbById["cur_omar_hisham"]?.let { curOmar ->
            val covered = results.filter { normalizeName(it.name).contains("عمر هشام") }.flatMap { it.surahs }.toSet()
            if (!curOmar.surahs.all { covered.contains(it) }) {
                results.add(curOmar)
            }
        }

        val deduped = results.distinctBy { it.id }
        if (deduped.size >= 100) {
            runCatching { cache.writeText(json.encodeToString(deduped)) }
        }
        if (deduped.isEmpty()) (staleCached?.distinctBy { it.id } ?: fallbackReciters()) else deduped
    }
}
