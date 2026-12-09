package fyi.tiffin.desktop

import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.health.connect.client.PermissionController
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  private var health: TiffinHealth? = null

  // registered before the activity starts, as Android requires; the page's request launches it
  private val healthPermissions = registerForActivityResult(PermissionController.createRequestPermissionResultContract()) { health?.onPermissionResult(it) }

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(TiffinOcr(webView), "TiffinOcr")
    health = TiffinHealth(webView).also { it.launcher = healthPermissions; webView.addJavascriptInterface(it, "TiffinHealth") }
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    // The shared Rust code finds its data folder through these (as on Linux). A phone has no home folder, so without
    // them it would try to write to "/" and nothing would be saved. Set before the native side starts.
    android.system.Os.setenv("XDG_DATA_HOME", filesDir.absolutePath, true)
    android.system.Os.setenv("HOME", filesDir.absolutePath, true)
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // The web view reports no safe-area insets, so the activity pads for the status bar, the gesture bar and
    // the keyboard itself; the page then sits inside them (and resizes when the keyboard opens).
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { v, insets ->
      val b = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.ime())
      v.setPadding(b.left, b.top, b.right, b.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }
}
