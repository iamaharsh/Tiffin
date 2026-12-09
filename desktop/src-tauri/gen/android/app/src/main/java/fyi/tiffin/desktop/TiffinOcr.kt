package fyi.tiffin.desktop

import android.graphics.BitmapFactory
import android.util.Base64
import android.webkit.JavascriptInterface
import android.webkit.WebView
import com.google.mlkit.vision.common.InputImage
import com.google.mlkit.vision.text.TextRecognition
import com.google.mlkit.vision.text.latin.TextRecognizerOptions
import org.json.JSONObject

// Reads the text in a picture with Google ML Kit, on the phone (the model ships inside the app, nothing is sent
// anywhere). The page calls TiffinOcr.recognize(id, base64Jpeg) and gets window.__tiffinOcr(id, text, error) back.
// Only the app's own pages ever load in this web view, so the bridge is not reachable from imported web pages.
class TiffinOcr(private val webView: WebView) {
  private val recognizer by lazy { TextRecognition.getClient(TextRecognizerOptions.DEFAULT_OPTIONS) }

  @JavascriptInterface
  fun recognize(id: String, base64: String) {
    val bytes = try { Base64.decode(base64, Base64.DEFAULT) } catch (e: IllegalArgumentException) { return reply(id, "", "The picture couldn't be read.") }
    val bitmap = BitmapFactory.decodeByteArray(bytes, 0, bytes.size) ?: return reply(id, "", "The picture couldn't be read.")
    recognizer.process(InputImage.fromBitmap(bitmap, 0))
      .addOnSuccessListener { reply(id, it.text, "") }
      .addOnFailureListener { reply(id, "", it.message ?: "Text recognition failed.") }
  }

  private fun reply(id: String, text: String, error: String) {
    webView.post { webView.evaluateJavascript("window.__tiffinOcr(${JSONObject.quote(id)}, ${JSONObject.quote(text)}, ${JSONObject.quote(error)})", null) }
  }
}
