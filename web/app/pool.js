// Runs the functions of worker.js in several Web Workers, so that the page stays responsive and the
// scans are recognized in parallel.

/** A call that takes longer than this is not going to end. */
const TIMEOUT = 60_000;

export class WorkerPool {
  /** The number of workers that can run at the same time, and that do */
  #size;
  #count = 0;
  /** The workers that have nothing to do, and the calls that wait for one */
  #idle = [];
  #waiting = [];
  #module;

  constructor(size) {
    this.#size = size;
  }

  set size(value) {
    this.#size = value;
    this.#idle.splice(0).forEach(worker => this.#release(worker));
  }

  /** Starts the first worker, so that the first call does not have to wait for it. */
  async start() {
    this.#release(await this.#take());
  }

  /** Calls a function of worker.js. */
  async call(name, ...args) {
    const worker = await this.#take();
    let reply;
    try {
      reply = await send(worker, { name, args });
    } catch (error) {
      this.#stop(worker);
      throw error;
    }

    if (reply.isBroken) {
      this.#stop(worker);
    } else {
      this.#release(worker);
    }
    if ('error' in reply) throw new Error(reply.error);
    return reply.result;
  }

  async #take() {
    while (!this.#idle.length) {
      if (this.#count < this.#size) return this.#startWorker();
      await new Promise(resolve => this.#waiting.push(resolve));
    }
    return this.#idle.pop();
  }

  #release(worker) {
    if (this.#count > this.#size) {
      this.#stop(worker);
    } else {
      this.#idle.push(worker);
      this.#waiting.shift()?.();
    }
  }

  #stop(worker) {
    worker?.terminate();
    this.#count--;
    this.#waiting.shift()?.();
  }

  async #startWorker() {
    this.#count++;
    let worker;
    try {
      const module = await this.#load();
      worker = new Worker(new URL('worker.js', import.meta.url), { type: 'module' });
      await send(worker, { module });
      return worker;
    } catch (error) {
      this.#stop(worker);
      throw error;
    }
  }

  /** Loads the Rust code. It is only compiled once for all the workers. */
  #load() {
    this.#module ??= compile().catch(error => {
      // Try again the next time
      this.#module = undefined;
      throw error;
    });
    return this.#module;
  }
}

/** Sends a message to a worker and returns its reply. */
function send(worker, message) {
  return new Promise((resolve, reject) => {
    const timeout = setTimeout(() => reject(new Error('The worker does not respond')), TIMEOUT);
    worker.onmessage = ({ data }) => {
      clearTimeout(timeout);
      resolve(data);
    };
    worker.onerror = ({ message }) => {
      clearTimeout(timeout);
      reject(new Error(message ?? 'The worker could not be loaded'));
    };
    worker.postMessage(message);
  });
}

async function compile() {
  const response = await fetch(new URL('mark2_bg.wasm', import.meta.url));
  if (!response.ok) throw new Error(`${response.url}: ${response.status}`);
  // Not all servers send the type that compileStreaming needs
  return response.headers.get('Content-Type') === 'application/wasm'
    ? WebAssembly.compileStreaming(response)
    : WebAssembly.compile(await response.arrayBuffer());
}
