// Runs before the app, in ES5 only, so that a webview too old for the
// interface shows a message instead of an empty page (SPEC §15 A1).
//
// The interface needs Chrome/WebView 111: `color-mix()` and Vite's build
// target (chrome111). Android 10 images still ship WebView 74. WebView2 and
// WebKitGTK are never this old; WebKitGTK has no "Chrome/" at all.
//
// The words live here rather than in the dictionary because the dictionary
// is part of the bundle that cannot run on such a webview.
(function () {
	var MINIMUM = 111;
	var found = /Chrome\/(\d+)/.exec(navigator.userAgent);
	if (!found || Number(found[1]) >= MINIMUM) return;
	var version = found[1];
	var indonesian = /^id\b/i.test(navigator.language || '');
	var title = indonesian
		? 'Perbarui Android System WebView di Play Store'
		: 'Update Android System WebView in the Play Store';
	var text = indonesian
		? 'Onsa butuh Android System WebView versi ' +
			MINIMUM +
			' atau lebih baru. Versi di perangkat ini ' +
			version +
			'. Sesudah diperbarui, buka Onsa lagi.'
		: 'Onsa needs Android System WebView ' +
			MINIMUM +
			' or newer. This device has version ' +
			version +
			'. Open Onsa again once it is updated.';

	function show() {
		var body = document.body;
		while (body.firstChild) body.removeChild(body.firstChild);
		body.setAttribute('data-onsa-webview-too-old', version);
		body.style.cssText =
			'margin:0;padding:32px 24px;background:#1e1f1c;color:#e8e4d4;' +
			'font:16px/1.5 sans-serif;min-height:100%;box-sizing:border-box';
		var heading = document.createElement('h1');
		heading.style.cssText = 'font-size:20px;margin:48px 0 12px';
		heading.appendChild(document.createTextNode(title));
		var paragraph = document.createElement('p');
		paragraph.style.cssText = 'margin:0;color:#b8b3a2';
		paragraph.appendChild(document.createTextNode(text));
		body.appendChild(heading);
		body.appendChild(paragraph);
	}

	if (document.readyState === 'loading') {
		document.addEventListener('DOMContentLoaded', show);
	} else {
		show();
	}
})();
