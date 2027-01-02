// A running `ruin lsp`: messages to it and from it, in the Language Server Protocol.
"use strict";

const { spawn } = require("node:child_process");

/** Calls `told(method, params)` for what the server says unasked, and `ended(why)` once it's gone. */
class Server {
  constructor(command, { told, ended, log }) {
    this.told = told;
    this.log = log;
    this.asked = new Map();
    this.next = 1;
    this.input = Buffer.alloc(0);
    // Started from where the editor is, and not from the folder that's open, as Windows looks for a program there first.
    this.process = spawn(command, ["lsp"], { stdio: "pipe", windowsHide: true });
    const end = (why) => {
      if (!this.process) return;
      this.process = undefined;
      for (const { reject } of this.asked.values()) reject(new Error(why));
      this.asked.clear();
      ended(why);
    };
    this.process.on("error", (e) => end(e.code === "ENOENT" ? "missing" : e.message));
    this.process.on("exit", (code) => end(`it ended with ${code}`));
    this.process.stdin.on("error", () => {});
    this.process.stderr.on("data", (text) => log(String(text)));
    this.process.stdout.on("data", (bytes) => this.read(bytes));
  }

  read(bytes) {
    this.input = Buffer.concat([this.input, bytes]);
    for (;;) {
      const head = this.input.indexOf("\r\n\r\n");
      if (head < 0) return;
      const length = Number(/content-length: *(\d+)/i.exec(this.input.toString("latin1", 0, head))?.[1] ?? 0);
      const end = head + 4 + length;
      if (this.input.length < end) return;
      const body = this.input.toString("utf8", head + 4, end);
      this.input = this.input.subarray(end);
      this.message(JSON.parse(body));
    }
  }

  message(message) {
    if (message.method) {
      // It asks for nothing that has to be done here.
      if (message.id !== undefined) this.send({ id: message.id, result: null });
      this.told(message.method, message.params);
      return;
    }
    const waits = this.asked.get(message.id);
    this.asked.delete(message.id);
    if (message.error) waits?.reject(Object.assign(new Error(message.error.message), { code: message.error.code }));
    else waits?.resolve(message.result);
  }

  send(message) {
    const body = Buffer.from(JSON.stringify({ jsonrpc: "2.0", ...message }));
    this.process?.stdin.write(`Content-Length: ${body.length}\r\n\r\n`);
    this.process?.stdin.write(body);
  }

  tell(method, params) {
    this.send({ method, params });
  }

  /** The answer to `method`. `token` is an editor's way to say that it doesn't want it any more. */
  ask(method, params, token) {
    if (!this.process) return Promise.reject(new Error("`ruin lsp` isn't running"));
    const id = this.next++;
    this.send({ id, method, params });
    const stop = token?.onCancellationRequested(() => this.tell("$/cancelRequest", { id }));
    return new Promise((resolve, reject) => this.asked.set(id, { resolve, reject })).finally(() => stop?.dispose());
  }

  /** Lets it end by itself, and ends it if it doesn't. */
  async stop() {
    const process = this.process;
    if (!process) return;
    this.process.removeAllListeners("exit");
    const gone = new Promise((done) => process.once("exit", done));
    const late = setTimeout(() => process.kill(), 1000);
    this.ask("shutdown").catch(() => {});
    this.tell("exit");
    await gone;
    clearTimeout(late);
    this.process = undefined;
  }
}

module.exports = { Server };
