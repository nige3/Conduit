#!/usr/bin/env python3
"""Minimal Conduit device agent skeleton.

Features:
- Enrolls with API server (POST /api/v1/devices/enroll)
- Periodically reports health to /health endpoint on API server (placeholder)
- Exposes Prometheus metrics at /metrics

This is intentionally small and dependency-light for demonstration.
"""

import os
import time
import json
import base64
import logging
import hashlib
import hmac
import tempfile
import subprocess
from http.server import BaseHTTPRequestHandler, HTTPServer
from threading import Thread

import requests
from prometheus_client import Gauge, Counter, generate_latest, CONTENT_TYPE_LATEST

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger("conduit-device-agent")

# Prometheus metrics
DEVICE_UP = Gauge('conduit_device_up', 'Device readiness')
LAST_ENROLL_SUCCESS = Gauge('conduit_device_last_enroll_success', 'Last successful enrollment timestamp')
ENROLL_ATTEMPTS = Counter('conduit_device_enroll_attempts_total', 'Enrollment attempts total')


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == '/metrics':
            self.send_response(200)
            self.send_header('Content-Type', CONTENT_TYPE_LATEST)
            self.end_headers()
            self.wfile.write(generate_latest())
            return
        elif self.path == '/health':
            self.send_response(200)
            self.send_header('Content-Type', 'application/json')
            self.end_headers()
            self.wfile.write(json.dumps({'status': 'ok'}).encode('utf-8'))
            return
        else:
            self.send_response(404)
            self.end_headers()


def run_metrics_server(port: int = 9092):
    server = HTTPServer(('0.0.0.0', port), Handler)
    logger.info(f"Device agent metrics listening on 0.0.0.0:{port}")
    server.serve_forever()


def generate_keypair() -> dict:
    # Placeholder: production must use proper WireGuard key generation
    private = base64.urlsafe_b64encode(os.urandom(32)).decode('ascii')
    public = base64.urlsafe_b64encode(os.urandom(32)).decode('ascii')
    return {'private_key': private, 'public_key': public}


def ensure_wireguard(interface: str, private_key: str, address: str = None):
    """Create and configure a WireGuard interface using system tools.

    This is a pragmatic approach for a prototype. Production agents should use
    a proper library and handle many edge cases.
    """
    try:
        # Check if interface exists
        out = subprocess.run(['ip', 'link', 'show', interface], capture_output=True)
        if out.returncode == 0:
            logging.info('WireGuard interface %s already exists', interface)
        else:
            logging.info('Creating WireGuard interface %s', interface)
            subprocess.check_call(['ip', 'link', 'add', 'dev', interface, 'type', 'wireguard'])

        # Write private key to a temp file with restricted permissions
        with tempfile.NamedTemporaryFile(mode='w', delete=False) as f:
            key_path = f.name
            f.write(private_key)
        os.chmod(key_path, 0o600)
        # Set private key
        subprocess.check_call(['wg', 'set', interface, 'private-key', key_path])

        # Assign IP if provided
        if address:
            try:
                subprocess.check_call(['ip', 'addr', 'add', address, 'dev', interface])
            except subprocess.CalledProcessError:
                logging.debug('Address may already be assigned for %s', interface)

        # Bring interface up
        subprocess.check_call(['ip', 'link', 'set', 'up', 'dev', interface])
        logging.info('WireGuard %s configured', interface)
    except Exception as e:
        logging.exception('Failed to configure WireGuard: %s', e)


def enroll(api_server: str, connector_id: str, device_info: dict) -> bool:
    ENROLL_ATTEMPTS.inc()
    try:
        url = f"{api_server}/api/v1/devices/enroll"
        # Support mTLS client certificate if provided
        cert_path = os.environ.get('CLIENT_CERT_PATH')
        key_path = os.environ.get('CLIENT_KEY_PATH')
        cert = None
        if cert_path and key_path and os.path.exists(cert_path) and os.path.exists(key_path):
            cert = (cert_path, key_path)

        verify = True
        ca_path = os.environ.get('CA_CERT_PATH')
        if ca_path and os.path.exists(ca_path):
            verify = ca_path

        headers = {}
        token = os.environ.get('ENROLL_TOKEN')
        if token:
            headers['Authorization'] = f"Bearer {token}"

        resp = requests.post(url, json={'connector_id': connector_id, 'device': device_info}, timeout=10, cert=cert, verify=verify, headers=headers)
        if resp.status_code in (200, 201):
            logger.info('Enrolled successfully')
            LAST_ENROLL_SUCCESS.set(time.time())
            return True
        else:
            logger.warning('Enroll failed: %s %s', resp.status_code, resp.text)
            return False
    except Exception as e:
        logger.exception('Enroll exception: %s', e)
        return False


