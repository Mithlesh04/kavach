// The playground's folder (decision 0170): a folder in memory, behind the
// WASI file calls a program's `Fs` capability makes. It starts with the
// program's own file and is gone when the run ends. Only what Rust's
// std::fs asks for on wasm32-wasip1 is here; the rest answers "not
// supported", and wasi-run.ts adds standard input and output.

export type Calls = Record<string, (...args: never[]) => number>;

export const E = {
  ACCES: 2,
  BADF: 8,
  EXIST: 20,
  INVAL: 28,
  ISDIR: 31,
  NOENT: 44,
  NOSYS: 52,
  NOTDIR: 54,
  NOTEMPTY: 55,
} as const;

type File = { kind: "file"; data: Uint8Array; size: number; mtime: bigint };
type Dir = { kind: "dir"; entries: Map<string, Node>; mtime: bigint };
type Node = File | Dir;
type Open = { node: Node; at: number; append: boolean };

const FILETYPE = { dir: 3, file: 4 } as const;
// Every right WASI preview 1 defines, so wasi-libc never refuses a call for want of one.
const ALL_RIGHTS = BigInt(0x1fffffff);
const now = () => BigInt(Date.now()) * BigInt(1e6);

export class MemFolder {
  readonly root: Dir = { kind: "dir", entries: new Map(), mtime: now() };

  constructor(files: Record<string, string>) {
    for (const [name, text] of Object.entries(files)) {
      const data = new TextEncoder().encode(text);
      this.root.entries.set(name, { kind: "file", data, size: data.length, mtime: now() });
    }
  }

  /** The node a path names inside `dir`, with its parent folder and last name. */
  walk(dir: Dir, path: string): { parent?: Dir; name: string; node?: Node } | number {
    const parts = path.split("/").filter((p) => p !== "" && p !== ".");
    if (parts.length === 0) return { name: ".", node: dir };
    const trail: Dir[] = [dir];
    for (const part of parts.slice(0, -1)) {
      const here = trail[trail.length - 1];
      if (part === "..") {
        if (trail.length === 1) return E.ACCES; // Never above the folder.
        trail.pop();
        continue;
      }
      const next = here.entries.get(part);
      if (!next) return E.NOENT;
      if (next.kind !== "dir") return E.NOTDIR;
      trail.push(next);
    }
    const parent = trail[trail.length - 1];
    const name = parts[parts.length - 1];
    if (name === "..") return trail.length === 1 ? E.ACCES : { name, node: trail[trail.length - 2] };
    return { parent, name, node: parent.entries.get(name) };
  }
}

