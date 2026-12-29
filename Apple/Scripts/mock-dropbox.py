# A stand-in for the Dropbox API on this machine, for the sync checks in CI:
#   python3 Apple/Scripts/mock-dropbox.py [port]
# then DOLISTY_DROPBOX_TEST_SERVER=http://127.0.0.1:<port> sends Dolisty's
# Dropbox requests here. Keeps files by path, with Dropbox's revision rules.
import json, http.server, hashlib, sys
STORE = {}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, f, *a): sys.stderr.write((f % a) + "\n")
    def cors(self):
        self.send_header('Access-Control-Allow-Origin', '*')
        self.send_header('Access-Control-Allow-Headers', '*')
        self.send_header('Access-Control-Expose-Headers', 'Dropbox-API-Result')
    def do_OPTIONS(self):
        self.send_response(200); self.cors(); self.end_headers()
    def reply(self, code, body=b'', ctype='application/json', extra=None):
        if isinstance(body, (dict, list)): body = json.dumps(body).encode()
        self.send_response(code); self.cors()
        self.send_header('Content-Type', ctype); self.send_header('Content-Length', str(len(body)))
        for k, v in (extra or {}).items(): self.send_header(k, v)
        self.end_headers(); self.wfile.write(body)
    def do_POST(self):
        n = int(self.headers.get('Content-Length') or 0); body = self.rfile.read(n) if n else b''
        p = self.path.split('?')[0]
        if p == '/oauth2/token':
            return self.reply(200, {"access_token": "demo-access", "refresh_token": "demo-refresh", "token_type": "bearer", "expires_in": 14400})
        if p == '/2/auth/token/revoke':
            return self.reply(200, b'null')
        # The path is in the header for contents, in the body for the rest.
        arg = json.loads(self.headers.get('Dropbox-API-Arg') or body or b'{}')
        path = arg.get('path')
        f = STORE.get(path)
        if p == '/2/files/get_metadata':
            if not f: return self.reply(409, {"error_summary": "path/not_found/"})
            return self.reply(200, {"name": "dolisty.sync", "rev": f['rev']})
        if p == '/2/files/download':
            if not f: return self.reply(409, {"error_summary": "path/not_found/"})
            return self.reply(200, f['data'], 'application/octet-stream', {"Dropbox-API-Result": json.dumps({"rev": f['rev']})})
        if p == '/2/files/upload':
            mode = arg.get('mode')
            if isinstance(mode, dict) and f and mode.get('update') != f['rev']:
                return self.reply(409, {"error_summary": "path/conflict/"})
            if mode == 'add' and f:
                return self.reply(409, {"error_summary": "path/conflict/"})
            rev = hashlib.sha1(body).hexdigest()[:12]
            STORE[path] = {"data": body, "rev": rev}
            return self.reply(200, {"name": "dolisty.sync", "rev": rev})
        if p == '/2/files/delete_v2':
            if not STORE.pop(path, None): return self.reply(409, {"error_summary": "path_lookup/not_found/"})
            return self.reply(200, {"metadata": {"rev": f['rev']}})
        self.reply(404, {"error_summary": "unknown"})
port = int(sys.argv[1]) if len(sys.argv) > 1 else 9999
http.server.ThreadingHTTPServer(('127.0.0.1', port), H).serve_forever()
