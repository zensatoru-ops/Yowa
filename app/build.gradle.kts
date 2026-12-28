plugins { id("com.android.application"); id("org.jetbrains.kotlin.android") }
android { namespace = "com.example.zmodeler"; compileSdk = 35
 compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
 kotlinOptions { jvmTarget = "17" }
 defaultConfig { applicationId = "com.example.zmodeler"; minSdk = 26; targetSdk = 35; versionCode = 1; versionName = "0.2.0"; externalNativeBuild { cmake { cppFlags += "-std=c++20" } } }
 buildTypes { getByName("debug") { isJniDebuggable = true } }
 externalNativeBuild { cmake { path = file("../native/CMakeLists.txt") } }
}
