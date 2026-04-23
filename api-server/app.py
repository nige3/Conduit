from http.server import BaseHTTPRequestHandler, HTTPServer
import json

class Handler(BaseHTTPRequestHandler):
    def _write_json(self, data, status=200):
        body = json.dumps(data).encode('utf-8')
        self.send_response(status)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path == '/health':
            self._write_json({'status': 'ok'})
            return
        if self.path == '/api/v1/ping':
            self._write_json({'message': 'conduit api server alive'})
            return
        self.send_response(404)
        self.end_headers()

    def do_POST(self):
        if self.path == '/api/v1/auth/oidc/callback':
            content_length = int(self.headers.get('Content-Length', '0'))
            body = self.rfile.read(content_length).decode('utf-8')
            self._write_json({'status': 'callback_received', 'body': body})
            return
        self.send_response(404)
        self.end_headers()

if __name__ == '__main__':
    server = HTTPServer(('0.0.0.0', 8080), Handler)
    print('Conduit API server placeholder listening on 0.0.0.0:8080')
    server.serve_forever()
