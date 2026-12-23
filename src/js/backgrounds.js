/**
 * Curated real nature photos + bundled real filmed scenic & space cinema MP4 loops
 * + custom 4K image/video persistence & watery Liquid Glass tuning (0%..100%).
 */

import { getWebGLGlassEngine } from "./webgl_glass.js";

const tauriCore = window.__TAURI__?.core;

const LEGACY_BG_REMAP = {
  mountains: "forest_photo_1",
  valley: "water_photo_4",
  forest: "forest_photo_2",
  ocean: "underwater_photo_2",
  space_4k: "space_jwst_nebula",
  aurora_4k: "ice_glacier_drone",
  motion_4k: "water_cascade_static",
  moon_clouds_4k: "forest_clouds_flow",
  mountains_clouds: "forest_clouds_flow",
  ocean_waves: "water_canyon_river",
  northern_aurora: "ice_glacier_drone",
  space_milkyway: "space_jwst_nebula",
};

export const BACKGROUND_CATEGORIES = [
  { id: "all", label: "الكل" },
  { id: "ice", label: "الجليد والثلوج" },
  { id: "space", label: "الفضاء والسديم" },
  { id: "forest", label: "الغابات والغيوم" },
  { id: "waterfalls", label: "الشلالات والأنهار" },
  { id: "underwater", label: "تحت الماء" },
  { id: "rain", label: "الشتاء والأمطار" },
  { id: "city", label: "أضواء المدن والأحياء" },
];

