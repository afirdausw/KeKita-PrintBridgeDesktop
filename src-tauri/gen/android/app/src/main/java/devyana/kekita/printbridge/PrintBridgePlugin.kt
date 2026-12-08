package devyana.kekita.printbridge

import android.annotation.SuppressLint
import android.app.Activity
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothSocket
import android.content.Context
import android.content.Intent
import android.database.sqlite.SQLiteDatabase
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.util.Base64
import android.util.Log
import android.webkit.WebView
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import androidx.core.content.FileProvider
import java.io.File
import java.io.IOException
import java.io.OutputStream
import java.util.UUID
import java.util.concurrent.Executors

@InvokeArg
class AutostartArgs {
    var enabled: Boolean = true
}

@InvokeArg
class InstallApkArgs {
    lateinit var path: String // APK di folder cache aplikasi, tanda tangannya sudah dicek Rust
}

@InvokeArg
class PrintArgs {
    lateinit var address: String
    lateinit var data: String // byte ESC/POS dalam Base64
}

/**
 * Jembatan Android untuk inti Rust: Bluetooth Classic (SPP), layanan latar depan, dan
 * pembacaan pengaturan dari aplikasi PrintBridge lama (Java) saat diperbarui di perangkat yang sama.
 *
 * Kode error saat reject cetak dipakai Rust untuk membedakan:
 * - "connect": belum ada data terkirim, aman dicoba ulang / dialihkan ke printer cadangan
 * - "send": gagal di tengah kiriman, jangan diulang supaya struk tidak tercetak dua kali
 */
@TauriPlugin
class PrintBridgePlugin(private val activity: Activity) : Plugin(activity) {
    private val tag = "PrintBridgeBT"
    private val sppUuid: UUID = UUID.fromString("00001101-0000-1000-8000-00805F9B34FB")

    // Satu thread: koneksi Bluetooth tidak pernah dipakai dua kiriman sekaligus, dan main thread tidak terblokir.
    private val worker = Executors.newSingleThreadExecutor()
    private var socket: BluetoothSocket? = null
    private var out: OutputStream? = null
    private var connectedAddress: String? = null

    override fun load(webView: WebView) {
        super.load(webView)
        // Layanan latar depan: menjaga proses (dan server Rust di dalamnya) tetap hidup saat layar mati.
        PrintBridgeService.start(activity)
    }

    private fun adapter(): BluetoothAdapter? =
        (activity.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager)?.adapter

    @SuppressLint("MissingPermission")
    @Command
    fun listPaired(invoke: Invoke) {
        worker.execute {
            try {
                val bt = adapter()
                val list = JSArray()
                if (bt != null && bt.isEnabled) {
                    for (d in bt.bondedDevices) {
                        val o = JSObject()
                        o.put("name", d.name ?: d.address)
                        o.put("address", d.address)
                        // Kelas utama perangkat (audio, telepon, imaging, ...) untuk memisahkan yang bukan printer.
                        o.put("major", d.bluetoothClass?.majorDeviceClass ?: -1)
                        list.put(o)
                    }
                }
                val res = JSObject()
                res.put("devices", list)
                invoke.resolve(res)
            } catch (e: SecurityException) {
                invoke.reject("Izin Bluetooth belum diberikan", "permission")
            }
        }
    }

    @Command
    fun print(invoke: Invoke) {
        val args = invoke.parseArgs(PrintArgs::class.java)
        worker.execute {
            val bytes = try {
                Base64.decode(args.data, Base64.DEFAULT)
            } catch (e: IllegalArgumentException) {
                invoke.reject("Data cetak tidak valid", "send")
                return@execute
            }

            val stream = try {
                connect(args.address)
            } catch (e: Exception) {
                Log.w(tag, "Gagal tersambung ke ${args.address}", e)
                close()
                invoke.reject(connectMessage(e), "connect")
                return@execute
            }

            try {
                stream.write(bytes)
                stream.flush()
                invoke.resolve()
            } catch (e: IOException) {
                Log.w(tag, "Kiriman ke ${args.address} terputus", e)
                close() // sambung ulang di kiriman berikutnya
                invoke.reject("Koneksi printer terputus saat mengirim", "send")
            }
        }
    }

