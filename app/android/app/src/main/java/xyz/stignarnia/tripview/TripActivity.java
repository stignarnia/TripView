package xyz.stignarnia.tripview;

import android.content.Intent;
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
            startActivity(new Intent(this, Restart.class).putExtra("process", Process.myPid()));
            Process.killProcess(Process.myPid());
        }
        started = true;
        super.onCreate(state);
        // Tells the app how much of the window the keyboard covers.
        if (Build.VERSION.SDK_INT >= 30) getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
            nativeKeyboard(insets.getInsets(WindowInsets.Type.ime()).bottom);
            return view.onApplyWindowInsets(insets);
        });
    }

    private static native void nativeKeyboard(int high);
}
