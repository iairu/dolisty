package app.dolisty

import android.Manifest
import android.annotation.SuppressLint
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationManager
import android.os.Build
import android.os.CancellationSignal
import androidx.core.content.ContextCompat
import app.dolisty.core.Dolisty
import java.util.function.Consumer

/**
 * Location reminders. Each open task with a place becomes a proximity alert
 * of the system's own location service (no Google Play services needed);
 * the alert fires on entering or leaving the circle.
 */
object Places {
    private const val PREFS = "places"
    private const val IDS = "watched"
    const val EXTRA_TASK = "task"

    fun hasForeground(context: Context): Boolean =
        ContextCompat.checkSelfPermission(context, Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED ||
            ContextCompat.checkSelfPermission(context, Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED

    fun hasBackground(context: Context): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.Q ||
            ContextCompat.checkSelfPermission(context, Manifest.permission.ACCESS_BACKGROUND_LOCATION) == PackageManager.PERMISSION_GRANTED

    private fun intent(context: Context, taskId: String, flags: Int): PendingIntent? =
        PendingIntent.getBroadcast(
            context, ("place:$taskId").hashCode(),
            Intent(context, PlaceReceiver::class.java).putExtra(EXTRA_TASK, taskId),
            // Mutable: the system adds whether this was entering or leaving.
            flags or PendingIntent.FLAG_MUTABLE,
        )

    @SuppressLint("MissingPermission")
    fun register(context: Context, core: Dolisty) {
        val lm = context.getSystemService(LocationManager::class.java) ?: return
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val before = prefs.getStringSet(IDS, emptySet()) ?: emptySet()
        val fences = if (hasForeground(context)) core.geofences() else emptyList()
        val wanted = HashSet<String>()
        for (f in fences) {
            val pi = intent(context, f.taskId, PendingIntent.FLAG_UPDATE_CURRENT) ?: continue
            try {
                lm.removeProximityAlert(pi)
                lm.addProximityAlert(f.place.latitude, f.place.longitude, f.place.radius.toFloat(), -1, pi)
                wanted.add(f.taskId)
            } catch (_: SecurityException) {
            } catch (_: IllegalArgumentException) {
            }
        }
        for (id in before - wanted) {
            intent(context, id, PendingIntent.FLAG_NO_CREATE)?.let {
                try {
                    lm.removeProximityAlert(it)
                } catch (_: SecurityException) {
                }
                it.cancel()
            }
        }
        prefs.edit().putStringSet(IDS, wanted).apply()
    }

    /** Where the phone is now, for "Use my location". */
    @SuppressLint("MissingPermission")
    fun current(context: Context, done: (Location?) -> Unit) {
        val lm = context.getSystemService(LocationManager::class.java)
        if (lm == null || !hasForeground(context)) return done(null)
        val provider = listOf(LocationManager.GPS_PROVIDER, LocationManager.NETWORK_PROVIDER, LocationManager.PASSIVE_PROVIDER)
            .firstOrNull { lm.isProviderEnabled(it) }
        val last = listOf(LocationManager.GPS_PROVIDER, LocationManager.NETWORK_PROVIDER, LocationManager.PASSIVE_PROVIDER)
            .mapNotNull { runCatching { lm.getLastKnownLocation(it) }.getOrNull() }
            .maxByOrNull { it.time }
        if (provider == null) return done(last)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            lm.getCurrentLocation(provider, CancellationSignal(), ContextCompat.getMainExecutor(context), Consumer { done(it ?: last) })
        } else {
            done(last)
        }
    }
}

class PlaceReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val taskId = intent.getStringExtra(Places.EXTRA_TASK) ?: return
        val entering = intent.getBooleanExtra(LocationManager.KEY_PROXIMITY_ENTERING, true)
        val app = DolistyApp.of(context)
        val task = app.core.task(taskId) ?: return
        val place = task.location ?: return
        if (task.checked || place.onLeave == entering) return
        Reminders.show(
            context, DolistyApp.CHANNEL_PLACES, ("place:$taskId").hashCode(), taskId,
            task.title.removePrefix("!").trim(), task.locationLabel ?: place.name,
        )
    }
}
