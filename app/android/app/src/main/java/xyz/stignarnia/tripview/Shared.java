package xyz.stignarnia.tripview;

import android.content.ClipData;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.util.Log;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.UUID;

/** Files that another app shares with this one. Each time they are copied into a folder of their own, which `door.rs` takes away once they are read. */
final class Shared {
    private static final int FILES = 20;
    private static final long BYTES = 50L << 20;

    static boolean is(Intent intent) {
        return Intent.ACTION_SEND.equals(intent.getAction()) || Intent.ACTION_SEND_MULTIPLE.equals(intent.getAction());
    }

    private static File all(Context context) { return new File(context.getCacheDir(), "shared"); }

    /** Copies them. Android puts what is shared into the clip data too. */
    static void keep(Context context, Intent intent) {
        ClipData clip = intent == null || !is(intent) ? null : intent.getClipData();
        if (clip == null) return;
        // It has its name only once it is whole.
        String id = UUID.randomUUID().toString();
        File part = new File(all(context), "." + id);
        for (int i = 0; i < Math.min(clip.getItemCount(), FILES); i++) {
            Uri uri = clip.getItemAt(i).getUri();
            // Only what another app offers: a path, or this app itself, could be used to reach its own files.
            if (uri == null || !"content".equals(uri.getScheme()) || uri.getAuthority() == null || uri.getAuthority().contains(context.getPackageName())) continue;
            File folder = new File(part, Integer.toString(i));
            if (!folder.mkdirs()) { Log.w("tripview", "shared files: no folder"); return; }
            try { copy(context, uri, new File(folder, name(context, uri))); } catch (IOException | RuntimeException e) { Log.w("tripview", "a shared file: " + e); }
        }
        if (part.exists() && !part.renameTo(new File(all(context), id))) Log.w("tripview", "shared files: cannot be kept");
    }

    /** Tells the app of all that is there. */
    static void waiting(Context context) {
        File[] there = all(context).listFiles((folder, name) -> !name.startsWith("."));
        if (there != null) for (File f : there) nativeFiles(f.getPath());
    }

    private static String name(Context context, Uri uri) {
        String name = null;
        try (Cursor c = context.getContentResolver().query(uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst()) name = c.getString(0);
        } catch (RuntimeException e) { Log.w("tripview", "the name of a shared file: " + e); }
        name = name == null ? "" : name.replaceAll("[/\\\\\\x00]", "_");
        if (name.length() > 80) name = name.substring(name.length() - 80);
        return name.isEmpty() || name.equals(".") || name.equals("..") ? "file" : name;
    }

    private static void copy(Context context, Uri from, File to) throws IOException {
        try (InputStream in = context.getContentResolver().openInputStream(from); OutputStream out = new FileOutputStream(to)) {
            if (in == null) throw new IOException("nothing there");
            byte[] some = new byte[1 << 16];
            long all = 0;
            for (int n; (n = in.read(some)) != -1; out.write(some, 0, n)) if ((all += n) > BYTES) throw new IOException("too large");
        } catch (IOException | RuntimeException e) {
            if (!to.delete()) Log.w("tripview", "a shared file stays");
            throw e;
        }
    }

    private static native void nativeFiles(String folder);

    private Shared() {}
}
