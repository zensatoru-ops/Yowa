plugins { id("com.android.application"); id("org.jetbrains.kotlin.android") }
android {
    namespace = "com.example.zmodeler"
    compileSdk = 35
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    kotlinOptions { jvmTarget = "17" }
    defaultConfig {
        applicationId = "com.example.zmodeler"
        minSdk = 26
        targetSdk = 35
        versionCode = 2
        versionName = "0.3.0"
        ndk { abiFilters += listOf("arm64-v8a") }
    }
    buildTypes { getByName("debug") { isJniDebuggable = true } }
    // The native engine is built from Rust (native/rust) by cargo-ndk and copied
    // into src/main/jniLibs/<abi>/libzmodeler_native.so before Gradle runs.
    sourceSets["main"].jniLibs.srcDirs("src/main/jniLibs")
}
