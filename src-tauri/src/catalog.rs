use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

const MP3QURAN_RECITERS_API: &str = "https://www.mp3quran.net/api/v3/reciters?language=ar";
const MP3QURAN_TIMING_READS_API: &str = "https://www.mp3quran.net/api/v3/ayat_timing/reads";
const MP3QURAN_V4_RECITATIONS_API: &str = "https://api.mp3quran.net/v4/recitations";
const QURANICAUDIO_QARIS_API: &str = "https://quranicaudio.com/api/qaris";
const ISLAMIC_NETWORK_BY_SURAH_API: &str = "https://cdn.islamic.network/quran/info/by-surah/info.json";
const ALQURAN_AUDIO_EDITIONS_API: &str = "https://api.alquran.cloud/v1/edition/format/audio";
const QURANIFY_CATALOG_JSON: &str = include_str!("../../src/data/quranify_catalog.json");

/// Parses the bundled Quranify.pro static catalog (extracted from public `Allow: /` pages).
pub fn parse_quranify_catalog() -> Vec<Value> {
    serde_json::from_str::<Vec<Value>>(QURANIFY_CATALOG_JSON).unwrap_or_default()
}

/// Dual-mode merge of Quranify.pro (`media.quranify.pro`) entries into `compact`:
/// - Attaches `qfServer` + `qfFileMap` as an automatic backup mirror onto existing matching
///   `(normalized_name, readingType, riwaya)` entries (zero duplicate cards).
/// - Adds standalone `qf_<rid>_<mid>` entries whenever Quranify offers an exclusive reciter,
///   a new reading style/riwaya, or surahs not already covered by existing entries.
/// Returns `(standalone_added, existing_mirrored)`.
pub fn merge_quranify_into_catalog(
    compact: &mut Vec<Value>,
    name_mirrors: &HashMap<String, Vec<String>>,
) -> (usize, usize) {
    let mut added = 0usize;
    let mut mirrored = 0usize;
    for qf in parse_quranify_catalog() {
        let id = qf["id"].as_str().unwrap_or("").trim();
        let raw_name = qf["name"].as_str().unwrap_or("").trim();
        let norm_name = normalize_reciter_display_name(raw_name);
        let server_raw = qf["server"].as_str().unwrap_or("").trim();
        if id.is_empty() || norm_name.is_empty() || !server_raw.starts_with("https://media.quranify.pro/") {
            continue;
        }
        let server = format!("{}/", server_raw.trim_end_matches('/'));
        let style = qf["style"].as_str().unwrap_or("حفص عن عاصم - مرتل — Quranify").trim();
        let country = qf["country"].as_str().unwrap_or("").trim();
        let Some(qa_file_map) = qf["qaFileMap"].as_object().cloned() else {
            continue;
        };
        let mut qf_surahs: Vec<u16> = qf["surahs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_u64().map(|n| n as u16))
            .filter(|n| (1..=114).contains(n) && qa_file_map.contains_key(&n.to_string()))
            .collect();
        qf_surahs.sort_unstable();
        qf_surahs.dedup();
        if qf_surahs.is_empty() {
            continue;
        }
        let (reading_type, reading_type_label, riwaya) = classify_reading_metadata(style, None, None);

        let mut covered_surahs: HashSet<u16> = HashSet::new();
        let mut attached_any = false;
        for item in compact.iter_mut() {
            let item_name = normalize_reciter_display_name(item["name"].as_str().unwrap_or(""));
            if item_name != norm_name
                || item["readingType"].as_str() != Some(reading_type)
                || item["riwaya"].as_str() != Some(riwaya)
            {
                continue;
            }
            if let Some(arr) = item["surahs"].as_array() {
                for s in arr.iter().filter_map(|v| v.as_u64().map(|n| n as u16)) {
                    covered_surahs.insert(s);
                }
            }
            if item.get("qfServer").and_then(|v| v.as_str()).is_none() {
                item["qfServer"] = Value::String(server.clone());
                item["qfFileMap"] = Value::Object(qa_file_map.clone());
                attached_any = true;
            }
        }
        if attached_any {
            mirrored += 1;
        }

        let fully_covered = qf_surahs.iter().all(|s| covered_surahs.contains(s));
        if !fully_covered && !compact.iter().any(|item| item["id"].as_str() == Some(id)) {
            let mut fallback_servers: Vec<String> = Vec::new();
            if reading_type == "murattal" && riwaya == "حفص عن عاصم" {
                if let Some(list) = name_mirrors.get(&norm_name) {
                    for s in list.iter().filter(|s| !s.contains("media.quranify.pro")).take(2) {
                        if !fallback_servers.contains(s) {
                            fallback_servers.push(s.clone());
                        }
                    }
                }
            }
            let era_label = if country.is_empty() {
                "Quranify.pro".to_string()
            } else {
                format!("Quranify • {country}")
            };
            compact.push(json!({
                "id": id,
                "name": norm_name,
                "style": style,
                "readingType": reading_type,
                "readingTypeLabel": reading_type_label,
                "riwaya": riwaya,
                "server": server,
                "fallbackServers": fallback_servers,
                "surahs": qf_surahs,
                "qaFileMap": Value::Object(qa_file_map),
                "timingId": Value::Null,
                "era": "recent",
                "eraLabel": era_label,
                "qaQariId": Value::Null
            }));
            added += 1;
        }
    }
    (added, mirrored)
}

pub async fn fetch_json(url: &str) -> Result<Value, String> {
    let resp = reqwest::get(url).await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let body = resp.text().await.map_err(|e| e.to_string())?;
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

/// Resolves exact Surah-to-filename map for partial QuranicAudio collections via QuranCDN.
pub async fn fetch_qa_surahs_map(qa_id: i64) -> Result<Value, String> {
    let url = format!(
        "https://api.qurancdn.com/api/qdc/audio/reciters/{}/audio_files",
        qa_id
    );
    let data = fetch_json(&url).await?;
    let mut map = serde_json::Map::new();
    for item in data["audio_files"].as_array().into_iter().flatten() {
        if let (Some(ch), Some(audio_url)) = (item["chapter_id"].as_i64(), item["audio_url"].as_str()) {
            if (1..=114).contains(&ch) {
                if let Some(filename) = audio_url.rsplit('/').next().filter(|s| !s.is_empty()) {
                    map.insert(ch.to_string(), Value::String(filename.to_string()));
                }
            }
        }
    }
    Ok(Value::Object(map))
}

/// Converts a Hijri year (e.g. 1430) to approximate Gregorian year (e.g. 2009).
pub fn hijri_to_approx_gregorian(hijri: u16) -> u16 {
    ((hijri as f64) * 0.970224 + 621.564).round() as u16
}

/// Classifies any recording's reading style (المرتل، المجود، المعلم، التراويح، نادر/مميز) and Riwaya.
pub fn classify_reading_metadata(
    style: &str,
    moshaf_type: Option<i64>,
    qa_section: Option<i64>,
) -> (&'static str, &'static str, &'static str) {
    let lower = style.to_ascii_lowercase();

    let (reading_type, reading_type_label) = if style.contains("المجود")
        || style.contains("مجود")
        || lower.contains("mujawwad")
        || moshaf_type == Some(12)
    {
        ("mujawwad", "المصحف المجود (التجويد)")
    } else if style.contains("المعلم")
        || style.contains("معلم")
        || style.contains("أطفال")
        || style.contains("اطفال")
        || lower.contains("muallam")
        || lower.contains("muallim")
        || lower.contains("children")
        || moshaf_type == Some(13)
    {
        ("muallim", "المصحف المعلم (تعليمي)")
    } else if style.contains("تراويح")
        || style.contains("التراويح")
        || style.contains("الحرم")
        || style.contains("النبوي")
        || style.contains("قباء")
        || lower.contains("taraweeh")
        || qa_section == Some(2)
    {
        ("taraweeh", "تراويح والحرمين")
    } else if style.contains("مميزة")
        || style.contains("الإذاعة")
        || style.contains("نادرة")
        || style.contains("نوادر")
        || style.contains("1967")
        || style.contains("1387")
        || style.contains("إصدار")
        || style.contains("ستديو")
        || style.contains("الأستوديو")
        || style.contains("غير مكتمل")
        || style.contains("متنوعة")
        || style.contains("مختارات")
        || moshaf_type == Some(14)
        || moshaf_type == Some(120)
    {
        ("special", "تسجيلات إذاعية ونادرة")
    } else {
        ("murattal", "المصحف المرتل (الترتيل)")
    };

    let riwaya = if style.contains("ورش") || lower.contains("warsh") {
        "ورش عن نافع"
    } else if style.contains("قالون") || lower.contains("qaloon") {
        "قالون عن نافع"
    } else if style.contains("أبو الحارث") || style.contains("أبي الحارث") || lower.contains("al7arith") {
        "أبو الحارث عن الكسائي"
    } else if style.contains("الدوري عن الكسائي") || style.contains("الكسائي") {
        "الدوري عن الكسائي"
    } else if style.contains("الدوري") || style.contains("دوري") || lower.contains("doori") {
        "الدوري عن أبي عمرو"
    } else if style.contains("السوسي") || lower.contains("soosi") {
        "السوسي عن أبي عمرو"
    } else if style.contains("شعبة") || lower.contains("shu") {
        "شعبة عن عاصم"
    } else if style.contains("خلف") || lower.contains("khalaf") {
        "خلف عن حمزة"
    } else if style.contains("البزي") || style.contains("قنبل") {
        "البزي وقنبل عن ابن كثير"
    } else if style.contains("ابن ذكوان") || style.contains("هشام") {
        "هشام وابن ذكوان عن ابن عامر"
    } else if style.contains("يعقوب") || style.contains("رويس") || style.contains("روح") {
        "يعقوب الحضرمي (رويس وروح)"
    } else if style.contains("ابن جماز") || style.contains("أبي جعفر") {
        "ابن جماز عن أبي جعفر"
    } else {
        "حفص عن عاصم"
    };

    (reading_type, reading_type_label, riwaya)
}

/// Normalizes Arabic reciter display names across mp3quran & QuranicAudio so variants group cleanly.
fn normalize_reciter_display_name(raw: &str) -> String {
    let s = raw
        .trim()
        .replace("عبد الباسط", "عبدالباسط")
        .replace("عبد الصمد", "عبدالصمد")
        .replace("عبد الرشيد", "عبدالرشيد")
        .replace("عبد الرحمن", "عبدالرحمن")
        .replace("عبد الله", "عبدالله")
        .replace("عبد المحسن", "عبدالمحسن")
        .replace("عبد الباري", "عبدالباري")
        .replace("عبد العزيز", "عبدالعزيز")
        .replace("عبد الودود", "عبدالودود")
        .replace("عبد الرزاق", "عبدالرزاق")
        .replace("عبد المنعم", "عبدالمنعم")
        .replace("المعيقلى", "المعيقلي")
        .replace("الشاطرى", "الشاطري")
        .replace("العزاوى", "العزاوي")
        .replace("عليلى", "عليلي")
        .replace("مشاري بن راشد العفاسي", "مشاري العفاسي")
        .replace("مشاري راشد العفاسي", "مشاري العفاسي")
        .replace("صلح بوخاطر", "صلاح بوخاطر")
        .replace("صلح البدير", "صلاح البدير")
        .replace("صلح الهاشم", "صلاح الهاشم")
        .replace("عبدالعزيز الحمد", "عبدالعزيز الأحمد")
        .replace("حامد سنان", "حمد سنان");
    s.trim().to_string()
}

/// Parses compound Arabic names from QuranicAudio like "محمد صديق المنشاوي - مجود".
fn split_qa_arabic_name_and_style(raw_ar: &str) -> (String, Option<String>) {
    let trimmed = raw_ar.trim();
    if let Some((left, right)) = trimmed.split_once(" - ") {
        let name = normalize_reciter_display_name(left.trim_start_matches("الشيخ ").trim());
        let suffix = right.trim();
        let style = match suffix {
            "مرتل" => "حفص عن عاصم - مرتل".to_string(),
            "مجود" => "حفص عن عاصم - المصحف المجود".to_string(),
            "ورش" => "ورش عن نافع - مرتل".to_string(),
            "السوسي" => "السوسي عن أبي عمرو - مرتل".to_string(),
            "خلف" => "خلف عن حمزة - مرتل".to_string(),
            "دوري" => "الدوري عن أبي عمرو - مرتل".to_string(),
            _ => suffix.to_string(),
        };
        return (name, Some(style));
    }
    if trimmed.contains("معلم") && trimmed.contains("الحصري") {
        let style = if trimmed.contains("اطفال") || trimmed.contains("أطفال") {
            "المصحف المعلم (مع ترديد الأطفال)".to_string()
        } else {
            "حفص عن عاصم - المصحف المعلم".to_string()
        };
        return ("محمود خليل الحصري".to_string(), Some(style));
    }
    if trimmed.contains("مع اطفال") {
        let clean = trimmed.replace("مع اطفال", "").trim().to_string();
        return (
            normalize_reciter_display_name(&clean),
            Some("المصحف المعلم (مع ترديد الأطفال)".to_string()),
        );
    }
    (normalize_reciter_display_name(trimmed.trim_start_matches("الشيخ ").trim()), None)
}

/// Classifies an mp3quran reciter+moshaf into an era bucket and label when known.
pub fn classify_mp3quran_era(name: &str, style: &str) -> (&'static str, String) {
    if style.contains("1967") || style.contains("1387") {
        return ("classic", "١٩٦٧م • ١٣٨٧هـ".to_string());
    }
    if name.contains("الحصري")
        || name.contains("المنشاوي")
        || name.contains("عبدالباسط")
        || name.contains("مصطفى إسماعيل")
        || name.contains("الطبلاوي")
        || name.contains("البنا")
        || name.contains("علي جابر")
        || name.contains("محمد أيوب")
        || name.contains("خياط")
    {
        return ("classic", "الزمن الذهبي".to_string());
    }
    if name.contains("السديس") || name.contains("الشريم") || name.contains("الحذيفي") {
        return ("classic", "كلاسيكيات الحرمين".to_string());
    }
    if style.contains("مميزة") {
        return ("2000s", "تسجيل مميز".to_string());
    }
    ("", String::new())
}

/// Translates and classifies QuranicAudio collections into Arabic names, styles, and historical eras.
fn map_quranicaudio_metadata(
    en_name: &str,
    ar_name: &str,
    rel_path: &str,
) -> Option<(String, String, &'static str, String)> {
    let lower = format!("{} {}", en_name, rel_path).to_ascii_lowercase();

    // Exact curated historical / era recordings
    if rel_path.contains("mahmood_khaleel_al-husaree_iza3a") {
        return Some((
            "محمود خليل الحصري".into(),
            "تسجيل الإذاعة المصرية الكلاسيكي".into(),
            "classic",
            "١٩٦٠–١٩٧٠م".into(),
        ));
    }
    if rel_path.contains("sa3ood_al-shuraym/older") {
        return Some((
            "سعود الشريم".into(),
            "تسجيلات الحرم القديمة".into(),
            "classic",
            "١٩٩٢–٢٠٠٥م".into(),
        ));
    }
    if rel_path.contains("sodais_and_shuraim/older") {
        return Some((
            "السديس والشريم".into(),
            "تراويح الحرم القديمة".into(),
            "classic",
            "١٩٩٢–٢٠٠٤م".into(),
        ));
    }
    if rel_path.contains("abdul_wadood_haneef_rare") {
        return Some((
            "عبدالودود حنيف".into(),
            "تسجيلات نادرة".into(),
            "classic",
            "نوادر قديمة".into(),
        ));
    }
    if rel_path.contains("maher_almu3aiqly/year1422-1423") {
        return Some((
            "ماهر المعيقلي".into(),
            "إصدار ١٤٢٢–١٤٢٣هـ المبكر".into(),
            "2000s",
            "٢٠٠١–٢٠٠٢م".into(),
        ));
    }
    if rel_path.contains("maher_almu3aiqly/year1424-1425") {
        return Some((
            "ماهر المعيقلي".into(),
            "إصدار ١٤٢٤–١٤٢٥هـ الخاشع".into(),
            "2000s",
            "٢٠٠٣–٢٠٠٤م".into(),
        ));
    }
    if rel_path.contains("maher_almu3aiqly/year1440") {
        return Some((
            "ماهر المعيقلي".into(),
            "إصدار ١٤٤٠هـ الحديث".into(),
            "modern",
            "٢٠١٩م • ١٤٤٠هـ".into(),
        ));
    }
    if rel_path.contains("mishaari_california") {
        return Some((
            "مشاري راشد العفاسي".into(),
            "تراويح كاليفورنيا ١٤٣٠هـ".into(),
            "2000s",
            "٢٠٠٩م • ١٤٣٠هـ".into(),
        ));
    }
    if rel_path.contains("jibreen_1426-1427") {
        return Some((
            "إبراهيم الجبرين".into(),
            "تسجيل ١٤٢٦–١٤٢٧هـ".into(),
            "2000s",
            "٢٠٠٥–٢٠٠٦م".into(),
        ));
    }
    if rel_path.contains("hatem_farid/taraweeh") {
        let year = rel_path
            .split("taraweeh")
            .nth(1)
            .and_then(|s| s.trim_end_matches('/').parse::<u16>().ok())
            .unwrap_or(1430);
        let greg = hijri_to_approx_gregorian(year);
        let era = if year <= 1433 { "2000s" } else { "modern" };
        return Some((
            "حاتم فريد الواعر".into(),
            format!("تراويح {}هـ", year),
            era,
            format!("{}م • {}هـ", greg, year),
        ));
    }
    if rel_path.contains("abdurrashid_sufi_soosi_2020") {
        return Some((
            "عبدالرشيد صوفي".into(),
            "رواية السوسي — إصدار ٢٠٢٠".into(),
            "modern",
            "٢٠٢٠م".into(),
        ));
    }
    if rel_path.contains("adel_kalbani_1437") {
        return Some((
            "عادل الكلباني".into(),
            "تسجيل ١٤٣٧هـ".into(),
            "modern",
            "٢٠١٦م • ١٤٣٧هـ".into(),
        ));
    }
    if rel_path.contains("muhaisny_1435") {
        return Some((
            "محمد المحيسني".into(),
            "تراويح ١٤٣٥هـ".into(),
            "modern",
            "٢٠١٤م • ١٤٣٥هـ".into(),
        ));
    }
    if rel_path.contains("masjid_quba_1434") {
        return Some((
            "تراويح مسجد قباء".into(),
            "المدينة المنورة ١٤٣٤هـ".into(),
            "modern",
            "٢٠١٣م • ١٤٣٤هـ".into(),
        ));
    }
    if rel_path.contains("abu_bakr_ash-shatri_tarawee7") {
        return Some((
            "أبو بكر الشاطري".into(),
            "تسجيل التراويح الخاشع".into(),
            "2000s",
            "حقبة الألفينات".into(),
        ));
    }
    if rel_path.contains("muhammad_ayyoob_hq") {
        return Some((
            "محمد أيوب".into(),
            "تراويح المسجد النبوي الكلاسيكية".into(),
            "classic",
            "حقبة التسعينات".into(),
        ));
    }

    // Makkah & Madinah Taraweeh archives by Hijri year (1419H – 1447H)
    if rel_path.starts_with("makkah_") || rel_path.starts_with("madinah_") {
        let is_makkah = rel_path.starts_with("makkah_");
        let prefix = if is_makkah { "makkah_" } else { "madinah_" };
        if let Some(year) = rel_path
            .strip_prefix(prefix)
            .and_then(|s| s.split('/').next())
            .and_then(|s| s.parse::<u16>().ok())
        {
            let greg = hijri_to_approx_gregorian(year);
            let era = if year <= 1420 {
                "classic"
            } else if year <= 1433 {
                "2000s"
            } else if year <= 1442 {
                "modern"
            } else {
                "recent"
            };
            let title = if is_makkah {
                "تراويح المسجد الحرام"
            } else {
                "تراويح المسجد النبوي"
            };
            let subtitle = format!(
                "{} — عام {}هـ",
                if is_makkah { "مكة المكرمة" } else { "المدينة المنورة" },
                year
            );
            return Some((title.into(), subtitle, era, format!("{}م • {}هـ", greg, year)));
        }
    }

    // Named contemporary, classic & Qira'at QuranicAudio archives lacking complete Arabic metadata
    let ar_fallback: &[(&str, &str, &str, &str)] = &[
        ("generated/husary_mujawwad", "محمود خليل الحصري", "المصحف المجود — حفص عن عاصم", "classic"),
        ("husary_muallim_kids_repeat", "محمود خليل الحصري", "المصحف المعلم (مع ترديد الأطفال)", "classic"),
        ("husary_muallim", "محمود خليل الحصري", "المصحف المعلم — تعليمي", "classic"),
        ("abdurrashid_sufi_abi_al7arith", "عبدالرشيد صوفي", "أبو الحارث عن الكسائي - مرتل", "modern"),
        ("abdurrashid_sufi_doori", "عبدالرشيد صوفي", "الدوري عن أبي عمرو - مرتل", "modern"),
        ("abdurrashid_sufi_shu3ba", "عبدالرشيد صوفي", "شعبة عن عاصم - مرتل", "modern"),
        ("abdurrashid_sufi/", "عبدالرشيد صوفي", "حفص عن عاصم - مرتل", "modern"),
        ("huthayfi_qaloon", "علي بن عبدالرحمن الحذيفي", "قالون عن نافع - مرتل", "classic"),
        ("mahmood_ali_albana", "محمود علي البنا", "المصحف المرتل — تسجيل نادر", "classic"),
        ("mostafa_ismaeel", "مصطفى إسماعيل", "المصحف المجود — تسجيل نادر", "classic"),
        ("mohammad_altablawi", "محمد الطبلاوي", "المصحف المجود — تسجيل كلاسيكي", "classic"),
        ("ahmad_nauina", "أحمد نعينع", "المصحف المرتل والمجود", "classic"),
        ("abdullah_matroud", "عبدالله المطرود", "المصحف المرتل", "2000s"),
        ("ibrahim_al_akhdar", "إبراهيم الأخضر", "المصحف المرتل", "classic"),
        ("khalid_alghamdi", "خالد الغامدي", "المصحف المرتل", "2000s"),
        ("abdulkareem_al_hazmi", "عبدالكريم الحازمي", "المصحف المرتل", "modern"),
        ("abdulmun3im_abdulmubdi2", "عبدالمنعم عبدالمبدئ", "المصحف المرتل — كلاسيكي", "classic"),
        ("ahmad_alhuthayfi", "أحمد الحذيفي", "المصحف المرتل", "modern"),
        ("akram_al_alaqmi", "أكرم العلاقمي", "المصحف المرتل", "modern"),
        ("ali_hajjaj_alsouasi", "علي حجاج السويسي", "المصحف المرتل", "classic"),
        ("adel_kalbani/", "عادل الكلباني", "المصحف المرتل", "2000s"),
        ("muhammad_khaleel", "محمد خليل القارئ", "المصحف المرتل", "modern"),
        ("mohammad_ismaeel_almuqaddim", "محمد إسماعيل المقدم", "المصحف المرتل", "classic"),
        ("muhammad_patel", "محمد سليمان باتيل", "المصحف المرتل", "modern"),
        ("asim_abdulaleem", "عاصم عبدالعليم", "المصحف المرتل", "modern"),
        ("abdallah_abdal", "عبدالله عبدل", "المصحف المرتل", "modern"),
        ("abdulrahman_al_shahat", "عبدالرحمن الشحات", "المصحف المرتل", "recent"),
        ("abdulaziz_bin_saleh_alzahrani", "عبدالعزيز بن صالح الزهراني", "المصحف المرتل", "modern"),
        ("alijon_qari", "عليجان قاري", "تلاوة مميزة", "recent"),
        ("peshawa_qadir_al-kurdi", "بيشوا قادر الكردي", "المصحف المرتل", "recent"),
        ("farman_shawani", "فرمان شواني", "المصحف المرتل", "recent"),
        ("bandar_baleela/complete", "بندر بليلة", "المصحف المرتل الكامل", "recent"),
        ("hatem_farid/collection", "حاتم فريد الواعر", "مختارات وتلاوات خاشعة", "2000s"),
        ("maher_256", "ماهر المعيقلي", "المصحف المرتل — جودة أستوديو", "2000s"),
        ("yasser_ad-dussary", "ياسر الدوسري", "تسجيلات التراويح الخاشعة", "2000s"),
        ("nasser_bin_ali_alqatami", "ناصر القطامي", "التلاوات الخاشعة المبكرة", "2000s"),
        ("idrees_abkar", "إدريس أبكر", "تلاوات خاشعة مميزة", "modern"),
        ("bandar_baleela", "بندر بليلة", "تلاوات المسجد الحرام", "recent"),
        ("badr_al_turki", "بدر التركي", "إمام المسجد الحرام — إصدار حديث", "recent"),
        ("raad_mohammad_al_kurdi", "رعد محمد الكردي", "إصدار حديث", "recent"),
        ("noreen_siddiq", "نورين محمد صديق", "الدوري عن أبي عمرو - مرتل", "modern"),
        ("khalifah_taniji", "خليفة الطنيجي", "المصحف المرتل", "modern"),
        ("wadee_hammadi", "وديع حمادي اليمني", "تلاوة حديثة", "recent"),
        ("ahmad_tahoun", "أحمد طاحون", "إصدار معاصر", "recent"),
        ("abdullaah_alee_jaabir_studio", "عبدالله علي جابر", "تسجيل الأستوديو", "classic"),
        ("abdullaah_alee_jaabir", "عبدالله علي جابر", "تراويح المسجد الحرام", "classic"),
        ("ali_jaber", "عبدالله علي جابر", "المصحف المرتل", "classic"),
    ];

    for (key, name_ar, style_ar, era) in ar_fallback {
        if rel_path.contains(key) {
            let era_label = match *era {
                "classic" => "الزمن الذهبي",
                "2000s" => "حقبة الألفينات",
                "modern" => "٢٠١٣–٢٠٢٠م",
                "recent" => "٢٠٢١–٢٠٢٦م",
                _ => "",
            };
            return Some(((*name_ar).into(), (*style_ar).into(), era, era_label.into()));
        }
    }

    // Keep any remaining Arabic-named collections from QuranicAudio (excluding translations sec=4)
    if !ar_name.trim().is_empty() && !lower.contains("translation") {
        let (clean_name, parsed_style) = split_qa_arabic_name_and_style(ar_name);
        let style_str = parsed_style.unwrap_or_else(|| {
            if lower.contains("mujawwad") {
                "حفص عن عاصم - المصحف المجود".to_string()
            } else if lower.contains("warsh") {
                "ورش عن نافع - مرتل".to_string()
            } else if lower.contains("soosi") {
                "السوسي عن أبي عمرو - مرتل".to_string()
            } else if lower.contains("khalaf") {
                "خلف عن حمزة - مرتل".to_string()
            } else if lower.contains("doori") {
                "الدوري عن أبي عمرو - مرتل".to_string()
            } else {
                "المصحف المرتل".to_string()
            }
        });
        let (era, era_label) = classify_mp3quran_era(&clean_name, &style_str);
        return Some((clean_name, style_str, era, era_label));
    }

    None
}

/// Parsed full-surah edition from Islamic Network CDN (`by-surah/info.json`).
#[derive(Debug, Clone)]
pub struct IslamicNetworkEdition {
    pub edition: String,
    pub server: String,
    pub surahs: Vec<u16>,
}

/// Extracts all verified Arabic full-surah 128kbps editions and exact surah lists
/// from `https://cdn.islamic.network/quran/info/by-surah/info.json`.
pub fn parse_islamic_network_editions(info_json: &Value) -> Vec<IslamicNetworkEdition> {
    let mut out = Vec::new();
    let Some(root_arr) = info_json.as_array() else {
        return out;
    };
    let Some(top_contents) = root_arr.first().and_then(|v| v["contents"].as_array()) else {
        return out;
    };
    let Some(dir_128) = top_contents.iter().find(|e| {
        e["type"].as_str() == Some("directory") && e["name"].as_str() == Some("128")
    }) else {
        return out;
    };
    for ed in dir_128["contents"].as_array().into_iter().flatten() {
        if ed["type"].as_str() != Some("directory") {
            continue;
        }
        let Some(name) = ed["name"].as_str().map(str::trim) else {
            continue;
        };
        if !name.starts_with("ar.") || name.contains("translation") || name.contains("english") {
            continue;
        }
        let mut surahs: Vec<u16> = ed["contents"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| f["type"].as_str() == Some("file"))
            .filter_map(|f| f["name"].as_str())
            .filter_map(|fname| fname.strip_suffix(".mp3"))
            .filter_map(|num| num.parse::<u16>().ok())
            .filter(|n| (1..=114).contains(n))
            .collect();
        surahs.sort_unstable();
        surahs.dedup();
        if surahs.len() >= 10 {
            out.push(IslamicNetworkEdition {
                edition: name.to_string(),
                server: format!("https://cdn.islamic.network/quran/audio-surah/128/{name}/"),
                surahs,
            });
        }
    }
    out
}

/// Maps well-known Islamic Network edition slugs to normalized Arabic reciter name + style hint.
fn map_islamic_network_reciter(edition: &str) -> Option<(&'static str, &'static str)> {
    match edition {
        "ar.alafasy" | "ar.misharyrashidalafasy" => Some(("مشاري العفاسي", "murattal")),
        "ar.abdulbasitmurattal" => Some(("عبدالباسط عبدالصمد", "murattal")),
        "ar.abdulbasitmujawwad" => Some(("عبدالباسط عبدالصمد", "mujawwad")),
        "ar.muhammadsiddiqalminshawimujawwad" => Some(("محمد صديق المنشاوي", "mujawwad")),
        "ar.mohamedtablawi" => Some(("محمد الطبلاوي", "murattal")),
        "ar.saudalshuraim" => Some(("سعود الشريم", "murattal")),
        "ar.nasseralqatami" => Some(("ناصر القطامي", "murattal")),
        "ar.ahmedalajmi" => Some(("أحمد بن علي العجمي", "murattal")),
        "ar.ahmadalnufais" => Some(("أحمد النفيس", "murattal")),
        "ar.abdullahalmatrood" => Some(("عبدالله المطرود", "murattal")),
        "ar.abdullahawadaljuhani" => Some(("عبدالله عواد الجهني", "murattal")),
        "ar.abdullahbasfar" => Some(("عبدالله بصفر", "murattal")),
        "ar.abdullahkhayat" => Some(("عبدالله خياط", "murattal")),
        "ar.abdulmuhsinalqasim" => Some(("عبدالمحسن القاسم", "murattal")),
        "ar.abdulbariaththubaity" => Some(("عبدالباري الثبيتي", "murattal")),
        "ar.abdulwadoodhaneef" => Some(("عبدالودود حنيف", "murattal")),
        "ar.adilkalbani" => Some(("عادل الكلباني", "murattal")),
        "ar.abdurrasheedsufisoosi" => Some(("عبدالرشيد صوفي", "السوسي")),
        "ar.abdurrasheedsufiaddoorianabiamr" => Some(("عبدالرشيد صوفي", "الدوري")),
        "ar.abdurrasheedsufishubahanasim" => Some(("عبدالرشيد صوفي", "شعبة")),
        "ar.abdurrasheedsufiabialhaarithanalkasaaee" => Some(("عبدالرشيد صوفي", "أبو الحارث")),
        _ => None,
    }
}

/// Extracts alternate `audio.base` server URLs keyed by normalized reciter name from mp3quran API v4.
pub fn extract_mp3quran_v4_mirrors(v4_json: &Value) -> HashMap<String, Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for item in v4_json["data"].as_array().into_iter().flatten() {
        let Some(raw_name) = item["reciter"]["name"].as_str() else {
            continue;
        };
        let norm = normalize_reciter_display_name(raw_name);
        let Some(base) = item["audio"]["base"].as_str().map(str::trim) else {
            continue;
        };
        if norm.is_empty() || !base.starts_with("https://") {
            continue;
        }
        let with_slash = format!("{}/", base.trim_end_matches('/'));
        let list = map.entry(norm).or_default();
        if !list.contains(&with_slash) {
            list.push(with_slash);
        }
    }
    map
}

fn quran_audio_chapters_mirror(norm_name: &str, reading_type: &str) -> Option<&'static str> {
    if reading_type != "murattal" {
        return None;
    }
    if norm_name.contains("العفاسي") {
        Some("https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/1/")
    } else if norm_name.contains("الشاطري") {
        Some("https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/2/")
    } else if norm_name.contains("القطامي") {
        Some("https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/3/")
    } else if norm_name.contains("الدوسري") {
        Some("https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/4/")
    } else if norm_name.contains("هاني الرفاعي") {
        Some("https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/5/")
    } else {
        None
    }
}

