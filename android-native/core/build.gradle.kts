plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
}

val generatedAssetsDir = layout.buildDirectory.dir("generated/unsAssets")

val syncUnsAssets by tasks.registering(Sync::class) {
    val repoSrc = rootProject.projectDir.parentFile.resolve("src")
    into(generatedAssetsDir)

    from(repoSrc.resolve("data/quran.json")) {
        into("data")
    }
    from(repoSrc.resolve("data/quranify_catalog.json")) {
        into("data")
    }
    from(repoSrc.resolve("assets/fonts")) {
        into("fonts")
        include("*.ttf")
    }
    from(repoSrc.resolve("assets/reciters")) {
        into("reciters")
        include("*.jpg", "*.png", "*.webp")
    }
    from(repoSrc.resolve("assets/ambient")) {
        into("ambient")
        include("*.mp3")
    }
    from(repoSrc.resolve("assets/backgrounds/photos")) {
        into("backgrounds")
        include(
            "space_photo_1.jpg",
            "space_photo_2.jpg",
            "underwater_photo_1.jpg",
            "underwater_photo_2.jpg",
            "underwater_photo_8.jpg",
            "forest_photo_1.jpg",
            "ice_photo_1.jpg",
            "rain_photo_1.jpg",
            "water_photo_1.jpg",
        )
    }
    from(repoSrc.resolve("assets/logo.svg")) {
        into("branding")
    }
}

android {
    namespace = "com.uns.core"
    compileSdk = 35

    defaultConfig {
        minSdk = 24
        consumerProguardFiles("consumer-rules.pro")
    }

    buildFeatures {
        compose = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    sourceSets {
        getByName("main").assets.srcDir(generatedAssetsDir)
    }
}

tasks.named("preBuild") {
    dependsOn(syncUnsAssets)
}

dependencies {
    api(libs.androidx.core.ktx)
    api(libs.androidx.lifecycle.runtime.ktx)
    api(libs.androidx.lifecycle.runtime.compose)
    api(libs.androidx.datastore.preferences)

    api(platform(libs.androidx.compose.bom))
    api(libs.androidx.compose.ui)
    api(libs.androidx.compose.ui.graphics)
    api(libs.androidx.compose.foundation)
    api(libs.androidx.compose.material3)
    api(libs.androidx.compose.material.icons.extended)

    api(libs.haze)
    api(libs.haze.materials)

    api(libs.androidx.media3.exoplayer)
    api(libs.androidx.media3.session)
    api(libs.androidx.media3.common)

    api(libs.kotlinx.coroutines.android)
    api(libs.kotlinx.serialization.json)
    api(libs.okhttp)
    api(libs.coil.compose)
    api(libs.coil.network.okhttp)
}
