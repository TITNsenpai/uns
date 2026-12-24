#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DhikrCategory {
    Morning,
    Evening,
    AfterPrayer,
}

#[derive(Debug, Clone, Copy)]
pub struct DhikrItem {
    pub id: &'static str,
    pub category: DhikrCategory,
    pub title: &'static str,
    pub text: &'static str,
    pub target_count: u8,
    pub benefit: &'static str,
}

pub const ADHKAR_LIST: &[DhikrItem] = &[
    // Morning Adhkar
    DhikrItem {
        id: "m_kursi",
        category: DhikrCategory::Morning,
        title: "آية الكرسي",
        text: "ٱللَّهُ لَآ إِلَٰهَ إِلَّا هُوَ ٱلْحَىُّ ٱلْقَيُّومُ ۚ لَا تَأْخُذُهُۥ سِنَةٌ وَلَا نَوْمٌ ۚ لَّهُۥ مَا فِى ٱلسَّمَٰوَٰتِ وَمَا فِى ٱلْأَرْضِ ۗ مَن ذَا ٱلَّذِى يَشْفَعُ عِندَهُۥٓ إِلَّا بِإِذْنِهِۦ ۚ يَعْلَمُ مَا بَيْنَ أَيْدِيهِمْ وَمَا خَلْفَهُمْ ۖ وَلَا يُحِيطُونَ بِشَىْءٍ مِّنْ عِلْمِهِۦٓ إِلَّا بِمَا شَآءَ ۚ وَسِعَ كُرْسِيُّهُ ٱلسَّمَٰوَٰتِ وَٱلْأَرْضَ ۖ وَلَا يَـُٔودُهُۥ حِفْظُهُمَا ۚ وَهُوَ ٱلْعَلِىُّ ٱلْعَظِيمُ",
        target_count: 1,
        benefit: "حفظٌ من الشيطان حتى يُمسي",
    },
    DhikrItem {
        id: "m_muawwidhat",
        category: DhikrCategory::Morning,
        title: "الإخلاص والفلق والناس",
        text: "قراءة سورة الإخلاص، ثم سورة الفلق، ثم سورة الناس — ثلاث مرات لكل سورة.",
        target_count: 3,
        benefit: "تكفيه من كل شيء",
    },
    DhikrItem {
        id: "m_sayyid",
        category: DhikrCategory::Morning,
        title: "سيد الاستغفار",
        text: "اللَّهُمَّ أَنْتَ رَبِّي لَا إِلَهَ إِلَّا أَنْتَ، خَلَقْتَنِي وَأَنَا عَبْدُكَ، وَأَنَا عَلَى عَهْدِكَ وَوَعْدِكَ مَا اسْتَطَعْتُ، أَعُوذُ بِكَ مِنْ شَرِّ مَا صَنَعْتُ، أَبُوءُ لَكَ بِنِعْمَتِكَ عَلَيَّ، وَأَبُوءُ بِذَنْبِي فَاغْفِرْ لِي فَإِنَّهُ لَا يَغْفِرُ الذُّنُوبَ إِلَّا أَنْتَ.",
        target_count: 1,
        benefit: "من قالها موقنًا بها فمات من يومه دخل الجنة",
    },
    DhikrItem {
        id: "m_asbahna",
        category: DhikrCategory::Morning,
        title: "أصبحنا وأصبح الملك لله",
        text: "أَصْبَحْنَا وَأَصْبَحَ الْمُلْكُ لِلَّهِ، وَالْحَمْدُ لِلَّهِ، لَا إِلَهَ إِلَّا اللَّهُ وَحْدَهُ لَا شَرِيكَ لَهُ، لَهُ الْمُلْكُ وَلَهُ الْحَمْدُ وَهُوَ عَلَى كُلِّ شَيْءٍ قَدِيرٌ.",
        target_count: 1,
        benefit: "استفتاح اليوم بالتوحيد والسكينة",
    },
    DhikrItem {
        id: "m_bismillah",
        category: DhikrCategory::Morning,
        title: "بسم الله الذي لا يضر مع اسمه شيء",
        text: "بِسْمِ اللَّهِ الَّذِي لَا يَضُرُّ مَعَ اسْمِهِ شَيْءٌ فِي الْأَرْضِ وَلَا فِي السَّمَاءِ وَهُوَ السَّمِيعُ الْعَلِيمُ.",
        target_count: 3,
        benefit: "لم يضره شيء بإذن الله",
    },
    DhikrItem {
        id: "m_raditu",
        category: DhikrCategory::Morning,
        title: "رضيت بالله ربًا",
        text: "رَضِيتُ بِاللَّهِ رَبًّا، وَبِالْإِسْلَامِ دِينًا، وَبِمُحَمَّدٍ ﷺ نَبِيًّا.",
        target_count: 3,
        benefit: "حقًّا على الله أن يرضيه يوم القيامة",
    },
    DhikrItem {
        id: "m_subhanallah",
        category: DhikrCategory::Morning,
        title: "سبحان الله وبحمده",
        text: "سُبْحَانَ اللَّهِ وَبِحَمْدِهِ.",
        target_count: 100,
        benefit: "حُطّت خطاياه وإن كانت مثل زبد البحر",
    },
    // Evening Adhkar
    DhikrItem {
        id: "e_kursi",
        category: DhikrCategory::Evening,
        title: "آية الكرسي",
        text: "ٱللَّهُ لَآ إِلَٰهَ إِلَّا هُوَ ٱلْحَىُّ ٱلْقَيُّومُ ۚ لَا تَأْخُذُهُۥ سِنَةٌ وَلَا نَوْمٌ ۚ لَّهُۥ مَا فِى ٱلسَّمَٰوَٰتِ وَمَا فِى ٱلْأَرْضِ ۗ مَن ذَا ٱلَّذِى يَشْفَعُ عِندَهُۥٓ إِلَّا بِإِذْنِهِۦ ۚ يَعْلَمُ مَا بَيْنَ أَيْدِيهِمْ وَمَا خَلْفَهُمْ ۖ وَلَا يُحِيطُونَ بِشَىْءٍ مِّنْ عِلْمِهِۦٓ إِلَّا بِمَا شَآءَ ۚ وَسِعَ كُرْسِيُّهُ ٱلسَّمَٰوَٰتِ وَٱلْأَرْضَ ۖ وَلَا يَـُٔودُهُۥ حِفْظُهُمَا ۚ وَهُوَ ٱلْعَلِىُّ ٱلْعَظِيمُ",
        target_count: 1,
        benefit: "حفظٌ من الشيطان حتى يُصبح",
    },
    DhikrItem {
        id: "e_muawwidhat",
        category: DhikrCategory::Evening,
        title: "الإخلاص والفلق والناس",
        text: "قراءة سورة الإخلاص، ثم سورة الفلق، ثم سورة الناس — ثلاث مرات لكل سورة.",
        target_count: 3,
        benefit: "تكفيه من كل شيء",
    },
    DhikrItem {
        id: "e_sayyid",
        category: DhikrCategory::Evening,
        title: "سيد الاستغفار",
        text: "اللَّهُمَّ أَنْتَ رَبِّي لَا إِلَهَ إِلَّا أَنْتَ، خَلَقْتَنِي وَأَنَا عَبْدُكَ، وَأَنَا عَلَى عَهْدِكَ وَوَعْدِكَ مَا اسْتَطَعْتُ، أَعُوذُ بِكَ مِنْ شَرِّ مَا صَنَعْتُ، أَبُوءُ لَكَ بِنِعْمَتِكَ عَلَيَّ، وَأَبُوءُ بِذَنْبِي فَاغْفِرْ لِي فَإِنَّهُ لَا يَغْفِرُ الذُّنُوبَ إِلَّا أَنْتَ.",
        target_count: 1,
        benefit: "من قالها موقنًا بها فمات من ليلته دخل الجنة",
    },
    DhikrItem {
        id: "e_amsayna",
        category: DhikrCategory::Evening,
        title: "أمسينا وأمسى الملك لله",
        text: "أَمْسَيْنَا وَأَمْسَى الْمُلْكُ لِلَّهِ، وَالْحَمْدُ لِلَّهِ، لَا إِلَهَ إِلَّا اللَّهُ وَحْدَهُ لَا شَرِيكَ لَهُ، لَهُ الْمُلْكُ وَلَهُ الْحَمْدُ وَهُوَ عَلَى كُلِّ شَيْءٍ قَدِيرٌ.",
        target_count: 1,
        benefit: "سكينة المساء والتوكل على الله",
    },
    DhikrItem {
        id: "e_bismillah",
        category: DhikrCategory::Evening,
        title: "بسم الله الذي لا يضر مع اسمه شيء",
        text: "بِسْمِ اللَّهِ الَّذِي لَا يَضُرُّ مَعَ اسْمِهِ شَيْءٌ فِي الْأَرْضِ وَلَا فِي السَّمَاءِ وَهُوَ السَّمِيعُ الْعَلِيمُ.",
        target_count: 3,
        benefit: "لم يضره شيء بإذن الله",
    },
    DhikrItem {
        id: "e_kalimat",
        category: DhikrCategory::Evening,
        title: "أعوذ بكلمات الله التامات",
        text: "أَعُوذُ بِكَلِمَاتِ اللَّهِ التَّامَّاتِ مِنْ شَرِّ مَا خَلَقَ.",
        target_count: 3,
        benefit: "حفظٌ من الأذى والشرور بالليل",
    },
    DhikrItem {
        id: "e_subhanallah",
        category: DhikrCategory::Evening,
        title: "سبحان الله وبحمده",
        text: "سُبْحَانَ اللَّهِ وَبِحَمْدِهِ.",
        target_count: 100,
        benefit: "حُطّت خطاياه وإن كانت مثل زبد البحر",
    },
    // After Prayer Adhkar
    DhikrItem {
        id: "p_istighfar",
        category: DhikrCategory::AfterPrayer,
        title: "الاستغفار عقب السلام",
        text: "أَسْتَغْفِرُ اللَّهَ، أَسْتَغْفِرُ اللَّهَ، أَسْتَغْفِرُ اللَّهَ. اللَّهُمَّ أَنْتَ السَّلَامُ وَمِنْكَ السَّلَامُ، تَبَارَكْتَ يَا ذَا الْجَلَالِ وَالْإِكْرَامِ.",
        target_count: 1,
        benefit: "سُنّة ثابتة بعد كل صلاة مكتوبة",
    },
    DhikrItem {
        id: "p_tasbih",
        category: DhikrCategory::AfterPrayer,
        title: "سبحان الله",
        text: "سُبْحَانَ اللَّهِ.",
        target_count: 33,
        benefit: "تمام التسبيح عقب الصلاة",
    },
    DhikrItem {
        id: "p_tahmid",
        category: DhikrCategory::AfterPrayer,
        title: "الحمد لله",
        text: "الْحَمْدُ لِلَّهِ.",
        target_count: 33,
        benefit: "تمام التحميد عقب الصلاة",
    },
    DhikrItem {
        id: "p_takbir",
        category: DhikrCategory::AfterPrayer,
        title: "الله أكبر",
        text: "اللَّهُ أَكْبَرُ.",
        target_count: 33,
        benefit: "يُختم بقول: لا إله إلا الله وحده لا شريك له...",
    },
    DhikrItem {
        id: "p_kursi",
        category: DhikrCategory::AfterPrayer,
        title: "آية الكرسي دبر كل صلاة",
        text: "ٱللَّهُ لَآ إِلَٰهَ إِلَّا هُوَ ٱلْحَىُّ ٱلْقَيُّومُ ۚ لَا تَأْخُذُهُۥ سِنَةٌ وَلَا نَوْمٌ ۚ لَّهُۥ مَا فِى ٱلسَّمَٰوَٰتِ وَمَا فِى ٱلْأَرْضِ ۗ مَن ذَا ٱلَّذِى يَشْفَعُ عِندَهُۥٓ إِلَّا بِإِذْنِهِۦ ۚ يَعْلَمُ مَا بَيْنَ أَيْدِيهِمْ وَمَا خَلْفَهُمْ ۖ وَلَا يُحِيطُونَ بِشَىْءٍ مِّنْ عِلْمِهِۦٓ إِلَّا بِمَا شَآءَ ۚ وَسِعَ كُرْسِيُّهُ ٱلسَّمَٰوَٰتِ وَٱلْأَرْضَ ۖ وَلَا يَـُٔودُهُۥ حِفْظُهُمَا ۚ وَهُوَ ٱلْعَلِىُّ ٱلْعَظِيمُ",
        target_count: 1,
        benefit: "لم يمنعه من دخول الجنة إلا الموت",
    },
];

