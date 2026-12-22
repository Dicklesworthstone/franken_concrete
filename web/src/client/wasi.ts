/**
 * Just enough WASI preview 1 to run `fconc` in a page: arguments, stdout, stderr, and one read-only tree of files
 * held in memory and mounted at `/`. Nothing reaches the network or the disk. Adapted from the same shim on
 * frankenaccounting.com.
 */

const OK = 0;
const EBADF = 8;
const EINVAL = 28;
const ENOENT = 44;
const ENOSYS = 52;
const DIRECTORY = 3;
const REGULAR = 4;

class Exit {
  constructor(readonly code: number) {}
}

export interface Run {
  exit: number;
  stdout: string;
  stderr: string;
  /** Milliseconds between entering `_start` and leaving it. */
  ms: number;
}

interface Open {
  data: Uint8Array;
  at: number;
  dir?: boolean;
}

const utf8 = new TextEncoder();
const clean = (path: string) => path.replace(/^(?:\.?\/+)+/, "").replace(/\/+$/, "");

/** Runs a WASI command once, from start to exit, over `files` keyed by path without a leading slash. */
export async function run(module: WebAssembly.Module, args: string[], files: Map<string, Uint8Array>): Promise<Run> {
  const argv = ["fconc", ...args].map((a) => utf8.encode(a + "\0"));
  const out: Uint8Array[] = [];
  const err: Uint8Array[] = [];
  const fds = new Map<number, Open>([
    [0, { data: new Uint8Array(), at: 0 }],
    [3, { data: new Uint8Array(), at: 0, dir: true }],
  ]);
  let next = 4;
  let memory: WebAssembly.Memory;
  const view = () => new DataView(memory.buffer);
  const bytes = () => new Uint8Array(memory.buffer);
  const isDir = (name: string) => name === "" || name === "." || [...files.keys()].some((f) => f.startsWith(`${name}/`));
  const find = (ptr: number, len: number): Open | undefined => {
    const name = clean(new TextDecoder().decode(bytes().slice(ptr, ptr + len)));
    const data = files.get(name);
    if (data) return { data, at: 0 };
    return isDir(name) ? { data: new Uint8Array(), at: 0, dir: true } : undefined;
  };
  const stat = (f: Open, ptr: number) => {
    const v = view();
    for (let i = 0; i < 64; i += 8) v.setBigUint64(ptr + i, 0n, true);
    v.setUint8(ptr + 16, f.dir ? DIRECTORY : REGULAR);
    v.setBigUint64(ptr + 24, 1n, true);
    v.setBigUint64(ptr + 32, BigInt(f.data.length), true);
    return OK;
  };

  const wasi: Record<string, (...a: any[]) => number> = {
    args_sizes_get(countPtr: number, sizePtr: number) {
      view().setUint32(countPtr, argv.length, true);
      view().setUint32(sizePtr, argv.reduce((n, a) => n + a.length, 0), true);
      return OK;
    },
    args_get(argvPtr: number, bufPtr: number) {
      let at = bufPtr;
      argv.forEach((item, i) => {
        view().setUint32(argvPtr + i * 4, at, true);
        bytes().set(item, at);
        at += item.length;
      });
      return OK;
    },
    environ_sizes_get(countPtr: number, sizePtr: number) {
      view().setUint32(countPtr, 0, true);
      view().setUint32(sizePtr, 0, true);
      return OK;
    },
    environ_get: () => OK,
    fd_write(fd: number, iovs: number, iovsLen: number, writtenPtr: number) {
      const sink = fd === 1 ? out : fd === 2 ? err : undefined;
      if (!sink) return EBADF;
      let written = 0;
      for (let i = 0; i < iovsLen; i++) {
        const ptr = view().getUint32(iovs + i * 8, true);
        const len = view().getUint32(iovs + i * 8 + 4, true);
        sink.push(bytes().slice(ptr, ptr + len));
        written += len;
      }
      view().setUint32(writtenPtr, written, true);
      return OK;
    },
    fd_read(fd: number, iovs: number, iovsLen: number, readPtr: number) {
      const f = fds.get(fd);
      if (!f || f.dir) return EBADF;
      let read = 0;
      for (let i = 0; i < iovsLen; i++) {
        const ptr = view().getUint32(iovs + i * 8, true);
        const len = view().getUint32(iovs + i * 8 + 4, true);
        const chunk = f.data.subarray(f.at, f.at + len);
        bytes().set(chunk, ptr);
        f.at += chunk.length;
        read += chunk.length;
        if (chunk.length < len) break;
      }
      view().setUint32(readPtr, read, true);
      return OK;
    },
    fd_seek(fd: number, offset: bigint, whence: number, atPtr: number) {
      const f = fds.get(fd);
      if (!f || f.dir) return EBADF;
      const base = whence === 0 ? 0 : whence === 1 ? f.at : f.data.length;
      const to = base + Number(offset);
      if (to < 0) return EINVAL;
      f.at = to;
      view().setBigUint64(atPtr, BigInt(to), true);
      return OK;
    },
    fd_close: (fd: number) => (fds.delete(fd) ? OK : EBADF),
    fd_fdstat_get(fd: number, ptr: number) {
      const f = fds.get(fd);
      if (!f && fd > 2) return EBADF;
      const v = view();
      v.setUint8(ptr, fd <= 2 ? 2 : f!.dir ? DIRECTORY : REGULAR);
      v.setUint16(ptr + 2, 0, true);
      v.setBigUint64(ptr + 8, 0xffffffffn, true);
      v.setBigUint64(ptr + 16, 0xffffffffn, true);
      return OK;
    },
    fd_filestat_get(fd: number, ptr: number) {
      const f = fds.get(fd);
      return f ? stat(f, ptr) : EBADF;
    },
    path_filestat_get(dirfd: number, _flags: number, pathPtr: number, pathLen: number, ptr: number) {
      if (dirfd !== 3) return EBADF;
      const f = find(pathPtr, pathLen);
      return f ? stat(f, ptr) : ENOENT;
    },
    fd_prestat_get(fd: number, ptr: number) {
      if (fd !== 3) return EBADF;
      view().setUint8(ptr, 0);
      view().setUint32(ptr + 4, 1, true);
      return OK;
    },
    fd_prestat_dir_name(fd: number, ptr: number, len: number) {
      if (fd !== 3) return EBADF;
      bytes().set(utf8.encode("/").subarray(0, len), ptr);
      return OK;
    },
    path_open(dirfd: number, _dirflags: number, pathPtr: number, pathLen: number, oflags: number, ...rest: any[]) {
      if (dirfd !== 3) return EBADF;
      // Creating or truncating (oflags 1, 4, 8) is refused: the tree is read-only.
      if (oflags & 0xd) return EINVAL;
      const f = find(pathPtr, pathLen);
      if (!f) return ENOENT;
      fds.set(next, f);
      view().setUint32(rest[rest.length - 1] as number, next++, true);
      return OK;
    },
    proc_exit(code: number) {
      throw new Exit(code);
    },
    random_get(ptr: number, len: number) {
      crypto.getRandomValues(bytes().subarray(ptr, ptr + len));
      return OK;
    },
    sched_yield: () => OK,
  };
  const instance = await WebAssembly.instantiate(module, {
    wasi_snapshot_preview1: new Proxy(wasi, { get: (target, name: string) => target[name] ?? (() => ENOSYS) }),
  });
  memory = instance.exports.memory as WebAssembly.Memory;
  const started = performance.now();
  let exit = 0;
  try {
    (instance.exports._start as () => void)();
  } catch (e) {
    if (!(e instanceof Exit)) throw e;
    exit = e.code;
  }
  const ms = performance.now() - started;
  const text = (parts: Uint8Array[]) => {
    const decoder = new TextDecoder();
    return parts.map((p) => decoder.decode(p, { stream: true })).join("") + decoder.decode();
  };
  return { exit, stdout: text(out), stderr: text(err), ms };
}
