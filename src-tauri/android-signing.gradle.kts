
// Appended to src-tauri/gen/android/app/build.gradle.kts by the release
// workflow (SPEC §15 A7), after `tauri android init`: the Android project is
// generated, not kept in the repo. The release APK is signed with the
// owner's key, read from the environment; the key is never in the repo.
android {
    signingConfigs {
        create("release") {
            storeFile = file(
                System.getenv("ONSA_ANDROID_KEYSTORE_FILE")
                    ?: error("ONSA_ANDROID_KEYSTORE_FILE is not set: no key to sign the release with")
            )
            storePassword = System.getenv("ONSA_ANDROID_KEYSTORE_PASSWORD")
            keyAlias = System.getenv("ONSA_ANDROID_KEY_ALIAS")
            keyPassword = System.getenv("ONSA_ANDROID_KEY_PASSWORD")
        }
    }
    buildTypes {
        getByName("release") {
            signingConfig = signingConfigs.getByName("release")
        }
    }
}
