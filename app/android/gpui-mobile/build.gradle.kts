// The Java of gpui-mobile, apart from ours: what the compiler says of it is not for us to correct.
plugins { id("com.android.library") }
android {
    namespace = "dev.gpui.mobile"
    compileSdk { version = release(37) { minorApiLevel = 2 } }
    buildToolsVersion = "37.0.0"
    defaultConfig { minSdk = 26 }
    sourceSets.getByName("main").java.directories.add((gradle.extra["gpuiMobile"] as File).path)
}
// The activity with a splash screen, which needs a library of its own. Ours is `TripActivity`.
tasks.withType<JavaCompile>().configureEach { exclude("**/GpuiActivity.java") }
