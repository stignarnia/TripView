package xyz.stignarnia.tripview;

import android.content.ClipData;
import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.provider.MediaStore;
import dev.gpui.mobile.GpuiOpener;
import java.io.File;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.file.Files;

/** Shares and keeps the pictures the app draws, which are PNGs, and the zip with all the data. Called from Rust. */
public final class Pictures {
    /** Asks which app gets the picture. */
    public static void share(Context context, String path) { share(context, path, "image/png"); }

    /** Asks which app gets the text, such as a link. */
    public static void shareText(Context context, String text) {
        Intent send = new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text);
        context.startActivity(Intent.createChooser(send, null).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
    }

    private static void share(Context context, String path, String type) {
        Uri uri = GpuiOpener.uriFor(context, new File(path));
        Intent send = new Intent(Intent.ACTION_SEND).setType(type).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        // The grant of the chooser follows what is in here.
        send.setClipData(ClipData.newRawUri(null, uri));
        context.startActivity(Intent.createChooser(send, null).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_GRANT_READ_URI_PERMISSION));
    }

    /** Puts a picture among those of the phone. Older than Android 10, this would need a permission: there, sharing is the way. */
    public static void keep(Context context, String path) throws IOException {
        if (Build.VERSION.SDK_INT < 29) throw new IOException("Android 10 or newer is needed");
        put(context, new File(path), "image/png", Environment.DIRECTORY_PICTURES, MediaStore.Images.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY));
    }

    /** Puts the zip among the downloads. False: older than Android 10, where it is offered to other apps instead. */
    public static boolean download(Context context, String path) throws IOException {
        if (Build.VERSION.SDK_INT < 29) { share(context, path, "application/zip"); return false; }
        put(context, new File(path), "application/zip", Environment.DIRECTORY_DOWNLOADS, MediaStore.Downloads.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY));
        return true;
    }

    private static void put(Context context, File file, String type, String folder, Uri where) throws IOException {
        ContentValues about = new ContentValues();
        about.put(MediaStore.MediaColumns.DISPLAY_NAME, file.getName());
        about.put(MediaStore.MediaColumns.MIME_TYPE, type);
        about.put(MediaStore.MediaColumns.RELATIVE_PATH, folder + "/TripView");
        about.put(MediaStore.MediaColumns.IS_PENDING, 1);
        ContentResolver all = context.getContentResolver();
        Uri to = all.insert(where, about);
        if (to == null) throw new IOException("Android gave no place for it");
        try {
            try (OutputStream out = all.openOutputStream(to)) {
                if (out == null) throw new IOException("it could not be written");
                Files.copy(file.toPath(), out);
            }
            about.clear();
            about.put(MediaStore.MediaColumns.IS_PENDING, 0);
            all.update(to, about, null, null);
        } catch (IOException | RuntimeException e) {
            all.delete(to, null, null);
            throw e;
        }
    }
}
