use crate::data::to_arabic_digits;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy)]
pub struct PrayerCity {
    pub id: &'static str,
    pub name: &'static str,
    pub lat: f64,
    pub lng: f64,
    pub std_offset_hours: f64,
    pub fajr_angle: f64,
    pub isha_angle: Option<f64>,
    pub isha_mins: Option<f64>,
}

#[derive(Debug, Clone, Copy)]
pub struct PrayerMeta {
    pub id: &'static str,
    pub label: &'static str,
    pub short_note: &'static str,
}

#[derive(Debug, Clone)]
pub struct PrayerItem {
    pub id: &'static str,
    pub label: &'static str,
    pub short_note: &'static str,
    pub minutes: i32,
    pub angle_deg: f64,
    pub formatted: String,
    pub passed: bool,
}

#[derive(Debug, Clone)]
pub struct DailyPrayerTimes {
    pub city: &'static PrayerCity,
    pub now_mins: f64,
    pub now_angle_deg: f64,
    pub items: Vec<PrayerItem>,
    pub next_index: usize,
    pub remaining_mins: i32,
}

pub const PRAYER_CITIES: &[PrayerCity] = &[
    PrayerCity { id: "cairo", name: "القاهرة، مصر", lat: 30.0444, lng: 31.2357, std_offset_hours: 2.0, fajr_angle: 19.5, isha_angle: Some(17.5), isha_mins: None },
    PrayerCity { id: "alexandria", name: "الإسكندرية، مصر", lat: 31.2001, lng: 29.9187, std_offset_hours: 2.0, fajr_angle: 19.5, isha_angle: Some(17.5), isha_mins: None },
    PrayerCity { id: "makkah", name: "مكة المكرمة", lat: 21.4225, lng: 39.8262, std_offset_hours: 3.0, fajr_angle: 18.5, isha_angle: None, isha_mins: Some(90.0) },
    PrayerCity { id: "madinah", name: "المدينة المنورة", lat: 24.4672, lng: 39.6112, std_offset_hours: 3.0, fajr_angle: 18.5, isha_angle: None, isha_mins: Some(90.0) },
    PrayerCity { id: "riyadh", name: "الرياض", lat: 24.7136, lng: 46.6753, std_offset_hours: 3.0, fajr_angle: 18.5, isha_angle: None, isha_mins: Some(90.0) },
    PrayerCity { id: "kuwait", name: "الكويت", lat: 29.3759, lng: 47.9774, std_offset_hours: 3.0, fajr_angle: 18.0, isha_angle: Some(17.5), isha_mins: None },
    PrayerCity { id: "doha", name: "الدوحة", lat: 25.2854, lng: 51.531, std_offset_hours: 3.0, fajr_angle: 18.5, isha_angle: None, isha_mins: Some(90.0) },
    PrayerCity { id: "dubai", name: "دبي", lat: 25.2048, lng: 55.2708, std_offset_hours: 4.0, fajr_angle: 18.2, isha_angle: Some(18.2), isha_mins: None },
    PrayerCity { id: "amman", name: "عمّان", lat: 31.9454, lng: 35.9284, std_offset_hours: 3.0, fajr_angle: 18.0, isha_angle: Some(17.0), isha_mins: None },
    PrayerCity { id: "jerusalem", name: "القدس الشريف", lat: 31.7683, lng: 35.2137, std_offset_hours: 2.0, fajr_angle: 18.0, isha_angle: Some(17.0), isha_mins: None },
    PrayerCity { id: "baghdad", name: "بغداد", lat: 33.3152, lng: 44.3661, std_offset_hours: 3.0, fajr_angle: 18.0, isha_angle: Some(17.0), isha_mins: None },
    PrayerCity { id: "casablanca", name: "الدار البيضاء", lat: 33.5731, lng: -7.5898, std_offset_hours: 1.0, fajr_angle: 18.0, isha_angle: Some(17.0), isha_mins: None },
    PrayerCity { id: "tunis", name: "تونس", lat: 36.8065, lng: 10.1815, std_offset_hours: 1.0, fajr_angle: 18.0, isha_angle: Some(17.0), isha_mins: None },
    PrayerCity { id: "algiers", name: "الجزائر", lat: 36.7538, lng: 3.0588, std_offset_hours: 1.0, fajr_angle: 18.0, isha_angle: Some(17.0), isha_mins: None },
    PrayerCity { id: "istanbul", name: "إسطنبول", lat: 41.0082, lng: 28.9784, std_offset_hours: 3.0, fajr_angle: 18.0, isha_angle: Some(17.0), isha_mins: None },
    PrayerCity { id: "london", name: "لندن", lat: 51.5072, lng: -0.1276, std_offset_hours: 0.0, fajr_angle: 18.0, isha_angle: Some(17.0), isha_mins: None },
];

