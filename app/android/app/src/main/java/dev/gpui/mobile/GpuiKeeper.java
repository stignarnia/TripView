package dev.gpui.mobile;

import android.content.Context;
import android.content.SharedPreferences;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;
import java.security.KeyStore;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/** Keeps passwords: enciphered with a key that never leaves Android's key store. Called from Rust. */
public final class GpuiKeeper {
    private static final String NAME = "gpui-keeper";

    private static SharedPreferences kept(Context context) { return context.getSharedPreferences(NAME, Context.MODE_PRIVATE); }

    private static SecretKey key() throws Exception {
        KeyStore store = KeyStore.getInstance("AndroidKeyStore");
        store.load(null);
        SecretKey key = (SecretKey) store.getKey(NAME, null);
        if (key != null) return key;
        KeyGenerator maker = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore");
        maker.init(new KeyGenParameterSpec.Builder(NAME, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256).build());
        return maker.generateKey();
    }

    /** Null as secret takes it away. */
    public static void write(Context context, String service, byte[] secret) throws Exception {
        SharedPreferences.Editor edit = kept(context).edit();
        if (secret == null) {
            edit.remove(service);
        } else {
            Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
            cipher.init(Cipher.ENCRYPT_MODE, key());
            cipher.updateAAD(service.getBytes("UTF-8"));
            byte[] hidden = cipher.doFinal(secret);
            edit.putString(service, Base64.encodeToString(cipher.getIV(), Base64.NO_WRAP) + ":" + Base64.encodeToString(hidden, Base64.NO_WRAP));
        }
        if (!edit.commit()) throw new java.io.IOException("not written");
    }

    /** Null if there is none. */
    public static byte[] read(Context context, String service) throws Exception {
        String text = kept(context).getString(service, null);
        if (text == null) return null;
        String[] parts = text.split(":");
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.DECRYPT_MODE, key(), new GCMParameterSpec(128, Base64.decode(parts[0], Base64.NO_WRAP)));
        cipher.updateAAD(service.getBytes("UTF-8"));
        return cipher.doFinal(Base64.decode(parts[1], Base64.NO_WRAP));
    }
}
