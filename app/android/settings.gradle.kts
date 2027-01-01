// The libraries and their versions are in the Cargo.toml of the repository, for Gradle too.
pluginManagement {
    repositories { google(); mavenCentral(); gradlePluginPortal() }
    val plugin = Regex("(?m)^plugin = \"([^\"]+)\"").find(rootDir.resolve("../../Cargo.toml").readText())!!.groupValues[1]
    resolutionStrategy { eachPlugin { if (requested.id.id.startsWith("com.android.")) useVersion(plugin) } }
}
val said = providers.exec { workingDir(rootDir.resolve("../..")); commandLine("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", "aarch64-linux-android") }.standardOutput.asText.get()
// What is in it, step by step: Gradle knows no types for it.
fun Any?.at(key: String): Any? = (this as Map<*, *>)[key]
val cargo: Any? = groovy.json.JsonSlurper().parseText(said)
fun library(name: String): Any? = (cargo.at("packages") as List<*>).single { it.at("name") == name }
// The Java of gpui-mobile lies beside its Rust, wherever Cargo has put it.
gradle.extra["gpuiMobile"] = File(library("gpui-mobile").at("manifest_path") as String).resolveSibling("src/android/java")
gradle.extra["rustls"] = "org.rustls:rustls-platform-verifier:" + library("rustls-platform-verifier-android").at("version")
dependencyResolutionManagement { repositories { google(); mavenCentral(); maven(cargo.at("metadata").at("android").at("rustls-maven") as String) { content { includeGroup("org.rustls") } } } }
// The version is that of the last tag, so that what is built here can be installed over a release too. Without git or tags, that of Cargo.toml.
val tag = providers.exec { workingDir(rootDir); commandLine("git", "describe", "--tags", "--abbrev=0", "--match", "v*.*.*"); isIgnoreExitValue = true }.standardOutput.asText.get().trim()
gradle.extra["version"] = tag.removePrefix("v").ifEmpty { library("tripview").at("version") as String }
rootProject.name = "tripview"
include(":app", ":gpui-mobile")
