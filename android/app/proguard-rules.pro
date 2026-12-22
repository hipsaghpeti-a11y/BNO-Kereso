# Keep kotlinx.serialization generated serializers
-keepattributes *Annotation*, InnerClasses
-dontnote kotlinx.serialization.AnnotationsKt

-keepclassmembers class kotlinx.serialization.json.** {
    *** Companion;
}
-keepclasseswithmembers class kotlinx.serialization.json.** {
    kotlinx.serialization.KSerializer serializer(...);
}

-keep,includedescriptorclasses class com.bno.search.data.model.**$$serializer { *; }
-keepclassmembers class com.bno.search.data.model.** {
    *** Companion;
}
-keepclasseswithmembers class com.bno.search.data.model.** {
    kotlinx.serialization.KSerializer serializer(...);
}

-keep,includedescriptorclasses class com.bno.search.data.prefs.**$$serializer { *; }
-keepclassmembers class com.bno.search.data.prefs.** {
    *** Companion;
}
-keepclasseswithmembers class com.bno.search.data.prefs.** {
    kotlinx.serialization.KSerializer serializer(...);
}

-keep enum com.bno.search.ui.theme.ThemePreset { *; }
-keepclassmembers class com.bno.search.ui.theme.ThemePreset {
    *** Companion;
}
-keepclasseswithmembers class com.bno.search.ui.theme.ThemePreset {
    kotlinx.serialization.KSerializer serializer(...);
}
