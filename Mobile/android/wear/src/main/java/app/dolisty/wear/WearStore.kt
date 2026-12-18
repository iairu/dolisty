package app.dolisty.wear

import android.content.Context
import android.net.Uri
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.google.android.gms.wearable.DataClient
import com.google.android.gms.wearable.DataEvent
import com.google.android.gms.wearable.DataEventBuffer
import com.google.android.gms.wearable.Wearable
import org.json.JSONArray
import org.json.JSONObject

/** One of today's tasks, as the phone sends it. */
data class WearTask(
    val id: String,
    val title: String,
    val isNote: Boolean,
    /** 1 (highest) to 4 (none). */
    val priority: Int,
    val overdue: Boolean,
    /** "Today 9:00 AM · Work". */
    val detail: String,
)

/**
 * What the watch knows: the phone app's last word on today's tasks (kept
 * for the next start), and what was sent back to it. The phone
 * (app/.../WearLink.kt) does each change in its data and answers with the
 * tasks as they are now.
 */
class WearStore(context: Context) : DataClient.OnDataChangedListener {
    private val context = context.applicationContext
    private val prefs = context.getSharedPreferences("watch", Context.MODE_PRIVATE)

    var tasks by mutableStateOf(listOf<WearTask>())
        private set
    /** The phone's texts, in its app's language. */
    var labels by mutableStateOf(mapOf<String, String>())
        private set
    var hasFeed by mutableStateOf(false)
        private set
    /** A task just added here, shown for a moment. */
    var note by mutableStateOf<String?>(null)
    /** Ticked off here: hidden until the phone's answer leaves them out. */
    private val ticked = mutableStateMapOf<String, Long>()

    val visible: List<WearTask> get() = tasks.filter { it.id !in ticked }

    init {
        prefs.getString("feed", null)?.let { apply(it) }
    }

    fun label(key: String, fallback: Int): String =
        labels[key]?.takeIf { it.isNotBlank() } ?: context.getString(fallback)

    /** On screen: listen to the phone, catch up, and ask for a fresh list. */
    fun start() {
        val data = Wearable.getDataClient(context)
        data.addListener(this)
        data.getDataItems(Uri.parse("wear://*$PATH_TODAY")).addOnSuccessListener { items ->
            items.forEach { item -> item.data?.let { apply(String(it, Charsets.UTF_8)) } }
            items.release()
        }
        flush()
        send(PATH_REFRESH, "now", queue = false)
    }

    fun stop() {
        Wearable.getDataClient(context).removeListener(this)
    }

    fun complete(task: WearTask) {
        if (task.isNote) return
        ticked[task.id] = System.currentTimeMillis()
        send(PATH_DONE, task.id)
    }

    fun add(text: String) {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return
        note = trimmed
        send(PATH_ADD, trimmed)
    }

    override fun onDataChanged(events: DataEventBuffer) {
        for (event in events) {
            if (event.type == DataEvent.TYPE_CHANGED && event.dataItem.uri.path == PATH_TODAY) {
                event.dataItem.data?.let { apply(String(it, Charsets.UTF_8)) }
            }
        }
    }

    private fun apply(json: String) {
        val feed = runCatching { JSONObject(json) }.getOrNull() ?: return
        prefs.edit().putString("feed", json).apply()
        val rows = feed.optJSONArray("tasks") ?: JSONArray()
        tasks = (0 until rows.length()).mapNotNull { i ->
            val row = rows.optJSONObject(i) ?: return@mapNotNull null
            WearTask(
                id = row.optString("id"),
                title = row.optString("title"),
                isNote = row.optBoolean("isNote"),
                priority = row.optInt("priority", 4),
                overdue = row.optBoolean("overdue"),
                detail = row.optString("detail"),
            )
        }
        val texts = feed.optJSONObject("labels")
        labels = texts?.keys()?.asSequence()?.associateWith { texts.optString(it) } ?: emptyMap()
        hasFeed = true
        // What the phone still lists a minute after it was ticked here was
        // not completed there (reopened, or done and repeated).
        val now = System.currentTimeMillis()
        val ids = tasks.map { it.id }.toSet()
        ticked.keys.filter { it in ids && now - (ticked[it] ?: now) > 60_000 }.forEach { ticked.remove(it) }
    }

    /**
     * To the phone the watch is connected to; kept and sent again the next
     * time the app opens when there is none.
     */
    private fun send(path: String, text: String, queue: Boolean = true) {
        Wearable.getNodeClient(context).connectedNodes
            .addOnSuccessListener { nodes ->
                val phone = nodes.firstOrNull { it.isNearby } ?: nodes.firstOrNull()
                if (phone == null) {
                    if (queue) enqueue(path, text)
                    return@addOnSuccessListener
                }
                Wearable.getMessageClient(context).sendMessage(phone.id, path, text.toByteArray())
                    .addOnFailureListener { if (queue) enqueue(path, text) }
            }
            .addOnFailureListener { if (queue) enqueue(path, text) }
    }

    private fun enqueue(path: String, text: String) {
        val waiting = JSONArray(prefs.getString("queue", "[]"))
        waiting.put(JSONArray().put(path).put(text))
        prefs.edit().putString("queue", waiting.toString()).apply()
    }

    private fun flush() {
        val waiting = runCatching { JSONArray(prefs.getString("queue", "[]")) }.getOrNull() ?: return
        if (waiting.length() == 0) return
        prefs.edit().remove("queue").apply()
        for (i in 0 until waiting.length()) {
            val item = waiting.optJSONArray(i) ?: continue
            if (item.optString(0) == PATH_DONE) ticked[item.optString(1)] = System.currentTimeMillis()
            send(item.optString(0), item.optString(1))
        }
    }

    companion object {
        // The same as the phone's (app/.../WearLink.kt).
        const val PATH_TODAY = "/dolisty/today"
        const val PATH_DONE = "/dolisty/done"
        const val PATH_ADD = "/dolisty/add"
        const val PATH_REFRESH = "/dolisty/refresh"
    }
}
