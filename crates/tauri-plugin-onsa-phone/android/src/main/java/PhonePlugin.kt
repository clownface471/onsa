package io.github.mufuyumoku.onsa.phone

import android.Manifest
import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.drawable.Icon
import android.media.AudioAttributes
import android.media.AudioDeviceInfo
import android.media.AudioFormat
import android.media.AudioMixerAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.media.MediaMetadata
import android.media.session.MediaSession
import android.media.session.PlaybackState
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.os.BatteryManager
import android.os.PowerManager
import android.provider.MediaStore
import android.provider.Settings
import android.view.WindowInsets
import android.webkit.WebView
import androidx.appcompat.app.AppCompatActivity
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

/** What the Rust side reports as playing (`NowPlaying` in lib.rs). */
@InvokeArg
class BitPerfectArgs {
  var rate: Int = 0
}

/** Folders, besides Music/ and Download/, whose videos the listener wants. */
@InvokeArg
class MusicFilesArgs {
  var videoFolders: List<String> = emptyList()
}

/** The video on the whole screen, or back. */
@InvokeArg
class FullscreenArgs {
  var on: Boolean = false
}

/** One frame of a video, for its thumbnail. */
@InvokeArg
class FrameArgs {
  var video: String = ""
  var atMs: Long = 0
  var target: String = ""
}

@InvokeArg
class NowPlaying {
  var title: String = ""
  var artist: String? = null
  var album: String? = null
  var cover: String? = null
  var durationMs: Long? = null
  var positionMs: Long = 0
  var state: String = "stopped"
  var line: String? = null
}

/**
 * The phone's side of playback (SPEC §15 A3): a media session for the lock
 * screen, headsets and the notification; a foreground service so the
 * music outlives the screen; audio focus, so a call pauses and resumes; and
 * the "becoming noisy" signal, so unplugged headphones pause.
 *
 * Every press becomes an action the Rust side collects with `nextAction`,
 * one at a time. The engine is Rust's, so nothing here touches the sound.
 */
@TauriPlugin(
  permissions = [
    // Reading the phone's own Music folder (SPEC §15 A5): one permission
    // from Android 13 on, the older, wider one before it.
    // Music videos come with it (decision 2026-12-12).
    Permission(
      strings = [Manifest.permission.READ_MEDIA_AUDIO, Manifest.permission.READ_MEDIA_VIDEO],
      alias = "musicNew"
    ),
    Permission(strings = [Manifest.permission.READ_EXTERNAL_STORAGE], alias = "musicOld"),
    // Scanning the laptop's pairing QR code (decision 2026-12-12).
    Permission(strings = [Manifest.permission.CAMERA], alias = "camera"),
  ]
)
class PhonePlugin(private val activity: Activity) : Plugin(activity) {
  companion object {
    private const val CHANNEL = "onsa.playback"
    private const val ACTION_PREFIX = "io.github.mufuyumoku.onsa.phone."
    /** Presses kept while the Rust side is busy; older ones are dropped. */
    private const val MOST_KEPT = 32
  }

  private val context: Context = activity.applicationContext
  private val audio = context.getSystemService(AudioManager::class.java)
  private val notifications = context.getSystemService(NotificationManager::class.java)

  private val lock = Any()
  private val actions = ArrayDeque<JSObject>()
  private var waiting: Invoke? = null

  private var session: MediaSession? = null
  private var focus: AudioFocusRequest? = null
  private var playing = false
  private var resumeOnGain = false
  private var serviceRunning = false
  private var coverPath: String? = null
  private var coverImage: Bitmap? = null

  @Volatile
  private var insetTop = 0f
  @Volatile
  private var insetBottom = 0f

