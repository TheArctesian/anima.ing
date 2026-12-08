// buildSrc resolves its plug-ins independently of the generated Android project.
pluginManagement {
    repositories {
        // Use the Maven Central mirror for Kotlin plugin dependencies on shared runners.
        maven("https://maven-central.storage-download.googleapis.com/maven2/") {
            content { includeGroup("org.jetbrains.kotlin") }
        }
        mavenCentral()
        gradlePluginPortal()
    }
}
