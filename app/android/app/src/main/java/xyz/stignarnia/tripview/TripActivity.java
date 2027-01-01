package xyz.stignarnia.tripview;

import android.Manifest;
import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Process;
import android.view.WindowInsets;
import dev.gpui.mobile.GpuiInputActivity;

/** The window of the app: that of gpui-mobile, and what it does not do yet. */
public final class TripActivity extends GpuiInputActivity {
    /** Whether this process already had an activity. The native side can only be started once. */
    private static boolean started;

    @Override protected void onCreate(Bundle state) {
        if (started) {
            // Android may open a second one before it has closed the first. The app starts again in a new process.
            if (state == null) Shared.keep(this, getIntent());
            startActivity(new Intent(this, Restart.class).setData(getIntent().getData()).putExtra("process", Process.myPid()));
            Process.killProcess(Process.myPid());
        }
        started = true;
        super.onCreate(state);
        // Tells the app how much of the window the keyboard covers.
        if (Build.VERSION.SDK_INT >= 30) getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
            nativeKeyboard(insets.getInsets(WindowInsets.Type.ime()).bottom);
            return view.onApplyWindowInsets(insets);
        });
        // Not again when Android only brings back what was there.
        if (state == null) take(getIntent());
        // What was kept before the app had to start again.
        Shared.waiting(this);
    }

    /** Whether the app is on the screen: then it looks for changes itself, else `Watch` does. */
    static volatile boolean visible;

    @Override protected void onStart() { super.onStart(); visible = true; nativeShown(true); }

    @Override protected void onStop() { visible = false; nativeShown(false); super.onStop(); }

    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        take(intent);
    }

    /** A link that opened the app, such as that of a shared trip. */
    private void take(Intent intent) {
        if (intent == null || (intent.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0) return;
        if (Shared.is(intent)) { new Thread(() -> { Shared.keep(this, intent); Shared.waiting(this); }).start(); return; }
        if (intent.getData() == null || !"tripview".equals(intent.getData().getScheme())) return;
        nativeLink(intent.getData().toString());
    }

    /** The local network has a permission of its own from Android 17 on. */
    public static boolean homeAllowed(Context context) {
        return Build.VERSION.SDK_INT < 37 || context.checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED;
    }

    public static void askForHome(Activity activity) {
        activity.runOnUiThread(() -> {
            if (homeAllowed(activity)) nativeHomeSaid();
            else activity.requestPermissions(new String[] {Manifest.permission.ACCESS_LOCAL_NETWORK}, HOME);
        });
    }

    @Override public void onRequestPermissionsResult(int request, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(request, permissions, results);
        if (request == HOME) nativeHomeSaid();
    }

    private static final int HOME = 1;

    private static native void nativeShown(boolean shown);

    private static native void nativeHomeSaid();

    private static native void nativeLink(String link);

    private static native void nativeKeyboard(int high);
}
