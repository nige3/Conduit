from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import time
import random
from prometheus_client import Gauge, Counter, Histogram, generate_latest, CONTENT_TYPE_LATEST

# Define metrics
CONNECTIONS_ACTIVE = Gauge('conduit_connector_connections_active', 'Number of active connections')
TRAFFIC_BYTES = Counter('conduit_connector_traffic_bytes_total', 'Total bytes relayed')
REQUEST_LATENCY = Histogram('conduit_connector_request_duration_seconds', 'Request latency')
CONNECTOR_UP = Gauge('conduit_connector_up', 'Connector readiness indicator')

class Handler(BaseHTTPRequestHandler):
    def _write_json(self, data, status=200):
        body = json.dumps(data).encode('utf-8')
        self.send_response(status)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        start_time = time.time()
        if self.path == '/health':
            CONNECTOR_UP.set(1)
            self._write_json({'status': 'connector-ok'})
        elif self.path == '/metrics':
            # Simulate real-time metrics
            CONNECTIONS_ACTIVE.set(random.randint(0, 10))
            TRAFFIC_BYTES.inc(random.randint(100, 1000))
            self.send_response(200)
            self.send_header('Content-Type', CONTENT_TYPE_LATEST)
            self.end_headers()
            self.wfile.write(generate_latest())
        else:
            self.send_response(404)
            self.end_headers()
        REQUEST_LATENCY.observe(time.time() - start_time)

if __name__ == '__main__':
    CONNECTOR_UP.set(1)
    server = HTTPServer(('0.0.0.0', 9091), Handler)
    print('Conduit connector listening on 0.0.0.0:9091 with real-time metrics')
    server.serve_forever()
