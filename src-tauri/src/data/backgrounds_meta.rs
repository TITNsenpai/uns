#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BgKind {
    Video,
    Photo,
}

#[derive(Debug, Clone, Copy)]
pub struct BackgroundCategory {
    pub id: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct BackgroundPreset {
    pub id: &'static str,
    pub category: &'static str,
    pub label: &'static str,
    pub kind: BgKind,
    pub badge: &'static str,
    pub src: &'static str,
    pub thumb: &'static str,
}

pub const BACKGROUND_CATEGORIES: &[BackgroundCategory] = &[
    BackgroundCategory { id: "all", label: "الكل" },
    BackgroundCategory { id: "ice", label: "الجليد والثلوج" },
    BackgroundCategory { id: "space", label: "الفضاء والسديم" },
    BackgroundCategory { id: "forest", label: "الغابات والغيوم" },
    BackgroundCategory { id: "waterfalls", label: "الشلالات والأنهار" },
    BackgroundCategory { id: "underwater", label: "تحت الماء" },
    BackgroundCategory { id: "rain", label: "الشتاء والأمطار" },
    BackgroundCategory { id: "city", label: "أضواء المدن والأحياء" },
];

pub const BUILTIN_BACKGROUNDS: &[BackgroundPreset] = &[
    // 1. Ice & Snow
    BackgroundPreset { id: "ice_glacier_drone", category: "ice", label: "أنهار القطب المتجمد", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/ice_glacier_drone.mp4", thumb: "assets/backgrounds/videos/ice_glacier_drone.jpg" },
    BackgroundPreset { id: "ice_under_frozen", category: "ice", label: "غوص تحت الماء المتجمد", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/ice_under_frozen.mp4", thumb: "assets/backgrounds/videos/ice_under_frozen.jpg" },
    BackgroundPreset { id: "ice_snowfall_static", category: "ice", label: "تساقط ثلوج هادئ", kind: BgKind::Video, badge: "كاميرا ثابتة", src: "assets/backgrounds/videos/ice_snowfall_static.mp4", thumb: "assets/backgrounds/videos/ice_snowfall_static.jpg" },
    BackgroundPreset { id: "ice_snow_crystals", category: "ice", label: "بلورات الثلج في الغابة", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/ice_snow_crystals.mp4", thumb: "assets/backgrounds/videos/ice_snow_crystals.jpg" },
    BackgroundPreset { id: "ice_snow_mountains", category: "ice", label: "قمم الثلوج عند الغسق", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/ice_snow_mountains.mp4", thumb: "assets/backgrounds/videos/ice_snow_mountains.jpg" },
    BackgroundPreset { id: "ice_iceland_river", category: "ice", label: "أنهار الجليد في أيسلندا", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/ice_iceland_river.mp4", thumb: "assets/backgrounds/videos/ice_iceland_river.jpg" },
    BackgroundPreset { id: "ice_arctic_floes", category: "ice", label: "طواف الجليد القطبي من الجو", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/ice_arctic_floes.mp4", thumb: "assets/backgrounds/videos/ice_arctic_floes.jpg" },
    BackgroundPreset { id: "ice_snowy_fog", category: "ice", label: "ضباب القمم الثلجية البيضاء", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/ice_snowy_fog.mp4", thumb: "assets/backgrounds/videos/ice_snowy_fog.jpg" },
    BackgroundPreset { id: "ice_alps_timelapse", category: "ice", label: "ثلوج جبال الألب عبر الزمن", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/ice_alps_timelapse.mp4", thumb: "assets/backgrounds/videos/ice_alps_timelapse.jpg" },
    BackgroundPreset { id: "ice_pine_snow", category: "ice", label: "ثلوج تغطي أغصان الصنوبر", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/ice_pine_snow.mp4", thumb: "assets/backgrounds/videos/ice_pine_snow.jpg" },
    BackgroundPreset { id: "ice_fjord_drift", category: "ice", label: "غروب القطب فوق سفوح الثلج", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/ice_fjord_drift.mp4", thumb: "assets/backgrounds/videos/ice_fjord_drift.jpg" },
    BackgroundPreset { id: "ice_northern_glacier", category: "ice", label: "أغصان الصنوبر والثلج المتساقط", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/ice_northern_glacier.mp4", thumb: "assets/backgrounds/videos/ice_northern_glacier.jpg" },
    BackgroundPreset { id: "ice_photo_1", category: "ice", label: "جبال الجليد القطبية", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/ice_photo_1.jpg", thumb: "assets/backgrounds/photos/ice_photo_1.jpg" },
    BackgroundPreset { id: "ice_photo_2", category: "ice", label: "نهر جليدي صافٍ", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/ice_photo_2.jpg", thumb: "assets/backgrounds/photos/ice_photo_2.jpg" },
    BackgroundPreset { id: "ice_photo_3", category: "ice", label: "قمم جرينلاند المثلجة", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/ice_photo_3.jpg", thumb: "assets/backgrounds/photos/ice_photo_3.jpg" },
    BackgroundPreset { id: "ice_photo_4", category: "ice", label: "عمق الجليد الأزرق", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/ice_photo_4.jpg", thumb: "assets/backgrounds/photos/ice_photo_4.jpg" },
    BackgroundPreset { id: "ice_photo_5", category: "ice", label: "غابة الشتاء البيضاء", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/ice_photo_5.jpg", thumb: "assets/backgrounds/photos/ice_photo_5.jpg" },
    BackgroundPreset { id: "ice_photo_6", category: "ice", label: "بحيرة الجليد الأزرق الساكنة", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/ice_photo_6.jpg", thumb: "assets/backgrounds/photos/ice_photo_6.jpg" },
    BackgroundPreset { id: "ice_photo_7", category: "ice", label: "كوخ الشتاء وغابة الثلوج", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/ice_photo_7.jpg", thumb: "assets/backgrounds/photos/ice_photo_7.jpg" },
    BackgroundPreset { id: "ice_photo_8", category: "ice", label: "انعكاس القمم المثلجة", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/ice_photo_8.jpg", thumb: "assets/backgrounds/photos/ice_photo_8.jpg" },

    // 2. Space & Nebulas
    BackgroundPreset { id: "space_jwst_nebula", category: "space", label: "سديم جيمس ويب والنجوم", kind: BgKind::Video, badge: "فضاء حقيقي", src: "assets/backgrounds/videos/space_jwst_nebula.mp4", thumb: "assets/backgrounds/videos/space_jwst_nebula.jpg" },
    BackgroundPreset { id: "space_black_hole", category: "space", label: "الثقب الأسود والقرص المضيء", kind: BgKind::Video, badge: "محاكاة 2K", src: "assets/backgrounds/videos/space_black_hole.mp4", thumb: "assets/backgrounds/videos/space_black_hole.jpg" },
    BackgroundPreset { id: "space_earth_orbit", category: "space", label: "الأرض والمدار الفضائي", kind: BgKind::Video, badge: "محطة الفضاء", src: "assets/backgrounds/videos/space_earth_orbit.mp4", thumb: "assets/backgrounds/videos/space_earth_orbit.jpg" },
    BackgroundPreset { id: "space_lion_nebula", category: "space", label: "سديم الأسد — جيمس ويب", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/space_lion_nebula.mp4", thumb: "assets/backgrounds/videos/space_lion_nebula.jpg" },
    BackgroundPreset { id: "space_aurora_cosmos", category: "space", label: "الشفق القطبي والنجوم", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/space_aurora_cosmos.mp4", thumb: "assets/backgrounds/videos/space_aurora_cosmos.jpg" },
    BackgroundPreset { id: "space_nebula_stars", category: "space", label: "سُدم الفضاء وبحر النجوم", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/space_nebula_stars.mp4", thumb: "assets/backgrounds/videos/space_nebula_stars.jpg" },
    BackgroundPreset { id: "space_star_travel", category: "space", label: "رحلة بين المجرات والسدم", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/space_star_travel.mp4", thumb: "assets/backgrounds/videos/space_star_travel.jpg" },
    BackgroundPreset { id: "space_desert_stars", category: "space", label: "سماء الصحراء المرصعة بالنجوم", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/space_desert_stars.mp4", thumb: "assets/backgrounds/videos/space_desert_stars.jpg" },
    BackgroundPreset { id: "space_deep_cosmos", category: "space", label: "مجرات الكون العميق والنجوم", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/space_deep_cosmos.mp4", thumb: "assets/backgrounds/videos/space_deep_cosmos.jpg" },
    BackgroundPreset { id: "space_colorful_nebula", category: "space", label: "سديم الكون المضيء الملون", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/space_colorful_nebula.mp4", thumb: "assets/backgrounds/videos/space_colorful_nebula.jpg" },
    BackgroundPreset { id: "space_aurora_night", category: "space", label: "وهج المجرة في سماء الليل", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/space_aurora_night.mp4", thumb: "assets/backgrounds/videos/space_aurora_night.jpg" },
    BackgroundPreset { id: "space_nebula_drift", category: "space", label: "سباحة السديم الكوني والنجوم", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/space_nebula_drift.mp4", thumb: "assets/backgrounds/videos/space_nebula_drift.jpg" },
    BackgroundPreset { id: "space_photo_1", category: "space", label: "أعمدة الخلق والسديم", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/space_photo_1.jpg", thumb: "assets/backgrounds/photos/space_photo_1.jpg" },
    BackgroundPreset { id: "space_photo_2", category: "space", label: "سديم المجرة العميق", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/space_photo_2.jpg", thumb: "assets/backgrounds/photos/space_photo_2.jpg" },
    BackgroundPreset { id: "space_photo_3", category: "space", label: "سديم الجبار الفضائي", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/space_photo_3.jpg", thumb: "assets/backgrounds/photos/space_photo_3.jpg" },
    BackgroundPreset { id: "space_photo_4", category: "space", label: "كوكب الأرض من السماء", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/space_photo_4.jpg", thumb: "assets/backgrounds/photos/space_photo_4.jpg" },
    BackgroundPreset { id: "space_photo_5", category: "space", label: "حقول النجوم الكونية", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/space_photo_5.jpg", thumb: "assets/backgrounds/photos/space_photo_5.jpg" },
    BackgroundPreset { id: "space_photo_6", category: "space", label: "تفاصيل سديم القاعدة المضيء", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/space_photo_6.jpg", thumb: "assets/backgrounds/photos/space_photo_6.jpg" },
    BackgroundPreset { id: "space_photo_7", category: "space", label: "درب التبانة فوق القمم", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/space_photo_7.jpg", thumb: "assets/backgrounds/photos/space_photo_7.jpg" },
    BackgroundPreset { id: "space_photo_8", category: "space", label: "وهج الشفق فوق أفق الأرض", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/space_photo_8.jpg", thumb: "assets/backgrounds/photos/space_photo_8.jpg" },

    // 3. Forests & Clouds
    BackgroundPreset { id: "forest_misty_pines", category: "forest", label: "غابات الصنوبر والضباب", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/forest_misty_pines.mp4", thumb: "assets/backgrounds/videos/forest_misty_pines.jpg" },
    BackgroundPreset { id: "forest_clouds_flow", category: "forest", label: "تدفق الغيوم فوق الجبال", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/forest_clouds_flow.mp4", thumb: "assets/backgrounds/videos/forest_clouds_flow.jpg" },
    BackgroundPreset { id: "forest_green_canopy", category: "forest", label: "قمم الأشجار والغابات", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/forest_green_canopy.mp4", thumb: "assets/backgrounds/videos/forest_green_canopy.jpg" },
    BackgroundPreset { id: "forest_freezing_fog", category: "forest", label: "ضباب الشتاء بين الأشجار", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/forest_freezing_fog.mp4", thumb: "assets/backgrounds/videos/forest_freezing_fog.jpg" },
    BackgroundPreset { id: "forest_alpine_valley", category: "forest", label: "الوادي الأخضر والمرتفعات", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/forest_alpine_valley.mp4", thumb: "assets/backgrounds/videos/forest_alpine_valley.jpg" },
    BackgroundPreset { id: "forest_tranquil_slide", category: "forest", label: "سكون الغابة المورقة والأشجار", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/forest_tranquil_slide.mp4", thumb: "assets/backgrounds/videos/forest_tranquil_slide.jpg" },
    BackgroundPreset { id: "forest_aerial_horizon", category: "forest", label: "أفق الغابات والجبال الممتدة", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/forest_aerial_horizon.mp4", thumb: "assets/backgrounds/videos/forest_aerial_horizon.jpg" },
    BackgroundPreset { id: "forest_alps_clouds", category: "forest", label: "قمم الألب والغيوم الصافية", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/forest_alps_clouds.mp4", thumb: "assets/backgrounds/videos/forest_alps_clouds.jpg" },
    BackgroundPreset { id: "forest_blue_clouds", category: "forest", label: "تدفق السحب في السماء الزرقاء", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/forest_blue_clouds.mp4", thumb: "assets/backgrounds/videos/forest_blue_clouds.jpg" },
    BackgroundPreset { id: "forest_sunlit_meadow", category: "forest", label: "مروج الجبال الخضراء الهادئة", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/forest_sunlit_meadow.mp4", thumb: "assets/backgrounds/videos/forest_sunlit_meadow.jpg" },
    BackgroundPreset { id: "forest_mist_morning", category: "forest", label: "ضباب الصباح الباكر في الغابة", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/forest_mist_morning.mp4", thumb: "assets/backgrounds/videos/forest_mist_morning.jpg" },
    BackgroundPreset { id: "forest_autumn_leaves", category: "forest", label: "أوراق الخريف الذهبية الهادئة", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/forest_autumn_leaves.mp4", thumb: "assets/backgrounds/videos/forest_autumn_leaves.jpg" },
    BackgroundPreset { id: "forest_photo_1", category: "forest", label: "غابة ضبابية هادئة", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/forest_photo_1.jpg", thumb: "assets/backgrounds/photos/forest_photo_1.jpg" },
    BackgroundPreset { id: "forest_photo_2", category: "forest", label: "أشعة الفجر بين الأشجار", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/forest_photo_2.jpg", thumb: "assets/backgrounds/photos/forest_photo_2.jpg" },
    BackgroundPreset { id: "forest_photo_3", category: "forest", label: "بحر الغيوم الذهبي", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/forest_photo_3.jpg", thumb: "assets/backgrounds/photos/forest_photo_3.jpg" },
    BackgroundPreset { id: "forest_photo_4", category: "forest", label: "مرتفعات خضراء ساحلية", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/forest_photo_4.jpg", thumb: "assets/backgrounds/photos/forest_photo_4.jpg" },
    BackgroundPreset { id: "forest_photo_5", category: "forest", label: "موجات السحاب العالية", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/forest_photo_5.jpg", thumb: "assets/backgrounds/photos/forest_photo_5.jpg" },
    BackgroundPreset { id: "forest_photo_6", category: "forest", label: "إشراقة الصباح فوق غابات الخريف", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/forest_photo_6.jpg", thumb: "assets/backgrounds/photos/forest_photo_6.jpg" },
    BackgroundPreset { id: "forest_photo_7", category: "forest", label: "سكون الضباب بين أشجار الخيزران", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/forest_photo_7.jpg", thumb: "assets/backgrounds/photos/forest_photo_7.jpg" },
    BackgroundPreset { id: "forest_photo_8", category: "forest", label: "وادي المروج الخضراء والغيوم", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/forest_photo_8.jpg", thumb: "assets/backgrounds/photos/forest_photo_8.jpg" },

    // 4. Waterfalls & Rivers
    BackgroundPreset { id: "water_cascade_static", category: "waterfalls", label: "شلال الغابة الهادئ", kind: BgKind::Video, badge: "كاميرا ثابتة", src: "assets/backgrounds/videos/water_cascade_static.mp4", thumb: "assets/backgrounds/videos/water_cascade_static.jpg" },
    BackgroundPreset { id: "water_forest_stream", category: "waterfalls", label: "جدول ونهر صافٍ", kind: BgKind::Video, badge: "كاميرا ثابتة", src: "assets/backgrounds/videos/water_forest_stream.mp4", thumb: "assets/backgrounds/videos/water_forest_stream.jpg" },
    BackgroundPreset { id: "water_canyon_river", category: "waterfalls", label: "وادي الأنهار والشلالات", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/water_canyon_river.mp4", thumb: "assets/backgrounds/videos/water_canyon_river.jpg" },
    BackgroundPreset { id: "water_crooked_canyon", category: "waterfalls", label: "جريان النهر الهادئ", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/water_crooked_canyon.mp4", thumb: "assets/backgrounds/videos/water_crooked_canyon.jpg" },
    BackgroundPreset { id: "water_crooked_rapids", category: "waterfalls", label: "ضفاف النهر الصخري", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/water_crooked_rapids.mp4", thumb: "assets/backgrounds/videos/water_crooked_rapids.jpg" },
    BackgroundPreset { id: "water_slow_river", category: "waterfalls", label: "انسياب المياه بالعرض البطيء", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/water_slow_river.mp4", thumb: "assets/backgrounds/videos/water_slow_river.jpg" },
    BackgroundPreset { id: "water_rocky_creek", category: "waterfalls", label: "جدول الجبل بين الصخور", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/water_rocky_creek.mp4", thumb: "assets/backgrounds/videos/water_rocky_creek.jpg" },
    BackgroundPreset { id: "water_iguazu_falls", category: "waterfalls", label: "شلالات إجوازو الكبرى", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/water_iguazu_falls.mp4", thumb: "assets/backgrounds/videos/water_iguazu_falls.jpg" },
    BackgroundPreset { id: "water_woods_river", category: "waterfalls", label: "نهر الغابة الهادئ الصافي", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/water_woods_river.mp4", thumb: "assets/backgrounds/videos/water_woods_river.jpg" },
    BackgroundPreset { id: "water_moss_falls", category: "waterfalls", label: "شلال الطحالب والأوراق الخضراء", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/water_moss_falls.mp4", thumb: "assets/backgrounds/videos/water_moss_falls.jpg" },
    BackgroundPreset { id: "water_alpine_falls", category: "waterfalls", label: "شلالات المرتفعات الكبرى", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/water_alpine_falls.mp4", thumb: "assets/backgrounds/videos/water_alpine_falls.jpg" },
    BackgroundPreset { id: "water_emerald_stream", category: "waterfalls", label: "جدول المياه الزمردي الصافي", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/water_emerald_stream.mp4", thumb: "assets/backgrounds/videos/water_emerald_stream.jpg" },
    BackgroundPreset { id: "water_photo_1", category: "waterfalls", label: "شلال صخري متدفق", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/water_photo_1.jpg", thumb: "assets/backgrounds/photos/water_photo_1.jpg" },
    BackgroundPreset { id: "water_photo_2", category: "waterfalls", label: "مجرى النهر الأخضر", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/water_photo_2.jpg", thumb: "assets/backgrounds/photos/water_photo_2.jpg" },
    BackgroundPreset { id: "water_photo_3", category: "waterfalls", label: "شلالات الجبال العالية", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/water_photo_3.jpg", thumb: "assets/backgrounds/photos/water_photo_3.jpg" },
    BackgroundPreset { id: "water_photo_4", category: "waterfalls", label: "نهر الوادي الكبير", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/water_photo_4.jpg", thumb: "assets/backgrounds/photos/water_photo_4.jpg" },
    BackgroundPreset { id: "water_photo_5", category: "waterfalls", label: "منعطف النهر الأخضر", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/water_photo_5.jpg", thumb: "assets/backgrounds/photos/water_photo_5.jpg" },
    BackgroundPreset { id: "water_photo_6", category: "waterfalls", label: "شلال أيسلندا وقوس المطر", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/water_photo_6.jpg", thumb: "assets/backgrounds/photos/water_photo_6.jpg" },
    BackgroundPreset { id: "water_photo_7", category: "waterfalls", label: "بحيرة الشلالات الفيروزية", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/water_photo_7.jpg", thumb: "assets/backgrounds/photos/water_photo_7.jpg" },
    BackgroundPreset { id: "water_photo_8", category: "waterfalls", label: "انسياب الشلال بين صخور الغابة", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/water_photo_8.jpg", thumb: "assets/backgrounds/photos/water_photo_8.jpg" },

    // 5. Underwater
    BackgroundPreset { id: "underwater_coral_reef", category: "underwater", label: "الشعاب المرجانية الهادئة", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/underwater_coral_reef.mp4", thumb: "assets/backgrounds/videos/underwater_coral_reef.jpg" },
    BackgroundPreset { id: "underwater_deep_blue", category: "underwater", label: "الأعماق الزرقاء الساكنة", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/underwater_deep_blue.mp4", thumb: "assets/backgrounds/videos/underwater_deep_blue.jpg" },
    BackgroundPreset { id: "underwater_jellyfish", category: "underwater", label: "قناديل البحر المضيئة", kind: BgKind::Video, badge: "كاميرا ثابتة", src: "assets/backgrounds/videos/underwater_jellyfish.mp4", thumb: "assets/backgrounds/videos/underwater_jellyfish.jpg" },
    BackgroundPreset { id: "underwater_tropical_reef", category: "underwater", label: "أسماك المرجان والأزرق العميق", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/underwater_tropical_reef.mp4", thumb: "assets/backgrounds/videos/underwater_tropical_reef.jpg" },
    BackgroundPreset { id: "underwater_ocean_rays", category: "underwater", label: "حياة الشعاب في قاع المحيط", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/underwater_ocean_rays.mp4", thumb: "assets/backgrounds/videos/underwater_ocean_rays.jpg" },
    BackgroundPreset { id: "underwater_bubbles_up", category: "underwater", label: "فقاعات المياه الصافية في الأعماق", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/underwater_bubbles_up.mp4", thumb: "assets/backgrounds/videos/underwater_bubbles_up.jpg" },
    BackgroundPreset { id: "underwater_pool_rays", category: "underwater", label: "انكسار الضوء تحت سطح الماء", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/underwater_pool_rays.mp4", thumb: "assets/backgrounds/videos/underwater_pool_rays.jpg" },
    BackgroundPreset { id: "underwater_coral_dive", category: "underwater", label: "شعاب المرجان المضيئة", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/underwater_coral_dive.mp4", thumb: "assets/backgrounds/videos/underwater_coral_dive.jpg" },
    BackgroundPreset { id: "underwater_multicolor_fish", category: "underwater", label: "حدائق المرجان الحيّة تحت البحر", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/underwater_multicolor_fish.mp4", thumb: "assets/backgrounds/videos/underwater_multicolor_fish.jpg" },
    BackgroundPreset { id: "underwater_exotic_coral", category: "underwater", label: "أسماك المرجان والأعماق الصافية", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/underwater_exotic_coral.mp4", thumb: "assets/backgrounds/videos/underwater_exotic_coral.jpg" },
    BackgroundPreset { id: "underwater_sea_turtle", category: "underwater", label: "قناديل البحر في الأعماق المضيئة", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/underwater_sea_turtle.mp4", thumb: "assets/backgrounds/videos/underwater_sea_turtle.jpg" },
    BackgroundPreset { id: "underwater_blue_lagoon", category: "underwater", label: "المياه الفيروزية والشعاب الحية", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/underwater_blue_lagoon.mp4", thumb: "assets/backgrounds/videos/underwater_blue_lagoon.jpg" },
    BackgroundPreset { id: "underwater_photo_1", category: "underwater", label: "تنوع المرجان والأعماق", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/underwater_photo_1.jpg", thumb: "assets/backgrounds/photos/underwater_photo_1.jpg" },
    BackgroundPreset { id: "underwater_photo_2", category: "underwater", label: "شعاب مضيئة تحت البحر", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/underwater_photo_2.jpg", thumb: "assets/backgrounds/photos/underwater_photo_2.jpg" },
    BackgroundPreset { id: "underwater_photo_3", category: "underwater", label: "شعاب المرجان المتشعبة", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/underwater_photo_3.jpg", thumb: "assets/backgrounds/photos/underwater_photo_3.jpg" },
    BackgroundPreset { id: "underwater_photo_4", category: "underwater", label: "حدائق المحيط الهادئ", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/underwater_photo_4.jpg", thumb: "assets/backgrounds/photos/underwater_photo_4.jpg" },
    BackgroundPreset { id: "underwater_photo_5", category: "underwater", label: "سكون الأعماق الليلي", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/underwater_photo_5.jpg", thumb: "assets/backgrounds/photos/underwater_photo_5.jpg" },
    BackgroundPreset { id: "underwater_photo_6", category: "underwater", label: "قناديل البحر الزرقاء الصافية", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/underwater_photo_6.jpg", thumb: "assets/backgrounds/photos/underwater_photo_6.jpg" },
    BackgroundPreset { id: "underwater_photo_7", category: "underwater", label: "كهوف المرجان وأسماك الأعماق", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/underwater_photo_7.jpg", thumb: "assets/backgrounds/photos/underwater_photo_7.jpg" },
    BackgroundPreset { id: "underwater_photo_8", category: "underwater", label: "غابات عشب البحر ونور الشمس", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/underwater_photo_8.jpg", thumb: "assets/backgrounds/photos/underwater_photo_8.jpg" },

    // 6. Winter Rain
    BackgroundPreset { id: "rain_winter_street", category: "rain", label: "ليلة ممطرة وفانوس دافئ", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/rain_winter_street.mp4", thumb: "assets/backgrounds/videos/rain_winter_street.jpg" },
    BackgroundPreset { id: "rain_window_drops_1", category: "rain", label: "قطرات المطر على الزجاج", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/rain_window_drops_1.mp4", thumb: "assets/backgrounds/videos/rain_window_drops_1.jpg" },
    BackgroundPreset { id: "rain_window_drops_2", category: "rain", label: "زخات المطر والطبيعة الضبابية", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/rain_window_drops_2.mp4", thumb: "assets/backgrounds/videos/rain_window_drops_2.jpg" },
    BackgroundPreset { id: "rain_forest_mist", category: "rain", label: "هطول المطر وسط الأشجار الهادئة", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/rain_forest_mist.mp4", thumb: "assets/backgrounds/videos/rain_forest_mist.jpg" },
    BackgroundPreset { id: "rain_puddle_ripples", category: "rain", label: "تموجات المطر الليلي الساكن", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/rain_puddle_ripples.mp4", thumb: "assets/backgrounds/videos/rain_puddle_ripples.jpg" },
    BackgroundPreset { id: "rain_storm_clouds", category: "rain", label: "سحب الرعد والبرق الساكن", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/rain_storm_clouds.mp4", thumb: "assets/backgrounds/videos/rain_storm_clouds.jpg" },
    BackgroundPreset { id: "rain_roof_drops", category: "rain", label: "تساقط قطرات المطر عن قرب", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/rain_roof_drops.mp4", thumb: "assets/backgrounds/videos/rain_roof_drops.jpg" },
    BackgroundPreset { id: "rain_night_clouds", category: "rain", label: "غيوم المطر وأضواء السماء ليلاً", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/rain_night_clouds.mp4", thumb: "assets/backgrounds/videos/rain_night_clouds.jpg" },
    BackgroundPreset { id: "rain_street_drops", category: "rain", label: "أجواء المطر الهادئ والشتاء", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/rain_street_drops.mp4", thumb: "assets/backgrounds/videos/rain_street_drops.jpg" },
    BackgroundPreset { id: "rain_lake_ripples", category: "rain", label: "حلقات المطر على صفحة البحيرة", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/rain_lake_ripples.mp4", thumb: "assets/backgrounds/videos/rain_lake_ripples.jpg" },
    BackgroundPreset { id: "rain_forest_drizzle", category: "rain", label: "رذاذ المطر فوق أوراق الغابة", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/rain_forest_drizzle.mp4", thumb: "assets/backgrounds/videos/rain_forest_drizzle.jpg" },
    BackgroundPreset { id: "rain_misty_clouds", category: "rain", label: "دوامة الغيوم الماطرة من السماء", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/rain_misty_clouds.mp4", thumb: "assets/backgrounds/videos/rain_misty_clouds.jpg" },
    BackgroundPreset { id: "rain_photo_1", category: "rain", label: "فانوس شتوي ومطر هادئ", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/rain_photo_1.jpg", thumb: "assets/backgrounds/photos/rain_photo_1.jpg" },
    BackgroundPreset { id: "rain_photo_2", category: "rain", label: "قطرات المطر الندية", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/rain_photo_2.jpg", thumb: "assets/backgrounds/photos/rain_photo_2.jpg" },
    BackgroundPreset { id: "rain_photo_3", category: "rain", label: "أجواء الغيم والمطر", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/rain_photo_3.jpg", thumb: "assets/backgrounds/photos/rain_photo_3.jpg" },
    BackgroundPreset { id: "rain_photo_4", category: "rain", label: "انعكاس المطر فوق صفحة الماء", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/rain_photo_4.jpg", thumb: "assets/backgrounds/photos/rain_photo_4.jpg" },
    BackgroundPreset { id: "rain_photo_5", category: "rain", label: "أفق الغيوم الماطرة عند الغسق", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/rain_photo_5.jpg", thumb: "assets/backgrounds/photos/rain_photo_5.jpg" },
    BackgroundPreset { id: "rain_photo_6", category: "rain", label: "قطرات الندى والمطر على الأوراق", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/rain_photo_6.jpg", thumb: "assets/backgrounds/photos/rain_photo_6.jpg" },

    // 7. Cities
    BackgroundPreset { id: "city_charlotte_night", category: "city", label: "أضواء المدينة وقت الغسق", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/city_charlotte_night.mp4", thumb: "assets/backgrounds/videos/city_charlotte_night.jpg" },
    BackgroundPreset { id: "city_ljubljana_night", category: "city", label: "إطلالة الأحياء الليلية المضيئة", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/city_ljubljana_night.mp4", thumb: "assets/backgrounds/videos/city_ljubljana_night.jpg" },
    BackgroundPreset { id: "city_neighborhood_lights", category: "city", label: "شوارع وأبراج المدينة ليلاً", kind: BgKind::Video, badge: "١٠٨٠p", src: "assets/backgrounds/videos/city_neighborhood_lights.mp4", thumb: "assets/backgrounds/videos/city_neighborhood_lights.jpg" },
    BackgroundPreset { id: "city_starry_skyline", category: "city", label: "سكون الأفق الليلي والنجوم", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/city_starry_skyline.mp4", thumb: "assets/backgrounds/videos/city_starry_skyline.jpg" },
    BackgroundPreset { id: "city_night_skyline", category: "city", label: "أضواء الأفق الهادئة ليلاً", kind: BgKind::Video, badge: "سينما حية", src: "assets/backgrounds/videos/city_night_skyline.mp4", thumb: "assets/backgrounds/videos/city_night_skyline.jpg" },
    BackgroundPreset { id: "city_aerial_glow", category: "city", label: "إطلالة جوية لأضواء المدينة ليلاً", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/city_aerial_glow.mp4", thumb: "assets/backgrounds/videos/city_aerial_glow.jpg" },
    BackgroundPreset { id: "city_avenue_lights", category: "city", label: "طرقات المدينة المضيئة ليلاً", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/city_avenue_lights.mp4", thumb: "assets/backgrounds/videos/city_avenue_lights.jpg" },
    BackgroundPreset { id: "city_night_boulevard", category: "city", label: "أضواء الشوارع والأبراج الهادئة", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/city_night_boulevard.mp4", thumb: "assets/backgrounds/videos/city_night_boulevard.jpg" },
    BackgroundPreset { id: "city_lighthouse_beam", category: "city", label: "المنارة المضيئة في سكون الليل", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/city_lighthouse_beam.mp4", thumb: "assets/backgrounds/videos/city_lighthouse_beam.jpg" },
    BackgroundPreset { id: "city_sea_beacon", category: "city", label: "نور المنارة وسط البحر الهادئ", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/city_sea_beacon.mp4", thumb: "assets/backgrounds/videos/city_sea_beacon.jpg" },
    BackgroundPreset { id: "city_istanbul_dusk", category: "city", label: "هدوء مضيق البوسفور عند الغسق", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/city_istanbul_dusk.mp4", thumb: "assets/backgrounds/videos/city_istanbul_dusk.jpg" },
    BackgroundPreset { id: "city_harbor_lights", category: "city", label: "انعكاس أضواء الميناء ليلاً", kind: BgKind::Video, badge: "جديد", src: "assets/backgrounds/videos/city_harbor_lights.mp4", thumb: "assets/backgrounds/videos/city_harbor_lights.jpg" },
    BackgroundPreset { id: "city_photo_1", category: "city", label: "غسق المدينة المضيئة", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/city_photo_1.jpg", thumb: "assets/backgrounds/photos/city_photo_1.jpg" },
    BackgroundPreset { id: "city_photo_2", category: "city", label: "إطلالة الأحياء الساكنة", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/city_photo_2.jpg", thumb: "assets/backgrounds/photos/city_photo_2.jpg" },
    BackgroundPreset { id: "city_photo_3", category: "city", label: "أضواء السماء الليلية", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/city_photo_3.jpg", thumb: "assets/backgrounds/photos/city_photo_3.jpg" },
    BackgroundPreset { id: "city_photo_4", category: "city", label: "أفق المآذن والقباب عند الغسق", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/city_photo_4.jpg", thumb: "assets/backgrounds/photos/city_photo_4.jpg" },
    BackgroundPreset { id: "city_photo_5", category: "city", label: "أبراج المدينة وانعكاس المساء", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/city_photo_5.jpg", thumb: "assets/backgrounds/photos/city_photo_5.jpg" },
    BackgroundPreset { id: "city_photo_6", category: "city", label: "هدوء الواجهة البحرية ليلاً", kind: BgKind::Photo, badge: "صورة HD", src: "assets/backgrounds/photos/city_photo_6.jpg", thumb: "assets/backgrounds/photos/city_photo_6.jpg" },
];

pub fn normalize_background_id(id: &str) -> &str {
    match id {
        "mountains" => "forest_photo_1",
        "valley" => "water_photo_4",
        "forest" => "forest_photo_2",
        "ocean" => "underwater_photo_2",
        "space_4k" | "space_milkyway" => "space_jwst_nebula",
        "aurora_4k" | "northern_aurora" => "ice_glacier_drone",
        "motion_4k" => "water_cascade_static",
        "moon_clouds_4k" | "mountains_clouds" => "forest_clouds_flow",
        "ocean_waves" => "water_canyon_river",
        other => other,
    }
}

pub fn find_background(id: &str) -> &'static BackgroundPreset {
    let clean = normalize_background_id(id);
    BUILTIN_BACKGROUNDS
        .iter()
        .find(|b| b.id == clean)
        .unwrap_or(&BUILTIN_BACKGROUNDS[0])
}

pub fn filter_backgrounds(category_id: &str, media_filter: &str) -> Vec<&'static BackgroundPreset> {
    BUILTIN_BACKGROUNDS
        .iter()
        .filter(|b| category_id == "all" || b.category == category_id)
        .filter(|b| match media_filter {
            "videos" => b.kind == BgKind::Video,
            "photos" => b.kind == BgKind::Photo,
            _ => true,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_all_builtin_backgrounds_exist_and_clean() {
        assert_eq!(BUILTIN_BACKGROUNDS.len(), 136, "Expected 136 built-in backgrounds (+5 per category)");
        let root = crate::data::resolve_assets_root();
        let mut ids = HashSet::new();
        let banned = ["ocean_waves", "space_milkyway", "northern_aurora", "mountains_clouds"];
        for b in BUILTIN_BACKGROUNDS {
            assert!(ids.insert(b.id), "Duplicate background id: {}", b.id);
            assert!(!banned.contains(&b.id), "Legacy watermarked id still registered: {}", b.id);
            let src = root.join(b.src);
            let thumb = root.join(b.thumb);
            assert!(src.exists(), "Missing background src: {}", src.display());
            assert!(thumb.exists(), "Missing background thumb: {}", thumb.display());
            let src_len = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(0);
            let thumb_len = std::fs::metadata(&thumb).map(|m| m.len()).unwrap_or(0);
            assert!(src_len > 20_000, "Suspiciously small src ({src_len}B): {}", src.display());
            assert!(thumb_len > 5_000, "Suspiciously small thumb ({thumb_len}B): {}", thumb.display());
        }
        for cat in BACKGROUND_CATEGORIES {
            if cat.id != "all" {
                let count = filter_backgrounds(cat.id, "all").len();
                assert!(count >= 18, "Category {} has only {} presets (expected >= 18)", cat.id, count);
            }
        }

        // Verify auto-rotate cycling advances cleanly without getting stuck on any media mode
        for media in ["all", "videos", "photos"] {
            let list = filter_backgrounds("all", media);
            assert!(list.len() >= 30, "media filter {media} returned too few items");
            let first = list[0].id;
            let pos = list.iter().position(|b| b.id == first).unwrap();
            let second = list[(pos + 1) % list.len()].id;
            assert_ne!(first, second, "auto-rotate did not advance for {media}");
        }
    }
}