pub const PRAYER_META: &[PrayerMeta] = &[
    PrayerMeta { id: "fajr", label: "الفجر", short_note: "بداية الفجر الصادق وتلاوة السحر" },
    PrayerMeta { id: "sunrise", label: "الشروق", short_note: "وقت الضحى والأذكار الصباحية" },
    PrayerMeta { id: "dhuhr", label: "الظهر", short_note: "زوال الشمس ومنتصف النهار" },
    PrayerMeta { id: "asr", label: "العصر", short_note: "الصلاة الوسطى وأذكار المساء" },
    PrayerMeta { id: "maghrib", label: "المغرب", short_note: "غروب الشمس وبداية الليل" },
    PrayerMeta { id: "isha", label: "العشاء", short_note: "السكينة وقيام الليل والوتر" },
];

const D2R: f64 = PI / 180.0;
const R2D: f64 = 180.0 / PI;
#[inline] fn dsin(d: f64) -> f64 { (d * D2R).sin() }
#[inline] fn dcos(d: f64) -> f64 { (d * D2R).cos() }
#[inline] fn dtan(d: f64) -> f64 { (d * D2R).tan() }
#[inline] fn darcsin(x: f64) -> f64 { x.clamp(-1.0, 1.0).asin() * R2D }
#[inline] fn darccos(x: f64) -> f64 { x.clamp(-1.0, 1.0).acos() * R2D }
#[inline] fn darccot(x: f64) -> f64 { (1.0 / x).atan() * R2D }
#[inline] fn fix_hour(h: f64) -> f64 { ((h % 24.0) + 24.0) % 24.0 }

fn to_julian(year: i32, month: i32, day: i32) -> f64 {
    let mut y = year;
    let mut m = month;
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = (y as f64 / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (y + 4716) as f64).floor() + (30.6001 * (m + 1) as f64).floor() + day as f64 + b - 1524.5
}

fn sun_position(jd: f64) -> (f64, f64) {
    let d = jd - 2451545.0;
    let g = fix_hour((357.529 + 0.98560028 * d) / 15.0) * 15.0;
    let q = fix_hour((280.459 + 0.98564736 * d) / 15.0) * 15.0;
    let l = q + 1.915 * dsin(g) + 0.02 * dsin(2.0 * g);
    let e = 23.439 - 0.00000036 * d;
    let ra = (f64::atan2(dcos(e) * dsin(l), dcos(l)) * R2D) / 15.0;
    let decl = darcsin(dsin(e) * dsin(l));
    let eqt = q / 15.0 - fix_hour(ra);
    (decl, eqt)
}

fn sun_angle_time(angle: f64, jd: f64, lat: f64, ccw: bool) -> f64 {
    let (decl, eqt) = sun_position(jd);
    let noon = fix_hour(12.0 - eqt);
    let top = -dsin(angle) - dsin(decl) * dsin(lat);
    let bot = dcos(decl) * dcos(lat);
    let ratio = (top / bot).clamp(-0.999, 0.999);
    let t = (1.0 / 15.0) * darccos(ratio);
    noon + if ccw { -t } else { t }
}

pub fn get_city_config(city_id: &str) -> &'static PrayerCity {
    PRAYER_CITIES
        .iter()
        .find(|c| c.id == city_id)
        .unwrap_or(&PRAYER_CITIES[0])
}

#[cfg(target_os = "windows")]
pub fn current_utc_ymd_hms() -> (i32, i32, i32, i32, i32, i32, i32, i32, i32) {
    use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
    unsafe {
        let st = GetSystemTime();
        let lt = GetLocalTime();
        (
            lt.wYear as i32,
            lt.wMonth as i32,
            lt.wDay as i32,
            lt.wDayOfWeek as i32,
            st.wHour as i32,
            st.wMinute as i32,
            st.wSecond as i32,
            lt.wHour as i32,
            lt.wMinute as i32,
        )
    }
}

