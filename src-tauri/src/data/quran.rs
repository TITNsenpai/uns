use serde::Deserialize;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

const BISMILLAH_PREFIX: &str = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ ";

#[derive(Debug, Clone, Deserialize)]
pub struct Ayah {
    pub n: u16,
    pub t: String,
    #[serde(default = "default_one")]
    pub p: u16,
    #[serde(default = "default_one")]
    pub j: u16,
}

fn default_one() -> u16 {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct Surah {
    pub n: u16,
    pub name: String,
    #[serde(rename = "type")]
    pub rev_type: String,
    pub ayahs: Vec<Ayah>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AyahToken {
    pub text: String,
    pub word_index: Option<u16>,
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub surah_number: u16,
    pub surah_name: String,
    pub ayah_number: u16,
    pub text: String,
}

struct SearchEntry {
    surah_number: u16,
    surah_name: String,
    surah_norm: String,
    ayah_number: u16,
    text: String,
    norm_text: String,
}

pub struct QuranDataset {
    pub surahs: Vec<Surah>,
    search_index: OnceLock<Vec<SearchEntry>>,
}

impl QuranDataset {
    pub fn load(assets_root: &Path) -> Result<Self, String> {
        let path = assets_root.join("data").join("quran.json");
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
        let surahs: Vec<Surah> =
            serde_json::from_str(&raw).map_err(|e| format!("Invalid quran.json: {}", e))?;
        Ok(Self {
            surahs,
            search_index: OnceLock::new(),
        })
    }

    pub fn surah_by_number(&self, number: u16) -> &Surah {
        self.surahs
            .iter()
            .find(|s| s.n == number)
            .unwrap_or(&self.surahs[0])
    }

    pub fn format_ayah_text(surah_number: u16, ayah: &Ayah) -> String {
        let mut text = ayah.t.trim_start_matches('\u{FEFF}').to_string();
        if surah_number != 1 && surah_number != 9 && ayah.n == 1 {
            if let Some(rest) = text.strip_prefix(BISMILLAH_PREFIX) {
                text = rest.to_string();
            }
        }
        attach_waqf_marks(&text)
    }

    fn ensure_search_index(&self) -> &[SearchEntry] {
        self.search_index.get_or_init(|| {
            let mut entries = Vec::with_capacity(6240);
            for surah in &self.surahs {
                let surah_norm = normalize_arabic(&surah.name);
                for ayah in &surah.ayahs {
                    let clean = Self::format_ayah_text(surah.n, ayah);
                    let norm_text = normalize_arabic(&clean);
                    entries.push(SearchEntry {
                        surah_number: surah.n,
                        surah_name: surah.name.clone(),
                        surah_norm: surah_norm.clone(),
                        ayah_number: ayah.n,
                        text: clean,
                        norm_text,
                    });
                }
            }
            entries
        })
    }

    pub fn search_ayahs(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let norm = normalize_arabic(query);
        if norm.chars().count() < 2 {
            return Vec::new();
        }
        let mut results = Vec::new();
        for entry in self.ensure_search_index() {
            if entry.norm_text.contains(&norm) || entry.surah_norm.contains(&norm) {
                results.push(SearchHit {
                    surah_number: entry.surah_number,
                    surah_name: entry.surah_name.clone(),
                    ayah_number: entry.ayah_number,
                    text: entry.text.clone(),
                });
                if results.len() >= limit {
                    break;
                }
            }
        }
        results
    }
}

pub fn format_revelation_type(rev_type: &str) -> &'static str {
    if rev_type == "Meccan" {
        "مكية"
    } else {
        "مدنية"
    }
}

fn is_diacritic_or_ornament(c: char) -> bool {
    matches!(c, '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{06D6}'..='\u{06ED}' | '\u{FEFF}' | '\u{0640}')
}

fn is_ornament_only_char(c: char) -> bool {
    matches!(c, '\u{06D6}'..='\u{06ED}')
}

/// Removes whitespace immediately before combining Quranic waqf marks (`U+06D6..=U+06DC`)
/// when preceded by a base character so DirectWrite / HarfBuzz attach them cleanly without
/// inserting a dotted circle (`U+25CC`), while keeping the space before spacing Sajdah (`U+06E9`).
pub fn attach_waqf_marks(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut pending_ws = String::new();
    let mut seen_non_ws = false;
    for ch in input.chars() {
        if ch.is_whitespace() {
            pending_ws.push(ch);
        } else {
            let is_waqf_mark = matches!(ch, '\u{06D6}'..='\u{06DC}');
            if !pending_ws.is_empty() {
                if !(is_waqf_mark && seen_non_ws) {
                    out.push_str(&pending_ws);
                }
                pending_ws.clear();
            }
            out.push(ch);
            seen_non_ws = true;
        }
    }
    if !pending_ws.is_empty() {
        out.push_str(&pending_ws);
    }
    out
}

pub fn normalize_arabic(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_space = true;
    for ch in input.chars() {
        if is_diacritic_or_ornament(ch) {
            continue;
        }
        let mapped = match ch {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ة' => 'ه',
            'ى' => 'ي',
            'ؤ' => 'و',
            'ئ' => 'ي',
            _ => ch,
        };
        if mapped.is_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(mapped);
            last_space = false;
        }
    }
    out.trim().to_string()
}

