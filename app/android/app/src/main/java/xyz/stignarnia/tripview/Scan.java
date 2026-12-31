package xyz.stignarnia.tripview;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.graphics.ImageFormat;
import android.graphics.Matrix;
import android.graphics.RectF;
import android.graphics.SurfaceTexture;
import android.hardware.camera2.CameraAccessException;
import android.hardware.camera2.CameraCaptureSession;
import android.hardware.camera2.CameraCharacteristics;
import android.hardware.camera2.CameraDevice;
import android.hardware.camera2.CameraManager;
import android.hardware.camera2.CaptureRequest;
import android.hardware.camera2.params.OutputConfiguration;
import android.hardware.camera2.params.SessionConfiguration;
import android.media.Image;
import android.media.ImageReader;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.util.Log;
import android.view.Gravity;
import android.view.Surface;
import android.view.TextureView;
import android.widget.FrameLayout;
import android.widget.TextView;
import java.nio.ByteBuffer;
import java.util.Arrays;
import java.util.List;

/** The camera, until it sees the secret of another device: see camera.rs. No picture is kept. From Android 9 on: `can_scan` there knows. */
public final class Scan extends Activity implements TextureView.SurfaceTextureListener {
    private static final int WIDE = 1280, HIGH = 720;
    private TextureView view;
    private HandlerThread thread;
    private Handler handler;
    private CameraDevice camera;
    private ImageReader reader;
    private boolean found;

