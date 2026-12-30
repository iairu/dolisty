// Dolisty on Wear OS: today's tasks from the phone app, a tap to complete
// one, and a new task by voice. No Rust core and no data of its own: it
// talks to the phone app over the Wear OS Data Layer (app/.../WearLink.kt).
plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

// The phone app's version (Scripts/version.sh bumps it there).
val phoneGradle = rootDir.resolve("app/build.gradle.kts").readText()
val phoneVersionName = Regex("""versionName = "(.*)"""").find(phoneGradle)!!.groupValues[1]
val phoneVersionCode = Regex("""versionCode = (\d+)""").find(phoneGradle)!!.groupValues[1].toInt()

android {
    namespace = "app.dolisty.wear"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }

    defaultConfig {
        // The Data Layer connects apps of the same package name and key.
        applicationId = "app.dolisty"
        minSdk = 30
        targetSdk = 36
        versionCode = phoneVersionCode
        versionName = phoneVersionName
    }

    signingConfigs {
        // The same key as the phone app (see app/build.gradle.kts).
        create("ci") {
            val store = System.getenv("DOLISTY_KEYSTORE")
            if (store != null && file(store).exists()) {
                storeFile = file(store)
                storePassword = System.getenv("DOLISTY_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("DOLISTY_KEY_ALIAS")
                keyPassword = System.getenv("DOLISTY_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            // Small on the watch: R8 drops what Compose and Play services
            // bring but the app never calls.
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            signingConfig = if (System.getenv("DOLISTY_KEYSTORE") != null) {
                signingConfigs.getByName("ci")
            } else {
                signingConfigs.getByName("debug")
            }
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures {
        compose = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2026.12.00")
    implementation(composeBom)
    implementation("androidx.core:core-ktx:1.20.0")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.wear.compose:compose-material:1.7.2")
    implementation("androidx.wear.compose:compose-foundation:1.7.2")
    implementation("androidx.wear:wear-input:1.2.0")
    implementation("com.google.android.gms:play-services-wearable:20.0.1")
    // Play services bring an old Fragment, which breaks the activity results.
    implementation("androidx.fragment:fragment:1.9.2")
}
