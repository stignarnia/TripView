package dev.gpui.mobile;

import android.content.ClipData;
import android.content.ContentProvider;
import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.os.ParcelFileDescriptor;
import android.provider.MediaStore;
import android.provider.OpenableColumns;
import android.webkit.MimeTypeMap;
import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.file.Files;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/** Opens web pages and documents in other apps. Called from Rust. Only a file handed over here can be read, and only by the app that opens it. */
public final class GpuiOpener extends ContentProvider {
    private static final ConcurrentHashMap<String, File> SHOWN = new ConcurrentHashMap<>();

    public static void url(Context context, String url) {
        context.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
    }

    public static void file(Context context, String path) {
        File file = new File(path);
        Uri uri = hand(context, file);
        context.startActivity(new Intent(Intent.ACTION_VIEW).setDataAndType(uri, type(file))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_GRANT_READ_URI_PERMISSION));
    }

    private static Uri hand(Context context, File file) {
        String name = UUID.randomUUID().toString();
        SHOWN.put(name, file);
        return new Uri.Builder().scheme("content").authority(context.getPackageName() + ".opener").appendPath(name).appendPath(file.getName()).build();
    }

    /** Asks which app gets the picture. */
    public static void share(Context context, String path) {
        File file = new File(path);
        Uri uri = hand(context, file);
        Intent send = new Intent(Intent.ACTION_SEND).setType(type(file)).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        // The grant of the chooser follows what is in here.
        send.setClipData(ClipData.newRawUri(null, uri));
        context.startActivity(Intent.createChooser(send, null).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_GRANT_READ_URI_PERMISSION));
    }

    /** Puts a picture among those of the phone. Older than Android 10, this would need a permission: there, sharing is the way. */
    public static void keep(Context context, String path) throws IOException {
        if (Build.VERSION.SDK_INT < 29) throw new IOException("Android 10 or newer is needed");
        File file = new File(path);
        ContentValues about = new ContentValues();
        about.put(MediaStore.MediaColumns.DISPLAY_NAME, file.getName());
        about.put(MediaStore.MediaColumns.MIME_TYPE, type(file));
        about.put(MediaStore.MediaColumns.RELATIVE_PATH, Environment.DIRECTORY_PICTURES + "/TripView");
        about.put(MediaStore.MediaColumns.IS_PENDING, 1);
        ContentResolver all = context.getContentResolver();
        Uri to = all.insert(MediaStore.Images.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY), about);
        if (to == null) throw new IOException("no room among the pictures");
        try {
            try (OutputStream out = all.openOutputStream(to)) {
                if (out == null) throw new IOException("the picture could not be written");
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

    private static String type(File file) {
        String name = file.getName();
        String type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(name.substring(name.lastIndexOf('.') + 1));
        return type == null ? "application/octet-stream" : type;
    }

    private static File shown(Uri uri) throws FileNotFoundException {
        File file = uri.getPathSegments().isEmpty() ? null : SHOWN.get(uri.getPathSegments().get(0));
        if (file == null) throw new FileNotFoundException();
        return file;
    }

    @Override public boolean onCreate() { return true; }

    @Override public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        if (!"r".equals(mode)) throw new FileNotFoundException("only to be read");
        return ParcelFileDescriptor.open(shown(uri), ParcelFileDescriptor.MODE_READ_ONLY);
    }

    @Override public String getType(Uri uri) {
        try { return type(shown(uri)); } catch (FileNotFoundException gone) { return null; }
    }

    @Override public Cursor query(Uri uri, String[] columns, String selection, String[] arguments, String order) {
        MatrixCursor out = new MatrixCursor(new String[] { OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE });
        try { File file = shown(uri); out.addRow(new Object[] { file.getName(), file.length() }); } catch (FileNotFoundException gone) { /* no row */ }
        return out;
    }

    @Override public Uri insert(Uri uri, ContentValues values) { throw new UnsupportedOperationException(); }
    @Override public int delete(Uri uri, String selection, String[] arguments) { throw new UnsupportedOperationException(); }
    @Override public int update(Uri uri, ContentValues values, String selection, String[] arguments) { throw new UnsupportedOperationException(); }
}
