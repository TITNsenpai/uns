use crate::data::quran::{clean_surah_title, Surah};
use crate::data::to_arabic_digits;

#[derive(Debug, Clone)]
pub struct KhatmaWird {
    pub day_index: u16,
    pub start_page: u16,
    pub end_page: u16,
    pub start_surah: u16,
    pub start_surah_name: String,
    pub start_ayah: u16,
    pub end_surah: u16,
    pub end_surah_name: String,
    pub end_ayah: u16,
}

pub fn today_epoch_day() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86400) as i64)
        .unwrap_or(0)
}

pub fn build_khatma_schedule(surahs: &[Surah], days: u16) -> Vec<KhatmaWird> {
    if surahs.is_empty() {
        return Vec::new();
    }
    const TOTAL_PAGES: f64 = 604.0;
    let clamped_days = days.clamp(3, 365);
    let pages_per_day = TOTAL_PAGES / clamped_days as f64;

    let mut all_ayahs: Vec<(u16, &str, u16, u16)> = Vec::with_capacity(6240);
    for s in surahs {
        for a in &s.ayahs {
            all_ayahs.push((s.n, s.name.as_str(), a.n, a.p.max(1)));
        }
    }
    if all_ayahs.is_empty() {
        return Vec::new();
    }

    let mut schedule = Vec::with_capacity(clamped_days as usize);
    for d in 0..clamped_days {
        let start_page = (d as f64 * pages_per_day).floor() as u16 + 1;
        let end_page = if d + 1 == clamped_days {
            604
        } else {
            ((d as f64 + 1.0) * pages_per_day).floor() as u16
        }
        .max(start_page);

        let mut first = all_ayahs[0];
        let mut last = all_ayahs[all_ayahs.len() - 1];
        let mut found_any = false;
        for &item in &all_ayahs {
            if item.3 >= start_page && item.3 <= end_page {
                if !found_any {
                    first = item;
                    found_any = true;
                }
                last = item;
            }
        }

        schedule.push(KhatmaWird {
            day_index: d,
            start_page,
            end_page,
            start_surah: first.0,
            start_surah_name: first.1.to_string(),
            start_ayah: first.2,
            end_surah: last.0,
            end_surah_name: last.1.to_string(),
            end_ayah: last.2,
        });
    }
    schedule
}

pub fn format_wird_summary(wird: &KhatmaWird) -> String {
    let s_name = clean_surah_title(&wird.start_surah_name);
    let e_name = clean_surah_title(&wird.end_surah_name);
    if wird.start_surah == wird.end_surah {
        to_arabic_digits(&format!(
            "{} (آية {} – {}) • ص {}–{}",
            s_name, wird.start_ayah, wird.end_ayah, wird.start_page, wird.end_page
        ))
    } else {
        to_arabic_digits(&format!(
            "من {} ({}) إلى {} ({}) • ص {}–{}",
            s_name,
            wird.start_ayah,
            e_name,
            wird.end_ayah,
            wird.start_page,
            wird.end_page
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::quran::Ayah;

    #[test]
    fn test_khatma_30_days_covers_1_to_604() {
        let surahs = vec![
            Surah {
                n: 1,
                name: "الفاتحة".into(),
                rev_type: "Meccan".into(),
                ayahs: vec![Ayah { n: 1, t: "ب".into(), p: 1, j: 1 }],
            },
            Surah {
                n: 114,
                name: "الناس".into(),
                rev_type: "Meccan".into(),
                ayahs: vec![Ayah { n: 6, t: "ن".into(), p: 604, j: 30 }],
            },
        ];
        let sched = build_khatma_schedule(&surahs, 30);
        assert_eq!(sched.len(), 30);
        assert_eq!(sched[0].start_page, 1);
        assert_eq!(sched[29].end_page, 604);
    }
}
