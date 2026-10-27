package devyana.kekita.printbridge;

import devyana.kekita.printbridge.config.AppConfig;
import devyana.kekita.printbridge.util.SingleInstanceGuard;

public class Main {

    public static void main(String[] args) {

        SingleInstanceGuard guard = new SingleInstanceGuard(AppConfig.get().getApi().getInstancePort());
        if (!guard.acquire()) {
            // Instance lain sudah berjalan dan sudah diminta menampilkan jendelanya.
            return;
        }

        Application app = new Application(guard);
        app.start();

    }

}