def sync_peers(api_server: str, connector_id: str, iface: str):
    """Fetch peer configurations from the API and apply them to the WireGuard interface."""
    try:
        url = f"{api_server}/api/v1/connectors/{connector_id}/peers"
        token = os.environ.get('ENROLL_TOKEN')
        headers = {}
        if token:
            headers['Authorization'] = f"Bearer {token}"
        resp = requests.get(url, timeout=10, headers=headers)
        if resp.status_code != 200:
            logger.debug('No peers or error fetching peers: %s', resp.status_code)
            return
        peers = resp.json()
        for p in peers:
            pub = p.get('public_key')
            allowed = p.get('allowed_ips')
            endpoint = p.get('endpoint')
            if not pub:
                continue
            cmd = ['wg', 'set', iface, 'peer', pub]
            if allowed:
                cmd += ['allowed-ips', allowed]
            if endpoint:
                cmd += ['endpoint', endpoint]
            try:
                subprocess.check_call(cmd)
                logger.info('Applied peer %s to %s', pub, iface)
            except Exception:
                logger.exception('Failed to apply peer %s', pub)
    except Exception:
        logger.exception('Error syncing peers')


def main():
    api_server = os.environ.get('API_SERVER_URL', 'http://localhost:8080')
    connector_id = os.environ.get('CONNECTOR_ID', 'agent-local')
    device_name = os.environ.get('DEVICE_NAME', 'device-01')

    # Start metrics server
    t = Thread(target=run_metrics_server, kwargs={'port': 9092}, daemon=True)
    t.start()

    # Generate keys (placeholder)
    keys = generate_keypair()

    device_info = {
        'device_name': device_name,
        'os_type': os.name,
        'os_version': 'unknown',
        'wireguard_public_key': keys['public_key'],
    }

    # WireGuard configuration from environment
    wg_iface = os.environ.get('WIREGUARD_INTERFACE', 'wg0')
    wg_address = os.environ.get('WIREGUARD_ADDRESS')  # e.g. 10.0.1.5/32
    wg_private = os.environ.get('WIREGUARD_PRIVATE_KEY')

    # OTA settings
    update_url = os.environ.get('UPDATE_CHECK_URL')
    update_hmac_secret = os.environ.get('UPDATE_HMAC_SECRET')

    # Configure WireGuard interface if requested
    if wg_private:
        ensure_wireguard(wg_iface, wg_private, address=wg_address)

    # Start update/check thread if configured
    def update_loop():
        if not update_url or not update_hmac_secret:
            return
        while True:
            try:
                logger.info('Checking for updates at %s', update_url)
                r = requests.get(update_url, timeout=15)
                if r.status_code == 200:
                    # Expect JSON: {"url": "https://.../artifact.tar.gz", "hmac": "hex"}
                    j = r.json()
                    artifact_url = j.get('url')
                    expected_hmac = j.get('hmac')
                    if artifact_url and expected_hmac:
                        art = requests.get(artifact_url, timeout=60)
                        if art.status_code == 200:
                            data = art.content
                            mac = hmac.new(update_hmac_secret.encode('utf-8'), data, hashlib.sha256).hexdigest()
                            if hmac.compare_digest(mac, expected_hmac):
                                # Save artifact for manual/automated install
                                path = '/opt/conduit/updates'
                                os.makedirs(path, exist_ok=True)
                                fname = os.path.join(path, f'artifact-{int(time.time())}.bin')
                                with open(fname, 'wb') as f:
                                    f.write(data)
                                logger.info('Downloaded and verified update to %s', fname)
                                # If cosign public key is present, also verify an accompanying signature if provided
                                sig_url = j.get('sig_url')
                                cosign_pub = '/opt/conduit/cosign.pub'
                                if sig_url and os.path.exists('/usr/local/bin/cosign') and os.path.exists(cosign_pub):
                                    try:
                                        sig_resp = requests.get(sig_url, timeout=30)
                                        if sig_resp.status_code == 200:
                                            sig_path = os.path.join(path, 'artifact.sig')
                                            with open(sig_path, 'wb') as sf:
                                                sf.write(sig_resp.content)
                                            # Verify using cosign verify-blob
                                            subprocess.check_call(['cosign', 'verify-blob', '--key', cosign_pub, '--signature', sig_path, fname])
                                            logger.info('cosign verification passed for %s', fname)
                                        else:
                                            logger.warning('Failed to download signature: %s', sig_resp.status_code)
                                    except Exception:
                                        logger.exception('cosign verification failed')
                            else:
                                logger.warning('Update HMAC mismatch')
                else:
                    logger.debug('No update available: %s', r.status_code)
            except Exception:
                logger.exception('Error checking updates')
            time.sleep(3600)

    Thread(target=update_loop, daemon=True).start()

    # Try to enroll periodically
    while True:
        success = enroll(api_server, connector_id, device_info)
        DEVICE_UP.set(1 if success else 0)
        # In production, backoff and handle network outages properly
        time.sleep(60)


if __name__ == '__main__':
    main()