  private val receiver = object : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
      when (val action = intent.action) {
        AudioManager.ACTION_AUDIO_BECOMING_NOISY -> if (playing) send("pause")
        null -> {}
        else -> if (action.startsWith(ACTION_PREFIX)) send(action.removePrefix(ACTION_PREFIX))
      }
    }
  }

  private val focusChange = AudioManager.OnAudioFocusChangeListener { change ->
    when (change) {
      AudioManager.AUDIOFOCUS_LOSS -> {
        resumeOnGain = false
        if (playing) send("pause")
      }
      AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> if (playing) {
        resumeOnGain = true
        send("pause")
      }
      AudioManager.AUDIOFOCUS_GAIN -> if (resumeOnGain) {
        resumeOnGain = false
        send("play")
      }
      // Ducking is left to the system, which lowers the volume by itself.
      else -> {}
    }
  }

  override fun load(webView: WebView) {
    notifications.createNotificationChannel(
      NotificationChannel(CHANNEL, context.getString(R.string.onsa_channel), NotificationManager.IMPORTANCE_LOW)
    )

    session = MediaSession(context, "Onsa").apply {
      setCallback(object : MediaSession.Callback() {
        override fun onPlay() = send("play")
        override fun onPause() = send("pause")
        override fun onSkipToNext() = send("next")
        override fun onSkipToPrevious() = send("previous")
        override fun onStop() = send("stop")
        override fun onSeekTo(pos: Long) = send("seek", pos)
      })
      isActive = true
    }

    val filter = IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY)
    listOf("previous", "toggle", "next").forEach { filter.addAction(ACTION_PREFIX + it) }
    if (Build.VERSION.SDK_INT >= 33) {
      context.registerReceiver(receiver, filter, Context.RECEIVER_NOT_EXPORTED)
    } else {
      context.registerReceiver(receiver, filter)
    }

    // The page is drawn under the status and gesture bars (edge to edge),
    // and the webview does not always say how much they cover.
    val decor = activity.window.decorView
    decor.setOnApplyWindowInsetsListener { view, windowInsets ->
      val density = view.resources.displayMetrics.density
      if (Build.VERSION.SDK_INT >= 30) {
        val bars = windowInsets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
        insetTop = bars.top / density
        insetBottom = bars.bottom / density
      } else {
        @Suppress("DEPRECATION")
        insetTop = windowInsets.systemWindowInsetTop / density
        @Suppress("DEPRECATION")
        insetBottom = windowInsets.systemWindowInsetBottom / density
      }
      view.onApplyWindowInsets(windowInsets)
    }
    decor.requestApplyInsets()
  }

  override fun onDestroy(activity: AppCompatActivity) {
    synchronized(lock) {
      waiting?.reject("closing")
      waiting = null
    }
    try {
      context.unregisterReceiver(receiver)
    } catch (_: IllegalArgumentException) {
    }
    focus?.let { audio.abandonAudioFocusRequest(it) }
    endBitPerfect()
    stopService()
    notifications.cancel(PlaybackService.NOTIFICATION_ID)
    session?.release()
    session = null
  }

  /** How much of the screen the status bar (top) and gesture bar (bottom) cover, in CSS pixels. */
  @Command
  fun insets(invoke: Invoke) {
    invoke.resolve(JSObject().apply {
      put("top", insetTop.toDouble())
      put("bottom", insetBottom.toDouble())
    })
  }

  private val musicNew = Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
  private val musicPermission =
    if (musicNew) Manifest.permission.READ_MEDIA_AUDIO else Manifest.permission.READ_EXTERNAL_STORAGE

  private val videoPermission =
    if (musicNew) Manifest.permission.READ_MEDIA_VIDEO else Manifest.permission.READ_EXTERNAL_STORAGE

  private fun granted(permission: String) =
    context.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

  private fun musicState() = JSObject().apply {
    put("granted", granted(musicPermission))
    put("videos", granted(videoPermission))
    // Every volume (the phone's own storage, an SD card) sits under it.
    put("folder", "/storage")
  }

  /**
   * Every song on the phone, as MediaStore knows it: files it calls music,
   * on every volume. Ringtones, notifications, recordings and voice notes
   * are left out. Nothing without the permission.
   */
  @Command
  fun musicFiles(invoke: Invoke) {
    val folders = listOf("Music/", "Download/") + invoke.parseArgs(MusicFilesArgs::class.java).videoFolders
    val files = JSArray()
    if (context.checkSelfPermission(musicPermission) == PackageManager.PERMISSION_GRANTED) {
      try {
        context.contentResolver.query(
          MediaStore.Audio.Media.getContentUri(MediaStore.VOLUME_EXTERNAL),
          arrayOf(MediaStore.Audio.Media.DATA),
          "${MediaStore.Audio.Media.IS_MUSIC} != 0",
          null,
          null
        )?.use { rows ->
          val path = rows.getColumnIndexOrThrow(MediaStore.Audio.Media.DATA)
          while (rows.moveToNext()) rows.getString(path)?.let { files.put(it) }
        }
      } catch (_: SecurityException) {
      }
    }
    // Music videos (decision 2026-12-12): only in Music/, Download/ and the
    // folders the listener added, so recordings and films stay out.
    if (granted(videoPermission)) {
      eachVideo { path, folder ->
        if (folders.any { folder.startsWith(it, ignoreCase = true) }) files.put(path)
      }
    }
    invoke.resolve(JSObject().apply { put("files", files) })
  }

  /** Every video MediaStore knows: its path and its folder (`Movies/Clips/`). */
  private fun eachVideo(each: (String, String) -> Unit) {
    try {
      context.contentResolver.query(
        MediaStore.Video.Media.getContentUri(MediaStore.VOLUME_EXTERNAL),
        arrayOf(MediaStore.Video.Media.DATA, MediaStore.Video.Media.RELATIVE_PATH),
        null,
        null,
        null
      )?.use { rows ->
        val path = rows.getColumnIndexOrThrow(MediaStore.Video.Media.DATA)
        val folder = rows.getColumnIndexOrThrow(MediaStore.Video.Media.RELATIVE_PATH)
        while (rows.moveToNext()) {
          val file = rows.getString(path) ?: continue
          each(file, rows.getString(folder) ?: "")
        }
      }
    } catch (_: SecurityException) {
    }
  }

  /** The folders with videos in them, for the listener to add one. */
  @Command
  fun videoFolders(invoke: Invoke) {
    val found = sortedSetOf<String>(String.CASE_INSENSITIVE_ORDER)
    if (granted(videoPermission)) eachVideo { _, folder -> if (folder.isNotEmpty()) found.add(folder) }
    invoke.resolve(JSObject().apply { put("folders", JSArray(found.toList())) })
  }

  /**
   * Saves one frame of a video, `atMs` in, as a JPEG at `target`: the
   * thumbnail of a music video on the phone (decision 2026-12-12).
   */
  @Command
  fun videoFrame(invoke: Invoke) {
    val args = invoke.parseArgs(FrameArgs::class.java)
    val retriever = android.media.MediaMetadataRetriever()
    try {
      retriever.setDataSource(args.video)
      val frame = retriever.getFrameAtTime(
        args.atMs * 1000,
        android.media.MediaMetadataRetriever.OPTION_CLOSEST_SYNC
      )
      if (frame == null) {
        invoke.reject("no frame")
        return
      }
      val wide = if (frame.width > 1280) {
        Bitmap.createScaledBitmap(frame, 1280, frame.height * 1280 / frame.width, true)
      } else {
        frame
      }
      java.io.File(args.target).also { it.parentFile?.mkdirs() }.outputStream().use {
        wide.compress(Bitmap.CompressFormat.JPEG, 85, it)
      }
      invoke.resolve()
    } catch (error: Exception) {
      invoke.reject(error.message ?: "no frame")
    } finally {
      retriever.release()
    }
  }

  /** Whether Onsa may read the phone's Music folder, and where that is. */
  /** Whether the phone's battery saver is on (SPEC §3.4). */
  /**
   * The video on the whole screen: turned to landscape, with the status and
   * navigation bars hidden until a swipe brings them back. Off gives the
   * phone its own orientation and bars again.
   */
  @Command
  fun fullscreen(invoke: Invoke) {
    val on = invoke.parseArgs(FullscreenArgs::class.java).on
    activity.runOnUiThread {
      activity.requestedOrientation = if (on) {
        ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
      } else {
        ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
      }
      val bars = androidx.core.view.WindowCompat.getInsetsController(activity.window, activity.window.decorView)
      if (on) {
        bars.systemBarsBehavior = androidx.core.view.WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        bars.hide(androidx.core.view.WindowInsetsCompat.Type.systemBars())
      } else {
        bars.show(androidx.core.view.WindowInsetsCompat.Type.systemBars())
      }
    }
    invoke.resolve()
  }

  @Command
  fun batterySaver(invoke: Invoke) {
    val power = activity.getSystemService(Context.POWER_SERVICE) as PowerManager
    invoke.resolve(JSObject().apply { put("on", power.isPowerSaveMode) })
  }

  /** Whether the phone is charging, when songs of its own get measured (M19). */
  @Command
  fun charging(invoke: Invoke) {
    val battery = activity.getSystemService(Context.BATTERY_SERVICE) as BatteryManager
    invoke.resolve(JSObject().apply { put("on", battery.isCharging) })
  }

  @Command
  fun music(invoke: Invoke) {
    invoke.resolve(musicState())
  }

  /** Asks for the permission to read music, unless it is there already. */
  @Command
  fun askMusic(invoke: Invoke) {
    // Asked again when only the songs were allowed, by a version before videos.
    if (granted(musicPermission) && granted(videoPermission)) {
      invoke.resolve(musicState())
    } else {
      requestPermissionForAlias(if (musicNew) "musicNew" else "musicOld", invoke, "musicAsked")
    }
  }

  @PermissionCallback
  fun musicAsked(invoke: Invoke) {
    invoke.resolve(musicState())
  }

  /**
   * Reads the laptop's pairing QR code with the camera, asking for the
   * camera first. Answers the code's text, or null with `denied` when the
   * camera was refused, or null alone when the listener backed out.
   */
  @Command
  fun scanQr(invoke: Invoke) {
    if (context.checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
      startActivityForResult(invoke, Intent(activity, ScanActivity::class.java), "scanned")
    } else {
      requestPermissionForAlias("camera", invoke, "cameraAsked")
    }
  }

  @PermissionCallback
  fun cameraAsked(invoke: Invoke) {
    if (context.checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
      startActivityForResult(invoke, Intent(activity, ScanActivity::class.java), "scanned")
    } else {
      invoke.resolve(JSObject().apply {
        put("text", null as String?)
        put("denied", true)
      })
    }
  }

  @ActivityCallback
  fun scanned(invoke: Invoke, result: ActivityResult) {
    invoke.resolve(JSObject().apply {
      put("text", result.data?.getStringExtra(ScanActivity.EXTRA_TEXT))
      put("denied", false)
    })
  }

  /** Opens Onsa's page in the system settings, where a refused permission is given. */
  @Command
  fun openAppSettings(invoke: Invoke) {
    val intent = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS)
      .setData(Uri.fromParts("package", context.packageName, null))
      .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    activity.startActivity(intent)
    invoke.resolve()
  }

  private val media = AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).build()
  /** The DAC the bit-perfect mixer was last set for, to clear it again. */
  private var bitPerfectDac: AudioDeviceInfo? = null

  private fun usbOutput(): AudioDeviceInfo? =
    audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS).firstOrNull {
      it.type == AudioDeviceInfo.TYPE_USB_HEADSET || it.type == AudioDeviceInfo.TYPE_USB_DEVICE
    }

  /** Bits per sample of a PCM encoding AAudio can take, 0 for float. */
  private fun bits(encoding: Int): Int? = when (encoding) {
    AudioFormat.ENCODING_PCM_32BIT -> 32
    AudioFormat.ENCODING_PCM_24BIT_PACKED -> 24
    AudioFormat.ENCODING_PCM_FLOAT -> 0
    AudioFormat.ENCODING_PCM_16BIT -> 16
    else -> null
  }

  /**
   * Prepares bit-perfect playback of a stereo track at `rate` (SPEC §15 A6):
   * on Android 14 and later, sets the USB DAC's bit-perfect mixer to that
   * rate and says which device and format the stream must use. Otherwise
   * says why not: `android` (older than 14), `noDac`, `rate` (the DAC has
   * no bit-perfect mixer at that rate) or `mixer` (Android refused it).
   */
  @Command
  fun bitPerfect(invoke: Invoke) {
    val rate = invoke.parseArgs(BitPerfectArgs::class.java).rate
    val answer = JSObject().apply { put("direct", false) }
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      invoke.resolve(answer.apply { put("reason", "android") })
      return
    }
    val dac = usbOutput()
    if (dac == null) {
      endBitPerfect()
      invoke.resolve(answer.apply { put("reason", "noDac") })
      return
    }
    answer.put("deviceId", dac.id)
    answer.put("name", dac.productName.toString())
    // Integer formats first: the widest that AAudio can write.
    val choice = audio.getSupportedMixerAttributes(dac)
      .filter {
        it.mixerBehavior == AudioMixerAttributes.MIXER_BEHAVIOR_BIT_PERFECT &&
          it.format.sampleRate == rate && it.format.channelCount == 2 && bits(it.format.encoding) != null
      }
      .maxByOrNull { bits(it.format.encoding).let { b -> if (b == 0) 25 else b ?: 0 } }
    if (choice == null) {
      endBitPerfect()
      invoke.resolve(answer.apply { put("reason", "rate") })
      return
    }
    if (!audio.setPreferredMixerAttributes(media, dac, choice)) {
      endBitPerfect()
      invoke.resolve(answer.apply { put("reason", "mixer") })
      return
    }
    bitPerfectDac = dac
    invoke.resolve(answer.apply {
      put("direct", true)
      put("bits", bits(choice.format.encoding))
    })
  }

  /** Gives the DAC back to the ordinary mixer, so other sounds are heard again. */
  @Command
  fun endBitPerfect(invoke: Invoke) {
    endBitPerfect()
    invoke.resolve()
  }

  private fun endBitPerfect() {
    val dac = bitPerfectDac ?: return
    bitPerfectDac = null
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      audio.clearPreferredMixerAttributes(media, dac)
    }
  }

  /** The phone's maker and model, for the laptop's list of paired phones. */
  @Command
  fun device(invoke: Invoke) {
    val model = Build.MODEL ?: ""
    val maker = Build.MANUFACTURER ?: ""
    val name = if (model.startsWith(maker, ignoreCase = true)) model else "$maker $model"
    invoke.resolve(JSObject().apply { put("name", name.trim()) })
  }

  /** Hands the Rust side the next press, waiting for one if there is none yet. */
  @Command
  fun nextAction(invoke: Invoke) {
    synchronized(lock) {
      val next = actions.removeFirstOrNull()
      if (next != null) {
        invoke.resolve(next)
      } else {
        waiting?.reject("replaced")
        waiting = invoke
      }
    }
  }

  @Command
  fun update(invoke: Invoke) {
    val now = invoke.parseArgs(NowPlaying::class.java)
    val wasPlaying = playing
    playing = now.state == "playing"
    if (playing && !wasPlaying) takeFocus()
    if (now.state == "stopped") {
      dropFocus()
      stopService()
      notifications.cancel(PlaybackService.NOTIFICATION_ID)
      // Otherwise the lock screen and headsets still think it is playing.
      session?.setPlaybackState(
        PlaybackState.Builder()
          .setActions(PlaybackState.ACTION_PLAY or PlaybackState.ACTION_PLAY_PAUSE)
          .setState(PlaybackState.STATE_STOPPED, now.positionMs, 0f)
          .build()
      )
    }

    val media = session
    if (media != null && now.state != "stopped") {
      media.setMetadata(metadata(now))
      media.setPlaybackState(
        PlaybackState.Builder()
          .setActions(
            PlaybackState.ACTION_PLAY or PlaybackState.ACTION_PAUSE or
              PlaybackState.ACTION_PLAY_PAUSE or PlaybackState.ACTION_SKIP_TO_NEXT or
              PlaybackState.ACTION_SKIP_TO_PREVIOUS or PlaybackState.ACTION_SEEK_TO or
              PlaybackState.ACTION_STOP
          )
          .setState(
            if (playing) PlaybackState.STATE_PLAYING else PlaybackState.STATE_PAUSED,
            now.positionMs,
            if (playing) 1f else 0f
          )
          .build()
      )
      val shown = notification(now, media)
      PlaybackService.notification = shown
      if (playing && !serviceRunning) {
        context.startForegroundService(Intent(context, PlaybackService::class.java))
        serviceRunning = true
      } else if (serviceRunning) {
        // A queue restored paused at start shows nothing until it plays.
        notifications.notify(PlaybackService.NOTIFICATION_ID, shown)
      }
    }
    invoke.resolve()
  }

  private fun metadata(now: NowPlaying): MediaMetadata {
    if (now.cover != coverPath) {
      coverPath = now.cover
      coverImage = now.cover?.let { BitmapFactory.decodeFile(it) }
    }
    val builder = MediaMetadata.Builder()
      .putString(MediaMetadata.METADATA_KEY_TITLE, now.title)
      .putString(MediaMetadata.METADATA_KEY_ARTIST, now.artist)
      .putString(MediaMetadata.METADATA_KEY_ALBUM, now.album)
      .putString(MediaMetadata.METADATA_KEY_DISPLAY_SUBTITLE, now.line ?: now.artist)
    now.durationMs?.let { builder.putLong(MediaMetadata.METADATA_KEY_DURATION, it) }
    coverImage?.let { builder.putBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART, it) }
    return builder.build()
  }

  private fun notification(now: NowPlaying, media: MediaSession): Notification {
    val open = context.packageManager.getLaunchIntentForPackage(context.packageName)?.let {
      it.addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP)
      PendingIntent.getActivity(context, 0, it, PendingIntent.FLAG_IMMUTABLE)
    }
    val builder = Notification.Builder(context, CHANNEL)
      .setSmallIcon(android.R.drawable.ic_media_play)
      .setContentTitle(now.title)
      // The line being sung, where there is one (SPEC §17.4).
      .setContentText(now.line ?: now.artist)
      .setSubText(now.album)
      .setLargeIcon(coverImage)
      .setContentIntent(open)
      .setOngoing(playing)
      .setShowWhen(false)
      .setVisibility(Notification.VISIBILITY_PUBLIC)
      .addAction(button("previous", android.R.drawable.ic_media_previous, R.string.onsa_previous))
      .addAction(
        if (playing) button("toggle", android.R.drawable.ic_media_pause, R.string.onsa_pause)
        else button("toggle", android.R.drawable.ic_media_play, R.string.onsa_play)
      )
      .addAction(button("next", android.R.drawable.ic_media_next, R.string.onsa_next))
      .setStyle(Notification.MediaStyle().setMediaSession(media.sessionToken).setShowActionsInCompactView(0, 1, 2))
    return builder.build()
  }

  private fun button(kind: String, icon: Int, label: Int): Notification.Action {
    val intent = Intent(ACTION_PREFIX + kind).setPackage(context.packageName)
    val pending = PendingIntent.getBroadcast(context, kind.hashCode(), intent, PendingIntent.FLAG_IMMUTABLE)
    return Notification.Action.Builder(Icon.createWithResource(context, icon), context.getString(label), pending).build()
  }

  private fun takeFocus() {
    val request = focus ?: AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
      .setAudioAttributes(
        AudioAttributes.Builder()
          .setUsage(AudioAttributes.USAGE_MEDIA)
          .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
          .build()
      )
      .setOnAudioFocusChangeListener(focusChange)
      .build()
      .also { focus = it }
    audio.requestAudioFocus(request)
  }

  private fun dropFocus() {
    resumeOnGain = false
    focus?.let { audio.abandonAudioFocusRequest(it) }
  }

  private fun stopService() {
    if (!serviceRunning) return
    context.stopService(Intent(context, PlaybackService::class.java))
    serviceRunning = false
  }

  private fun send(kind: String, positionMs: Long? = null) {
    val action = JSObject().apply {
      put("kind", kind)
      if (positionMs != null) put("positionMs", positionMs)
    }
    synchronized(lock) {
      val taker = waiting
      if (taker != null) {
        waiting = null
        taker.resolve(action)
      } else {
        if (actions.size >= MOST_KEPT) actions.removeFirst()
        actions.addLast(action)
      }
    }
  }
}
