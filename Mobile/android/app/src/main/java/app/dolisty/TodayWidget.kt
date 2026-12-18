package app.dolisty

import android.app.Activity
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.view.View
import android.widget.RemoteViews
import android.widget.RemoteViewsService
import app.dolisty.core.TaskRow
import app.dolisty.ui.T
import app.dolisty.ui.TN

/**
 * The home-screen widget: today's and overdue tasks. Tap the circle to
 * complete a task, the task to open it, + to type a new one.
 */
class TodayWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        for (id in ids) manager.updateAppWidget(id, views(context, id))
        manager.notifyAppWidgetViewDataChanged(ids, R.id.widget_list)
    }

    companion object {
        const val EXTRA_ACTION = "app.dolisty.widget.ACTION"
        const val EXTRA_QUICK_ADD = "app.dolisty.widget.QUICK_ADD"
        const val ACTION_DONE = "done"
        const val ACTION_OPEN = "open"
        private const val LIMIT = 50

        /** Open (not done) tasks for today, overdue first, as the Today list shows them. */
        fun today(context: Context): List<TaskRow> {
            val core = DolistyApp.of(context).core
            // With app lock on, the Home Screen shows no tasks.
            if (core.lockEnabled() || DolistyApp.of(context).needsPasscode) return emptyList()
            return core.tasks("today", false)
                .flatMap { it.tasks }
                .filter { !it.checked && it.depth == 0u }
                .take(LIMIT)
        }

        /** Redraw every widget after a change in the app. */
        fun refresh(context: Context) {
            val manager = AppWidgetManager.getInstance(context) ?: return
            val ids = manager.getAppWidgetIds(ComponentName(context, TodayWidget::class.java))
            if (ids.isEmpty()) return
            for (id in ids) manager.updateAppWidget(id, views(context, id))
            manager.notifyAppWidgetViewDataChanged(ids, R.id.widget_list)
        }

        private fun views(context: Context, widgetId: Int): RemoteViews {
            val v = RemoteViews(context.packageName, R.layout.widget_today)
            v.setTextViewText(R.id.widget_title, T("Today"))
            val count = runCatching { today(context).size }.getOrDefault(0)
            v.setTextViewText(R.id.widget_count, if (count > 0) TN("{n} task", "{n} tasks", count).replace("{n}", count.toString()) else "")

            val service = Intent(context, TodayWidgetService::class.java)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
            // A distinct address per widget, so the system keeps their lists apart.
            service.data = Uri.parse(service.toUri(Intent.URI_INTENT_SCHEME))
            v.setRemoteAdapter(R.id.widget_list, service)
            v.setEmptyView(R.id.widget_list, R.id.widget_empty)

            val open = Intent(context, MainActivity::class.java)
                .setFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            v.setOnClickPendingIntent(
                R.id.widget_title,
                PendingIntent.getActivity(context, 1, open, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE),
            )
            v.setOnClickPendingIntent(
                R.id.widget_add,
                PendingIntent.getActivity(
                    context, 2, Intent(open).putExtra(EXTRA_QUICK_ADD, true),
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
                ),
            )
            // Each row fills in what was tapped (see TodayWidgetFactory).
            val template = Intent(context, WidgetActionActivity::class.java)
            v.setPendingIntentTemplate(
                R.id.widget_list,
                PendingIntent.getActivity(context, 3, template, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE),
            )
            return v
        }
    }
}

/** The rows of the widget's list. */
class TodayWidgetService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory = TodayWidgetFactory(applicationContext)
}

class TodayWidgetFactory(private val context: Context) : RemoteViewsService.RemoteViewsFactory {
    private var rows: List<TaskRow> = emptyList()

    override fun onCreate() {}
    override fun onDestroy() {}

    override fun onDataSetChanged() {
        rows = runCatching { TodayWidget.today(context) }.getOrDefault(emptyList())
    }

    override fun getCount(): Int = rows.size

    override fun getViewAt(position: Int): RemoteViews {
        val v = RemoteViews(context.packageName, R.layout.widget_task)
        val row = rows.getOrNull(position) ?: return v
        v.setTextViewText(R.id.task_title, row.title)
        val detail = listOfNotNull(row.dueLabel, row.projectName.takeIf { it.isNotBlank() }).joinToString(" · ")
        v.setViewVisibility(R.id.task_detail, if (detail.isEmpty()) View.GONE else View.VISIBLE)
        v.setTextViewText(R.id.task_detail, detail)
        v.setTextColor(R.id.task_detail, if (row.overdue) Color.parseColor("#E8321F") else context.getColor(R.color.widget_muted))
        val ring = when (row.priority.toInt()) {
            1 -> Color.parseColor("#E8321F")
            2 -> Color.parseColor("#E68A00")
            3 -> Color.parseColor("#3A7BD5")
            else -> context.getColor(R.color.widget_muted)
        }
        v.setInt(R.id.task_check, "setColorFilter", ring)
        v.setViewVisibility(R.id.task_check, if (row.isNote) View.INVISIBLE else View.VISIBLE)
        v.setOnClickFillInIntent(
            R.id.task_check,
            Intent().putExtra(TodayWidget.EXTRA_ACTION, TodayWidget.ACTION_DONE).putExtra(Reminders.EXTRA_TASK, row.id),
        )
        v.setOnClickFillInIntent(
            R.id.task_row,
            Intent().putExtra(TodayWidget.EXTRA_ACTION, TodayWidget.ACTION_OPEN).putExtra(Reminders.EXTRA_TASK, row.id),
        )
        return v
    }

    override fun getLoadingView(): RemoteViews? = null
    override fun getViewTypeCount(): Int = 1
    override fun getItemId(position: Int): Long = rows.getOrNull(position)?.id?.hashCode()?.toLong() ?: position.toLong()
    override fun hasStableIds(): Boolean = true
}

/**
 * A tap on a task in the widget. Completing one happens here, without
 * opening the app; opening one hands it to the app.
 */
class WidgetActionActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val task = intent.getStringExtra(Reminders.EXTRA_TASK)
        when (intent.getStringExtra(TodayWidget.EXTRA_ACTION)) {
            TodayWidget.ACTION_DONE -> if (task != null) {
                val app = DolistyApp.of(this)
                if (app.core.task(task)?.checked == false) app.core.toggle(task)
                app.refreshSystem()
            }
            else -> startActivity(
                Intent(this, MainActivity::class.java)
                    .setFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                    .putExtra(Reminders.EXTRA_TASK, task),
            )
        }
        finish()
        @Suppress("DEPRECATION")
        overridePendingTransition(0, 0)
    }
}
