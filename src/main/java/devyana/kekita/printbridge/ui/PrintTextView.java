package devyana.kekita.printbridge.ui;

import com.formdev.flatlaf.FlatClientProperties;
import devyana.kekita.printbridge.api.PrintRequest;
import devyana.kekita.printbridge.config.AppConfig;
import devyana.kekita.printbridge.model.PrinterConfig;
import devyana.kekita.printbridge.service.PrinterService;
import devyana.kekita.printbridge.ui.components.CardPanel;
import devyana.kekita.printbridge.util.Log;

import javax.swing.*;
import javax.swing.border.EmptyBorder;
import java.awt.*;
import java.util.concurrent.CompletableFuture;

public class PrintTextView extends JPanel {

    private static final int MAX_PRINTER_NAME_LENGTH = 24;

    private final PrinterService printerService;
    private final JTextArea textArea = new JTextArea();
    private final JLabel settingsLabel = new JLabel();
    private final JButton btnClear = new JButton("Clear");
    private final JButton btnPrint = new JButton("Cetak");

    public PrintTextView(PrinterService printerService) {
        this.printerService = printerService;

        setLayout(new BorderLayout(0, 16));
        setBorder(new EmptyBorder(14, 28, 14, 28));
        setOpaque(false);

        add(createHeaderPanel(), BorderLayout.NORTH);
        add(createBodyPanel(), BorderLayout.CENTER);

        refreshData();
    }

    private JPanel createHeaderPanel() {
        JPanel header = new JPanel();
        header.setLayout(new BoxLayout(header, BoxLayout.Y_AXIS));
        header.setOpaque(false);

        JLabel title = new JLabel("Cetak Teks");
        title.setFont(title.getFont().deriveFont(Font.BOLD, 22f));
        title.setAlignmentX(Component.LEFT_ALIGNMENT);

        JLabel subtitle = new JLabel("Tulis teks bebas lalu cetak langsung dengan pengaturan printer yang tersimpan");
        subtitle.setFont(subtitle.getFont().deriveFont(13f));
        subtitle.setForeground(UIManager.getColor("Label.disabledForeground"));
        subtitle.setAlignmentX(Component.LEFT_ALIGNMENT);

        JPanel dividerLine = new JPanel();
        dividerLine.setOpaque(true);
        dividerLine.setBackground(UIManager.getColor("Component.borderColor"));
        dividerLine.setMaximumSize(new Dimension(Integer.MAX_VALUE, 1));
        dividerLine.setPreferredSize(new Dimension(0, 1));
        dividerLine.setAlignmentX(Component.LEFT_ALIGNMENT);

        header.add(title);
        header.add(Box.createRigidArea(new Dimension(0, 4)));
        header.add(subtitle);
        header.add(Box.createRigidArea(new Dimension(0, 12)));
        header.add(dividerLine);
        return header;
    }

    private JPanel createBodyPanel() {
        CardPanel card = new CardPanel("Isi Teks");

        textArea.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 13));
        textArea.setLineWrap(false);
        textArea.setMargin(new Insets(8, 10, 8, 10));

        JScrollPane scrollPane = new JScrollPane(textArea);
        scrollPane.putClientProperty(FlatClientProperties.STYLE, "arc: 10;");

        settingsLabel.setFont(settingsLabel.getFont().deriveFont(11f));
        settingsLabel.setForeground(UIManager.getColor("Label.disabledForeground"));

        btnClear.setFont(btnClear.getFont().deriveFont(Font.PLAIN, 13f));
        btnClear.putClientProperty(FlatClientProperties.STYLE, "arc: 10;");
        btnClear.addActionListener(e -> {
            textArea.setText("");
            textArea.requestFocusInWindow();
        });

        btnPrint.setFont(btnPrint.getFont().deriveFont(Font.BOLD, 13f));
        btnPrint.putClientProperty(FlatClientProperties.STYLE, ""
                + "background: #0067C0;"
                + "foreground: #FFFFFF;"
                + "arc: 10;"
        );
        btnPrint.addActionListener(e -> doPrint());

        JPanel buttons = new JPanel(new FlowLayout(FlowLayout.RIGHT, 0, 0));
        buttons.setOpaque(false);
        buttons.add(btnClear);
        buttons.add(Box.createRigidArea(new Dimension(12, 0)));
        buttons.add(btnPrint);

        JPanel footer = new JPanel(new BorderLayout(12, 0));
        footer.setOpaque(false);
        footer.setBorder(new EmptyBorder(8, 0, 0, 0));
        footer.add(settingsLabel, BorderLayout.CENTER);
        footer.add(buttons, BorderLayout.EAST);

        card.add(scrollPane, BorderLayout.CENTER);
        card.add(footer, BorderLayout.SOUTH);
        return card;
    }

    /** Memperbarui ringkasan pengaturan cetak yang sedang aktif. */
    public void refreshData() {
        SwingUtilities.invokeLater(() -> {
            PrinterConfig cfg = AppConfig.get().getPrinter();
            String printer = cfg.getDefaultPrinter();
            if (printer == null || printer.trim().isEmpty()) {
                printer = "Belum dipilih";
            }
            String summary = "Printer: " + truncate(printer, MAX_PRINTER_NAME_LENGTH)
                    + "  |  Kertas: " + cfg.getPaperSize() + " mm"
                    + "  |  Logo: " + (cfg.isEnableLogo() ? "Ya" : "Tidak")
                    + "  |  Auto Cut: " + (cfg.isAutoCut() ? "Ya" : "Tidak")
                    + "  |  Laci: " + (cfg.isEnableCashDrawer() ? "Ya" : "Tidak");
            settingsLabel.setText(summary);
            // Nama printer lengkap tetap bisa dilihat lewat tooltip.
            settingsLabel.setToolTipText("Printer: " + printer);
        });
    }

    private static String truncate(String value, int maxLength) {
        if (value.length() <= maxLength) {
            return value;
        }
        return value.substring(0, maxLength - 1).trim() + "\u2026";
    }

    private void doPrint() {
        String text = textArea.getText();
        if (text == null || text.trim().isEmpty()) {
            JOptionPane.showMessageDialog(this, "Teks masih kosong.", "Cetak", JOptionPane.WARNING_MESSAGE);
            return;
        }

        String printer = AppConfig.get().getPrinter().getDefaultPrinter();
        if (printer == null || printer.trim().isEmpty()) {
            JOptionPane.showMessageDialog(this,
                    "Belum ada printer default. Pilih printer di menu Printer lalu simpan konfigurasi.",
                    "Cetak", JOptionPane.WARNING_MESSAGE);
            return;
        }

        PrintRequest request = new PrintRequest();
        request.setPrinter(printer);
        request.setText(text);

        btnPrint.setEnabled(false);
        CompletableFuture.runAsync(() -> {
            try {
                printerService.printRaw(request);
                SwingUtilities.invokeLater(() -> JOptionPane.showMessageDialog(this,
                        "Teks berhasil dikirim ke " + printer,
                        "Sukses", JOptionPane.INFORMATION_MESSAGE));
            } catch (Exception ex) {
                Log.error("Cetak teks gagal", ex);
                SwingUtilities.invokeLater(() -> JOptionPane.showMessageDialog(this,
                        "Gagal mencetak: " + ex.getMessage(),
                        "Error", JOptionPane.ERROR_MESSAGE));
            } finally {
                SwingUtilities.invokeLater(() -> btnPrint.setEnabled(true));
            }
        });
    }
}
