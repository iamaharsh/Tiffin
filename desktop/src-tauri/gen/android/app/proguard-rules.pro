# Add project specific ProGuard rules here.
# You can control the set of applied configuration files using the
# proguardFiles setting in build.gradle.
#
# For more details, see
#   http://developer.android.com/guide/developing/tools/proguard.html

# If your project uses WebView with JS, uncomment the following
# and specify the fully qualified class name to the JavaScript interface
# class:
#-keepclassmembers class fqcn.of.javascript.interface.for.webview {
#   public *;
#}

# The page calls these by name through addJavascriptInterface (label photos, Health Connect), so a release
# build must keep their methods and the annotation the web view checks.
-keepclassmembers class fyi.tiffin.desktop.TiffinOcr, fyi.tiffin.desktop.TiffinHealth {
    @android.webkit.JavascriptInterface public <methods>;
}
-keepattributes RuntimeVisibleAnnotations

# Without this, a release build's TextRecognition.getClient returns null (its text component is shrunk away) and every
# label photo fails with a Java exception.
# shortcut: keeps all of ML Kit whole; narrow it once the missing rule is known (check with -printconfiguration).
-keep class com.google.mlkit.** { *; }
-keep class com.google.android.gms.internal.mlkit_** { *; }

# Uncomment this to preserve the line number information for
# debugging stack traces.
#-keepattributes SourceFile,LineNumberTable

# If you keep the line number information, uncomment this to
# hide the original source file name.
#-renamesourcefileattribute SourceFile