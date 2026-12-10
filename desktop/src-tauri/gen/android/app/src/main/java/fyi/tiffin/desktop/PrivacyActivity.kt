package fyi.tiffin.desktop

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Bundle

// Health Connect opens this to show why Tiffin reads health data (Android 13 and older through the rationale action,
// 14 and newer through the ViewPermissionUsageActivity alias). It opens the privacy policy and closes, so the app
// itself isn't started (closing the app's own activity would close the app).
class PrivacyActivity : Activity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    try {
      startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(POLICY)))
    } catch (e: ActivityNotFoundException) {
      // no browser on the device: nothing can show the page
    }
    finish()
  }

  companion object {
    const val POLICY = "https://tiffin.fyi/privacy/"
  }
}
