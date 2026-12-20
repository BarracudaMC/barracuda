package barracuda

import com.sun.jna.Library
import com.sun.jna.Native
import org.slf4j.LoggerFactory

interface BarracudaLib : Library {
    fun bc_engine_start(configPath: Pointer): Int
    fun bc_engine_stop(): Unit
    fun bc_engine_dispatch_command(cmd: Pointer): Unit
}

class NativeBridge {
    private val logger = LoggerFactory.getLogger(NativeBridge::class.java)
    private var lib: BarracudaLib? = null
    private var running = false

    fun loadNativeLibrary() {
        logger.info("Loading Barracuda native library...")
        lib = Native.load("barracuda_engine", BarracudaLib::class.java) as BarracudaLib
        logger.info("Native library loaded")
    }

    fun startEngine(configPath: String): Int {
        val configPtr = Native.toPointer(configPath)
        val result = lib?.bc_engine_start(configPtr) ?: -1
        running = result == 0
        logger.info("Engine start result: $result (running=$running)")
        return result
    }

    fun stopEngine() {
        lib?.bc_engine_stop()
        running = false
        logger.info("Engine stopped")
    }

    fun dispatchCommand(cmd: String) {
        lib?.bc_engine_dispatch_command(Native.toPointer(cmd))
    }

    fun isRunning(): Boolean {
        return running
    }
}

class Watchdog {
    private val logger = LoggerFactory.getLogger(Watchdog::class.java)
    private var running = false

    fun start(bridge: NativeBridge) {
        running = true
        val thread = Thread {
            while (running) {
                if (!bridge.isRunning()) {
                    logger.warn("Engine not running, attempting restart...")
                    // Restart logic could go here
                }
                Thread.sleep(5000)
            }
        }
        thread.isDaemon = true
        thread.start()
        logger.info("Watchdog started")
    }

    fun stop() {
        running = false
        logger.info("Watchdog stopped")
    }
}