    /** Tombol back di Beranda (tekan kedua): pindah ke latar, bukan ditutup, supaya layanan tetap jalan. */
    @Command
    fun moveToBack(invoke: Invoke) {
        activity.runOnUiThread { activity.moveTaskToBack(true) }
        invoke.resolve()
    }

    // ===== Autostart saat perangkat menyala (lihat BootReceiver.kt) =====

    private fun autostartStatus(): JSObject {
        val res = JSObject()
        res.put("enabled", Autostart.isEnabled(activity))
        // Android 10+ melarang membuka aplikasi dari latar, kecuali punya izin "tampil di atas aplikasi lain".
        res.put(
            "overlayNeeded",
            Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q && !Settings.canDrawOverlays(activity)
        )
        // MIUI punya izin "Autostart" sendiri; tanpa itu sinyal boot tidak sampai ke aplikasi.
        res.put("xiaomi", Build.MANUFACTURER.equals("xiaomi", ignoreCase = true))
        return res
    }

    @Command
    fun getAutostart(invoke: Invoke) {
        invoke.resolve(autostartStatus())
    }

    @Command
    fun setAutostart(invoke: Invoke) {
        val args = invoke.parseArgs(AutostartArgs::class.java)
        Autostart.setEnabled(activity, args.enabled)
        invoke.resolve(autostartStatus())
    }

    @Command
    fun openOverlaySettings(invoke: Invoke) {
        openFirst(
            Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:${activity.packageName}")),
        )
        invoke.resolve()
    }

    /** Pengaturan Autostart MIUI; kalau tidak ada, info aplikasi. */
    @Command
    fun openAutostartSettings(invoke: Invoke) {
        openFirst(
            Intent().setClassName("com.miui.securitycenter", "com.miui.permcenter.autostart.AutoStartManagementActivity"),
            Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:${activity.packageName}")),
        )
        invoke.resolve()
    }

    // ===== Pembaruan dari dalam aplikasi (lihat updater.rs) =====

    /**
     * Buka layar pemasangan Android untuk APK pembaruan. Android sendiri juga menolak APK yang
     * ditandatangani keystore lain, jadi hanya APK PrintBridge resmi yang bisa memperbarui aplikasi ini.
     * Kalau izin "Instal aplikasi tidak dikenal" belum diberikan, buka pengaturannya dan reject "permission".
     */
    @Command
    fun installApk(invoke: Invoke) {
        val args = invoke.parseArgs(InstallApkArgs::class.java)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !activity.packageManager.canRequestPackageInstalls()) {
            openFirst(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${activity.packageName}")))
            invoke.reject(
                "Izinkan \"Instal aplikasi tidak dikenal\" untuk PrintBridge di layar yang terbuka, lalu tekan Perbarui lagi.",
                "permission"
            )
            return
        }
        try {
            val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", File(args.path))
            val intent = Intent(Intent.ACTION_VIEW)
                .setDataAndType(uri, "application/vnd.android.package-archive")
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
            activity.startActivity(intent)
            invoke.resolve()
        } catch (e: Exception) {
            Log.e(tag, "Gagal membuka pemasang APK", e)
            invoke.reject("Gagal membuka layar pemasangan: ${e.message}", "install")
        }
    }

    private fun openFirst(vararg intents: Intent) {
        for (intent in intents) {
            try {
                activity.startActivity(intent)
                return
            } catch (_: Exception) {
            }
        }
    }

