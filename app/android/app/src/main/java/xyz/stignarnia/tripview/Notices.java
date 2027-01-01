package xyz.stignarnia.tripview;

import android.Manifest;
import android.app.Activity;
import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import android.os.Build;
import android.provider.Settings;
import android.util.Log;
import java.util.Iterator;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The notifications. What is to be said later is a list, which `notify.rs` writes: whatever is in it is said at its hour, with the app closed too, and once.
 * There is only ever an alarm for the next one, set in two ways, and whichever rings first counts: when it rings, when the phone starts and when the app is new, the list is looked at again.
 */
public final class Notices extends BroadcastReceiver {
    private static final String REMINDERS = "reminders";
    private static final String CHANGES = "changes";
    private static final long WINDOW = 10L * 60 * 1000;
    /** What was said is remembered for so long. */
    private static final long MONTH = 30L * 24 * 3600 * 1000;

    @Override public void onReceive(Context context, Intent intent) {
        look(context);
        // After a restart or an update. The alarm itself has no action.
        if (intent.getAction() != null) Watch.in(context, 1);
    }

    /** The reminders there are from now on, in place of those before. From the app, which may be closed next: then `Watch` takes over. */
    public static void plan(Context context, String list) {
        keep(context, list);
        Watch.in(context, 15);
    }

    static synchronized void keep(Context context, String list) {
        kept(context).edit().putString("list", list).apply();
        look(context);
    }

    /** Says what is due, and has Android wake us for the next one. */
    static synchronized void look(Context context) {
        SharedPreferences kept = kept(context);
        long now = System.currentTimeMillis();
        long next = Long.MAX_VALUE;
        try {
            JSONArray all = new JSONArray(kept.getString("list", "[]"));
            JSONObject said = new JSONObject(kept.getString("said", "{}"));
            for (Iterator<String> i = said.keys(); i.hasNext(); ) if (said.getLong(i.next()) < now - MONTH) i.remove();
            for (int i = 0; i < all.length(); i++) {
                JSONObject one = all.getJSONObject(i);
                if (one.getLong("until") <= now || said.has(one.getString("key"))) continue;
                if (one.getLong("at") > now) { next = Math.min(next, one.getLong("at")); continue; }
                if (show(context, one, REMINDERS, one.getLong("until") - now)) said.put(one.getString("key"), now);
            }
            kept.edit().putString("said", said.toString()).apply();
        } catch (JSONException e) { Log.e("tripview", "the reminders: " + e); }
        AlarmManager alarms = context.getSystemService(AlarmManager.class);
        PendingIntent soon = ring(context, 0);
        PendingIntent asleep = ring(context, 1);
        if (next == Long.MAX_VALUE) { alarms.cancel(soon); alarms.cancel(asleep); return; }
        // Within ten minutes, the least Android allows without a permission of its own. It does not ring while the phone sleeps deeply: the other one does, but may be later.
        alarms.setWindow(AlarmManager.RTC_WAKEUP, next, WINDOW, soon);
        alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, next, asleep);
    }

    private static PendingIntent ring(Context context, int which) {
        return PendingIntent.getBroadcast(context, which, new Intent(context, Notices.class), PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
    }

    /** What changed, at once. */
    public static void tell(Context context, String notice) {
        try { show(context, new JSONObject(notice), CHANGES, 0); } catch (JSONException e) { Log.e("tripview", "a notification: " + e); }
    }

    /** Whether the user lets the app show any. */
    public static boolean allowed(Context context) { return context.getSystemService(NotificationManager.class).areNotificationsEnabled(); }

    /** Android asks the user, from 13 on. Before, they are allowed. */
    public static void ask(Activity activity) {
        if (Build.VERSION.SDK_INT >= 33) activity.runOnUiThread(() -> activity.requestPermissions(new String[] {Manifest.permission.POST_NOTIFICATIONS}, 2));
    }

    /** Where they are turned on and off, each kind on its own. */
    public static void settings(Activity activity) {
        channels(activity);
        activity.startActivity(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, activity.getPackageName()));
    }

    private static SharedPreferences kept(Context context) { return context.getSharedPreferences("notices", Context.MODE_PRIVATE); }

    private static void channels(Context context) {
        NotificationManager all = context.getSystemService(NotificationManager.class);
        all.createNotificationChannel(new NotificationChannel(REMINDERS, context.getString(R.string.reminders), NotificationManager.IMPORTANCE_HIGH));
        all.createNotificationChannel(new NotificationChannel(CHANGES, context.getString(R.string.changes), NotificationManager.IMPORTANCE_HIGH));
    }

    /** False: the user does not want any. It goes by itself after so many milliseconds, if that is not 0. */
    private static boolean show(Context context, JSONObject one, String channel, long gone) throws JSONException {
        if (!allowed(context)) return false;
        channels(context);
        Intent open = new Intent(Intent.ACTION_VIEW, Uri.parse(one.getString("link")), context, TripActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        Notification.Builder n = new Notification.Builder(context, channel).setSmallIcon(R.drawable.notice).setContentTitle(one.getString("title")).setContentText(one.getString("text"))
            .setStyle(new Notification.BigTextStyle().bigText(one.getString("text"))).setAutoCancel(true).setShowWhen(true)
            .setContentIntent(PendingIntent.getActivity(context, 0, open, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT));
        if (gone > 0) n.setTimeoutAfter(gone);
        context.getSystemService(NotificationManager.class).notify(one.getString("key"), 0, n.build());
        return true;
    }
}
