plugins { id("com.android.application") }
android {
    namespace = "xyz.stignarnia.tripview"
    compileSdk { version = release(37) { minorApiLevel = 2 } }
    buildToolsVersion = "37.0.0"
    defaultConfig {
        applicationId = "xyz.stignarnia.tripview"
        minSdk = 26
        targetSdk = 37 // The newest, always. A target has no minor version, as compileSdk has.
        versionCode = 5
        versionName = "0.5"
    }
    buildTypes { release { isMinifyEnabled = true; isShrinkResources = true; signingConfig = signingConfigs.getByName("debug")
        proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "keep.pro") } }
    lint { warningsAsErrors = true; checkReleaseBuilds = false } // `assembleRelease` runs all of it, below.
    packaging { jniLibs { useLegacyPackaging = true; keepDebugSymbols += "**/*.so" } }
}

// The pictures of planes and the logos come along: `unpack` in `lib.rs` takes them out.
val packed = layout.buildDirectory.dir("packed")
val pack = tasks.register<Sync>("pack") {
    into(packed)
    for (folder in listOf("planes", "logos", "seats")) from(rootDir.resolve("../../$folder")) { into(folder); include("*.txt", "*.svg", "*.png", "*.webp", "index.json", "LICENSE") }
}
android.sourceSets.getByName("main").assets.directories.add(packed.get().asFile.path)
tasks.named("preBuild") { dependsOn(pack) }

// The Java of the libraries: `settings.gradle.kts` finds it.
dependencies { implementation(project(":gpui-mobile")); implementation(gradle.extra["rustls"] as String) }
// A warning in our own code is an error, in Java and for lint too: every build runs both. The libraries are not asked.
tasks.withType<JavaCompile>().configureEach { options.compilerArgs.addAll(listOf("-Xlint:all", "-Werror")) }
tasks.configureEach { if (name == "assembleRelease") dependsOn("lintRelease") }
