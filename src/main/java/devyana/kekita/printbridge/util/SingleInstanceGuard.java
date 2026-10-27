package devyana.kekita.printbridge.util;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.PrintWriter;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;

/**
 * Memastikan hanya satu instance PrintBridge yang berjalan.
 * Instance pertama membuka lock socket di loopback. Instance berikutnya
 * mengirim sinyal "SHOW" ke instance pertama lalu keluar.
 */
public class SingleInstanceGuard {

    private static final String SHOW_COMMAND = "PRINTBRIDGE_SHOW";
    private static final String ACK = "OK";
    private static final int CONNECT_TIMEOUT_MS = 1000;

    private final int lockPort;
    private ServerSocket lockSocket;
    private volatile Runnable activationListener;

    public SingleInstanceGuard(int lockPort) {
        this.lockPort = lockPort;
    }

    /**
     * @return true jika ini instance pertama (lanjutkan startup),
     * false jika instance lain sudah berjalan dan sudah diberi sinyal.
     */
    public boolean acquire() {
        try {
            lockSocket = new ServerSocket();
            lockSocket.bind(new InetSocketAddress(InetAddress.getLoopbackAddress(), lockPort), 5);
            startListening();
            return true;
        } catch (IOException e) {
            closeQuietly();
            // Port terpakai: cek apakah benar PrintBridge lain yang menjawab.
            if (signalExistingInstance()) {
                return false;
            }
            // Port dipakai aplikasi lain, jalankan tanpa guard agar tidak gagal start.
            Log.warn("Lock port " + lockPort + " dipakai proses lain, single-instance dinonaktifkan.");
            return true;
        }
    }

    public void setActivationListener(Runnable listener) {
        this.activationListener = listener;
    }

    private boolean signalExistingInstance() {
        try (Socket socket = new Socket()) {
            socket.connect(new InetSocketAddress(InetAddress.getLoopbackAddress(), lockPort), CONNECT_TIMEOUT_MS);
            socket.setSoTimeout(CONNECT_TIMEOUT_MS);

            PrintWriter out = new PrintWriter(socket.getOutputStream(), true, StandardCharsets.UTF_8);
            out.println(SHOW_COMMAND);

            BufferedReader in = new BufferedReader(new InputStreamReader(socket.getInputStream(), StandardCharsets.UTF_8));
            return ACK.equals(in.readLine());
        } catch (IOException e) {
            return false;
        }
    }

    private void startListening() {
        Thread thread = new Thread(() -> {
            while (lockSocket != null && !lockSocket.isClosed()) {
                try (Socket client = lockSocket.accept()) {
                    client.setSoTimeout(CONNECT_TIMEOUT_MS);
                    BufferedReader in = new BufferedReader(new InputStreamReader(client.getInputStream(), StandardCharsets.UTF_8));
                    if (SHOW_COMMAND.equals(in.readLine())) {
                        PrintWriter out = new PrintWriter(client.getOutputStream(), true, StandardCharsets.UTF_8);
                        out.println(ACK);
                        Runnable listener = activationListener;
                        if (listener != null) {
                            listener.run();
                        }
                    }
                } catch (IOException e) {
                    // koneksi gagal atau socket ditutup, lanjut ke loop berikutnya
                }
            }
        }, "single-instance-listener");
        thread.setDaemon(true);
        thread.start();
    }

    private void closeQuietly() {
        if (lockSocket != null) {
            try {
                lockSocket.close();
            } catch (IOException ignored) {
            }
            lockSocket = null;
        }
    }
}
