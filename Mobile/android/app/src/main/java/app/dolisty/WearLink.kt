package app.dolisty

import android.content.Context
import android.os.Handler
import android.os.Looper
import app.dolisty.ui.T
import app.dolisty.ui.TN
import com.google.android.gms.wearable.MessageEvent
import com.google.android.gms.wearable.PutDataRequest
import com.google.android.gms.wearable.Wearable
import com.google.android.gms.wearable.WearableListenerService
import org.json.JSONArray
import org.json.JSONObject
import java.time.LocalDate

/**
 * The phone's side of the Wear OS app (Mobile/android/wear): the watch has
 * no data of its own. After every change the phone puts today's tasks, with
 * the few texts the watch shows in the app's language, in a Data Layer
 * item the watch reads; the watch sends back the tasks ticked off and the
 * tasks dictated on it as messages, which [WearListener] does here like any
 * other change, so they sync on from the phone.
 *
 * Both apps carry the package name app.dolisty and are signed with the same
 * key, as the Data Layer asks. Without Google Play services (or a watch)
 * the calls fail quietly.
 */
object WearLink {
    const val PATH_TODAY = "/dolisty/today"
    const val PATH_DONE = "/dolisty/done"
    const val PATH_ADD = "/dolisty/add"
    /** The watch app opened: send today's tasks again (a new day). */
    const val PATH_REFRESH = "/dolisty/refresh"

    private var last: String? = null

    /** After any change: hand the watch today's tasks, when they changed. */
    fun update(context: Context, force: Boolean = false) {
        if (force) last = null
        val json = runCatching { feed(context).toString() }.getOrNull() ?: return
        if (json == last) return
        last = json
        runCatching {
            val request = PutDataRequest.create(PATH_TODAY).setData(json.toByteArray()).setUrgent()
            Wearable.getDataClient(context.applicationContext).putDataItem(request)
                .addOnFailureListener { last = null }
        }.onFailure { last = null }
    }

    /** Today's open tasks, overdue first, as the widget lists them. */
    fun feed(context: Context): JSONObject {
        val tasks = JSONArray()
        for (row in TodayWidget.today(context)) {
            tasks.put(
                JSONObject()
                    .put("id", row.id)
                    .put("title", row.title)
                    .put("isNote", row.isNote)
                    .put("priority", row.priority.toInt())
                    .put("overdue", row.overdue)
                    .put("detail", listOfNotNull(row.dueLabel, row.projectName.takeIf { it.isNotBlank() }).joinToString(" · ")),
            )
        }
        val n = tasks.length()
        return JSONObject()
            .put("day", LocalDate.now().toString())
            .put("tasks", tasks)
            .put(
                "labels",
                JSONObject()
                    .put("today", T("Today"))
                    .put("empty", T("Nothing left for today."))
                    .put("add", T("Add a task"))
                    .put("speak", T("Speak a task"))
                    .put("count", if (n > 0) TN("{n} task", "{n} tasks", n).replace("{n}", n.toString()) else ""),
            )
    }
}

/** What the watch sends: a task ticked off, or a task dictated on it. */
class WearListener : WearableListenerService() {
    override fun onMessageReceived(event: MessageEvent) {
        val app = DolistyApp.of(this)
        if (event.path == WearLink.PATH_REFRESH) {
            WearLink.update(app, force = true)
            return
        }
        val text = String(event.data, Charsets.UTF_8).trim()
        if (text.isEmpty()) return
        when (event.path) {
            WearLink.PATH_DONE -> if (app.core.task(text)?.checked == false) app.core.toggle(text)
            WearLink.PATH_ADD -> app.core.add(text, "today", null)
            else -> return
        }
        // The screens, when the app is open, and the widget, reminders and
        // the watch itself.
        Handler(Looper.getMainLooper()).post {
            app.onOutsideChange?.invoke()
            app.refreshSystem()
        }
    }
}