    /**
     * Pengaturan aplikasi lama: tabel `settings` di `settings.db` dan SharedPreferences `printbridge_prefs`.
     * Hanya dibaca (database dibuka read-only), tidak diubah atau dihapus.
     */
    @Command
    fun legacySettings(invoke: Invoke) {
        worker.execute {
            val res = JSObject()
            val settings = JSObject()
            var found = false
            try {
                val dbFile = activity.getDatabasePath("settings.db")
                if (dbFile.exists()) {
                    SQLiteDatabase.openDatabase(dbFile.path, null, SQLiteDatabase.OPEN_READONLY).use { db ->
                        db.rawQuery("SELECT setting_key, setting_value FROM settings", null).use { c ->
                            while (c.moveToNext()) {
                                val key = c.getString(0) ?: continue
                                settings.put(key, c.getString(1) ?: "")
                                found = true
                            }
                        }
                    }
                }
            } catch (e: Exception) {
                Log.w(tag, "Gagal membaca settings.db lama", e)
            }

            val prefs = activity.getSharedPreferences("printbridge_prefs", Context.MODE_PRIVATE)
            val address = prefs.getString("printer_address", null)
            if (address != null) found = true
            res.put("found", found)
            res.put("settings", settings)
            res.put("printerAddress", address ?: "")
            res.put("printerName", prefs.getString("printer_name", null) ?: "")
            res.put("paperWidth", prefs.getString("paper_width", null) ?: "58")
            invoke.resolve(res)
        }
    }

    /** Pakai koneksi yang masih terbuka kalau alamatnya sama; kalau tidak, sambung baru. */
    @SuppressLint("MissingPermission")
    private fun connect(address: String): OutputStream {
        val current = out
        if (current != null && connectedAddress.equals(address, ignoreCase = true) && socket?.isConnected == true) {
            return current
        }
        close()

        val bt = adapter() ?: throw IOException("Perangkat ini tidak punya Bluetooth")
        if (!bt.isEnabled) throw IOException("Bluetooth mati")
        val device = bt.getRemoteDevice(address.uppercase())
        bt.cancelDiscovery()

        val s = openSocket(device)
        socket = s
        out = s.outputStream
        connectedAddress = address
        return s.outputStream
    }

    /**
     * Sambung RFCOMM dengan beberapa cara, karena printer thermal murah tidak seragam:
     * 1. SPP aman (standar), 2. SPP tanpa enkripsi, 3. kanal 1 langsung (lewati pencarian layanan SDP).
     * Semua langkah terjadi sebelum ada data terkirim, jadi aman dicoba berurutan.
     */
    @SuppressLint("MissingPermission")
    private fun openSocket(device: BluetoothDevice): BluetoothSocket {
        val attempts = listOf<() -> BluetoothSocket>(
            { device.createRfcommSocketToServiceRecord(sppUuid) },
            { device.createInsecureRfcommSocketToServiceRecord(sppUuid) },
            {
                device.javaClass.getMethod("createRfcommSocket", Int::class.javaPrimitiveType)
                    .invoke(device, 1) as BluetoothSocket
            },
        )
        var last: Exception? = null
        for ((i, create) in attempts.withIndex()) {
            var s: BluetoothSocket? = null
            try {
                s = create()
                s.connect()
                if (i > 0) Log.i(tag, "Tersambung ke ${device.address} dengan cara cadangan #$i")
                return s
            } catch (e: Exception) {
                last = e
                try { s?.close() } catch (_: IOException) {}
            }
        }
        throw last ?: IOException("Printer tidak bisa dihubungi")
    }

    private fun connectMessage(e: Exception): String = when (e) {
        is SecurityException -> "Izin Bluetooth belum diberikan"
        is IllegalArgumentException -> "Alamat Bluetooth tidak valid"
        else -> e.message?.takeIf { it.isNotBlank() && !it.startsWith("read failed") }
            ?: "Printer Bluetooth tidak bisa dihubungi (mati atau di luar jangkauan)"
    }

    private fun close() {
        try { out?.close() } catch (_: IOException) {}
        try { socket?.close() } catch (_: IOException) {}
        out = null
        socket = null
        connectedAddress = null
    }
}
