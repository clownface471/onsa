#!/usr/bin/env python3
"""Plays video files muted in WebKitGTK, the webview Onsa uses on Linux.

SPEC M18 asks for download formats that are proven to play in the webview
on both systems. WebKitGTK decodes through GStreamer, so what plays depends
on the GStreamer plugins installed; this reports, per file, whether frames
were decoded and a seek landed. Run under a display (xvfb-run on CI):

    xvfb-run -a python3 scripts/webkit-video-check.py <file>...

Exit code 1 when any file did not play.
"""

import json
import pathlib
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("WebKit2", "4.1")
from gi.repository import GLib, Gtk, WebKit2  # noqa: E402

PAGE = """<!doctype html><body><script>
const files = %s;
async function one(src) {
  const v = document.createElement('video');
  v.muted = true;
  v.src = src;
  document.body.appendChild(v);
  try { await v.play(); } catch (e) { return { error: String(e), code: v.error && v.error.code }; }
  await new Promise((r) => setTimeout(r, 2000));
  const moved = v.currentTime;
  v.currentTime = 6;
  await new Promise((r) => { v.addEventListener('seeked', r, { once: true }); setTimeout(r, 5000); });
  await new Promise((r) => setTimeout(r, 500));
  const out = { moved, w: v.videoWidth, h: v.videoHeight, t: v.currentTime,
                frames: v.getVideoPlaybackQuality().totalVideoFrames,
                painted: v.webkitDecodedFrameCount, error: v.error && v.error.code };
  v.remove();
  return out;
}
(async () => {
  const results = {};
  for (const f of files) results[f] = await one(f);
  document.title = 'DONE' + JSON.stringify(results);
})();
</script></body>"""


def main() -> int:
    files = [pathlib.Path(name).resolve().as_uri() for name in sys.argv[1:]]
    view = WebKit2.WebView()
    settings = view.get_settings()
    settings.set_property("media-playback-requires-user-gesture", False)
    settings.set_property("allow-file-access-from-file-urls", True)
    window = Gtk.Window()
    window.add(view)
    window.show_all()
    outcome = {"code": 1}

    def titled(*_):
        title = view.get_title() or ""
        if not title.startswith("DONE"):
            return
        results = json.loads(title[4:])
        played = True
        for src, result in results.items():
            ok = ((result.get("frames") or 0) > 0 and result.get("moved", 0) > 1
                  and abs(result.get("t", 0) - 6) < 2)
            played &= ok
            print(("OK  " if ok else "FAIL"), pathlib.Path(src).name, json.dumps(result))
        outcome["code"] = 0 if played else 1
        Gtk.main_quit()

    view.connect("notify::title", titled)
    GLib.timeout_add_seconds(60, lambda: (print("FAIL timed out"), Gtk.main_quit()))
    base = pathlib.Path(sys.argv[1]).resolve().parent.as_uri() + "/"
    view.load_html(PAGE % json.dumps(files), base)
    Gtk.main()
    return outcome["code"]


if __name__ == "__main__":
    sys.exit(main())