pub fn tokenize_ayah_words(text: &str) -> Vec<AyahToken> {
    let mut tokens = Vec::new();
    let mut word_idx: u16 = 0;
    for raw in text.split_whitespace() {
        if raw.is_empty() {
            continue;
        }
        if raw.chars().all(is_ornament_only_char) {
            tokens.push(AyahToken {
                text: raw.to_string(),
                word_index: None,
            });
        } else {
            word_idx = word_idx.saturating_add(1);
            tokens.push(AyahToken {
                text: raw.to_string(),
                word_index: Some(word_idx),
            });
        }
    }
    tokens
}

pub fn clean_surah_title(name: &str) -> String {
    name.chars()
        .filter_map(|ch| {
            if is_diacritic_or_ornament(ch) || matches!(ch, '\u{0610}'..='\u{061A}') {
                None
            } else if ch == '\u{0671}' {
                Some('ا')
            } else {
                Some(ch)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_and_tokenize() {
        let norm = normalize_arabic("بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ");
        assert_eq!(norm, "بسم الله الرحمن");
        let tokens = tokenize_ayah_words("ذَٰلِكَ ٱلْكِتَٰبُ لَا رَيْبَ ۛ فِيهِ");
        assert_eq!(tokens.len(), 6);
        assert_eq!(tokens[3].word_index, Some(4));
        assert_eq!(tokens[4].word_index, None);
        assert_eq!(tokens[5].word_index, Some(5));
    }

    #[test]
    fn test_bismillah_strip_on_fatiha_vs_baqara() {
        let a1 = Ayah {
            n: 1,
            t: "\u{FEFF}بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ الٓمٓ".to_string(),
            p: 2,
            j: 1,
        };
        assert_eq!(
            QuranDataset::format_ayah_text(1, &a1),
            "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ الٓمٓ"
        );
        assert_eq!(QuranDataset::format_ayah_text(2, &a1), "الٓمٓ");
    }

    #[test]
    fn test_waqf_marks_attach_without_breaking_word_indices() {
        let araf3 = Ayah {
            n: 3,
            t: "أَوْلِيَآءَ ۗ قَلِيلًۭا".to_string(),
            p: 151,
            j: 8,
        };
        assert_eq!(
            QuranDataset::format_ayah_text(7, &araf3),
            "أَوْلِيَآءَۗ قَلِيلًۭا"
        );

        let baq2 = Ayah {
            n: 2,
            t: "لَا رَيْبَ ۛ فِيهِ ۛ هُدًى".to_string(),
            p: 2,
            j: 1,
        };
        let attached_baq2 = QuranDataset::format_ayah_text(2, &baq2);
        assert_eq!(attached_baq2, "لَا رَيْبَۛ فِيهِۛ هُدًى");

        let tokens = tokenize_ayah_words(&attached_baq2);
        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[0].word_index, Some(1));
        assert_eq!(tokens[1].word_index, Some(2));
        assert_eq!(tokens[2].word_index, Some(3));
        assert_eq!(tokens[3].word_index, Some(4));
        assert!(crate::ui::widgets::word_u16_range(&attached_baq2, 3).is_some());
        assert!(crate::ui::widgets::word_u16_range(&attached_baq2, 4).is_some());

        let sajdah = "وَٱسْجُدْ وَٱقْتَرِب ۩";
        assert_eq!(attach_waqf_marks(sajdah), sajdah);
    }
}
