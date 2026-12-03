/**
 * Offline astronomical Islamic Prayer Times calculator + Wheel Timeline data model.
 * Uses standard solar declination & equation-of-time formulas with per-city conventions.
 */

export const PRAYER_CITIES = [
  { id: "cairo", name: "القاهرة، مصر", lat: 30.0444, lng: 31.2357, tz: "Africa/Cairo", fajr: 19.5, isha: 17.5 },
  { id: "alexandria", name: "الإسكندرية، مصر", lat: 31.2001, lng: 29.9187, tz: "Africa/Cairo", fajr: 19.5, isha: 17.5 },
  { id: "makkah", name: "مكة المكرمة", lat: 21.4225, lng: 39.8262, tz: "Asia/Riyadh", fajr: 18.5, ishaMins: 90 },
  { id: "madinah", name: "المدينة المنورة", lat: 24.4672, lng: 39.6112, tz: "Asia/Riyadh", fajr: 18.5, ishaMins: 90 },
  { id: "riyadh", name: "الرياض", lat: 24.7136, lng: 46.6753, tz: "Asia/Riyadh", fajr: 18.5, ishaMins: 90 },
  { id: "kuwait", name: "الكويت", lat: 29.3759, lng: 47.9774, tz: "Asia/Kuwait", fajr: 18.0, isha: 17.5 },
  { id: "doha", name: "الدوحة", lat: 25.2854, lng: 51.531, tz: "Asia/Qatar", fajr: 18.5, ishaMins: 90 },
  { id: "dubai", name: "دبي", lat: 25.2048, lng: 55.2708, tz: "Asia/Dubai", fajr: 18.2, isha: 18.2 },
  { id: "amman", name: "عمّان", lat: 31.9454, lng: 35.9284, tz: "Asia/Amman", fajr: 18.0, isha: 17.0 },
  { id: "jerusalem", name: "القدس الشريف", lat: 31.7683, lng: 35.2137, tz: "Asia/Jerusalem", fajr: 18.0, isha: 17.0 },
  { id: "baghdad", name: "بغداد", lat: 33.3152, lng: 44.3661, tz: "Asia/Baghdad", fajr: 18.0, isha: 17.0 },
  { id: "casablanca", name: "الدار البيضاء", lat: 33.5731, lng: -7.5898, tz: "Africa/Casablanca", fajr: 18.0, isha: 17.0 },
  { id: "tunis", name: "تونس", lat: 36.8065, lng: 10.1815, tz: "Africa/Tunis", fajr: 18.0, isha: 17.0 },
  { id: "algiers", name: "الجزائر", lat: 36.7538, lng: 3.0588, tz: "Africa/Algiers", fajr: 18.0, isha: 17.0 },
  { id: "istanbul", name: "إسطنبول", lat: 41.0082, lng: 28.9784, tz: "Europe/Istanbul", fajr: 18.0, isha: 17.0 },
  { id: "london", name: "لندن", lat: 51.5072, lng: -0.1276, tz: "Europe/London", fajr: 18.0, isha: 17.0 },
];

export const PRAYER_META = [
  { id: "fajr", label: "الفجر", shortNote: "بداية الفجر الصادق وتلاوة السحر" },
  { id: "sunrise", label: "الشروق", shortNote: "وقت الضحى والأذكار الصباحية" },
  { id: "dhuhr", label: "الظهر", shortNote: "زوال الشمس ومنتصف النهار" },
  { id: "asr", label: "العصر", shortNote: "الصلاة الوسطى وأذكار المساء" },
  { id: "maghrib", label: "المغرب", shortNote: "غروب الشمس وبداية الليل" },
  { id: "isha", label: "العشاء", shortNote: "السكينة وقيام الليل والوتر" },
];

const D2R = Math.PI / 180;
const R2D = 180 / Math.PI;
const sin = (d) => Math.sin(d * D2R);
const cos = (d) => Math.cos(d * D2R);
const tan = (d) => Math.tan(d * D2R);
const arcsin = (x) => Math.asin(Math.max(-1, Math.min(1, x))) * R2D;
const arccos = (x) => Math.acos(Math.max(-1, Math.min(1, x))) * R2D;
const arccot = (x) => Math.atan(1 / x) * R2D;
const fixHour = (h) => ((h % 24) + 24) % 24;

function toJulian(year, month, day) {
  let y = year;
  let m = month;
  if (m <= 2) {
    y -= 1;
    m += 12;
  }
  const a = Math.floor(y / 100);
  const b = 2 - a + Math.floor(a / 4);
  return Math.floor(365.25 * (y + 4716)) + Math.floor(30.6001 * (m + 1)) + day + b - 1524.5;
}

function sunPosition(jd) {
  const d = jd - 2451545.0;
  const g = fixHour((357.529 + 0.98560028 * d) / 15) * 15;
  const q = fixHour((280.459 + 0.98564736 * d) / 15) * 15;
  const l = q + 1.915 * sin(g) + 0.02 * sin(2 * g);
  const e = 23.439 - 0.00000036 * d;
  const ra = (Math.atan2(cos(e) * sin(l), cos(l)) * R2D) / 15;
  const decl = arcsin(sin(e) * sin(l));
  const eqt = q / 15 - fixHour(ra);
  return { decl, eqt };
}

/**
 * Resolve current UTC offset in fractional hours for any IANA timezone on date `d`.
 */
