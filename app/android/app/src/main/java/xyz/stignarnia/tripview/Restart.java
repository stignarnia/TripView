package xyz.stignarnia.tripview;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;
import android.os.Process;

/** Opens the app again once its old process is gone. Has a process of its own, and nothing to show. */
public final class Restart extends Activity {
    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        Process.killProcess(getIntent().getIntExtra("process", 0));
        startActivity(new Intent(this, TripActivity.class).setData(getIntent().getData()).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK));
        finish();
        Process.killProcess(Process.myPid());
    }
}
