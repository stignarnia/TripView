package dev.gpui.mobile;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import android.webkit.MimeTypeMap;
import java.io.File;
import java.io.FileNotFoundException;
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
        String name = UUID.randomUUID().toString();
        SHOWN.put(name, file);
        Uri uri = new Uri.Builder().scheme("content").authority(context.getPackageName() + ".opener").appendPath(name).appendPath(file.getName()).build();
        context.startActivity(new Intent(Intent.ACTION_VIEW).setDataAndType(uri, type(file))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_GRANT_READ_URI_PERMISSION));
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