export const BUILTIN_BACKGROUNDS = [
  // 1. Ice & Snow & Under-Ice (3 Cinema Videos + 5 Photos)
  {
    id: "ice_glacier_drone",
    category: "ice",
    label: "أنهار القطب المتجمد",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/ice_glacier_drone.mp4",
    thumb: "assets/backgrounds/videos/ice_glacier_drone.jpg",
  },
  {
    id: "ice_under_frozen",
    category: "ice",
    label: "غوص تحت الماء المتجمد",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/ice_under_frozen.mp4",
    thumb: "assets/backgrounds/videos/ice_under_frozen.jpg",
  },
  {
    id: "ice_snowfall_static",
    category: "ice",
    label: "تساقط ثلوج هادئ",
    kind: "video",
    badge: "كاميرا ثابتة",
    src: "assets/backgrounds/videos/ice_snowfall_static.mp4",
    thumb: "assets/backgrounds/videos/ice_snowfall_static.jpg",
  },
  {
    id: "ice_snow_crystals",
    category: "ice",
    label: "بلورات الثلج في الغابة",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/ice_snow_crystals.mp4",
    thumb: "assets/backgrounds/videos/ice_snow_crystals.jpg",
  },
  {
    id: "ice_snow_mountains",
    category: "ice",
    label: "قمم الثلوج عند الغسق",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/ice_snow_mountains.mp4",
    thumb: "assets/backgrounds/videos/ice_snow_mountains.jpg",
  },
  { id: "ice_iceland_river", category: "ice", label: "أنهار الجليد في أيسلندا", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/ice_iceland_river.mp4", thumb: "assets/backgrounds/videos/ice_iceland_river.jpg" },
  { id: "ice_arctic_floes", category: "ice", label: "طواف الجليد القطبي من الجو", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/ice_arctic_floes.mp4", thumb: "assets/backgrounds/videos/ice_arctic_floes.jpg" },
  { id: "ice_snowy_fog", category: "ice", label: "ضباب القمم الثلجية البيضاء", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/ice_snowy_fog.mp4", thumb: "assets/backgrounds/videos/ice_snowy_fog.jpg" },
  { id: "ice_alps_timelapse", category: "ice", label: "ثلوج جبال الألب عبر الزمن", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/ice_alps_timelapse.mp4", thumb: "assets/backgrounds/videos/ice_alps_timelapse.jpg" },
  { id: "ice_pine_snow", category: "ice", label: "ثلوج تغطي أغصان الصنوبر", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/ice_pine_snow.mp4", thumb: "assets/backgrounds/videos/ice_pine_snow.jpg" },
  { id: "ice_photo_1", category: "ice", label: "جبال الجليد القطبية", kind: "photo", src: "assets/backgrounds/photos/ice_photo_1.jpg" },
  { id: "ice_photo_2", category: "ice", label: "نهر جليدي صافٍ", kind: "photo", src: "assets/backgrounds/photos/ice_photo_2.jpg" },
  { id: "ice_photo_3", category: "ice", label: "قمم جرينلاند المثلجة", kind: "photo", src: "assets/backgrounds/photos/ice_photo_3.jpg" },
  { id: "ice_photo_4", category: "ice", label: "عمق الجليد الأزرق", kind: "photo", src: "assets/backgrounds/photos/ice_photo_4.jpg" },
  { id: "ice_photo_5", category: "ice", label: "غابة الشتاء البيضاء", kind: "photo", src: "assets/backgrounds/photos/ice_photo_5.jpg" },

  // 2. Space & Nebulas & Black Holes & Planets (3 Cinema Videos + 5 Photos)
  {
    id: "space_jwst_nebula",
    category: "space",
    label: "سديم جيمس ويب والنجوم",
    kind: "video",
    badge: "فضاء حقيقى",
    src: "assets/backgrounds/videos/space_jwst_nebula.mp4",
    thumb: "assets/backgrounds/videos/space_jwst_nebula.jpg",
  },
  {
    id: "space_black_hole",
    category: "space",
    label: "الثقب الأسود والقرص المضيء",
    kind: "video",
    badge: "محاكاة 2K",
    src: "assets/backgrounds/videos/space_black_hole.mp4",
    thumb: "assets/backgrounds/videos/space_black_hole.jpg",
  },
  {
    id: "space_earth_orbit",
    category: "space",
    label: "الأرض والمدار الفضائي",
    kind: "video",
    badge: "محطة الفضاء",
    src: "assets/backgrounds/videos/space_earth_orbit.mp4",
    thumb: "assets/backgrounds/videos/space_earth_orbit.jpg",
  },
  {
    id: "space_lion_nebula",
    category: "space",
    label: "سديم الأسد — جيمس ويب",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/space_lion_nebula.mp4",
    thumb: "assets/backgrounds/videos/space_lion_nebula.jpg",
  },
  {
    id: "space_aurora_cosmos",
    category: "space",
    label: "الشفق القطبي والنجوم",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/space_aurora_cosmos.mp4",
    thumb: "assets/backgrounds/videos/space_aurora_cosmos.jpg",
  },
  { id: "space_nebula_stars", category: "space", label: "سُدم الفضاء وبحر النجوم", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/space_nebula_stars.mp4", thumb: "assets/backgrounds/videos/space_nebula_stars.jpg" },
  { id: "space_star_travel", category: "space", label: "رحلة بين المجرات والسدم", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/space_star_travel.mp4", thumb: "assets/backgrounds/videos/space_star_travel.jpg" },
  { id: "space_desert_stars", category: "space", label: "سماء الصحراء المرصعة بالنجوم", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/space_desert_stars.mp4", thumb: "assets/backgrounds/videos/space_desert_stars.jpg" },
  { id: "space_deep_cosmos", category: "space", label: "مجرات الكون العميق والنجوم", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/space_deep_cosmos.mp4", thumb: "assets/backgrounds/videos/space_deep_cosmos.jpg" },
  { id: "space_colorful_nebula", category: "space", label: "سديم الكون المضيء الملون", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/space_colorful_nebula.mp4", thumb: "assets/backgrounds/videos/space_colorful_nebula.jpg" },
  { id: "space_photo_1", category: "space", label: "أعمدة الخلق والسديم", kind: "photo", src: "assets/backgrounds/photos/space_photo_1.jpg" },
  { id: "space_photo_2", category: "space", label: "سديم المجرة العميق", kind: "photo", src: "assets/backgrounds/photos/space_photo_2.jpg" },
  { id: "space_photo_3", category: "space", label: "أفق الثقب الأسود", kind: "photo", src: "assets/backgrounds/photos/space_photo_3.jpg" },
  { id: "space_photo_4", category: "space", label: "كوكب الأرض من السماء", kind: "photo", src: "assets/backgrounds/photos/space_photo_4.jpg" },
  { id: "space_photo_5", category: "space", label: "حقول النجوم الكونية", kind: "photo", src: "assets/backgrounds/photos/space_photo_5.jpg" },

  // 3. Forests & Clouds (3 Cinema Videos + 5 Photos)
  {
    id: "forest_misty_pines",
    category: "forest",
    label: "غابات الصنوبر والضباب",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/forest_misty_pines.mp4",
    thumb: "assets/backgrounds/videos/forest_misty_pines.jpg",
  },
  {
    id: "forest_clouds_flow",
    category: "forest",
    label: "تدفق الغيوم فوق الجبال",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/forest_clouds_flow.mp4",
    thumb: "assets/backgrounds/videos/forest_clouds_flow.jpg",
  },
  {
    id: "forest_green_canopy",
    category: "forest",
    label: "قمم الأشجار والغابات",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/forest_green_canopy.mp4",
    thumb: "assets/backgrounds/videos/forest_green_canopy.jpg",
  },
  {
    id: "forest_freezing_fog",
    category: "forest",
    label: "ضباب الشتاء بين الأشجار",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/forest_freezing_fog.mp4",
    thumb: "assets/backgrounds/videos/forest_freezing_fog.jpg",
  },
  {
    id: "forest_alpine_valley",
    category: "forest",
    label: "الوادي الأخضر والمرتفعات",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/forest_alpine_valley.mp4",
    thumb: "assets/backgrounds/videos/forest_alpine_valley.jpg",
  },
  { id: "forest_tranquil_slide", category: "forest", label: "سكون الغابة المورقة والأشجار", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/forest_tranquil_slide.mp4", thumb: "assets/backgrounds/videos/forest_tranquil_slide.jpg" },
  { id: "forest_aerial_horizon", category: "forest", label: "أفق الغابات والجبال الممتدة", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/forest_aerial_horizon.mp4", thumb: "assets/backgrounds/videos/forest_aerial_horizon.jpg" },
  { id: "forest_alps_clouds", category: "forest", label: "قمم الألب والغيوم الصافية", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/forest_alps_clouds.mp4", thumb: "assets/backgrounds/videos/forest_alps_clouds.jpg" },
  { id: "forest_blue_clouds", category: "forest", label: "تدفق السحب في السماء الزرقاء", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/forest_blue_clouds.mp4", thumb: "assets/backgrounds/videos/forest_blue_clouds.jpg" },
  { id: "forest_sunlit_meadow", category: "forest", label: "مروج خضراء تحت نور الشمس", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/forest_sunlit_meadow.mp4", thumb: "assets/backgrounds/videos/forest_sunlit_meadow.jpg" },
  { id: "forest_photo_1", category: "forest", label: "غابة ضبابية هادئة", kind: "photo", src: "assets/backgrounds/photos/forest_photo_1.jpg" },
  { id: "forest_photo_2", category: "forest", label: "أشعة الفجر بين الأشجار", kind: "photo", src: "assets/backgrounds/photos/forest_photo_2.jpg" },
  { id: "forest_photo_3", category: "forest", label: "بحر الغيوم الذهبي", kind: "photo", src: "assets/backgrounds/photos/forest_photo_3.jpg" },
  { id: "forest_photo_4", category: "forest", label: "مرتفعات خضراء ساحلية", kind: "photo", src: "assets/backgrounds/photos/forest_photo_4.jpg" },
  { id: "forest_photo_5", category: "forest", label: "موجات السحاب العالية", kind: "photo", src: "assets/backgrounds/photos/forest_photo_5.jpg" },

  // 4. Waterfalls & Rivers (3 Cinema Videos + 5 Photos)
  {
    id: "water_cascade_static",
    category: "waterfalls",
    label: "شلال الغابة الهادئ",
    kind: "video",
    badge: "كاميرا ثابتة",
    src: "assets/backgrounds/videos/water_cascade_static.mp4",
    thumb: "assets/backgrounds/videos/water_cascade_static.jpg",
  },
  {
    id: "water_forest_stream",
    category: "waterfalls",
    label: "جدول ونهر صافٍ",
    kind: "video",
    badge: "كاميرا ثابتة",
    src: "assets/backgrounds/videos/water_forest_stream.mp4",
    thumb: "assets/backgrounds/videos/water_forest_stream.jpg",
  },
  {
    id: "water_canyon_river",
    category: "waterfalls",
    label: "وادي الأنهار والشلالات",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/water_canyon_river.mp4",
    thumb: "assets/backgrounds/videos/water_canyon_river.jpg",
  },
  {
    id: "water_crooked_canyon",
    category: "waterfalls",
    label: "جريان النهر الهادئ",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/water_crooked_canyon.mp4",
    thumb: "assets/backgrounds/videos/water_crooked_canyon.jpg",
  },
  {
    id: "water_crooked_rapids",
    category: "waterfalls",
    label: "ضفاف النهر الصخري",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/water_crooked_rapids.mp4",
    thumb: "assets/backgrounds/videos/water_crooked_rapids.jpg",
  },
  { id: "water_slow_river", category: "waterfalls", label: "انسياب المياه بالعرض البطيء", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/water_slow_river.mp4", thumb: "assets/backgrounds/videos/water_slow_river.jpg" },
  { id: "water_rocky_creek", category: "waterfalls", label: "جدول الجبل بين الصخور", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/water_rocky_creek.mp4", thumb: "assets/backgrounds/videos/water_rocky_creek.jpg" },
  { id: "water_iguazu_falls", category: "waterfalls", label: "شلالات إجوازو الكبرى", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/water_iguazu_falls.mp4", thumb: "assets/backgrounds/videos/water_iguazu_falls.jpg" },
  { id: "water_woods_river", category: "waterfalls", label: "نهر الغابة الهادئ الصافي", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/water_woods_river.mp4", thumb: "assets/backgrounds/videos/water_woods_river.jpg" },
  { id: "water_moss_falls", category: "waterfalls", label: "شلال الطحالب والأوراق الخضراء", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/water_moss_falls.mp4", thumb: "assets/backgrounds/videos/water_moss_falls.jpg" },
  { id: "water_photo_1", category: "waterfalls", label: "شلال صخري متدفق", kind: "photo", src: "assets/backgrounds/photos/water_photo_1.jpg" },
  { id: "water_photo_2", category: "waterfalls", label: "مجرى النهر الأخضر", kind: "photo", src: "assets/backgrounds/photos/water_photo_2.jpg" },
  { id: "water_photo_3", category: "waterfalls", label: "شلالات الجبال العالية", kind: "photo", src: "assets/backgrounds/photos/water_photo_3.jpg" },
  { id: "water_photo_4", category: "waterfalls", label: "نهر الوادي الكبير", kind: "photo", src: "assets/backgrounds/photos/water_photo_4.jpg" },
  { id: "water_photo_5", category: "waterfalls", label: "منعطف النهر الأخضر", kind: "photo", src: "assets/backgrounds/photos/water_photo_5.jpg" },

  // 5. Underwater (3 Cinema Videos + 5 Photos)
  {
    id: "underwater_coral_reef",
    category: "underwater",
    label: "الشعاب المرجانية الهادئة",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/underwater_coral_reef.mp4",
    thumb: "assets/backgrounds/videos/underwater_coral_reef.jpg",
  },
  {
    id: "underwater_deep_blue",
    category: "underwater",
    label: "الأعماق الزرقاء الساكنة",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/underwater_deep_blue.mp4",
    thumb: "assets/backgrounds/videos/underwater_deep_blue.jpg",
  },
  {
    id: "underwater_jellyfish",
    category: "underwater",
    label: "قناديل البحر المضيئة",
    kind: "video",
    badge: "كاميرا ثابتة",
    src: "assets/backgrounds/videos/underwater_jellyfish.mp4",
    thumb: "assets/backgrounds/videos/underwater_jellyfish.jpg",
  },
  {
    id: "underwater_tropical_reef",
    category: "underwater",
    label: "أسماك المرجان والأزرق العميق",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/underwater_tropical_reef.mp4",
    thumb: "assets/backgrounds/videos/underwater_tropical_reef.jpg",
  },
  {
    id: "underwater_ocean_rays",
    category: "underwater",
    label: "حياة الشعاب في قاع المحيط",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/underwater_ocean_rays.mp4",
    thumb: "assets/backgrounds/videos/underwater_ocean_rays.jpg",
  },
  { id: "underwater_bubbles_up", category: "underwater", label: "فقاعات المياه الصافية في الأعماق", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/underwater_bubbles_up.mp4", thumb: "assets/backgrounds/videos/underwater_bubbles_up.jpg" },
  { id: "underwater_pool_rays", category: "underwater", label: "انكسار الضوء تحت سطح الماء", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/underwater_pool_rays.mp4", thumb: "assets/backgrounds/videos/underwater_pool_rays.jpg" },
  { id: "underwater_coral_dive", category: "underwater", label: "شعاب المرجان المضيئة", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/underwater_coral_dive.mp4", thumb: "assets/backgrounds/videos/underwater_coral_dive.jpg" },
  { id: "underwater_multicolor_fish", category: "underwater", label: "حدائق المرجان الحيّة تحت البحر", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/underwater_multicolor_fish.mp4", thumb: "assets/backgrounds/videos/underwater_multicolor_fish.jpg" },
  { id: "underwater_exotic_coral", category: "underwater", label: "أسماك المرجان والأعماق الصافية", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/underwater_exotic_coral.mp4", thumb: "assets/backgrounds/videos/underwater_exotic_coral.jpg" },
  { id: "underwater_photo_1", category: "underwater", label: "تنوع المرجان والأعماق", kind: "photo", src: "assets/backgrounds/photos/underwater_photo_1.jpg" },
  { id: "underwater_photo_2", category: "underwater", label: "شعاب مضيئة تحت البحر", kind: "photo", src: "assets/backgrounds/photos/underwater_photo_2.jpg" },
  { id: "underwater_photo_3", category: "underwater", label: "أشعة الشمس تحت الماء", kind: "photo", src: "assets/backgrounds/photos/underwater_photo_3.jpg" },
  { id: "underwater_photo_4", category: "underwater", label: "حدائق المحيط الهادئ", kind: "photo", src: "assets/backgrounds/photos/underwater_photo_4.jpg" },
  { id: "underwater_photo_5", category: "underwater", label: "سكون الأعماق الليلي", kind: "photo", src: "assets/backgrounds/photos/underwater_photo_5.jpg" },

  // 6. Winter Rain & Quiet Streets (5 Cinema Videos + 3 Photos)
  {
    id: "rain_winter_street",
    category: "rain",
    label: "ليلة ممطرة وفانوس دافئ",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/rain_winter_street.mp4",
    thumb: "assets/backgrounds/videos/rain_winter_street.jpg",
  },
  {
    id: "rain_window_drops_1",
    category: "rain",
    label: "قطرات المطر على الزجاج",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/rain_window_drops_1.mp4",
    thumb: "assets/backgrounds/videos/rain_window_drops_1.jpg",
  },
  {
    id: "rain_window_drops_2",
    category: "rain",
    label: "زخات المطر والطبيعة الضبابية",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/rain_window_drops_2.mp4",
    thumb: "assets/backgrounds/videos/rain_window_drops_2.jpg",
  },
  {
    id: "rain_forest_mist",
    category: "rain",
    label: "هطول المطر وسط الأشجار الهادئة",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/rain_forest_mist.mp4",
    thumb: "assets/backgrounds/videos/rain_forest_mist.jpg",
  },
  {
    id: "rain_puddle_ripples",
    category: "rain",
    label: "تموجات المطر الليلي الساكن",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/rain_puddle_ripples.mp4",
    thumb: "assets/backgrounds/videos/rain_puddle_ripples.jpg",
  },
  { id: "rain_storm_clouds", category: "rain", label: "سحب الرعد والبرق الساكن", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/rain_storm_clouds.mp4", thumb: "assets/backgrounds/videos/rain_storm_clouds.jpg" },
  { id: "rain_roof_drops", category: "rain", label: "تساقط قطرات المطر عن قرب", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/rain_roof_drops.mp4", thumb: "assets/backgrounds/videos/rain_roof_drops.jpg" },
  { id: "rain_night_clouds", category: "rain", label: "غيوم المطر وأضواء السماء ليلاً", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/rain_night_clouds.mp4", thumb: "assets/backgrounds/videos/rain_night_clouds.jpg" },
  { id: "rain_street_drops", category: "rain", label: "أجواء المطر الهادئ والشتاء", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/rain_street_drops.mp4", thumb: "assets/backgrounds/videos/rain_street_drops.jpg" },
  { id: "rain_lake_ripples", category: "rain", label: "حلقات المطر على صفحة البحيرة", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/rain_lake_ripples.mp4", thumb: "assets/backgrounds/videos/rain_lake_ripples.jpg" },
  { id: "rain_photo_1", category: "rain", label: "فانوس شتوي ومطر هادئ", kind: "photo", src: "assets/backgrounds/photos/rain_photo_1.jpg" },
  { id: "rain_photo_2", category: "rain", label: "قطرات المطر الندية", kind: "photo", src: "assets/backgrounds/photos/rain_photo_2.jpg" },
  { id: "rain_photo_3", category: "rain", label: "أجواء الغيم والمطر", kind: "photo", src: "assets/backgrounds/photos/rain_photo_3.jpg" },

  // 7. Illuminated Cities & Night Neighborhoods (5 Cinema Videos + 3 Photos - Zero Humans)
  {
    id: "city_charlotte_night",
    category: "city",
    label: "أضواء المدينة وقت الغسق",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/city_charlotte_night.mp4",
    thumb: "assets/backgrounds/videos/city_charlotte_night.jpg",
  },
  {
    id: "city_ljubljana_night",
    category: "city",
    label: "إطلالة الأحياء الليلية المضيئة",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/city_ljubljana_night.mp4",
    thumb: "assets/backgrounds/videos/city_ljubljana_night.jpg",
  },
  {
    id: "city_neighborhood_lights",
    category: "city",
    label: "شوارع وأبراج المدينة ليلاً",
    kind: "video",
    badge: "١٠٨٠p",
    src: "assets/backgrounds/videos/city_neighborhood_lights.mp4",
    thumb: "assets/backgrounds/videos/city_neighborhood_lights.jpg",
  },
  {
    id: "city_starry_skyline",
    category: "city",
    label: "سكون الأفق الليلي والنجوم",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/city_starry_skyline.mp4",
    thumb: "assets/backgrounds/videos/city_starry_skyline.jpg",
  },
  {
    id: "city_night_skyline",
    category: "city",
    label: "أضواء الأفق الهادئة ليلاً",
    kind: "video",
    badge: "سينما حية",
    src: "assets/backgrounds/videos/city_night_skyline.mp4",
    thumb: "assets/backgrounds/videos/city_night_skyline.jpg",
  },
  { id: "city_aerial_glow", category: "city", label: "إطلالة جوية لأضواء المدينة ليلاً", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/city_aerial_glow.mp4", thumb: "assets/backgrounds/videos/city_aerial_glow.jpg" },
  { id: "city_avenue_lights", category: "city", label: "طرقات المدينة المضيئة ليلاً", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/city_avenue_lights.mp4", thumb: "assets/backgrounds/videos/city_avenue_lights.jpg" },
  { id: "city_night_boulevard", category: "city", label: "أضواء الشوارع والأبراج الهادئة", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/city_night_boulevard.mp4", thumb: "assets/backgrounds/videos/city_night_boulevard.jpg" },
  { id: "city_lighthouse_beam", category: "city", label: "المنارة المضيئة في سكون الليل", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/city_lighthouse_beam.mp4", thumb: "assets/backgrounds/videos/city_lighthouse_beam.jpg" },
  { id: "city_sea_beacon", category: "city", label: "نور المنارة وسط البحر الهادئ", kind: "video", badge: "جديد", src: "assets/backgrounds/videos/city_sea_beacon.mp4", thumb: "assets/backgrounds/videos/city_sea_beacon.jpg" },
  { id: "city_photo_1", category: "city", label: "غسق المدينة المضيئة", kind: "photo", src: "assets/backgrounds/photos/city_photo_1.jpg" },
  { id: "city_photo_2", category: "city", label: "إطلالة الأحياء الساكنة", kind: "photo", src: "assets/backgrounds/photos/city_photo_2.jpg" },
  { id: "city_photo_3", category: "city", label: "أضواء السماء الليلية", kind: "photo", src: "assets/backgrounds/photos/city_photo_3.jpg" },
];

export function getBackgroundsByCategory(categoryId = "all", mediaFilter = "all") {
  let pool =
    !categoryId || categoryId === "all"
      ? BUILTIN_BACKGROUNDS
      : BUILTIN_BACKGROUNDS.filter((bg) => bg.category === categoryId);
  if (mediaFilter === "videos") {
    pool = pool.filter((bg) => bg.kind === "video");
  } else if (mediaFilter === "photos") {
    pool = pool.filter((bg) => bg.kind === "photo");
  }
  return pool;
}

let autoRotateTimer = null;

export function startAutoRotateBackground(getStateFn, onRotateCallback) {
  stopAutoRotateBackground();
  const state = getStateFn?.();
  if (!state?.auto_rotate_bg) return;
  const secs = Math.max(20, Number(state.auto_rotate_secs) || 120);
  autoRotateTimer = setInterval(() => {
    const cur = getStateFn?.();
    if (!cur?.auto_rotate_bg) {
      stopAutoRotateBackground();
      return;
    }
    const mediaMode = cur.auto_rotate_media || "all";
    const allowedAll = getBackgroundsByCategory("all", mediaMode);
    const curId = normalizeBackgroundId(cur.background_id);
    const currentBg = BUILTIN_BACKGROUNDS.find((b) => b.id === curId);
    const sameCat = currentBg
      ? allowedAll.filter((b) => b.category === currentBg.category)
      : allowedAll;
    const pool = sameCat.length > 1 ? sameCat : allowedAll;
    const list = pool.length > 0 ? pool : BUILTIN_BACKGROUNDS;
    const idx = list.findIndex((b) => b.id === curId);
    const next = list[(idx + 1) % list.length] || list[0];
    if (next) {
      onRotateCallback?.(next);
    }
  }, secs * 1000);
}

export function stopAutoRotateBackground() {
  if (autoRotateTimer) {
    clearInterval(autoRotateTimer);
    autoRotateTimer = null;
  }
}

let customDataUrlCache = null;

export function isVideoPath(path = "") {
  return /\.(mp4|webm)(\?.*)?$/i.test(String(path));
}

export function normalizeBackgroundId(id) {
  return LEGACY_BG_REMAP[id] || id;
}

export function resolveBackgroundUrl(backgroundId, customPath) {
  const cleanId = normalizeBackgroundId(backgroundId);
  if (cleanId === "custom") {
    if (!isVideoPath(customPath) && customDataUrlCache) return customDataUrlCache;
    if (customPath && tauriCore?.convertFileSrc) {
      return tauriCore.convertFileSrc(customPath);
    }
  }
  const found = BUILTIN_BACKGROUNDS.find((bg) => bg.id === cleanId);
  return found?.src || BUILTIN_BACKGROUNDS[0].src;
}

export async function applyBackground(backgroundId, customPath, { lowRamMode = null } = {}) {
  const useLowRam =
    lowRamMode !== null
      ? Boolean(lowRamMode)
      : document.documentElement.classList.contains("low-ram-mode");
  const platformParam =
    typeof window !== "undefined"
      ? new URLSearchParams(window.location.search).get("platform")
      : null;
  const targetFlag =
    typeof window !== "undefined"
      ? window.__UNS_TARGET__ || document.documentElement.dataset.appTarget || null
      : null;
  const isAndroidNoVideoApk =
    typeof window !== "undefined" &&
    (window.location.hostname === "uns.local" ||
      window.__UNS_ANDROID_APP__ === true ||
      window.__UNS_ANDROID_TV__ === true ||
      targetFlag === "mobile" ||
      targetFlag === "tablet" ||
      targetFlag === "tv" ||
      platformParam === "android" ||
      platformParam === "mobile" ||
      platformParam === "tablet" ||
      platformParam === "tv");
  const cleanId = normalizeBackgroundId(backgroundId);
  const preset = BUILTIN_BACKGROUNDS.find((bg) => bg.id === cleanId);
  const bgImg = document.getElementById("app-bg-img");
  const bgVideo = document.getElementById("app-bg-video");
  const engine = getWebGLGlassEngine();

  engine?.setSceneMode?.(0);

  if (preset?.kind === "video" && !useLowRam && !isAndroidNoVideoApk) {
    if (bgVideo) {
      bgVideo.loop = true;
      bgVideo.muted = true;
      bgVideo.autoplay = true;
      bgVideo.playsInline = true;
      bgVideo.disableRemotePlayback = true;
      bgVideo.preload = "auto";
      bgVideo.classList.remove("hidden");
      if (!bgVideo.getAttribute("src")?.endsWith(preset.src)) {
        bgVideo.pause();
        bgVideo.src = preset.src;
        bgVideo.load();
      }
      if (!bgVideo.dataset.watchdogBound) {
        bgVideo.dataset.watchdogBound = "1";
        bgVideo.addEventListener("error", () => {
          // Graceful HD photo fallback when video clips are omitted (e.g., compact Android/TV APK)
          const curPreset = BUILTIN_BACKGROUNDS.find((b) => bgVideo.getAttribute("src")?.endsWith(b.src));
          bgVideo.pause();
          bgVideo.classList.add("hidden");
          engine?.setVideoSource?.(null);
          if (bgImg && curPreset?.thumb) {
            bgImg.src = curPreset.thumb;
          }
        });
        bgVideo.addEventListener("ended", () => {
          if (!bgVideo.classList.contains("hidden")) {
            bgVideo.currentTime = 0;
            bgVideo.play().catch(() => {});
          }
        });
        bgVideo.addEventListener("timeupdate", () => {
          // Proactive EOF wrap prevents Win11 MediaFoundation from freezing on the last frame
          if (
            bgVideo.loop &&
            !bgVideo.classList.contains("hidden") &&
            Number.isFinite(bgVideo.duration) &&
            bgVideo.duration > 0.5 &&
            bgVideo.currentTime >= bgVideo.duration - 0.14
          ) {
            bgVideo.currentTime = 0.02;
            if (bgVideo.paused) bgVideo.play().catch(() => {});
          }
        });
        bgVideo.addEventListener("stalled", () => {
          if (!bgVideo.classList.contains("hidden") && bgVideo.paused) {
            bgVideo.play().catch(() => {});
          }
        });
        bgVideo.addEventListener("waiting", () => {
          if (!bgVideo.classList.contains("hidden") && bgVideo.paused) {
            bgVideo.play().catch(() => {});
          }
        });
        document.addEventListener("visibilitychange", () => {
          if (document.hidden) {
            if (!bgVideo.paused) bgVideo.pause();
          } else if (!bgVideo.classList.contains("hidden") && bgVideo.paused) {
            bgVideo.play().catch(() => {});
          }
        });
      }
      bgVideo.play().catch(() => {});
      engine?.setVideoSource?.(bgVideo);
    }
    if (bgImg && preset.thumb && !bgImg.getAttribute("src")) {
      bgImg.src = preset.thumb;
    }
    return;
  }

  if (cleanId === "custom" && isVideoPath(customPath) && !useLowRam) {
    const videoUrl = tauriCore?.convertFileSrc ? tauriCore.convertFileSrc(customPath) : customPath;
    if (bgVideo && videoUrl) {
      bgVideo.loop = true;
      bgVideo.muted = true;
      bgVideo.autoplay = true;
      bgVideo.playsInline = true;
      bgVideo.classList.remove("hidden");
      if (bgVideo.src !== videoUrl) {
        bgVideo.src = videoUrl;
        bgVideo.load();
      }
      bgVideo.play().catch(() => {});
      engine?.setVideoSource?.(bgVideo);
    }
    return;
  }

  if (bgVideo) {
    bgVideo.pause();
    bgVideo.removeAttribute("src");
    bgVideo.classList.add("hidden");
  }
  engine?.setVideoSource?.(null);

  let src =
    preset?.kind === "video" && preset.thumb
      ? preset.thumb
      : cleanId === "custom" && isVideoPath(customPath)
      ? BUILTIN_BACKGROUNDS[0].thumb || BUILTIN_BACKGROUNDS[0].src
      : resolveBackgroundUrl(cleanId, customPath);

  if (cleanId === "custom" && !customDataUrlCache && tauriCore?.invoke) {
    try {
      const dataUrl = await tauriCore.invoke("read_custom_background_data_url");
      if (dataUrl) {
        customDataUrlCache = dataUrl;
        src = dataUrl;
      }
    } catch (err) {
      console.warn("Could not read custom background data URL:", err);
    }
  }

  if (bgImg) {
    bgImg.classList.add("is-switching");
    const onDone = () => bgImg.classList.remove("is-switching");
    bgImg.addEventListener("load", onDone, { once: true });
    bgImg.src = src;
    setTimeout(onDone, 180);
  }
}

export function applyVisualPreferences({ glassIntensity = 0.55, bgBrightness = 0.92 } = {}) {
  const g = Math.max(0.0, Math.min(1.0, Number(glassIntensity)));
  const b = Math.max(0.35, Math.min(1.2, Number(bgBrightness)));

  const lensBlurPx = Math.round(g * 14);
  const blurPx = Math.round(2 + g * 18);
  const lensAlpha = (g * 0.24).toFixed(3);
  const surfaceAlpha = (0.04 + g * 0.24).toFixed(3);
  const controlAlpha = (0.08 + g * 0.26).toFixed(3);
  const readerAlpha = (0.18 + g * 0.34).toFixed(3);

  const root = document.documentElement.style;
  root.setProperty("--glass-lens-blur", `${lensBlurPx}px`);
  root.setProperty("--glass-blur", `${blurPx}px`);
  root.setProperty("--glass-lens-bg", `rgba(10, 18, 30, ${lensAlpha})`);
  root.setProperty("--glass-bg", `rgba(10, 18, 32, ${surfaceAlpha})`);
  root.setProperty("--glass-surface-control", `rgba(12, 22, 38, ${controlAlpha})`);
  root.setProperty("--glass-reader-bg", `rgba(8, 16, 28, ${readerAlpha})`);
  root.setProperty("--bg-brightness", String(b));

  getWebGLGlassEngine()?.setPreferences({ glassIntensity: g, bgBrightness: b });
}

export async function uploadCustomBackground(file) {
  if (!tauriCore?.invoke) {
    throw new Error("Tauri backend is unavailable");
  }
  const buffer = await file.arrayBuffer();
  const bytes = Array.from(new Uint8Array(buffer));
  const savedPath = await tauriCore.invoke("save_custom_background", {
    filename: file.name,
    bytes,
  });
  if (!isVideoPath(savedPath)) {
    const dataUrl = await tauriCore.invoke("read_custom_background_data_url");
    if (dataUrl) {
      customDataUrlCache = dataUrl;
    }
  } else {
    customDataUrlCache = null;
  }
  return savedPath;
}