pub fn items_for_category(cat: DhikrCategory) -> Vec<&'static DhikrItem> {
    ADHKAR_LIST.iter().filter(|d| d.category == cat).collect()
}

/// Pure Daily Streak & Wird progress updater.
/// Returns `(new_streak_count, new_last_day, new_today_ayahs, new_today_date)`.
pub fn update_daily_streak_and_wird(
    today: i64,
    prev_streak: u32,
    prev_last_day: i64,
    prev_ayahs_today: u32,
    prev_ayahs_date: i64,
    added_ayahs: u32,
    goal_ayahs: u32,
) -> (u32, i64, u32, i64) {
    let base_today = if prev_ayahs_date == today {
        prev_ayahs_today
    } else {
        0
    };
    let next_today = base_today.saturating_add(added_ayahs);

    let (next_streak, next_last_day) = if next_today >= goal_ayahs.max(1) {
        if prev_last_day == today {
            (prev_streak.max(1), today)
        } else if prev_last_day == today - 1 {
            (prev_streak.saturating_add(1), today)
        } else {
            (1, today)
        }
    } else if prev_last_day < today - 1 {
        (0, prev_last_day)
    } else {
        (prev_streak, prev_last_day)
    };
    (next_streak, next_last_day, next_today, today)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adhkar_categories_populated() {
        assert!(items_for_category(DhikrCategory::Morning).len() >= 6);
        assert!(items_for_category(DhikrCategory::Evening).len() >= 6);
        assert!(items_for_category(DhikrCategory::AfterPrayer).len() >= 4);
    }

    #[test]
    fn test_daily_streak_increments_and_resets() {
        // Reaching goal on day 10 starts streak at 1
        let (s, ld, t, td) = update_daily_streak_and_wird(10, 0, 0, 0, 9, 10, 10);
        assert_eq!((s, ld, t, td), (1, 10, 10, 10));
        // More activity same day keeps streak 1
        let (s2, ld2, t2, _) = update_daily_streak_and_wird(10, s, ld, t, td, 5, 10);
        assert_eq!((s2, ld2, t2), (1, 10, 15));
        // Consecutive day 11 increments streak to 2
        let (s3, ld3, t3, _) = update_daily_streak_and_wird(11, s2, ld2, t2, 10, 10, 10);
        assert_eq!((s3, ld3, t3), (2, 11, 10));
        // Missed day 12, activity on day 13 before goal resets streak to 0
        let (s4, _, t4, _) = update_daily_streak_and_wird(13, s3, ld3, t3, 11, 3, 10);
        assert_eq!((s4, t4), (0, 3));
        // Reaching goal on day 13 restarts streak at 1
        let (s5, ld5, t5, _) = update_daily_streak_and_wird(13, s4, ld3, t4, 13, 7, 10);
        assert_eq!((s5, ld5, t5), (1, 13, 10));
    }
}
