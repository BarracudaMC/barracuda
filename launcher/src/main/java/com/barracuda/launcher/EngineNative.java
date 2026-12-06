package com.barracuda.launcher;

import com.sun.jna.Library;
import com.sun.jna.Native;

import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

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

    /** Resource path inside server.jar where the fat jar bundles the engine. */
    private static final String RESOURCE_PATH =
            "/com/sun/jna/linux-x86-64/libbarracuda_engine.so";

    private static Engine engine;

    private EngineNative() {
    }

    /** Load the native library (from java.library.path or extracted from the jar). */
    public static synchronized Engine load() {
        if (engine != null) {
            return engine;
        }
        try {
            engine = Native.load("barracuda_engine", Engine.class);
            return engine;
        } catch (UnsatisfiedLinkError direct) {
            // Not on the system library path — extract the bundled copy.
        }
        try {
            File extracted = extractBundled();
            engine = Native.load(extracted.getAbsolutePath(), Engine.class);
            return engine;
        } catch (IOException io) {
            throw new UnsatisfiedLinkError(
                    "native lib not found and could not extract: " + io.getMessage());
        }
    }

    /** Copy the bundled engine .so from the classpath to a temp file. */
    private static File extractBundled() throws IOException {
        try (InputStream in = EngineNative.class.getResourceAsStream(RESOURCE_PATH)) {
            if (in == null) {
                throw new IOException("resource " + RESOURCE_PATH + " not found in jar");
            }
            Path tmp = Files.createTempFile("libbarracuda_engine", ".so");
            tmp.toFile().deleteOnExit();
            Files.copy(in, tmp, StandardCopyOption.REPLACE_EXISTING);
            return tmp.toFile();
        }
    }
}