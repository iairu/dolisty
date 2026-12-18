package app.dolisty

import android.app.Activity
import android.content.Context
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import android.os.SystemClock
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * App lock on Android. The data file is encrypted with a key made from the
 * passcode (in the Rust core). The passcode itself is kept here, sealed with
 * a key in the Android Keystore that never leaves this phone, so reminders,
 * the widget and a fingerprint can open the data without typing it. A
 * restored backup on another phone cannot unseal it and asks for the
 * passcode instead.
 */
object AppLock {
    /** The passcode is being asked for. */
    var locked by mutableStateOf(false)

    /** When the app last went into the background, and was last unlocked. */
    private var pausedAt = 0L
    private var unlockedAt = 0L

    private const val ALIAS = "dolisty.passcode"
    private const val PREFS = "lock"

    fun paused() {
        pausedAt = SystemClock.elapsedRealtime()
    }

    fun unlocked() {
        locked = false
        unlockedAt = SystemClock.elapsedRealtime()
    }

    /** Back in front: lock again when the app was away long enough. */
    fun resumed(minutes: Int, enabled: Boolean) {
        if (!enabled || locked || pausedAt == 0L || pausedAt < unlockedAt) return
        if (SystemClock.elapsedRealtime() - pausedAt >= minutes * 60_000L) locked = true
    }

    // -- The passcode, sealed with a Keystore key -----------------------------

    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(ALIAS, null) as? SecretKey)?.let { return it }
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        gen.init(
            KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .build(),
        )
        return gen.generateKey()
    }

    fun savePasscode(context: Context, passcode: String) {
        runCatching {
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.ENCRYPT_MODE, key())
            val sealed = cipher.doFinal(passcode.toByteArray(Charsets.UTF_8))
            val text = Base64.encodeToString(cipher.iv, Base64.NO_WRAP) + ":" + Base64.encodeToString(sealed, Base64.NO_WRAP)
            context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putString("passcode", text).apply()
        }
    }

    fun passcode(context: Context): String? = runCatching {
        val text = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString("passcode", null) ?: return null
        val (iv, sealed) = text.split(":", limit = 2).map { Base64.decode(it, Base64.NO_WRAP) }
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, iv))
        String(cipher.doFinal(sealed), Charsets.UTF_8)
    }.getOrNull()

    fun forgetPasscode(context: Context) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().remove("passcode").apply()
    }

    // -- Fingerprint or face ----------------------------------------------------

    fun biometricsWanted(context: Context): Boolean =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getBoolean("biometrics", true)

    fun setBiometricsWanted(context: Context, on: Boolean) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putBoolean("biometrics", on).apply()
    }

    /** The phone can unlock with a fingerprint or face (Android 10 and later). */
    fun biometricsAvailable(context: Context): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return false
        val manager = context.getSystemService(BiometricManager::class.java) ?: return false
        val result = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            manager.canAuthenticate(BiometricManager.Authenticators.BIOMETRIC_WEAK)
        } else {
            @Suppress("DEPRECATION")
            manager.canAuthenticate()
        }
        return result == BiometricManager.BIOMETRIC_SUCCESS
    }

    /** Ask for a fingerprint or face; [ok] runs when it matched. */
    fun askBiometrics(activity: Activity, title: String, usePasscode: String, ok: () -> Unit) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return
        val builder = BiometricPrompt.Builder(activity)
            .setTitle(title)
            .setNegativeButton(usePasscode, activity.mainExecutor) { _, _ -> }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            builder.setAllowedAuthenticators(BiometricManager.Authenticators.BIOMETRIC_WEAK)
        }
        runCatching {
            builder.build().authenticate(
                CancellationSignal(),
                activity.mainExecutor,
                object : BiometricPrompt.AuthenticationCallback() {
                    override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult?) {
                        ok()
                    }
                },
            )
        }
    }
}
