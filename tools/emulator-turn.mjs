// Turns the emulator's virtual phone: node turn.mjs <token> <x> <y> <z> (degrees).
import http2 from 'node:http2';
const [token, kind, ...angles] = process.argv.slice(2);
const floats = Buffer.alloc(12);
angles.map(Number).forEach((v, i) => floats.writeFloatLE(v, i * 4));
const param = Buffer.concat([Buffer.from([0x0a, 12]), floats]); // ParameterValue.data, packed
const msg = Buffer.concat([Buffer.from([0x08, Number(kind), 0x1a, param.length]), param]); // target=ROTATION, value
const frame = Buffer.concat([Buffer.from([0, 0, 0, 0, msg.length]), msg]);
const client = http2.connect('http://127.0.0.1:8554');
const req = client.request({
  ':method': 'POST',
  ':path': '/android.emulation.control.EmulatorController/setPhysicalModel',
  'content-type': 'application/grpc',
  te: 'trailers',
  authorization: `Bearer ${token}`,
});
req.on('response', (h) => console.log('status', h[':status'], h['grpc-status'] ?? ''));
req.on('trailers', (t) => console.log('grpc', t['grpc-status'], t['grpc-message'] ?? ''));
req.on('end', () => client.close());
req.resume();
req.end(frame);
