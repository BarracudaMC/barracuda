package barracuda

import barracuda.NativeBridge
import barracuda.Watchdog
import org.slf4j.LoggerFactory
import java.io.File

fun main() {
    val logger = LoggerFactory.getLogger("Launcher")
    logger.info("Barracuda Kotlin Launcher starting...")

    val configPath = if (java.lang.System.getProperty("barracuda.config") != null) {
        java.lang.System.getProperty("barracuda.config")
    } else {
        "server.toml"
    }

    val watchdog = Watchdog()
    val bridge = NativeBridge()

    Runtime.getRuntime().addShutdownHook(object : Thread() {
        override fun run() {
            logger.info("Shutdown hook: stopping engine...")
            bridge.stopEngine()
            watchdog.stop()
        }
    })

    try {
        bridge.loadNativeLibrary()
        val result = bridge.startEngine(configPath)
        if (result != 0) {
            logger.error("Engine failed to start with status: $result")
            java.lang.System.exit(1)
        }
        logger.info("Engine started successfully")

        watchdog.start(bridge)

        // Keep main thread alive while engine runs
        while (bridge.isRunning()) {
            Thread.sleep(1000)
        }
    } catch (e: Exception) {
        logger.error("Launcher error: {}", e.message, e)
        java.lang.System.exit(1)
    }
}
