pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral()
    maven("https://github.com/rustls/rustls-platform-verifier/raw/maven-archive/android-release-support/maven/") { content { includeGroup("org.rustls") } } } }
rootProject.name = "gpui-trips"
include(":app")
