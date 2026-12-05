package com.barracuda.launcher;

import java.io.BufferedReader;
import java.io.InputStreamReader;

/**
 * Barracuda Launcher - thin Java entry point for hosting compatibility
 * (Pterodactyl). Loads the native engine via JNA, runs it on the main thread
 * (blocking) so native inherits stdin/stdout/stderr, forwards console commands
 * from stdin, and stops cleanly on SIGTERM via a shutdown hook.
 */
public final class Main {

    private static EngineNative.Engine engine;

    private Main() {
    }

    public static void main(String[] args) {
        System.out.println("=== Barracuda Launcher ===");

        String configPath = parseConfigPath(args);
        System.out.println("[launcher] config: " + configPath);

        try {
            engine = EngineNative.load();
        } catch (Throwable t) {
            System.err.println("[launcher] failed to load native engine: " + t.getMessage());
            System.exit(1);
            return;
        }

        // Forward console commands from stdin to the engine without buffering.
        Thread stdin = new Thread(() -> readConsole(), "barracuda-stdin");
        stdin.setDaemon(true);
        stdin.start();

        // Stop the engine on SIGTERM (Pterodactyl Stop button).
        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
            System.out.println("[launcher] SIGTERM -> stopping engine");
            if (engine != null) {
                engine.bc_engine_stop();
            }
        }, "barracuda-shutdown"));

        // Blocking: native tick loop runs here; inherits stdio.
        int code = engine.bc_engine_start(configPath);
        System.out.println("[launcher] engine exited with code " + code);
        System.exit(code);
    }

    private static void readConsole() {
        try (BufferedReader r = new BufferedReader(new InputStreamReader(System.in))) {
            String line;
            while ((line = r.readLine()) != null) {
                if (engine != null) {
                    engine.bc_engine_dispatch_command(line);
                }
            }
        } catch (Exception ignored) {
            // stdin closed (no console) - exit quietly.
        }
    }

    private static String parseConfigPath(String[] args) {
        for (int i = 0; i < args.length; i++) {
            if ("--config".equals(args[i]) && i + 1 < args.length) {
                return args[i + 1];
            }
        }
        return "config.toml";
    }
}