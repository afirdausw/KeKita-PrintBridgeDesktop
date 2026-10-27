package devyana.kekita.printbridge.model;

public class ApiConfig {

    private int port;
    private int instancePort = 47821;

    public ApiConfig() {
    }

    public int getPort() {
        return port;
    }

    public void setPort(int port) {
        this.port = port;
    }

    public int getInstancePort() {
        return instancePort;
    }

    public void setInstancePort(int instancePort) {
        this.instancePort = instancePort;
    }

}