export function getTimeZoneOffsetHours(timeZone, date = new Date()) {
  try {
    const parts = new Intl.DateTimeFormat("en-US", {
      timeZone,
      hour12: false,
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    }).formatToParts(date);
    const val = (t) => Number(parts.find((p) => p.type === t)?.value || 0);
    const asUtc = Date.UTC(val("year"), val("month") - 1, val("day"), val("hour") % 24, val("minute"));
    const nowUtc = Date.UTC(
      date.getUTCFullYear(),
      date.getUTCMonth(),
      date.getUTCDate(),
      date.getUTCHours(),
      date.getUTCMinutes()
    );
    return Math.round((asUtc - nowUtc) / 60000) / 60;
  } catch {
    return -date.getTimezoneOffset() / 60;
  }
}

export function getCityCurrentClockMinutes(timeZone, date = new Date()) {
  try {
    const parts = new Intl.DateTimeFormat("en-US", {
      timeZone,
      hour12: false,
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
    }).formatToParts(date);
    const val = (t) => Number(parts.find((p) => p.type === t)?.value || 0);
    return (val("hour") % 24) * 60 + val("minute") + val("second") / 60;
  } catch {
    return date.getHours() * 60 + date.getMinutes() + date.getSeconds() / 60;
  }
}

export function getCityConfig(cityId = "cairo") {
  return PRAYER_CITIES.find((c) => c.id === cityId) || PRAYER_CITIES[0];
}

function sunAngleTime(angle, jd, lat, ccw = false) {
  const { decl, eqt } = sunPosition(jd);
  const noon = fixHour(12 - eqt);
  const top = -sin(angle) - sin(decl) * sin(lat);
  const bot = cos(decl) * cos(lat);
  const ratio = Math.max(-0.999, Math.min(0.999, top / bot));
  const t = (1 / 15) * arccos(ratio);
  return noon + (ccw ? -t : t);
}

/**
 * Compute daily prayer times in minutes since 00:00 local city time.
 */
export function computePrayerTimesForCity(cityId = "cairo", now = new Date()) {
  const city = getCityConfig(cityId);
  const tzOffset = getTimeZoneOffsetHours(city.tz, now);
  const jd = toJulian(now.getFullYear(), now.getMonth() + 1, now.getDate()) - city.lng / (15 * 24);

  const shift = (h) => fixHour(h + tzOffset - city.lng / 15);
  const midDay = () => fixHour(12 - sunPosition(jd + 0.5).eqt);

  const sunriseH = shift(sunAngleTime(0.833, jd + 6 / 24, city.lat, true));
  let fajrH = shift(sunAngleTime(city.fajr, jd + 5 / 24, city.lat, true));
  const dhuhrH = shift(midDay() + 1 / 60);

  const { decl } = sunPosition(jd + 13 / 24);
  const asrAngle = -arccot(1 + tan(Math.abs(city.lat - decl)));
  const asrH = shift(sunAngleTime(asrAngle, jd + 13 / 24, city.lat, false));

  const maghribH = shift(sunAngleTime(0.833, jd + 18 / 24, city.lat, false));
  let ishaH = city.ishaMins
    ? fixHour(maghribH + city.ishaMins / 60)
    : shift(sunAngleTime(city.isha, jd + 18 / 24, city.lat, false));

  // High-latitude persistent twilight guard (e.g. London summer solstice): keep Fajr/Isha inside the same civil day
  const nightSpan = fixHour(sunriseH - maghribH);
  if (fajrH >= sunriseH || sunriseH - fajrH > nightSpan) {
    fajrH = Math.max(0.05, sunriseH - nightSpan / 7);
  }
  if (ishaH <= maghribH || ishaH - maghribH > nightSpan) {
    ishaH = Math.min(23.95, maghribH + nightSpan / 7);
  }

  const hoursMap = {
    fajr: fajrH,
    sunrise: sunriseH,
    dhuhr: dhuhrH,
    asr: asrH,
    maghrib: maghribH,
    isha: ishaH,
  };

  const nowMins = getCityCurrentClockMinutes(city.tz, now);
  const items = PRAYER_META.map((meta) => {
    const mins = Math.round(hoursMap[meta.id] * 60);
    return {
      ...meta,
      minutes: mins,
      angleDeg: (mins / 1440) * 360,
      formatted: formatMinutes12hAr(mins),
      passed: mins <= nowMins,
    };
  });

  let nextIdx = items.findIndex((p) => p.minutes > nowMins);
  let remainingMins = 0;
  if (nextIdx >= 0) {
    remainingMins = Math.max(0, Math.round(items[nextIdx].minutes - nowMins));
  } else {
    nextIdx = 0;
    remainingMins = Math.max(0, Math.round(1440 - nowMins + items[0].minutes));
  }

  return {
    city,
    nowMins,
    nowAngleDeg: (nowMins / 1440) * 360,
    items,
    nextIndex: nextIdx,
    nextPrayer: items[nextIdx],
    remainingMins,
  };
}

export function formatMinutes12hAr(totalMins) {
  const mNorm = ((Math.round(totalMins) % 1440) + 1440) % 1440;
  const h24 = Math.floor(mNorm / 60);
  const mins = mNorm % 60;
  const suffix = h24 >= 12 ? "م" : "ص";
  const h12 = h24 % 12 === 0 ? 12 : h24 % 12;
  const pad = (n) => String(n).padStart(2, "0");
  return `${pad(h12)}:${pad(mins)} ${suffix}`.replace(/[0-9]/g, (d) => "٠١٢٣٤٥٦٧٨٩"[Number(d)]);
}

export function formatCountdownAr(mins) {
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  const toAr = (n) => String(n).replace(/[0-9]/g, (d) => "٠١٢٣٤٥٦٧٨٩"[Number(d)]);
  if (h <= 0) return `${toAr(m)} د`;
  return `${toAr(h)} س ${toAr(m)} د`;
}
