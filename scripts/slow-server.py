#!/usr/bin/env python3
"""A local web server that sends one folder at a fixed speed, with Range support, to test
Encore on a weak connection (homefront #113 tested mpv at 6 and 3 Mbit).
    scripts/slow-server.py DIR --mbit 3 --port 8770 [--cut-after SECONDS]
--cut-after drops every connection after that many seconds of sending (a lost connection)."""
import argparse, os, re, time, http.server, socketserver, urllib.parse

ap = argparse.ArgumentParser()
ap.add_argument("dir"); ap.add_argument("--mbit", type=float, default=3.0)
ap.add_argument("--port", type=int, default=8770); ap.add_argument("--cut-after", type=float, default=0)
a = ap.parse_args()
RATE = a.mbit * 1e6 / 8

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *x): pass
    def do_HEAD(self): self.serve(False)
    def do_GET(self): self.serve(True)
    def serve(self, body):
        p = os.path.join(a.dir, urllib.parse.unquote(self.path.split("?")[0].lstrip("/")))
        if not os.path.isfile(p):
            self.send_error(404); return
        size = os.path.getsize(p); start, end = 0, size - 1
        m = re.match(r"bytes=(\d*)-(\d*)", self.headers.get("Range", ""))
        if m:
            if m.group(1): start = int(m.group(1))
            if m.group(2): end = min(int(m.group(2)), size - 1)
            self.send_response(206); self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
        else:
            self.send_response(200)
        self.send_header("Accept-Ranges", "bytes"); self.send_header("Content-Length", str(end - start + 1))
        self.send_header("Content-Type", "video/mp4"); self.end_headers()
        if not body: return
        t0 = time.monotonic(); sent = 0
        with open(p, "rb") as f:
            f.seek(start); left = end - start + 1
            while left > 0:
                if a.cut_after and time.monotonic() - t0 > a.cut_after: return
                n = min(16384, left); chunk = f.read(n)
                try: self.wfile.write(chunk)
                except (BrokenPipeError, ConnectionResetError): return
                sent += n; left -= n
                ahead = sent / RATE - (time.monotonic() - t0)
                if ahead > 0: time.sleep(ahead)

class S(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True; allow_reuse_address = True
print(f"serving {a.dir} at {a.mbit} Mbit/s on 127.0.0.1:{a.port}", flush=True)
S(("127.0.0.1", a.port), H).serve_forever()
