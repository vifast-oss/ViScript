# SPDX-License-Identifier: MIT OR Apache-2.0
"""Mock HTTP tối thiểu cho web/server/static/content/examples/http-get.vis và docs/xu-ly-http.md.

127.0.0.1:8765 - /x -> 200 text, /redir -> 302, /data.json -> 200 JSON,
/slow -> 200 sau 200 ms, /missing -> 404; HEAD trả header; POST/PUT/PATCH echo thân.
"""
import time
from http.server import BaseHTTPRequestHandler, HTTPServer

JSON_BODY = b'{"server":{"port":8080}}'

class Handler(BaseHTTPRequestHandler):
    def _gui(self, status, body, loai="text/plain; charset=utf-8"):
        self.send_response(status)
        self.send_header("Content-Type", loai)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path == "/x":
            self._gui(200, b"xin chao")
        elif self.path == "/data.json":
            self._gui(200, JSON_BODY, "application/json")
        elif self.path == "/slow":
            time.sleep(0.2)
            self._gui(200, b"cham")
        elif self.path == "/redir":
            self.send_response(302)
            self.send_header("Location", "/x")
            self.send_header("Content-Length", "0")
            self.end_headers()
        else:
            self._gui(404, b"")

    def do_HEAD(self):
        if self.path in ("/x", "/data.json"):
            self.send_response(200)
            self.send_header("Content-Type", "text/plain; charset=utf-8")
            self.send_header("Content-Length", "0")
            self.end_headers()
        else:
            self.send_response(404)
            self.send_header("Content-Length", "0")
            self.end_headers()

    def do_POST(self):
        n = int(self.headers.get("Content-Length", "0"))
        body = self.rfile.read(n)
        self._gui(200, body, self.headers.get("Content-Type", "application/octet-stream"))

    do_PUT = do_POST
    do_PATCH = do_POST
    do_DELETE = do_POST

    def log_message(self, *args):
        pass

if __name__ == "__main__":
    HTTPServer(("127.0.0.1", 8765), Handler).serve_forever()
