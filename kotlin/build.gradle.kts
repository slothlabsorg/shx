plugins {
    kotlin("jvm") version "2.2.20"
    `maven-publish`
}

group = "com.slothlabs"
// Version is overridable from the command line / CI / JitPack:
//   gradle publishToMavenLocal -Pversion=0.1.0
//   gradle ... -Pversion=v0.2.0   (a leading "v" from a git tag is stripped)
version = (findProperty("version") as String?)?.removePrefix("v") ?: "0.1.0"

repositories {
    mavenCentral()
}

dependencies {
    api("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.10.2")

    testImplementation(kotlin("test"))
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.10.2")
}

kotlin {
    jvmToolchain(17)
}

java {
    withSourcesJar()
    withJavadocJar()
}

tasks.test {
    useJUnitPlatform()
}

publishing {
    publications {
        create<MavenPublication>("maven") {
            from(components["java"])
            artifactId = "shx"

            pom {
                name.set("shx")
                description.set(
                    "Type-safe shell runner for Kotlin/JVM with safe-by-default " +
                        "interpolation (no shell, no injection) and typed output parsers.",
                )
                url.set("https://github.com/slothlabsorg/shx")

                licenses {
                    license {
                        name.set("MIT License")
                        url.set("https://opensource.org/licenses/MIT")
                    }
                }

                developers {
                    developer {
                        id.set("slothlabsorg")
                        name.set("SlothLabs")
                        url.set("https://github.com/slothlabsorg")
                    }
                }

                scm {
                    url.set("https://github.com/slothlabsorg/shx")
                    connection.set("scm:git:https://github.com/slothlabsorg/shx.git")
                    developerConnection.set("scm:git:ssh://git@github.com/slothlabsorg/shx.git")
                }
            }
        }
    }

    repositories {
        // GitHub Packages target — only configured when credentials are present,
        // so local builds (publishToMavenLocal) and JitPack never need a token.
        val ghUser = (findProperty("gpr.user") as String?) ?: System.getenv("GITHUB_ACTOR")
        val ghToken = (findProperty("gpr.token") as String?) ?: System.getenv("GITHUB_TOKEN")
        if (ghUser != null && ghToken != null) {
            maven {
                name = "GitHubPackages"
                url = uri("https://maven.pkg.github.com/slothlabsorg/shx")
                credentials {
                    username = ghUser
                    password = ghToken
                }
            }
        }
    }
}
