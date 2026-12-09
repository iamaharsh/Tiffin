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
