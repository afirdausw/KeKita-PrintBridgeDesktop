package devyana.kekita.printbridge

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

/**
 * Jalankan PrintBridge otomatis saat perangkat menyala (dan setelah aplikasi diperbarui),
 * supaya tablet kasir yang restart tetap bisa menerima cetakan tanpa dibuka manual.
 *
 * Inti Rust (server HTTP, antrean) baru hidup setelah activity pertama dibuat, jadi selain
 * menyalakan layanan latar, MainActivity dibuka dalam mode latar dan langsung disembunyikan.
 */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action ?: return
        if (action !in ACTIONS) return
        if (!Autostart.isEnabled(context)) {
            Log.i(TAG, "Autostart mati, abaikan $action")
            return
        }
        Log.i(TAG, "Menjalankan PrintBridge otomatis ($action)")
        try {
            PrintBridgeService.start(context)
        } catch (e: Exception) {
            Log.w(TAG, "Layanan latar gagal dijalankan", e)
        }
        try {
            context.startActivity(
                Intent(context, MainActivity::class.java)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    .putExtra(MainActivity.EXTRA_BACKGROUND, true)
            )
        } catch (e: Exception) {
            // Android 10+ tanpa izin "Tampil di atas aplikasi lain": layanan tetap jalan,
            // inti Rust hidup saat aplikasi dibuka (notifikasi layanan bisa diketuk).
            Log.w(TAG, "Aplikasi tidak bisa dibuka dari latar", e)
        }
    }

    companion object {
        private const val TAG = "PrintBridgeBoot"
        private val ACTIONS = setOf(
            Intent.ACTION_BOOT_COMPLETED,
            Intent.ACTION_MY_PACKAGE_REPLACED,
            "android.intent.action.QUICKBOOT_POWERON", // sebagian ROM (MIUI, HTC)
        )
    }
}

/** Pengaturan autostart, disimpan di sisi Android supaya bisa dibaca sebelum inti Rust berjalan. */
object Autostart {
    private const val PREFS = "printbridge_android"
    private const val KEY = "autostart"

    /** Bawaan aktif: tablet kasir sebaiknya langsung siap setelah menyala. */
    fun isEnabled(context: Context): Boolean =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getBoolean(KEY, true)

    fun setEnabled(context: Context, enabled: Boolean) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putBoolean(KEY, enabled).apply()
    }
}
