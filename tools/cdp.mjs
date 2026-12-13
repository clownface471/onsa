// Evaluates the JS in each file argument in Onsa's page, printing results.
// Usage: node cdp.mjs <port> <file.js>... ; a "shot:<png>" argument saves a screenshot.
import { readFileSync, writeFileSync } from 'node:fs';
const [port, ...steps] = process.argv.slice(2);
const list = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
const ws = new WebSocket(list.find((p) => p.type === 'page').webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener('open', r));
let id = 0; const pending = new Map();
ws.addEventListener('message', (e) => { const m = JSON.parse(e.data); if (pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); } });
const call = (method, params = {}) => new Promise((r) => { const n = ++id; pending.set(n, r); ws.send(JSON.stringify({ id: n, method, params })); });
for (const step of steps) {
	if (step.startsWith('shot:')) {
		const r = await call('Page.captureScreenshot', { format: 'png' });
		writeFileSync(step.slice(5), Buffer.from(r.result.data, 'base64'));
		console.log('saved', step.slice(5));
		continue;
	}
	const r = await call('Runtime.evaluate', { expression: readFileSync(step, 'utf8'), awaitPromise: true, returnByValue: true });
	console.log(step.split(/[\\/]/).pop(), JSON.stringify(r.result.result?.value ?? r.result.exceptionDetails?.exception?.description ?? r.result));
}
ws.close();