/// Fetches and caches the unified multi-platform reciter catalog (mp3quran v3 + v4,
/// QuranicAudio + QuranCDN exact surah maps, Islamic Network 128kbps CDN,
/// The-Quran-Project GitHub mirrors, and curated Archive.org collections).
pub async fn load_or_build_catalog(cache_dir: &Path) -> Result<Value, String> {
    for old_name in [
        "reciters_catalog_v7.json",
        "reciters_catalog_v8.json",
        "reciters_catalog_v9.json",
    ] {
        let old = cache_dir.join(old_name);
        if old.exists() {
            let _ = fs::remove_file(&old);
        }
    }
    let cache_path = cache_dir.join("reciters_catalog_v10.json");
    if cache_path.exists() {
        if let Ok(raw) = fs::read_to_string(&cache_path) {
            if let Ok(parsed) = serde_json::from_str::<Value>(&raw) {
                if parsed.as_array().map(|a| a.len() > 250).unwrap_or(false) {
                    return Ok(parsed);
                }
            }
        }
    }

    let h_mp3 = tokio::spawn(fetch_json(MP3QURAN_RECITERS_API));
    let h_reads = tokio::spawn(fetch_json(MP3QURAN_TIMING_READS_API));
    let h_qa = tokio::spawn(fetch_json(QURANICAUDIO_QARIS_API));
    let h_v4 = tokio::spawn(fetch_json(MP3QURAN_V4_RECITATIONS_API));
    let h_in = tokio::spawn(fetch_json(ISLAMIC_NETWORK_BY_SURAH_API));
    let h_alq = tokio::spawn(fetch_json(ALQURAN_AUDIO_EDITIONS_API));

    let mp3_res = h_mp3.await.map_err(|e| e.to_string())?;
    let reads_res = h_reads.await.map_err(|e| e.to_string()).and_then(|r| r);
    let qa_res = h_qa.await.map_err(|e| e.to_string()).and_then(|r| r);
    let v4_res = h_v4.await.map_err(|e| e.to_string()).and_then(|r| r);
    let in_res = h_in.await.map_err(|e| e.to_string()).and_then(|r| r);
    let alq_res = h_alq.await.map_err(|e| e.to_string()).and_then(|r| r);

    let v4_mirrors = v4_res
        .as_ref()
        .map(extract_mp3quran_v4_mirrors)
        .unwrap_or_default();
    let in_editions = in_res
        .as_ref()
        .map(parse_islamic_network_editions)
        .unwrap_or_default();
    let mut alq_names: HashMap<String, String> = HashMap::new();
    if let Ok(alq) = &alq_res {
        for ed in alq["data"].as_array().into_iter().flatten() {
            if let (Some(id), Some(name)) = (ed["identifier"].as_str(), ed["name"].as_str()) {
                alq_names.insert(id.to_string(), name.to_string());
            }
        }
    }

    let reciters_resp = mp3_res?;
    let mut timing_map: HashMap<String, i64> = HashMap::new();
    if let Ok(reads) = reads_res {
        for r in reads.as_array().into_iter().flatten() {
            let id = match r["id"].as_i64() {
                Some(v) => v,
                None => continue,
            };
            if let Some(url) = r["folder_url"].as_str() {
                timing_map.insert(url.trim_end_matches('/').to_string(), id);
            }
        }
    }

    // Collect working mp3quran servers grouped by normalized Arabic reciter name for automatic mirror fallback
    let mut name_mirrors: HashMap<String, Vec<String>> = HashMap::new();
    for reciter in reciters_resp["reciters"].as_array().into_iter().flatten() {
        let rec_name = normalize_reciter_display_name(reciter["name"].as_str().unwrap_or(""));
        if rec_name.is_empty() {
            continue;
        }
        for moshaf in reciter["moshaf"].as_array().into_iter().flatten() {
            let server = moshaf["server"].as_str().unwrap_or("").trim();
            if server.starts_with("https://") {
                let norm = format!("{}/", server.trim_end_matches('/'));
                let list = name_mirrors.entry(rec_name.clone()).or_default();
                if !list.contains(&norm) {
                    list.push(norm);
                }
            }
        }
    }

    let mut compact = Vec::new();
    let mut seen_servers = HashSet::new();

    for reciter in reciters_resp["reciters"].as_array().into_iter().flatten() {
        let rec_id = reciter["id"].as_i64().unwrap_or(0);
        let rec_name = normalize_reciter_display_name(reciter["name"].as_str().unwrap_or(""));
        if rec_id <= 0 || rec_name.is_empty() {
            continue;
        }
        for moshaf in reciter["moshaf"].as_array().into_iter().flatten() {
            let m_id = moshaf["id"].as_i64().unwrap_or(0);
            let m_type = moshaf["moshaf_type"].as_i64();
            let m_name = moshaf["name"].as_str().unwrap_or("").trim();
            let server = moshaf["server"].as_str().unwrap_or("").trim();
            if !server.starts_with("https://") {
                continue;
            }
            let surah_list: Vec<u16> = moshaf["surah_list"]
                .as_str()
                .unwrap_or("")
                .split(',')
                .filter_map(|s| s.trim().parse::<u16>().ok())
                .filter(|n| (1..=114).contains(n))
                .collect();
            if surah_list.is_empty() {
                continue;
            }
            let normalized_server = server.trim_end_matches('/').to_string();
            let primary_server = format!("{}/", normalized_server);
            seen_servers.insert(normalized_server.clone());
            let (era, era_label) = classify_mp3quran_era(&rec_name, m_name);
            let (reading_type, reading_type_label, riwaya) =
                classify_reading_metadata(m_name, m_type, None);
            let timing_id = timing_map.get(&normalized_server).copied();
            let mut fallback_servers: Vec<String> = Vec::new();
            let mut push_fb = |srv: String| {
                if !srv.is_empty() && srv != primary_server && !fallback_servers.contains(&srv) {
                    fallback_servers.push(srv);
                }
            };
            if let Some(v4_list) = v4_mirrors.get(&rec_name) {
                for s in v4_list.iter().take(2) {
                    push_fb(s.clone());
                }
            }
            if let Some(qac) = quran_audio_chapters_mirror(&rec_name, reading_type) {
                push_fb(qac.to_string());
            }
            if let Some(list) = name_mirrors.get(&rec_name) {
                for s in list.iter().filter(|s| *s != &primary_server).take(2) {
                    push_fb(s.clone());
                }
            }

            compact.push(json!({
                "id": format!("{}_{}", rec_id, m_id),
                "name": rec_name,
                "style": m_name,
                "readingType": reading_type,
                "readingTypeLabel": reading_type_label,
                "riwaya": riwaya,
                "server": primary_server,
                "fallbackServers": fallback_servers,
                "surahs": surah_list,
                "timingId": timing_id,
                "era": era,
                "eraLabel": era_label,
                "qaQariId": Value::Null
            }));
        }
    }

    // Known partial / non-114 QuranicAudio collections whose exact surah lists are resolved via qurancdn
    let mut partial_qa_tasks = Vec::new();
    let mut qa_entries = Vec::new();

    // Append QuranicAudio historical / era / Qira'at collections
    if let Ok(qa_list) = qa_res {
        let default_surahs: Vec<u16> = (1..=114).collect();
        for item in qa_list.as_array().into_iter().flatten() {
            let section_id = item["section_id"].as_i64().unwrap_or(1);
            if section_id == 4 {
                continue; // Skip English/Urdu translations
            }
            let qa_id = item["id"].as_i64().unwrap_or(0);
            let rel_path = item["relative_path"].as_str().unwrap_or("").trim();
            if qa_id <= 0 || rel_path.is_empty() {
                continue;
            }

            let en_name = item["name"].as_str().unwrap_or("");
            let ar_name = item["arabic_name"].as_str().unwrap_or("");
            let Some((name_ar, style_ar, era, era_label)) =
                map_quranicaudio_metadata(en_name, ar_name, rel_path)
            else {
                continue;
            };

            let server = format!(
                "https://download.quranicaudio.com/quran/{}/",
                rel_path.trim_matches('/')
            );
            if seen_servers.contains(server.trim_end_matches('/')) {
                continue;
            }

            let (reading_type, reading_type_label, riwaya) =
                classify_reading_metadata(&style_ar, None, Some(section_id));
            // Resolve exact available surah lists for all QuranicAudio entries so partial
            // collections never advertise missing surahs as 1..=114 and trigger 404s.
            let check_exact = true;
            if check_exact {
                partial_qa_tasks.push((qa_entries.len(), qa_id));
            }

            let fallback_servers: Vec<String> = name_mirrors
                .get(&normalize_reciter_display_name(&name_ar))
                .map(|list| list.iter().take(2).cloned().collect())
                .unwrap_or_default();

            qa_entries.push(json!({
                "id": format!("qa_{}", qa_id),
                "name": name_ar,
                "style": style_ar,
                "readingType": reading_type,
                "readingTypeLabel": reading_type_label,
                "riwaya": riwaya,
                "server": server,
                "fallbackServers": fallback_servers,
                "surahs": default_surahs,
                "timingId": Value::Null,
                "era": era,
                "eraLabel": era_label,
                "qaQariId": qa_id
            }));
        }
    }

    // Fetch exact QuranicAudio surah maps in bounded batches of 8 to avoid hammering the API
    for chunk in partial_qa_tasks.chunks(8) {
        let mut batch = Vec::with_capacity(chunk.len());
        for &(idx, qa_id) in chunk {
            batch.push((idx, tokio::spawn(fetch_qa_surahs_map(qa_id))));
        }
        for (idx, handle) in batch {
            if let Ok(Ok(map_val)) = handle.await {
                if let Some(obj) = map_val.as_object() {
                    let mut surs: Vec<u16> = obj
                        .keys()
                        .filter_map(|k| k.parse::<u16>().ok())
                        .filter(|n| (1..=114).contains(n))
                        .collect();
                    surs.sort_unstable();
                    surs.dedup();
                    if !surs.is_empty() {
                        qa_entries[idx]["surahs"] = json!(surs);
                        qa_entries[idx]["qaFileMap"] = map_val;
                    } else {
                        qa_entries[idx]["surahs"] = json!([]);
                    }
                }
            }
        }
    }

    for entry in qa_entries {
        if entry["surahs"].as_array().map(|a| !a.is_empty()).unwrap_or(false) {
            compact.push(entry);
        }
    }

    // Attach Islamic Network 128kbps CDN as high-availability fallback mirrors on matching reciters,
    // and expose standalone full-surah editions not already covered by mp3quran/QuranicAudio.
    let mut matched_in_editions = HashSet::new();
    for ed in &in_editions {
        if let Some((ar_name, hint)) = map_islamic_network_reciter(&ed.edition) {
            let norm_target = normalize_reciter_display_name(ar_name);
            let mut attached = false;
            for item in &mut compact {
                let item_name = normalize_reciter_display_name(item["name"].as_str().unwrap_or(""));
                if item_name != norm_target {
                    continue;
                }
                let rt = item["readingType"].as_str().unwrap_or("");
                let rw = item["riwaya"].as_str().unwrap_or("");
                let matches_style = hint == rt || rw.contains(hint);
                if matches_style {
                    let fb = item["fallbackServers"]
                        .as_array_mut()
                        .expect("fallbackServers array");
                    let srv_val = Value::String(ed.server.clone());
                    if !fb.contains(&srv_val) {
                        fb.insert(0, srv_val);
                    }
                    attached = true;
                }
            }
            if attached {
                matched_in_editions.insert(ed.edition.clone());
            }
        }
    }
    for ed in in_editions {
        if matched_in_editions.contains(&ed.edition) || seen_servers.contains(ed.server.trim_end_matches('/')) {
            continue;
        }
        let known_ar = map_islamic_network_reciter(&ed.edition).map(|(n, _)| n.to_string());
        let display_name = known_ar
            .or_else(|| alq_names.get(&ed.edition).cloned())
            .unwrap_or_else(|| ed.edition.trim_start_matches("ar.").to_string());
        let lower_ed = ed.edition.to_ascii_lowercase();
        let (reading_type, reading_type_label, riwaya) = classify_reading_metadata(&lower_ed, None, None);
        // Only add as standalone entry if no identical name+readingType+riwaya already exists
        let norm_disp = normalize_reciter_display_name(&display_name);
        let duplicate = compact.iter().any(|item| {
            normalize_reciter_display_name(item["name"].as_str().unwrap_or("")) == norm_disp
                && item["readingType"].as_str() == Some(reading_type)
                && item["riwaya"].as_str() == Some(riwaya)
        });
        if !duplicate {
            compact.push(json!({
                "id": format!("in_{}", ed.edition.trim_start_matches("ar.").replace('.', "_")),
                "name": display_name,
                "style": format!("{} — Islamic Network CDN", reading_type_label),
                "readingType": reading_type,
                "readingTypeLabel": reading_type_label,
                "riwaya": riwaya,
                "server": ed.server,
                "fallbackServers": [],
                "surahs": ed.surahs,
                "timingId": Value::Null,
                "era": "",
                "eraLabel": "Islamic Network",
                "qaQariId": Value::Null
            }));
        }
    }

    // Merge verified Quranify.pro reciters & backup audio mirrors before Archive.org fallbacks
    // so curated Archive entries are skipped only when Quranify already covers all of their surahs.
    merge_quranify_into_catalog(&mut compact, &name_mirrors);

    // Curated modern beloved & hidden-gem reciters verified via Archive.org HTTPS CDN
    let curated_additions = vec![
        json!({
            "id": "cur_omar_hisham",
            "name": "عمر هشام العربي",
            "style": "الترتيل الهادئ الخاشع — ٧١ سورة",
            "readingType": "murattal",
            "readingTypeLabel": "المصحف المرتل (الترتيل)",
            "riwaya": "حفص عن عاصم",
            "server": "https://archive.org/download/alfirdwsiy1433_gmail_116_201457447457577457472477245747457777/",
            "fallbackServers": ["https://archive.org/download/omar-hisham-al-arabi/"],
            "surahs": [1,12,14,16,17,18,19,20,22,25,32,36,40,44,49,50,51,52,53,54,55,56,58,59,61,62,66,67,68,69,70,71,72,73,75,76,77,78,79,80,81,82,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,109,110,111,112,113,114],
            "timingId": Value::Null,
            "era": "modern",
            "eraLabel": "تلاوات هادئة معاصرة",
            "qaQariId": Value::Null
        }),
        json!({
            "id": "cur_omar_diaa",
            "name": "عمر بن ضياء الدين",
            "style": "المصحف المرتل — ٥١ سورة",
            "readingType": "murattal",
            "readingTypeLabel": "المصحف المرتل (الترتيل)",
            "riwaya": "حفص عن عاصم",
            "server": "https://archive.org/download/omar-ben-diya-al-din/",
            "fallbackServers": [],
            "surahs": [2,3,4,5,6,8,9,10,12,15,17,18,19,20,23,24,25,29,31,32,33,34,35,40,44,47,49,50,53,55,56,57,58,59,60,62,63,64,66,67,68,69,70,71,72,73,74,75,76,77,78],
            "timingId": Value::Null,
            "era": "modern",
            "eraLabel": "أصوات معاصرة",
            "qaQariId": Value::Null
        }),
        json!({
            "id": "cur_abdulrahman_mossad",
            "name": "عبدالرحمن مسعد",
            "style": "تلاوات خاشعة مختارة",
            "readingType": "murattal",
            "readingTypeLabel": "المصحف المرتل (الترتيل)",
            "riwaya": "حفص عن عاصم",
            "server": "https://archive.org/download/a2025112aaaaa5/",
            "fallbackServers": [],
            "surahs": [32,49,67,73,78,87,88,100,107],
            "qaFileMap": {
                "32": "032%20-%20%D8%A7%D9%84%D8%B3%D8%AC%D8%AF%D8%A9.mp3",
                "49": "049%20-%20%D8%A7%D9%84%D8%AD%D8%AC%D8%B1%D8%A7%D8%AA.mp3",
                "67": "067%20-%20%D8%A7%D9%84%D9%85%D9%84%D9%83.mp3",
                "73": "073%20-%20%D8%A7%D9%84%D9%85%D8%B2%D9%85%D9%84.mp3",
                "78": "078%20-%20%D8%A7%D9%84%D9%86%D8%A8%D8%A3.mp3",
                "87": "087%20-%20%D8%A7%D9%84%D8%A3%D8%B9%D9%84%D9%89.mp3",
                "88": "088%20-%20%D8%A7%D9%84%D8%BA%D8%A7%D8%B4%D9%8A%D8%A9.mp3",
                "100": "100%20-%20%D8%A7%D9%84%D8%B9%D8%A7%D8%AF%D9%8A%D8%A7%D8%AA.mp3",
                "107": "107%20-%20%D8%A7%D9%84%D9%85%D8%A7%D8%B9%D9%88%D9%86.mp3"
            },
            "timingId": Value::Null,
            "era": "modern",
            "eraLabel": "تلاوات هادئة معاصرة",
            "qaQariId": Value::Null
        }),
        json!({
            "id": "cur_sherif_mostafa",
            "name": "شريف مصطفى",
            "style": "تلاوات خاشعة مختارة",
            "readingType": "murattal",
            "readingTypeLabel": "المصحف المرتل (الترتيل)",
            "riwaya": "حفص عن عاصم",
            "server": "https://archive.org/download/020_2b2012b7_b202201/",
            "fallbackServers": [],
            "surahs": [20,31,32,53,55,56,57,67,75,89],
            "timingId": Value::Null,
            "era": "modern",
            "eraLabel": "تلاوات مصرية معاصرة",
            "qaQariId": Value::Null
        })
    ];
    for extra_rec in curated_additions {
        let extra_name = extra_rec["name"].as_str().unwrap_or("");
        let norm_extra = normalize_reciter_display_name(extra_name);
        let extra_surahs: HashSet<u16> = extra_rec["surahs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_u64().map(|n| n as u16))
            .collect();
        let mut existing_surahs: HashSet<u16> = HashSet::new();
        for item in &compact {
            let n = item["name"].as_str().unwrap_or("");
            if normalize_reciter_display_name(n) == norm_extra {
                for s in item["surahs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_u64().map(|x| x as u16))
                {
                    existing_surahs.insert(s);
                }
            }
        }
        let already = !extra_surahs.is_empty() && extra_surahs.is_subset(&existing_surahs);
        if !already {
            compact.push(extra_rec);
        }
    }

    let result = Value::Array(compact);
    if fs::create_dir_all(cache_dir).is_ok() {
        if let Ok(serialized) = serde_json::to_string(&result) {
            let _ = fs::write(&cache_path, serialized);
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hijri_conversion_and_era_mapping() {
        assert_eq!(hijri_to_approx_gregorian(1430), 2009);
        assert_eq!(hijri_to_approx_gregorian(1440), 2019);

        let m = map_quranicaudio_metadata("Makkah Taraweeh 1428", "", "makkah_1428/").unwrap();
        assert_eq!(m.2, "2000s");
        assert!(m.3.contains("1428") || m.3.contains("١٤٢٨"));

        let c = map_quranicaudio_metadata("Husary", "", "mahmood_khaleel_al-husaree_iza3a/").unwrap();
        assert_eq!(c.2, "classic");
    }

    #[test]
    fn test_reading_type_and_riwaya_classification() {
        let (rt, _, rw) = classify_reading_metadata("حفص عن عاصم - المصحف المجود", Some(12), None);
        assert_eq!(rt, "mujawwad");
        assert_eq!(rw, "حفص عن عاصم");

        let (rt2, _, rw2) = classify_reading_metadata("المصحف المعلم (مع ترديد الأطفال)", None, Some(1));
        assert_eq!(rt2, "muallim");
        assert_eq!(rw2, "حفص عن عاصم");

        let (rt3, _, rw3) = classify_reading_metadata("ورش عن نافع من طريق الأزرق - مرتل", Some(181), None);
        assert_eq!(rt3, "murattal");
        assert_eq!(rw3, "ورش عن نافع");

        let (rt4, _, rw4) = classify_reading_metadata("مكة المكرمة — عام ١٤٤٠هـ", None, Some(2));
        assert_eq!(rt4, "taraweeh");
        assert_eq!(rw4, "حفص عن عاصم");

        let (split_name, split_style) = split_qa_arabic_name_and_style("عبد الباسط عبد الصمد - ورش");
        assert_eq!(split_name, "عبدالباسط عبدالصمد");
        assert_eq!(split_style.as_deref(), Some("ورش عن نافع - مرتل"));
    }

    #[test]
    fn test_quranicaudio_2020s_and_izaa_classification() {
        let modern = map_quranicaudio_metadata("Maher 1440", "", "maher_almu3aiqly/year1440/").unwrap();
        assert_eq!(modern.2, "modern");

        let soosi = map_quranicaudio_metadata("Abdurrashid Sufi", "", "abdurrashid_sufi_soosi_2020/").unwrap();
        assert_eq!(soosi.2, "modern");

        let (rt_spec, _, _) = classify_reading_metadata("تسجيل الإذاعة النادر ١٩٦٧", None, Some(10));
        assert_eq!(rt_spec, "special");
    }

    #[test]
    fn test_parse_islamic_network_and_v4_mirrors() {
        let info = json!([
            {
                "type": "directory",
                "name": "/mnt/cdn/islamic-network-cdn/quran/audio-surah",
                "contents": [
                    {
                        "type": "directory",
                        "name": "128",
                        "contents": [
                            {
                                "type": "directory",
                                "name": "ar.alafasy",
                                "contents": (1..=114).map(|n| json!({"type": "file", "name": format!("{n}.mp3")})).collect::<Vec<_>>()
                            },
                            {
                                "type": "directory",
                                "name": "en.misharytranslation",
                                "contents": (1..=114).map(|n| json!({"type": "file", "name": format!("{n}.mp3")})).collect::<Vec<_>>()
                            }
                        ]
                    }
                ]
            }
        ]);
        let eds = parse_islamic_network_editions(&info);
        assert_eq!(eds.len(), 1);
        assert_eq!(eds[0].edition, "ar.alafasy");
        assert_eq!(eds[0].surahs.len(), 114);
        assert_eq!(eds[0].server, "https://cdn.islamic.network/quran/audio-surah/128/ar.alafasy/");

        let v4 = json!({
            "data": [{
                "reciter": { "name": "محمود خليل الحصري" },
                "audio": { "base": "https://server13.mp3quran.net/husr/" }
            }]
        });
        let mirrors = extract_mp3quran_v4_mirrors(&v4);
        assert_eq!(
            mirrors.get("محمود خليل الحصري").and_then(|v| v.first()).map(String::as_str),
            Some("https://server13.mp3quran.net/husr/")
        );
    }

    #[test]
    fn test_quranify_catalog_embedded_and_valid() {
        let items = parse_quranify_catalog();
        assert!(items.len() >= 50, "expected >= 50 quranify entries, got {}", items.len());
        for entry in &items {
            let id = entry["id"].as_str().unwrap_or("");
            let server = entry["server"].as_str().unwrap_or("");
            let surahs = entry["surahs"].as_array().expect("surahs array");
            let fmap = entry["qaFileMap"].as_object().expect("qaFileMap object");
            assert!(id.starts_with("qf_"), "bad id: {id}");
            assert!(server.starts_with("https://media.quranify.pro/"), "bad server: {server}");
            assert!(!surahs.is_empty(), "empty surahs for {id}");
            for sv in surahs {
                let n = sv.as_u64().expect("surah num");
                let f = fmap.get(&n.to_string()).and_then(|v| v.as_str()).unwrap_or("");
                assert!(f.ends_with(".mp3"), "missing .mp3 mapping for {id} surah {n}");
            }
        }
    }

    #[test]
    fn test_merge_quranify_attaches_mirror_and_adds_exclusive() {
        let all_114: Vec<u16> = (1..=114).collect();
        let mut compact = vec![json!({
            "id": "118_118",
            "name": "محمود خليل الحصري",
            "style": "حفص عن عاصم - مرتل",
            "readingType": "murattal",
            "readingTypeLabel": "المصحف المرتل (الترتيل)",
            "riwaya": "حفص عن عاصم",
            "server": "https://cdn.mp3quran.net/audio/mahmoud-husary/r1/",
            "fallbackServers": [],
            "surahs": all_114,
            "timingId": 118,
            "era": "classic",
            "eraLabel": "الزمن الذهبي",
            "qaQariId": Value::Null
        })];
        let mirrors = HashMap::new();
        let (added, mirrored) = merge_quranify_into_catalog(&mut compact, &mirrors);
        assert!(added >= 30, "expected exclusive/partial quranify entries added, got {added}");
        assert!(mirrored >= 1, "expected husary mirrored, got {mirrored}");
        let husary_count = compact.iter().filter(|e| e["name"].as_str() == Some("محمود خليل الحصري")).count();
        assert_eq!(husary_count, 1, "husary must not be duplicated");
        let husary = &compact[0];
        assert!(husary["qfServer"].as_str().unwrap_or("").starts_with("https://media.quranify.pro/"));
        assert_eq!(husary["qfFileMap"]["1"].as_str(), Some("1179.mp3"));
        assert!(compact.iter().any(|e| e["id"].as_str() == Some("qf_21207_100008")));
    }
}
