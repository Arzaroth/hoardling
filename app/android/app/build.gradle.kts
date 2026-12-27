plugins {
    id("com.android.application")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "dev.marcdown.hoardling"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    buildFeatures {
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        applicationId = "dev.marcdown.hoardling"
        minSdk = 28
        targetSdk = flutter.targetSdkVersion
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    flavorDimensions += "access"
    productFlavors {
        create("demo") {
            applicationIdSuffix = ".demo"
            dimension = "access"
            manifestPlaceholders["appLabel"] = "Hoardling"
        }
        create("personal") {
            dimension = "access"
            manifestPlaceholders["appLabel"] = "Hoardling Private"
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.getByName("debug")
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}

dependencies {
    "personalImplementation"("com.google.android.gms:play-services-auth-api-phone:18.0.2")
    testImplementation("junit:junit:4.13.2")
}
