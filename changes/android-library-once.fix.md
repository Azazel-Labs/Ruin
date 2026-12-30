An app from `cargo xtask android` takes a third less room on the phone, 17 MB for the sample where it was 25: Android runs
its library from the APK, where it unpacked a second copy. The APK itself grows from 8 to 17 MB, as the library is in it
uncompressed. An app of your own needs `android:extractNativeLibs="false"` in its manifest for it.
