import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "ing.anima.runner"
    compileSdk = 36

    defaultConfig {
        minSdk = 24
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    if (System.getenv("ANIMA_PROOT") == "1") {
        val runtime = file("../../../../target/android-proot")
        val inputs = listOf(
            "jniLibs/arm64-v8a/libproot.so",
            "jniLibs/arm64-v8a/libproot-loader.so",
            "assets/alpine/bin/busybox",
            "assets/alpine/lib/ld-musl-aarch64.so.1",
        )
        check(inputs.all { runtime.resolve(it).isFile } &&
            rootProject.file("app/build.gradle.kts").readText().contains("// Anima optional PRoot packaging")) {
            "Run apps/desktop/runner/android/prepare-proot.py after Tauri Android initialization"
        }
        val sets: NamedDomainObjectContainer<out com.android.build.api.dsl.AndroidSourceSet> = sourceSets
        sets.getByName("main").apply {
            jniLibs.srcDir(runtime.resolve("jniLibs"))
            assets.srcDir(runtime.resolve("assets"))
        }
        packaging.jniLibs.useLegacyPackaging = true
        packaging.jniLibs.keepDebugSymbols.add("**/libproot*.so")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

dependencies {
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test:runner:1.5.1")
    implementation("androidx.core:core-ktx:1.9.0")
    implementation(project(":tauri-android"))
}
