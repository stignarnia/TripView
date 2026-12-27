// The libraries and their versions are in the Cargo.toml of the repository, for Gradle too.
pluginManagement {
    repositories { google(); mavenCentral(); gradlePluginPortal() }
    val plugin = Regex("(?m)^plugin = \"([^\"]+)\"").find(rootDir.resolve("../../Cargo.toml").readText())!!.groupValues[1]
    resolutionStrategy { eachPlugin { if (requested.id.id == "com.android.application") useVersion(plugin) } }
}
val said = providers.exec { workingDir(rootDir.resolve("../..")); commandLine("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", "aarch64-linux-android") }.standardOutput.asText.get()
@Suppress("UNCHECKED_CAST") val cargo = groovy.json.JsonSlurper().parseText(said) as Map<String, Any>
@Suppress("UNCHECKED_CAST") val packages = (cargo["packages"] as List<Map<String, Any>>).associateBy { it["name"] as String }
@Suppress("UNCHECKED_CAST") val android = (cargo["metadata"] as Map<String, Map<String, String>>)["android"]!!
// The Java of gpui-mobile lies beside its Rust, wherever Cargo has put it.
gradle.extra["gpuiMobile"] = File(packages["gpui-mobile"]!!["manifest_path"] as String).resolveSibling("src/android/java")
gradle.extra["rustls"] = "org.rustls:rustls-platform-verifier:" + packages["rustls-platform-verifier-android"]!!["version"]
dependencyResolutionManagement { repositories { google(); mavenCentral(); maven(android["rustls-maven"]!!) { content { includeGroup("org.rustls") } } } }
rootProject.name = "gpui-trips"
include(":app")
