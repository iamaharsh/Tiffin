package fyi.tiffin.desktop

import android.os.Build
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.result.ActivityResultLauncher
import androidx.health.connect.client.HealthConnectClient
import androidx.health.connect.client.permission.HealthPermission
import androidx.health.connect.client.records.ActiveCaloriesBurnedRecord
import androidx.health.connect.client.records.StepsRecord
import androidx.health.connect.client.request.AggregateRequest
import androidx.health.connect.client.time.TimeRangeFilter
import java.time.LocalDate
import java.time.format.DateTimeParseException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.json.JSONObject

// Reads one day's steps and active calories from Health Connect, on the phone. Read only: nothing is written to
// Health Connect and nothing leaves the device. The page calls TiffinHealth.read(id, "YYYY-MM-DD", ask) and gets
// window.__tiffinHealth(id, json, error) back; json is {"state": "unavailable" | "denied" | "ok", "steps": n|null, "kcal": n|null}.
// A value Health Connect has no data for is null (unknown), never 0. Only the app's own pages load in this web view.
class TiffinHealth(private val webView: WebView, private val scope: CoroutineScope = CoroutineScope(Dispatchers.Main)) {
  private val wanted = setOf(HealthPermission.getReadPermission(StepsRecord::class), HealthPermission.getReadPermission(ActiveCaloriesBurnedRecord::class))

  /** Set by the activity: the system's Health Connect permission screen. */
  var launcher: ActivityResultLauncher<Set<String>>? = null
  private var waiting: Pair<String, LocalDate>? = null

  @JavascriptInterface
  fun available(): Boolean = client() != null

  @JavascriptInterface
  fun read(id: String, day: String, ask: Boolean) {
    val date = try { LocalDate.parse(day) } catch (e: DateTimeParseException) { return reply(id, "", "That isn't a day.") }
    val c = client() ?: return reply(id, """{"state":"unavailable"}""", "")
    scope.launch {
      try {
        if (!c.permissionController.getGrantedPermissions().containsAll(wanted)) {
          val l = launcher
          if (ask && l != null) { waiting = id to date; l.launch(wanted) } else reply(id, """{"state":"denied"}""", "")
          return@launch
        }
        reply(id, aggregate(c, date), "")
      } catch (e: Exception) { reply(id, "", e.message ?: "Health Connect failed.") }
    }
  }

  /** The permission screen closed: read now if everything was allowed, else say denied. */
  fun onPermissionResult(granted: Set<String>) {
    val (id, date) = waiting ?: return
    waiting = null
    val c = client()
    if (c == null || !granted.containsAll(wanted)) return reply(id, """{"state":"denied"}""", "")
    scope.launch { try { reply(id, aggregate(c, date), "") } catch (e: Exception) { reply(id, "", e.message ?: "Health Connect failed.") } }
  }

  private suspend fun aggregate(c: HealthConnectClient, date: LocalDate): String {
    val r = c.aggregate(AggregateRequest(
      metrics = setOf(StepsRecord.COUNT_TOTAL, ActiveCaloriesBurnedRecord.ACTIVE_CALORIES_TOTAL),
      timeRangeFilter = TimeRangeFilter.between(date.atStartOfDay(), date.plusDays(1).atStartOfDay()),
    ))
    return JSONObject().put("state", "ok")
      .put("steps", r[StepsRecord.COUNT_TOTAL] ?: JSONObject.NULL)
      .put("kcal", r[ActiveCaloriesBurnedRecord.ACTIVE_CALORIES_TOTAL]?.inKilocalories ?: JSONObject.NULL).toString()
  }

  // minSdk is 24 but Health Connect's library needs 26, so older phones simply have none.
  private fun client(): HealthConnectClient? {
    val status = if (Build.VERSION.SDK_INT >= 26) HealthConnectClient.getSdkStatus(webView.context) else -1
    return if (status == HealthConnectClient.SDK_AVAILABLE) HealthConnectClient.getOrCreate(webView.context) else null
  }

  private fun reply(id: String, json: String, error: String) {
    webView.post { webView.evaluateJavascript("window.__tiffinHealth(${JSONObject.quote(id)}, ${JSONObject.quote(json)}, ${JSONObject.quote(error)})", null) }
  }
}