#[cfg(not(target_os = "windows"))]
pub fn current_utc_ymd_hms() -> (i32, i32, i32, i32, i32, i32, i32, i32, i32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86400);
    let tod = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    // 1970-01-01 was Thursday (4); Sunday=0..Saturday=6 matches Win32 wDayOfWeek
    let dow = (days + 4).rem_euclid(7) as i32;
    let uh = (tod / 3600) as i32;
    let um = ((tod % 3600) / 60) as i32;
    let us = (tod % 60) as i32;
    (y, m, d, dow, uh, um, us, uh, um)
}

/// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01 -> Y, M, D).
#[cfg(not(target_os = "windows"))]
fn civil_from_days(z: i64) -> (i32, i32, i32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as i32, d as i32)
}

fn days_in_month(year: i32, month: i32) -> i32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Day-of-week (0=Sun..6=Sat) via Sakamoto's formula.
fn day_of_week(year: i32, month: i32, day: i32) -> i32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    (y + y / 4 - y / 100 + y / 400 + T[(month - 1).clamp(0, 11) as usize] + day).rem_euclid(7)
}

/// Finds the last occurrence of `target_dow` (0=Sun..6=Sat) in a given `(year, month)`.
fn last_weekday_of_month(year: i32, month: i32, target_dow: i32) -> i32 {
    let last_day = days_in_month(year, month);
    let last_dow = day_of_week(year, month, last_day);
    let diff = (last_dow - target_dow).rem_euclid(7);
    last_day - diff
}

fn effective_tz_offset_hours(city: &PrayerCity, year: i32, month: i32, day: i32) -> f64 {
    let in_dst = match city.id {
        // Egypt (Law No. 24 of 2023): last Friday of April through last Thursday of October
        "cairo" | "alexandria" => {
            let start_day = last_weekday_of_month(year, 4, 5); // Friday
            let end_day = last_weekday_of_month(year, 10, 4); // Thursday
            (month > 4 && month < 10)
                || (month == 4 && day >= start_day)
                || (month == 10 && day <= end_day)
        }
        // UK BST: last Sunday of March through last Sunday of October (approx day-level)
        "london" => {
            let start_day = last_weekday_of_month(year, 3, 0);
            let end_day = last_weekday_of_month(year, 10, 0);
            (month > 3 && month < 10)
                || (month == 3 && day >= start_day)
                || (month == 10 && day < end_day)
        }
        // Jerusalem IDT: Friday before last Sunday of March through last Sunday of October
        "jerusalem" => {
            let start_day = (last_weekday_of_month(year, 3, 0) - 2).max(1);
            let end_day = last_weekday_of_month(year, 10, 0);
            (month > 3 && month < 10)
                || (month == 3 && day >= start_day)
                || (month == 10 && day < end_day)
        }
        _ => false,
    };
    if in_dst {
        city.std_offset_hours + 1.0
    } else {
        city.std_offset_hours
    }
}

pub fn compute_prayer_times_for_date(
    city_id: &str,
    year: i32,
    month: i32,
    day: i32,
    utc_hour: i32,
    utc_min: i32,
    utc_sec: i32,
) -> DailyPrayerTimes {
    let city = get_city_config(city_id);
    let tz_offset = effective_tz_offset_hours(city, year, month, day);
    let jd = to_julian(year, month, day) - city.lng / (15.0 * 24.0);
    let shift = |h: f64| fix_hour(h + tz_offset - city.lng / 15.0);
    let (_, eqt_noon) = sun_position(jd + 0.5);
    let mid_day = fix_hour(12.0 - eqt_noon);

    let sunrise_h = shift(sun_angle_time(0.833, jd + 6.0 / 24.0, city.lat, true));
    let mut fajr_h = shift(sun_angle_time(city.fajr_angle, jd + 5.0 / 24.0, city.lat, true));
    let dhuhr_h = shift(mid_day + 1.0 / 60.0);

    let (decl, _) = sun_position(jd + 13.0 / 24.0);
    let asr_angle = -darccot(1.0 + dtan((city.lat - decl).abs()));
    let asr_h = shift(sun_angle_time(asr_angle, jd + 13.0 / 24.0, city.lat, false));

    let maghrib_h = shift(sun_angle_time(0.833, jd + 18.0 / 24.0, city.lat, false));
    let mut isha_h = if let Some(mins) = city.isha_mins {
        fix_hour(maghrib_h + mins / 60.0)
    } else {
        shift(sun_angle_time(city.isha_angle.unwrap_or(17.5), jd + 18.0 / 24.0, city.lat, false))
    };

    let night_span = fix_hour(sunrise_h - maghrib_h);
    if fajr_h >= sunrise_h || sunrise_h - fajr_h > night_span {
        fajr_h = (sunrise_h - night_span / 7.0).max(0.05);
    }
    if isha_h <= maghrib_h || isha_h - maghrib_h > night_span {
        isha_h = (maghrib_h + night_span / 7.0).min(23.95);
    }

    let utc_mins = utc_hour as f64 * 60.0 + utc_min as f64 + utc_sec as f64 / 60.0;
    let now_mins = ((utc_mins + tz_offset * 60.0) % 1440.0 + 1440.0) % 1440.0;

    let hours = [fajr_h, sunrise_h, dhuhr_h, asr_h, maghrib_h, isha_h];
    let mut items = Vec::with_capacity(6);
    for (idx, meta) in PRAYER_META.iter().enumerate() {
        let mins = (hours[idx] * 60.0).round() as i32;
        items.push(PrayerItem {
            id: meta.id,
            label: meta.label,
            short_note: meta.short_note,
            minutes: mins,
            angle_deg: (mins as f64 / 1440.0) * 360.0,
            formatted: format_minutes_12h_ar(mins),
            passed: (mins as f64) <= now_mins,
        });
    }

    let (next_index, remaining_mins) = if let Some((i, p)) = items
        .iter()
        .enumerate()
        .find(|(_, p)| (p.minutes as f64) > now_mins)
    {
        (i, (p.minutes as f64 - now_mins).round().max(0.0) as i32)
    } else {
        (0, (1440.0 - now_mins + items[0].minutes as f64).round().max(0.0) as i32)
    };

    DailyPrayerTimes {
        city,
        now_mins,
        now_angle_deg: (now_mins / 1440.0) * 360.0,
        items,
        next_index,
        remaining_mins,
    }
}

