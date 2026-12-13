package io.github.mufuyumoku.onsa.phone

import android.app.Activity
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import android.util.TypedValue
import android.view.Gravity
import android.view.ViewGroup
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.NotFoundException
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

/**
 * Reads the laptop's pairing QR code with the camera (decision 2026-12-12):
 * CameraX for the picture, ZXing for the code, nothing from Google. The
 * first QR code read ends it, with the code's text as [EXTRA_TEXT]; the
 * pairing itself is the Rust side's. Back or the button cancels.
 */
class ScanActivity : AppCompatActivity() {
  companion object {
    const val EXTRA_TEXT = "text"
  }

  private lateinit var analysis: ExecutorService
  private val reader = QRCodeReader()
  private val hints = mapOf(
    DecodeHintType.POSSIBLE_FORMATS to listOf(BarcodeFormat.QR_CODE),
    DecodeHintType.TRY_HARDER to true,
    // A theme may draw the code light on dark.
    DecodeHintType.ALSO_INVERTED to true,
  )
  @Volatile
  private var done = false

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    analysis = Executors.newSingleThreadExecutor()
    val preview = PreviewView(this)
    val hint = TextView(this).apply {
      text = getString(R.string.scan_hint)
      setTextColor(Color.WHITE)
      setTextSize(TypedValue.COMPLEX_UNIT_SP, 18f)
      gravity = Gravity.CENTER
      setShadowLayer(6f, 0f, 0f, Color.BLACK)
    }
    val cancel = Button(this).apply {
      text = getString(R.string.scan_cancel)
      minHeight = (48 * resources.displayMetrics.density).toInt()
      setOnClickListener { finishWith(null) }
    }
    val bottom = LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
      gravity = Gravity.CENTER_HORIZONTAL
      val pad = (24 * resources.displayMetrics.density).toInt()
      setPadding(pad, pad, pad, pad * 2)
      addView(hint)
      addView(cancel)
    }
    setContentView(FrameLayout(this).apply {
      addView(preview, ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
      addView(
        bottom,
        FrameLayout.LayoutParams(
          ViewGroup.LayoutParams.MATCH_PARENT,
          ViewGroup.LayoutParams.WRAP_CONTENT,
          Gravity.BOTTOM
        )
      )
    })
    val providing = ProcessCameraProvider.getInstance(this)
    providing.addListener({
      try {
        val provider = providing.get()
        val shown = Preview.Builder().build().also { it.surfaceProvider = preview.surfaceProvider }
        val reading = ImageAnalysis.Builder()
          .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
          .build()
          .also { it.setAnalyzer(analysis, ::read) }
        provider.unbindAll()
        provider.bindToLifecycle(this, CameraSelector.DEFAULT_BACK_CAMERA, shown, reading)
      } catch (_: Exception) {
        // No camera to use: the window says the scan did not happen.
        finishWith(null)
      }
    }, mainExecutor)
  }

  /** One camera frame: the brightness plane is all a QR code needs. */
  private fun read(image: ImageProxy) {
    image.use {
      if (done) return
      val plane = it.planes[0]
      val buffer = plane.buffer
      val bytes = ByteArray(buffer.remaining())
      buffer.get(bytes)
      val source = PlanarYUVLuminanceSource(
        bytes, plane.rowStride, it.height, 0, 0, it.width, it.height, false
      )
      try {
        val result = reader.decode(BinaryBitmap(HybridBinarizer(source)), hints)
        runOnUiThread { finishWith(result.text) }
      } catch (_: NotFoundException) {
      } catch (_: ReaderException) {
      } finally {
        reader.reset()
      }
    }
  }

  private fun finishWith(text: String?) {
    if (done) return
    done = true
    if (text == null) {
      setResult(Activity.RESULT_CANCELED)
    } else {
      setResult(Activity.RESULT_OK, Intent().putExtra(EXTRA_TEXT, text))
    }
    finish()
  }

  override fun onDestroy() {
    super.onDestroy()
    analysis.shutdown()
  }
}
