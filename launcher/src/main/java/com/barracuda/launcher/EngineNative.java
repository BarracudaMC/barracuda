package com.barracuda.launcher;

import com.sun.jna.Library;
import com.sun.jna.Native;

/**
 * JNA mapping to the native Barracuda engine (libbarracuda_engine).
 * The native functions are blocking; the launcher runs the engine on the main
 * thread so it inherits stdin/stdout/stderr (Pterodactyl-friendly).
 */
public final class EngineNative {

    /** Native C-ABI entry points. */
    public interface Engine extends Library {
        /** Blocking: run the engine tick loop until stop. Returns 0 on clean exit. */
        int bc_engine_start(String configPath);

        /** Signal the engine to stop (sets an atomic flag). */
        void bc_engine_stop();

        /** Dispatch a console command (stop/save/reload/help). */
        void bc_engine_dispatch_command(String cmd);
    }

    private static Engine engine;

    private EngineNative() {
    }

    /** Load the native library (from java.library.path or extracted temp). */
    public static synchronized Engine load() {
        if (engine != null) {
            return engine;
        }
        try {
            engine = Native.load("barracuda_engine", Engine.class);
        } catch (UnsatisfiedLinkError e) {
            try {
                String extracted = Native.extractFromResourcePath("barracuda_engine").getAbsolutePath();
                engine = Native.load(extracted, Engine.class);
            } catch (java.io.IOException io) {
                throw new UnsatisfiedLinkError("native lib not found and could not extract: " + io.getMessage());
            }
        }
        return engine;
    }
}