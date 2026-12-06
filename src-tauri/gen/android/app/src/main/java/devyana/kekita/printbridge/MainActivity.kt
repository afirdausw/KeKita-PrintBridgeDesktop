package devyana.kekita.printbridge

import android.Manifest
import android.annotation.SuppressLint
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import android.view.View
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

// Tombol back ditangani UI lewat `onBackButtonPress` (@tauri-apps/api/app), lihat app.svelte.ts.
class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    fitSystemBars()

    // Dibuka otomatis saat perangkat menyala (BootReceiver): cukup hidupkan inti, langsung ke latar.
    if (intent?.getBooleanExtra(EXTRA_BACKGROUND, false) == true) {
      moveTaskToBack(true)
      return
    }
    requestRuntimePermissions()
    requestIgnoreBatteryOptimizations()
  }

  /**
   * Status bar & navigasi seragam di semua versi Android.
   *
   * Android 15+ (targetSdk 35+) memaksa aplikasi edge-to-edge: warna status bar dari tema diabaikan
   * dan konten digambar di bawah status bar / bar navigasi (header & tab bawah tertimpa). Jadi di
   * semua versi kita sengaja edge-to-edge, lalu konten diberi jarak sebesar bar sistem (dan keyboard),
   * dengan latar gelap sewarna header di baliknya.
   */
  private fun fitSystemBars() {
    WindowCompat.setDecorFitsSystemWindows(window, false)
    val bar = ContextCompat.getColor(this, R.color.pb_bar)
    window.decorView.setBackgroundColor(bar)
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.VANILLA_ICE_CREAM) {
      @Suppress("DEPRECATION")
      window.statusBarColor = bar
      @Suppress("DEPRECATION")
      window.navigationBarColor = bar
    }
    WindowInsetsControllerCompat(window, window.decorView).apply {
      isAppearanceLightStatusBars = false // ikon status bar terang di atas latar gelap
      isAppearanceLightNavigationBars = false
    }

    val content = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      val ime = insets.getInsets(WindowInsetsCompat.Type.ime())
      // Keyboard terbuka: tampilan ikut naik, supaya kolom isian tidak tertutup.
      view.setPadding(bars.left, bars.top, bars.right, maxOf(bars.bottom, ime.bottom))
      WindowInsetsCompat.CONSUMED
    }
    ViewCompat.requestApplyInsets(content)
  }

  /** Izin Bluetooth (Android 12+) dan notifikasi (Android 13+). */
  private fun requestRuntimePermissions() {
    val needed = mutableListOf<String>()
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
      needed += Manifest.permission.BLUETOOTH_CONNECT
    }
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      needed += Manifest.permission.POST_NOTIFICATIONS
    }
    val missing = needed.filter {
      ContextCompat.checkSelfPermission(this, it) != PackageManager.PERMISSION_GRANTED
    }
    if (missing.isNotEmpty()) {
      ActivityCompat.requestPermissions(this, missing.toTypedArray(), 2001)
    }
  }

  /** Minta pengecualian penghemat baterai supaya Android tidak menidurkan PrintBridge. */
  @SuppressLint("BatteryLife")
  private fun requestIgnoreBatteryOptimizations() {
    val pm = getSystemService(POWER_SERVICE) as PowerManager
    if (!pm.isIgnoringBatteryOptimizations(packageName)) {
      try {
        startActivity(
          Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName"))
        )
      } catch (_: Exception) {
        // Beberapa ROM tidak punya layar ini; abaikan.
      }
    }
  }

  companion object {
    /** Extra dari BootReceiver: aplikasi dibuka otomatis dan langsung ke latar belakang. */
    const val EXTRA_BACKGROUND = "devyana.kekita.printbridge.BACKGROUND"
  }
}
