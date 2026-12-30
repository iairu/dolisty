buildscript {
    dependencies {
        // The Android plugin compiles Kotlin itself; this sets the version it
        // uses, which must be the Compose compiler plugin's below.
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.5.0")
    }
}

plugins {
    id("com.android.application") version "9.5.3" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.5.0" apply false
}
