// A virtual OpenShock hub: the real firmware image on the emulated chip, in a worker.
//
//   const hub = new OpenShockSim();
//   hub.addEventListener('rf', (e) => console.log(e.detail.command));
//   await hub.boot(new URL('hubs/core-v2.json', location.href));
//
// Events (CustomEvent, data in `detail`):
//   status  string                                  what the hub is doing (loading, running, failed: ...)
//   serial  { src, data }                           console output (src 'usb' or 'uart0'), ANSI colours stripped
//   rf      { pin, tickPs, symbols, command }       one RMT transmission; `command` is decode()'s reading or null
//   leds    [[r, g, b], ...]                        the board's LEDs (the WS2812 first, then the plain LED)
//   stat    { time, speed }                         emulated seconds since boot, emulated seconds per wall second
//   stopped number                                  the machine stopped (0 asked to, otherwise an error)
//
// The manifest is esp32sim's (web/wasm/fw/README.md) plus `openshock: { rf_pin, estop_pin }`.
// Its file names resolve against the manifest's own URL.
import { decode } from './decode.mjs';

const KINDS = { rom: 0, bootloader: 1, ptable: 2, app: 3, elf: 4, flash: 5, script: 6 };
const ANSI = /\x1b\[[0-9;]*[A-Za-z]/g;

export class OpenShockSim extends EventTarget {
  /** `base`: the URL of esp32sim's web/ directory (worker and module), by default this file's parent. */
  constructor({ base = new URL('../', import.meta.url) } = {}) {
    super();
    this.base = new URL(base);
    this.manifest = null;
    this.running = false;
    this.worker = null;
    this.pending = new Map();
    this.ready = null;
  }

  emit(type, detail) { this.dispatchEvent(new CustomEvent(type, { detail })); }

  /** Start the worker and the module once; later boots reuse them. */
  init() {
    if (this.ready) return this.ready;
    this.worker = new Worker(new URL('wasm/worker.js', this.base), { type: 'module' });
    this.worker.onmessage = (ev) => this.onWorker(ev.data);
    this.ready = new Promise((resolve, reject) => {
      this.pending.set('ready', resolve);
      fetch(new URL('wasm/esp32sim.wasm', this.base))
        .then((r) => { if (!r.ok) throw new Error(`esp32sim.wasm: HTTP ${r.status}`); return r.arrayBuffer(); })
        .then((buf) => this.worker.postMessage({ op: 'init', wasm: buf }, [buf]))
        .catch(reject);
    });
    return this.ready;
  }

  ask(key, msg, transfer = []) {
    return new Promise((resolve) => { this.pending.set(key, resolve); this.worker.postMessage(msg, transfer); });
  }

  settle(key, value) { const r = this.pending.get(key); this.pending.delete(key); r?.(value); }

  onWorker(m) {
    if (m.ready) return this.settle('ready', true);
    if (m.created !== undefined) return this.settle('created', m.created);
    if (m.loaded !== undefined) return this.settle('load' + m.loaded, m.ok);
    if (m.started !== undefined) {
      this.running = m.started;
      this.emit('status', m.started ? 'running' : `failed: ${m.error || 'boot failed'}`);
      return;
    }
    if (m.stopped !== undefined) { this.running = false; this.emit('stopped', m.stopped); return; }
    if (m.log !== undefined) { this.emit('serial', { src: 'emu', data: m.log + '\n' }); return; }
    if (m.text !== undefined) this.onText(m.text);
  }

  onText(text) {
    let msg;
    try { msg = JSON.parse(text); } catch { return; }
    switch (msg.t) {
      case 'serial': this.emit('serial', { src: msg.src, data: msg.data.replace(ANSI, '') }); break;
      case 'emu': this.emit('serial', { src: 'emu', data: msg.msg + '\n' }); break;
      case 'ring': this.emit('leds', msg.leds); break;
      case 'stat': this.emit('stat', { time: msg.time, speed: msg.speed }); break;
      case 'rmt': this.emit('rf', { pin: msg.pin, tickPs: msg.tick_ps, symbols: msg.sym, command: decode(msg.sym, msg.tick_ps) }); break;
    }
  }

  /** Boot the hub a manifest describes; resolves once the firmware is running. */
  async boot(manifestUrl) {
    manifestUrl = new URL(manifestUrl, location.href);
    this.emit('status', 'loading the emulator');
    await this.init();
    const res = await fetch(manifestUrl, { cache: 'no-cache' });
    if (!res.ok) throw new Error(`${manifestUrl.pathname}: HTTP ${res.status}`);
    const man = this.manifest = await res.json();

    this.emit('status', 'downloading firmware');
    const files = [];
    const get = async (name) => {
      const r = await fetch(new URL(name, manifestUrl));
      if (!r.ok) throw new Error(`${name}: HTTP ${r.status}`);
      return r.arrayBuffer();
    };
    for (const [kind, names] of Object.entries(man.files || {})) for (const name of [].concat(names)) files.push({ kind, data: await get(name) });
    for (const [at, name] of Object.entries(man.flash_at || {})) files.push({ at: parseInt(at, 16), data: await get(name) });

    this.emit('status', 'booting');
    if (!await this.ask('created', { op: 'create', board: man.board, flash_mb: man.flash_mb ?? 8, psram_mb: man.psram_mb ?? 0 })) {
      throw new Error(`the emulator has no board "${man.board}"`);
    }
    for (const f of files) {
      const ok = f.at !== undefined
        ? await this.ask('loadat' + f.at, { op: 'load', at: f.at, data: f.data }, [f.data])
        : await this.ask('load' + KINDS[f.kind], { op: 'load', kind: KINDS[f.kind], data: f.data }, [f.data]);
      if (!ok) throw new Error(`could not load ${f.at !== undefined ? 'flash at 0x' + f.at.toString(16) : f.kind}`);
    }
    for (const spec of [].concat(man.wifi || [])) this.worker.postMessage({ op: 'wifi', spec });
    for (const spec of [].concat(man.wifi_nearby || [])) this.worker.postMessage({ op: 'wifi-nearby', spec });
    this.worker.postMessage({ op: 'start' });
  }

  send(msg) { if (this.running) this.worker.postMessage({ op: 'text', data: JSON.stringify(msg) }); }

  /** A console line, as typed and followed by Enter, on the console the manifest names. */
  serial(line) { this.send({ t: 'serial', line, src: this.manifest?.console === 'uart0' ? 'uart0' : 'usb' }); }

  /** Hold the E-Stop button down (true) or release it (false): its pin is pulled low while pressed. */
  estop(pressed) {
    const pin = this.manifest?.openshock?.estop_pin;
    if (pin !== undefined) this.send({ t: 'btn', pin, v: pressed ? 1 : 0 });
  }

  stop() { this.worker?.postMessage({ op: 'stop' }); }

  /** Stop the machine and the worker for good. */
  dispose() { this.worker?.terminate(); this.worker = null; this.ready = null; this.running = false; }
}
