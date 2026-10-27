# Panduan Build & Release - PrintBridge Desktop

Dokumen ini berisi panduan kompilasi, pembuatan paket rilis, dan pendistribusian aplikasi **PrintBridge Desktop** untuk lingkungan Windows.

---

## 🛠️ Persyaratan Lingkungan (Prerequisites)

Sebelum melakukan build, pastikan perangkat pengembang telah terinstall:
- **Java Development Kit (JDK)**: OpenJDK 15+ atau JDK 21 LTS (harus menyertakan `jpackage`)
- **Apache Maven**: Versi 3.8+ (atau tombol Maven di IntelliJ jika `mvn` tidak ada di PATH)
- **Sistem Operasi Target**: Windows 10 / Windows 11 (64-bit)
- *(Opsional, hanya untuk installer setup)* **WiX Toolset 3.x**

---

## 🖱️ Release 1 Klik

Klik dua kali **[`docs/build.bat`](build.bat)**. Skrip ini otomatis:
1. mencari Maven (PATH → `MAVEN_HOME` → bawaan IntelliJ) lalu menjalankan `mvn clean package`,
2. menyiapkan folder staging berisi JAR saja,
3. menjalankan `jpackage` dan membuka folder hasil **`dist/PrintBridge/`**.

Sebelum rilis baru, ubah `APP_VERSION` di bagian atas `build.bat` agar sama dengan versi di `application.json` dan `pom.xml`.

Jika ingin menjalankan langkah manual, lihat bagian di bawah.

---

## ⚡ Quick Release (Manual)

Cara manual dalam 2 langkah:

1. **Build JAR** (di root project):
   ```cmd
   mvn clean package
   ```
2. **Buat paket `.exe` portable** (Git Bash, di root project):
   ```bash
   rm -rf dist && mkdir -p /tmp/pbstage dist && cp target/printbridge-1.0-SNAPSHOT.jar /tmp/pbstage/ && jpackage --type app-image --name PrintBridge --app-version 1.0.0 --input /tmp/pbstage --main-jar printbridge-1.0-SNAPSHOT.jar --main-class devyana.kekita.printbridge.Main --icon src/main/resources/icons/icon.ico --dest dist --add-modules java.base,java.desktop,java.instrument,java.management,java.naming,java.security.jgss,java.sql,java.logging,java.xml,jdk.unsupported,jdk.crypto.ec --jlink-options "--strip-debug --no-header-files --no-man-pages --compress=0"
   ```

Hasil: folder **`dist/PrintBridge/`** (± 60 MB) berisi `PrintBridge.exe` + Java bawaan. Komputer tujuan **tidak perlu install Java**.

> Naikkan angka `--app-version` dan versi di `application.json` / `pom.xml` setiap rilis baru.

---

## 📦 1. Kompilasi Source Code

```cmd
mvn clean compile
```

---

## 🔨 2. Pembuatan Executable JAR (Fat / Shade JAR)

Menggabungkan seluruh dependensi (Javalin, Jackson, FlatLaf, MigLayout, jSerialComm) ke dalam 1 file `.jar`:

```cmd
mvn clean package
```

Hasil build di `target/`:
```text
target/printbridge-1.0-SNAPSHOT.jar
```

---

## 🚀 3. Pembuatan Paket `.exe` Standalone (Tanpa Java)

Memakai **`jpackage`** bawaan JDK dengan tipe `app-image`. Tipe ini **tidak membutuhkan WiX** dan menghasilkan folder yang siap pakai.

### 🔹 Git Bash
Gunakan perintah pada bagian **Quick Release** di atas.

