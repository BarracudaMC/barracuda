package barracuda

import org.slf4j.LoggerFactory

class Watchdog {
    private val logger = LoggerFactory.getLogger(Watchdog::class.java)
    private var running = false

    fun start() {
        running = true
        logger.info("Watchdog started")
    }

    fun stop() {
        running = false
        logger.info("Watchdog stopped")
    }
}
