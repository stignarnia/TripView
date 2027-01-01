package xyz.stignarnia.tripview;

import android.app.job.JobInfo;
import android.app.job.JobParameters;
import android.app.job.JobScheduler;
import android.app.job.JobService;
import android.content.ComponentName;
import android.content.Context;
import android.util.Log;
import dev.gpui.mobile.GpuiCredentials;
import java.io.File;
import org.json.JSONArray;
import org.json.JSONObject;

/** Looks for changes while the app is closed: one round of `background.rs`, which says when the next is due. Android may make it later, never sooner. */
public final class Watch extends JobService {
    private static final int JOB = 1;

    /** The next round, in so many minutes, in place of the one that was planned. */
    static void in(Context context, long minutes) {
        JobInfo job = new JobInfo.Builder(JOB, new ComponentName(context, Watch.class)).setMinimumLatency(minutes * 60_000).setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY).setPersisted(true).build();
        if (context.getSystemService(JobScheduler.class).schedule(job) != JobScheduler.RESULT_SUCCESS) Log.w("tripview", "no round is planned");
    }

    @Override public boolean onStartJob(JobParameters job) {
        new Thread(() -> {
            long next = 60;
            try { next = round(); } catch (Exception | LinkageError e) { Log.e("tripview", "a round while closed: " + e); }
            jobFinished(job, false);
            if (next > 0) in(getApplicationContext(), next);
        }).start();
        return true;
    }

    /** Android wants it to end: again later. */
    @Override public boolean onStopJob(JobParameters job) { return true; }

    private long round() throws Exception {
        // On the screen, the app does all this itself.
        if (TripActivity.visible) return 15;
        File data = new File(getFilesDir(), "data");
        if (!new File(data, "tripview.db").exists()) return 0;
        System.loadLibrary("tripview");
        String service = nativeLogin(data.getPath());
        byte[] login = service == null || service.isEmpty() ? null : GpuiCredentials.read(this, service);
        String said = nativeRound(getApplicationContext(), data.getPath(), login == null ? new byte[0] : login);
        if (said == null || said.isEmpty()) return 60;
        JSONObject all = new JSONObject(said);
        // The sign-in of Cloudreve changes as it goes.
        if (!all.isNull("login")) {
            JSONArray now = all.getJSONArray("login");
            byte[] bytes = new byte[now.length()];
            for (int i = 0; i < bytes.length; i++) bytes[i] = (byte) now.getInt(i);
            GpuiCredentials.write(this, service, bytes);
        }
        JSONArray news = all.getJSONArray("news");
        for (int i = 0; i < news.length(); i++) Notices.tell(this, news.getJSONObject(i).toString());
        Notices.keep(this, all.getString("plan"));
        return all.getLong("next");
    }

    /** Under which name the login of the user's server is kept. Empty: there is none. */
    private static native String nativeLogin(String data);

    private static native String nativeRound(Context context, String data, byte[] login);
}