### 🔹 PowerShell
```powershell
Remove-Item -Recurse -Force dist, $env:TEMP\pbstage -ErrorAction SilentlyContinue
New-Item -ItemType Directory dist, $env:TEMP\pbstage | Out-Null
Copy-Item target\printbridge-1.0-SNAPSHOT.jar $env:TEMP\pbstage\

jpackage `
  --type app-image `
  --name PrintBridge `
  --app-version 1.0.0 `
  --input $env:TEMP\pbstage `
  --main-jar printbridge-1.0-SNAPSHOT.jar `
  --main-class devyana.kekita.printbridge.Main `
  --icon src\main\resources\icons\icon.ico `
  --dest dist `
  --add-modules java.base,java.desktop,java.instrument,java.management,java.naming,java.security.jgss,java.sql,java.logging,java.xml,jdk.unsupported,jdk.crypto.ec `
  --jlink-options "--strip-debug --no-header-files --no-man-pages --compress=0"
```

### Catatan Penting
- **Folder `--input` harus hanya berisi JAR** (di-stage ke folder sementara). Jangan memakai `target/` langsung, karena seluruh isinya (classes, dll.) ikut terbawa.
- **`--add-modules`** membatasi runtime ke modul yang dibutuhkan saja. Tanpa ini ukuran menjadi ± 157 MB (JDK Liberica Full membawa JavaFX).
- Jika dependensi berubah, cek ulang modul yang dibutuhkan:
  ```bash
  jdeps --multi-release 15 --ignore-missing-deps --print-module-deps target/printbridge-1.0-SNAPSHOT.jar
  ```
  Lalu tambahkan hasilnya ke `--add-modules` (modul `java.logging`, `java.xml`, `jdk.unsupported`, `jdk.crypto.ec` tetap dipertahankan untuk Jetty/logging/HTTPS).

### Cara Distribusi
1. Zip folder `dist/PrintBridge`.
2. Di komputer tujuan, ekstrak ke lokasi yang **bisa ditulis**, misalnya `C:\PrintBridge` atau Desktop.
3. Jalankan `PrintBridge.exe`.

> ⚠️ **Jangan taruh di `C:\Program Files`.** `application.json` disimpan di folder aplikasi, sehingga pengaturan tidak akan tersimpan jika folder tidak bisa ditulis.

---

## 💿 4. (Opsional) Installer Setup `.exe`

Untuk installer dengan shortcut Start Menu / Desktop, instal **WiX Toolset 3.x** terlebih dahulu, lalu ganti `--type app-image` dengan `--type exe` dan tambahkan `--win-shortcut --win-menu --win-per-user-install`:

```bash
jpackage --type exe --name PrintBridge --app-version 1.0.0 --input /tmp/pbstage --main-jar printbridge-1.0-SNAPSHOT.jar --main-class devyana.kekita.printbridge.Main --icon src/main/resources/icons/icon.ico --dest dist --win-shortcut --win-menu --win-per-user-install --add-modules java.base,java.desktop,java.instrument,java.management,java.naming,java.security.jgss,java.sql,java.logging,java.xml,jdk.unsupported,jdk.crypto.ec
```

Hasil: `dist/PrintBridge-1.0.0.exe`. Opsi `--win-per-user-install` memasang ke folder user sehingga config tetap bisa ditulis.

---

## 📋 Checklist Rilis Publikasi

Sebelum mendistribusikan ke pengguna akhir:
1. [ ] Versi pada `application.json`, `pom.xml`, dan `--app-version` sudah sesuai.
2. [ ] `mvn clean package` sukses, JAR di `target/` adalah build terbaru.
3. [ ] Font `RedditSans-Regular.ttf` ada di `resources/fonts/`.
4. [ ] Ikon `icon.ico`, `icon.png`, dan `tray_icon.png` ada di `resources/icons/`.
5. [ ] Jalankan `dist/PrintBridge/PrintBridge.exe`, lalu pastikan `GET http://127.0.0.1:8080/status` merespons.
6. [ ] Test Print (58mm dan 80mm) ke printer thermal fisik dari versi `.exe`.
7. [ ] Indikator System Tray berfungsi saat jendela ditutup.