    public static void open(Activity from, String title) {
        from.runOnUiThread(() -> from.startActivity(new Intent(from, Scan.class).putExtra("title", title)));
    }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        FrameLayout all = new FrameLayout(this);
        all.setBackgroundColor(Color.BLACK);
        view = new TextureView(this);
        view.setSurfaceTextureListener(this);
        all.addView(view);
        TextView title = new TextView(this);
        title.setText(getIntent().getStringExtra("title"));
        title.setTextColor(Color.WHITE);
        title.setTextSize(18);
        title.setGravity(Gravity.CENTER);
        title.setShadowLayer(8, 0, 0, Color.BLACK);
        int edge = (int) (24 * getResources().getDisplayMetrics().density);
        title.setPadding(edge, edge, edge, 3 * edge);
        all.addView(title, new FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM));
        setContentView(all);
        if (checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) requestPermissions(new String[] {Manifest.permission.CAMERA}, 1);
    }

    @Override public void onRequestPermissionsResult(int request, String[] permissions, int[] results) {
        if (results.length > 0 && results[0] == PackageManager.PERMISSION_GRANTED) start(); else finish();
    }

    @Override protected void onResume() { super.onResume(); start(); }
    @Override protected void onPause() { stop(); super.onPause(); }
    @Override protected void onDestroy() { if (!found && isFinishing()) nativeClosed(); super.onDestroy(); }
    @Override public void onSurfaceTextureAvailable(SurfaceTexture s, int w, int h) { start(); }
    @Override public void onSurfaceTextureSizeChanged(SurfaceTexture s, int w, int h) { fit(); }
    @Override public boolean onSurfaceTextureDestroyed(SurfaceTexture s) { stop(); return true; }
    @Override public void onSurfaceTextureUpdated(SurfaceTexture s) {}

    /** The picture fills the window, and keeps its shape. */
    private void fit() {
        float w = view.getWidth(), h = view.getHeight();
        int turn = view.getDisplay().getRotation();
        Matrix m = new Matrix();
        RectF whole = new RectF(0, 0, w, h);
        if (turn == Surface.ROTATION_90 || turn == Surface.ROTATION_270) {
            RectF picture = new RectF(0, 0, HIGH, WIDE);
            picture.offset(whole.centerX() - picture.centerX(), whole.centerY() - picture.centerY());
            m.setRectToRect(whole, picture, Matrix.ScaleToFit.FILL);
            float s = Math.max(h / HIGH, w / WIDE);
            m.postScale(s, s, whole.centerX(), whole.centerY());
            m.postRotate(90 * (turn - 2), whole.centerX(), whole.centerY());
        } else {
            float s = Math.max(w / HIGH, h / WIDE);
            m.setScale(HIGH * s / w, WIDE * s / h, whole.centerX(), whole.centerY());
        }
        view.setTransform(m);
    }

    private void start() {
        if (camera != null || thread != null || !view.isAvailable() || checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) return;
        fit();
        thread = new HandlerThread("camera");
        thread.start();
        handler = new Handler(thread.getLooper());
        CameraManager all = getSystemService(CameraManager.class);
        try {
            String id = null;
            for (String i : all.getCameraIdList()) {
                Integer to = all.getCameraCharacteristics(i).get(CameraCharacteristics.LENS_FACING);
                if (id == null || to != null && to == CameraCharacteristics.LENS_FACING_BACK) { id = i; if (to != null && to == CameraCharacteristics.LENS_FACING_BACK) break; }
            }
            if (id == null) { finish(); return; }
            all.openCamera(id, new CameraDevice.StateCallback() {
                @Override public void onOpened(CameraDevice c) { if (thread == null) c.close(); else { camera = c; film(); } }
                @Override public void onDisconnected(CameraDevice c) { c.close(); runOnUiThread(Scan.this::finish); }
                @Override public void onError(CameraDevice c, int error) { Log.e("tripview", "the camera: " + error); c.close(); runOnUiThread(Scan.this::finish); }
            }, handler);
        } catch (CameraAccessException | SecurityException e) { Log.e("tripview", "the camera: " + e); finish(); }
    }

    private void film() {
        if (Build.VERSION.SDK_INT < 28) { runOnUiThread(this::finish); return; }
        try {
            SurfaceTexture texture = view.getSurfaceTexture();
            if (texture == null) return;
            texture.setDefaultBufferSize(WIDE, HIGH);
            Surface shown = new Surface(texture);
            reader = ImageReader.newInstance(WIDE, HIGH, ImageFormat.YUV_420_888, 2);
            reader.setOnImageAvailableListener(this::look, handler);
            CaptureRequest.Builder b = camera.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW);
            b.addTarget(shown);
            b.addTarget(reader.getSurface());
            b.set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_PICTURE);
            List<OutputConfiguration> to = Arrays.asList(new OutputConfiguration(shown), new OutputConfiguration(reader.getSurface()));
            camera.createCaptureSession(new SessionConfiguration(SessionConfiguration.SESSION_REGULAR, to, handler::post, new CameraCaptureSession.StateCallback() {
                @Override public void onConfigured(CameraCaptureSession s) {
                    try { s.setRepeatingRequest(b.build(), null, handler); } catch (CameraAccessException | IllegalStateException e) { Log.w("tripview", "the camera: " + e); }
                }
                @Override public void onConfigureFailed(CameraCaptureSession s) { runOnUiThread(Scan.this::finish); }
            }));
        } catch (CameraAccessException | IllegalStateException e) { Log.e("tripview", "the camera: " + e); runOnUiThread(this::finish); }
    }

    private void look(ImageReader from) {
        try (Image i = from.acquireLatestImage()) {
            if (i == null || found) return;
            Image.Plane grey = i.getPlanes()[0];
            ByteBuffer b = grey.getBuffer();
            int w = i.getWidth(), h = i.getHeight(), line = grey.getRowStride();
            byte[] all = new byte[w * h];
            for (int y = 0; y < h; y++) { b.position(y * line); b.get(all, y * w, w); }
            if (nativeRead(all, w, h)) { found = true; runOnUiThread(this::finish); }
        } catch (IllegalStateException e) { Log.w("tripview", "the camera: " + e); }
    }

    private void stop() {
        if (camera != null) { camera.close(); camera = null; }
        if (thread != null) { thread.quitSafely(); try { thread.join(1000); } catch (InterruptedException e) { Thread.currentThread().interrupt(); } thread = null; }
        if (reader != null) { reader.close(); reader = null; }
    }

    private static native boolean nativeRead(byte[] grey, int wide, int high);

    private static native void nativeClosed();
}