pub fn compute_prayer_times_now(city_id: &str) -> DailyPrayerTimes {
    let (y, m, d, _, uh, um, us, _, _) = current_utc_ymd_hms();
    compute_prayer_times_for_date(city_id, y, m, d, uh, um, us)
}

pub fn format_minutes_12h_ar(total_mins: i32) -> String {
    let m_norm = ((total_mins % 1440) + 1440) % 1440;
    let h24 = m_norm / 60;
    let mins = m_norm % 60;
    let suffix = if h24 >= 12 { "م" } else { "ص" };
    let h12 = if h24 % 12 == 0 { 12 } else { h24 % 12 };
    to_arabic_digits(&format!("{:02}:{:02} {}", h12, mins, suffix))
}

pub fn format_countdown_ar(mins: i32) -> String {
    let h = mins / 60;
    let m = mins % 60;
    if h <= 0 {
        to_arabic_digits(&format!("{} د", m))
    } else {
        to_arabic_digits(&format!("{} س {} د", h, m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cairo_prayer_times_order() {
        let p = compute_prayer_times_for_date("cairo", 2026, 12, 7, 10, 0, 0);
        assert_eq!(p.items.len(), 6);
        for w in p.items.windows(2) {
            assert!(w[0].minutes < w[1].minutes, "{} >= {}", w[0].id, w[1].id);
        }
        assert!(p.items[0].minutes >= 240 && p.items[0].minutes <= 360); // Fajr 4:00-6:00 AM
        assert!(p.items[2].minutes >= 690 && p.items[2].minutes <= 780); // Dhuhr 11:30-13:00
    }

    #[test]
    fn test_egypt_dst_exact_boundaries_2026() {
        let cairo = get_city_config("cairo");
        // In 2026: last Friday of April is April 24; last Thursday of October is October 29.
        assert_eq!(effective_tz_offset_hours(cairo, 2026, 4, 23), 2.0);
        assert_eq!(effective_tz_offset_hours(cairo, 2026, 4, 24), 3.0);
        assert_eq!(effective_tz_offset_hours(cairo, 2026, 10, 29), 3.0);
        assert_eq!(effective_tz_offset_hours(cairo, 2026, 10, 30), 2.0);
        // London 2026: last Sunday of March is 29, last Sunday of October is 25.
        let london = get_city_config("london");
        assert_eq!(effective_tz_offset_hours(london, 2026, 3, 28), 0.0);
        assert_eq!(effective_tz_offset_hours(london, 2026, 3, 29), 1.0);
        assert_eq!(effective_tz_offset_hours(london, 2026, 10, 24), 1.0);
        assert_eq!(effective_tz_offset_hours(london, 2026, 10, 25), 0.0);
    }
}