/** The file calls, over `folder`, opened as descriptor 3 named "/". */
export function fsCalls(
  folder: MemFolder,
  mem: () => { view: DataView; bytes: Uint8Array },
  stdio: Calls,
): Calls {
  const open = new Map<number, Open>([[3, { node: folder.root, at: 0, append: false }]]);
  let nextFd = 4;
  const text = (ptr: number, len: number) => new TextDecoder().decode(mem().bytes.subarray(ptr, ptr + len));
  const dirOf = (fd: number): Dir | number => {
    const o = open.get(fd);
    if (!o) return E.BADF;
    return o.node.kind === "dir" ? o.node : E.NOTDIR;
  };
  const iovs = (ptr: number, count: number): Array<[number, number]> => {
    const v = mem().view;
    return Array.from({ length: count }, (_, i) => [v.getUint32(ptr + i * 8, true), v.getUint32(ptr + i * 8 + 4, true)]);
  };
  const stat = (node: Node, ptr: number) => {
    const { view, bytes } = mem();
    bytes.fill(0, ptr, ptr + 64);
    view.setUint8(ptr + 16, FILETYPE[node.kind]);
    view.setBigUint64(ptr + 24, BigInt(1), true);
    view.setBigUint64(ptr + 32, BigInt(node.kind === "file" ? node.size : 0), true);
    for (const at of [40, 48, 56]) view.setBigUint64(ptr + at, node.mtime, true);
    return 0;
  };
  const grow = (f: File, size: number) => {
    if (size > f.data.length) {
      const bigger = new Uint8Array(Math.max(size, f.data.length * 2, 64));
      bigger.set(f.data.subarray(0, f.size));
      f.data = bigger;
    } else if (size > f.size) f.data.fill(0, f.size, size);
    f.size = size;
  };
  const read = (fd: number, list: number, count: number, out: number, at?: number) => {
    const o = open.get(fd);
    if (!o) return E.BADF;
    if (o.node.kind !== "file") return E.ISDIR;
    const f = o.node;
    let pos = at ?? o.at;
    let n = 0;
    for (const [ptr, len] of iovs(list, count)) {
      const take = Math.max(0, Math.min(len, f.size - pos));
      mem().bytes.set(f.data.subarray(pos, pos + take), ptr);
      pos += take;
      n += take;
      if (take < len) break;
    }
    if (at === undefined) o.at = pos;
    mem().view.setUint32(out, n, true);
    return 0;
  };
  const write = (fd: number, list: number, count: number, out: number, at?: number) => {
    const o = open.get(fd);
    if (!o) return E.BADF;
    if (o.node.kind !== "file") return E.ISDIR;
    const f = o.node;
    let pos = at ?? (o.append ? f.size : o.at);
    let n = 0;
    for (const [ptr, len] of iovs(list, count)) {
      if (pos + len > f.size) grow(f, pos + len);
      f.data.set(mem().bytes.subarray(ptr, ptr + len), pos);
      pos += len;
      n += len;
    }
    f.mtime = now();
    if (at === undefined) o.at = pos;
    mem().view.setUint32(out, n, true);
    return 0;
  };

  const calls: Record<string, (...a: never[]) => number> = {
    fd_prestat_get(fd: number, ptr: number) {
      if (fd !== 3) return E.BADF;
      mem().view.setUint8(ptr, 0);
      mem().view.setUint32(ptr + 4, 1, true);
      return 0;
    },
    fd_prestat_dir_name(fd: number, ptr: number, len: number) {
      if (fd !== 3) return E.BADF;
      if (len >= 1) mem().bytes[ptr] = 0x2f; // "/"
      return 0;
    },
    fd_fdstat_get(fd: number, ptr: number) {
      if (fd <= 2) return stdio.fd_fdstat_get(fd as never, ptr as never);
      const o = open.get(fd);
      if (!o) return E.BADF;
      const { view, bytes } = mem();
      bytes.fill(0, ptr, ptr + 24);
      view.setUint8(ptr, FILETYPE[o.node.kind]);
      view.setUint16(ptr + 2, o.append ? 1 : 0, true);
      view.setBigUint64(ptr + 8, ALL_RIGHTS, true);
      view.setBigUint64(ptr + 16, ALL_RIGHTS, true);
      return 0;
    },
    fd_fdstat_set_flags(fd: number, flags: number) {
      const o = open.get(fd);
      if (!o) return E.BADF;
      o.append = (flags & 1) !== 0;
      return 0;
    },
    path_open(dirfd: number, _lookup: number, p: number, plen: number, oflags: number, _rb: bigint, _ri: bigint, fdflags: number, out: number) {
      const dir = dirOf(dirfd);
      if (typeof dir === "number") return dir;
      const found = folder.walk(dir, text(p, plen));
      if (typeof found === "number") return found;
      let node = found.node;
      if (node && oflags & 1 && oflags & 4) return E.EXIST; // CREAT | EXCL
      if (!node) {
        if (!(oflags & 1) || !found.parent) return E.NOENT;
        node = { kind: "file", data: new Uint8Array(0), size: 0, mtime: now() };
        found.parent.entries.set(found.name, node);
      }
      if (oflags & 2 && node.kind !== "dir") return E.NOTDIR; // DIRECTORY
      if (oflags & 8) {
        if (node.kind === "dir") return E.ISDIR; // TRUNC
        grow(node, 0);
        node.mtime = now();
      }
      const fd = nextFd++;
      open.set(fd, { node, at: 0, append: (fdflags & 1) !== 0 });
      mem().view.setUint32(out, fd, true);
      return 0;
    },
    fd_close(fd: number) {
      if (fd <= 2) return 0;
      return open.delete(fd) ? 0 : E.BADF;
    },
    fd_read(fd: number, list: number, count: number, out: number) {
      return fd <= 2 ? stdio.fd_read(fd as never, list as never, count as never, out as never) : read(fd, list, count, out);
    },
    fd_write(fd: number, list: number, count: number, out: number) {
      return fd <= 2 ? stdio.fd_write(fd as never, list as never, count as never, out as never) : write(fd, list, count, out);
    },
    fd_pread: (fd: number, list: number, count: number, at: bigint, out: number) => read(fd, list, count, out, Number(at)),
    fd_pwrite: (fd: number, list: number, count: number, at: bigint, out: number) => write(fd, list, count, out, Number(at)),
    fd_seek(fd: number, offset: bigint, whence: number, out: number) {
      const o = open.get(fd);
      if (!o) return E.BADF;
      if (o.node.kind !== "file") return E.ISDIR;
      const from = whence === 0 ? 0 : whence === 1 ? o.at : o.node.size;
      const to = from + Number(offset);
      if (to < 0) return E.INVAL;
      o.at = to;
      mem().view.setBigUint64(out, BigInt(to), true);
      return 0;
    },
    fd_tell(fd: number, out: number) {
      const o = open.get(fd);
      if (!o) return E.BADF;
      mem().view.setBigUint64(out, BigInt(o.at), true);
      return 0;
    },
    fd_filestat_get(fd: number, ptr: number) {
      if (fd <= 2) {
        mem().bytes.fill(0, ptr, ptr + 64);
        return 0;
      }
      const o = open.get(fd);
      return o ? stat(o.node, ptr) : E.BADF;
    },
    fd_filestat_set_size(fd: number, size: bigint) {
      const o = open.get(fd);
      if (!o) return E.BADF;
      if (o.node.kind !== "file") return E.ISDIR;
      grow(o.node, Number(size));
      o.node.mtime = now();
      return 0;
    },
    fd_filestat_set_times: () => 0,
    fd_sync: () => 0,
    fd_datasync: () => 0,
    fd_advise: () => 0,
    fd_allocate: () => 0,
    path_filestat_get(dirfd: number, _flags: number, p: number, plen: number, ptr: number) {
      const dir = dirOf(dirfd);
      if (typeof dir === "number") return dir;
      const found = folder.walk(dir, text(p, plen));
      if (typeof found === "number") return found;
      return found.node ? stat(found.node, ptr) : E.NOENT;
    },
    path_filestat_set_times: () => 0,
    path_create_directory(dirfd: number, p: number, plen: number) {
      const dir = dirOf(dirfd);
      if (typeof dir === "number") return dir;
      const found = folder.walk(dir, text(p, plen));
      if (typeof found === "number") return found;
      if (found.node) return E.EXIST;
      if (!found.parent) return E.NOENT;
      found.parent.entries.set(found.name, { kind: "dir", entries: new Map(), mtime: now() });
      return 0;
    },
    path_remove_directory(dirfd: number, p: number, plen: number) {
      const dir = dirOf(dirfd);
      if (typeof dir === "number") return dir;
      const found = folder.walk(dir, text(p, plen));
      if (typeof found === "number") return found;
      if (!found.node || !found.parent) return E.NOENT;
      if (found.node.kind !== "dir") return E.NOTDIR;
      if (found.node.entries.size > 0) return E.NOTEMPTY;
      found.parent.entries.delete(found.name);
      return 0;
    },
    path_unlink_file(dirfd: number, p: number, plen: number) {
      const dir = dirOf(dirfd);
      if (typeof dir === "number") return dir;
      const found = folder.walk(dir, text(p, plen));
      if (typeof found === "number") return found;
      if (!found.node || !found.parent) return E.NOENT;
      if (found.node.kind === "dir") return E.ISDIR;
      found.parent.entries.delete(found.name);
      return 0;
    },
    path_rename(fromfd: number, fp: number, flen: number, tofd: number, tp: number, tlen: number) {
      const fromDir = dirOf(fromfd);
      const toDir = dirOf(tofd);
      if (typeof fromDir === "number") return fromDir;
      if (typeof toDir === "number") return toDir;
      const from = folder.walk(fromDir, text(fp, flen));
      const to = folder.walk(toDir, text(tp, tlen));
      if (typeof from === "number") return from;
      if (typeof to === "number") return to;
      if (!from.node || !from.parent || !to.parent) return E.NOENT;
      if (to.node?.kind === "dir" && from.node.kind !== "dir") return E.ISDIR;
      if (to.node?.kind === "dir" && to.node.entries.size > 0) return E.NOTEMPTY;
      from.parent.entries.delete(from.name);
      to.parent.entries.set(to.name, from.node);
      return 0;
    },
    fd_readdir(fd: number, buf: number, len: number, cookie: bigint, out: number) {
      const dir = dirOf(fd);
      if (typeof dir === "number") return dir;
      const { view, bytes } = mem();
      const names = [...dir.entries.keys()].sort();
      let used = 0;
      for (let i = Number(cookie); i < names.length && used < len; i++) {
        const name = new TextEncoder().encode(names[i]);
        const entry = new Uint8Array(24 + name.length);
        const ev = new DataView(entry.buffer);
        ev.setBigUint64(0, BigInt(i + 1), true);
        ev.setBigUint64(8, BigInt(i + 1), true);
        ev.setUint32(16, name.length, true);
        ev.setUint8(20, FILETYPE[dir.entries.get(names[i])!.kind]);
        entry.set(name, 24);
        // The last entry may be cut short: wasi-libc then asks again with a bigger buffer.
        const take = Math.min(entry.length, len - used);
        bytes.set(entry.subarray(0, take), buf + used);
        used += take;
      }
      view.setUint32(out, used, true);
      return 0;
    },
    path_readlink: () => E.INVAL,
    path_symlink: () => E.NOSYS,
    path_link: () => E.NOSYS,
  };
  return calls;
}
