package devyana.kekita.printbridge.ui;

import devyana.kekita.printbridge.config.AppConfig;

import javax.swing.*;
import javax.swing.border.EmptyBorder;
import javax.swing.text.html.HTMLEditorKit;
import java.awt.*;

public class HelpView extends JPanel {

    public HelpView() {
        setLayout(new BorderLayout(0, 16));
        setBorder(new EmptyBorder(14, 28, 14, 28));
        setOpaque(false);

        add(createHeaderPanel(), BorderLayout.NORTH);
        add(createContentPanel(), BorderLayout.CENTER);
    }

    private JPanel createHeaderPanel() {
        JPanel header = new JPanel();
        header.setLayout(new BoxLayout(header, BoxLayout.Y_AXIS));
        header.setOpaque(false);

        JLabel title = new JLabel("Bantuan");
        title.setFont(title.getFont().deriveFont(Font.BOLD, 22f));
        title.setAlignmentX(Component.LEFT_ALIGNMENT);

        JLabel subtitle = new JLabel("Panduan dan dokumentasi penggunaan PrintBridge");
        subtitle.setFont(subtitle.getFont().deriveFont(13f));
        subtitle.setForeground(UIManager.getColor("Label.disabledForeground"));
        subtitle.setAlignmentX(Component.LEFT_ALIGNMENT);

        JSeparator separator = new JSeparator();
        separator.setMaximumSize(new Dimension(Integer.MAX_VALUE, 1));
        separator.setAlignmentX(Component.LEFT_ALIGNMENT);

        header.add(title);
        header.add(Box.createRigidArea(new Dimension(0, 4)));
        header.add(subtitle);
        header.add(Box.createRigidArea(new Dimension(0, 14)));
        header.add(separator);

        return header;
    }

    private JScrollPane createContentPanel() {
        JEditorPane pane = new JEditorPane();
        pane.setEditorKit(new HTMLEditorKit());
        pane.setEditable(false);
        pane.setOpaque(false);
        // Pakai font komponen (sama dengan halaman lain), bukan ukuran px dari CSS.
        pane.putClientProperty(JEditorPane.HONOR_DISPLAY_PROPERTIES, Boolean.TRUE);
        pane.setFont(UIManager.getFont("Label.font").deriveFont(13f));
        pane.setForeground(UIManager.getColor("Label.foreground"));
        pane.setBorder(new EmptyBorder(0, 0, 0, 12));
        pane.setText(buildHtml());
        pane.setCaretPosition(0);

        JScrollPane scrollPane = new JScrollPane(pane);
        scrollPane.setBorder(BorderFactory.createEmptyBorder());
        scrollPane.setOpaque(false);
        scrollPane.getViewport().setOpaque(false);
        scrollPane.getVerticalScrollBar().setUnitIncrement(16);
        return scrollPane;
    }

