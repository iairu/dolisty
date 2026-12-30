plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

val generatedKotlin = layout.buildDirectory.dir("generated/uniffi")
val jniLibs = layout.projectDirectory.dir("src/main/jniLibs")

android {
    namespace = "app.dolisty"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }

    defaultConfig {
        applicationId = "app.dolisty"
        minSdk = 26
        targetSdk = 36
        versionCode = 902
        versionName = "0.9.2"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
    }

    signingConfigs {
        // CI signs release builds with a key from secrets when there is one;
        // otherwise the release APK uses the debug key so it still installs.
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
            isMinifyEnabled = false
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
        buildConfig = true
    }
    sourceSets["main"].kotlin.directories.add(generatedKotlin.get().asFile.path)
    packaging {
        jniLibs.useLegacyPackaging = false
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

// The Rust core: built with cargo-ndk into jniLibs, with its Kotlin bindings.
// Set DOLISTY_SKIP_RUST=1 when CI has built it already.
val buildRust = tasks.register<Exec>("buildRust") {
    val profile = if (gradle.startParameter.taskNames.any { it.contains("Release", true) }) "release" else "debug"
    workingDir = rootDir.parentFile
    commandLine("bash", "build-android-core.sh", profile, jniLibs.asFile.path, generatedKotlin.get().asFile.path)
    onlyIf { System.getenv("DOLISTY_SKIP_RUST") == null }
    inputs.dir(rootDir.parentFile.resolve("core/src"))
    inputs.dir(rootDir.parentFile.resolve("../Native/src/core"))
    inputs.file(rootDir.parentFile.resolve("../Native/src/net.rs"))
    outputs.dir(generatedKotlin)
    outputs.dir(jniLibs)
}
// The texts in every language, from Mobile/strings and the i18n/ catalogs.
val generateStrings = tasks.register<Exec>("generateStrings") {
    workingDir = rootDir.parentFile
    commandLine("python3", "strings/generate.py")
    inputs.dir(rootDir.parentFile.resolve("strings"))
    inputs.dir(rootDir.parentFile.resolve("../i18n"))
    outputs.dir(layout.projectDirectory.dir("src/main/res"))
}
tasks.named("preBuild") { dependsOn(buildRust, generateStrings) }

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2026.12.00")
    implementation(composeBom)
    implementation("androidx.core:core-ktx:1.20.0")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.11.1")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-extended")
    implementation("androidx.compose.ui:ui-tooling-preview")
    debugImplementation("androidx.compose.ui:ui-tooling")
    // UniFFI's Kotlin bindings call the Rust library through JNA.
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
    // The Wear OS app's link to the phone (WearLink.kt).
    implementation("com.google.android.gms:play-services-wearable:20.0.1")
    // Play services bring an old Fragment, which breaks the activity results.
    implementation("androidx.fragment:fragment:1.9.2")

    androidTestImplementation(composeBom)
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test:rules:1.7.0")
    androidTestImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
}
