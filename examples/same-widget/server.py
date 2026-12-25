#!/usr/bin/env python3
"""A made-up job queue, for trying the widgets: http://127.0.0.1:8099/stats

    python3 examples/same-widget/server.py
"""

import json
import math
import time
from http.server import BaseHTTPRequestHandler, HTTPServer


class Stats(BaseHTTPRequestHandler):
    def do_GET(self):
        now = time.time()
        wave = 1 + math.sin(now / 20)
        body = json.dumps({
            "at": int(now * 1000),
            "waiting": round(65 * wave),
            "workers": 4,
            "p99_ms": round(120 + 90 * wave),
        }).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


HTTPServer(("127.0.0.1", 8099), Stats).serve_forever()