    private String buildHtml() {
        int port = AppConfig.get().getApi().getPort();
        String version = AppConfig.get().getApplication().getVersion();
        String base = "http://127.0.0.1:" + port;

        String text = toHex(UIManager.getColor("Label.foreground"), "#222222");
        String muted = toHex(UIManager.getColor("Label.disabledForeground"), "#777777");
        String codeBg = "#E9EBEF";

        StringBuilder h = new StringBuilder();
        h.append("<html><head><style>")
                .append("body{color:").append(text).append(";}")
                .append("h2{font-size:115%;margin:18px 0 6px 0;}")
                .append("p{margin:4px 0;}")
                .append("li{margin:3px 0;}")
                .append("code{font-family:Consolas,monospace;font-size:92%;background:").append(codeBg).append(";}")
                .append("pre{font-family:Consolas,monospace;font-size:92%;background:").append(codeBg)
                .append(";margin:6px 0;padding:8px;}")
                .append("td,th{padding:4px 12px 4px 0;text-align:left;}")
                .append(".muted{color:").append(muted).append(";}")
                .append("</style></head><body>");

        h.append("<h2>1. Mulai Cepat</h2><ol>")
                .append("<li>Buka menu <b>Printer</b>, pilih printer thermal, atur ukuran kertas, lalu klik <b>Simpan Konfigurasi</b>.</li>")
                .append("<li>Buka <b>Dashboard</b> dan pastikan HTTP Server berstatus <b>Running</b>.</li>")
                .append("<li>Klik <b>Test Print</b> untuk memastikan printer mencetak.</li>")
                .append("<li>Kirim perintah cetak dari aplikasi web ke <code>").append(base).append("/print</code>.</li>")
                .append("</ol>");

        h.append("<h2>2. Fungsi Menu</h2><table>")
                .append("<tr><td><b>Dashboard</b></td><td>Ringkasan status server dan printer, tombol Start/Stop Server dan Test Print.</td></tr>")
                .append("<tr><td><b>Printer</b></td><td>Pilih printer default, ukuran kertas, logo struk, laci kasir, auto cut, dan auto start Windows.</td></tr>")
                .append("<tr><td><b>Cetak Teks</b></td><td>Tulis teks bebas lalu cetak langsung memakai pengaturan printer yang tersimpan.</td></tr>")
                .append("<tr><td><b>Server</b></td><td>Ubah port HTTP Server dan jalankan atau hentikan service.</td></tr>")
                .append("<tr><td><b>Logs</b></td><td>Riwayat aktivitas: request API, koneksi printer, hasil cetak, dan error.</td></tr>")
                .append("</table>");

        h.append("<h2>3. Mencetak dari Aplikasi Web</h2>")
                .append("<p>Kirim <code>POST</code> berformat JSON ke <code>").append(base).append("/print</code>:</p>")
                .append("<pre>fetch(\"").append(base).append("/print\", {\n")
                .append("  method: \"POST\",\n")
                .append("  headers: { \"Content-Type\": \"application/json\" },\n")
                .append("  body: JSON.stringify({\n")
                .append("    printer: \"\",          // kosong = printer default\n")
                .append("    text: \"Halo dari web\\nTotal Rp 10.000\"\n")
                .append("  })\n")
                .append("}).then(r =&gt; r.json()).then(console.log);</pre>")
                .append("<table>")
                .append("<tr><th>Field</th><th>Keterangan</th></tr>")
                .append("<tr><td><code>printer</code></td><td>Nama printer persis seperti di <code>/printers</code>. Kosong = printer default di aplikasi.</td></tr>")
                .append("<tr><td><code>text</code></td><td>Teks biasa yang akan dicetak.</td></tr>")
                .append("<tr><td><code>data</code></td><td>Byte ESC/POS dalam Base64, untuk struk dengan format sendiri.</td></tr>")
                .append("</table>")
                .append("<p class='muted'>Logo, laci kasir, dan auto cut diatur di menu Printer dan otomatis ikut pada setiap cetakan.</p>");

        h.append("<h2>4. Daftar Endpoint</h2><table>")
                .append("<tr><th>Method</th><th>URL</th><th>Fungsi</th></tr>")
                .append("<tr><td>GET</td><td><code>/status</code></td><td>Cek service berjalan dan versi aplikasi.</td></tr>")
                .append("<tr><td>GET</td><td><code>/printers</code></td><td>Daftar printer yang terdeteksi.</td></tr>")
                .append("<tr><td>POST</td><td><code>/print</code></td><td>Cetak teks atau data ESC/POS.</td></tr>")
                .append("<tr><td>POST</td><td><code>/test</code></td><td>Cetak struk uji.</td></tr>")
                .append("</table>")
                .append("<p class='muted'>Semua respons berformat <code>{\"success\": true/false, \"message\": \"...\"}</code>.</p>");

        h.append("<h2>5. Jika Bermasalah</h2><ul>")
                .append("<li><b>Tidak ada yang tercetak:</b> pastikan printer default sudah dipilih dan disimpan di menu Printer, lalu coba Test Print dan lihat menu Logs.</li>")
                .append("<li><b>Printer tidak muncul:</b> klik <b>Refresh Printer</b>. Untuk Bluetooth, pasangkan dulu di Windows sampai muncul port COM.</li>")
                .append("<li><b>Server gagal Start:</b> port ").append(port).append(" mungkin dipakai aplikasi lain. Ganti port di menu Server.</li>")
                .append("<li><b>Web tidak bisa memanggil API:</b> pastikan alamat memakai <code>127.0.0.1</code> atau <code>localhost</code> dan server berstatus Running.</li>")
                .append("<li><b>Teks terpotong atau turun baris:</b> kertas 58 mm memuat sekitar 32 karakter per baris, 80 mm sekitar 48.</li>")
                .append("</ul>");

        h.append("<h2>6. Tombol Penutup Jendela</h2><ul>")
                .append("<li><b>Tombol X dan Minimize:</b> jendela disembunyikan ke System Tray, server tetap berjalan.</li>")
                .append("<li><b>Keluar:</b> menutup aplikasi dan menghentikan HTTP Server (ada konfirmasi).</li>")
                .append("<li>Membuka PrintBridge lagi dari shortcut hanya menampilkan jendela yang sudah ada, tidak membuat proses baru.</li>")
                .append("</ul>");

        h.append("<h2>7. Tentang</h2><table>")
                .append("<tr><td>Versi</td><td><b>").append(version).append("</b></td></tr>")
                .append("<tr><td>Alamat API</td><td><code>").append(base).append("</code></td></tr>")
                .append("<tr><td>Konfigurasi</td><td><code>application.json</code> di folder aplikasi</td></tr>")
                .append("</table><p></p>");

        h.append("</body></html>");
        return h.toString();
    }

    private String toHex(Color color, String fallback) {
        if (color == null) {
            return fallback;
        }
        return String.format("#%02X%02X%02X", color.getRed(), color.getGreen(), color.getBlue());
    }
}
