package io.github.mufuyumoku.onsa.phone

import android.app.Notification
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.IBinder

/**
 * Keeps Onsa's process running while music plays with the screen off.
 *
 * It does nothing itself: the sound comes from the Rust engine, and the
 * notification is built by [PhonePlugin], which hands it over in
 * [notification] before starting the service.
 */
class PlaybackService : Service() {
  companion object {
    const val NOTIFICATION_ID = 1

    /** The media notification to show while in the foreground. */
    @Volatile
    var notification: Notification? = null
  }

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    val shown = notification
    if (shown == null) {
      stopSelf()
      return START_NOT_STICKY
    }
    startForeground(NOTIFICATION_ID, shown, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
    return START_NOT_STICKY
  }
}
