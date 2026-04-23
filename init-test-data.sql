-- Conduit sample tenant and user data
INSERT INTO tenants (name, domain) VALUES ('Example Tenant', 'example.com');

INSERT INTO users (tenant_id, email, display_name, oidc_sub, oidc_issuer, mfa_enabled)
SELECT id, 'user@example.com', 'Example User', 'oidc-sub-example', 'https://accounts.google.com', TRUE
FROM tenants
WHERE domain = 'example.com';

INSERT INTO devices (tenant_id, device_name, device_id, os_type, os_version, wireguard_public_key, health_status)
SELECT id, 'linux-workstation', 'linux-workstation-01', 'linux', '5.15.0-106-generic', 'example-public-key', 'healthy'
FROM tenants
WHERE domain = 'example.com';

INSERT INTO resources (tenant_id, name, resource_type, address, port, protocol)
SELECT id, 'private-api', 'l4', '192.168.1.100', 443, 'tcp'
FROM tenants
WHERE domain = 'example.com';

INSERT INTO policies (tenant_id, name, description, policy_text)
SELECT id, 'default-allow-user-device-resource', 'Allow example user on healthy Linux device to access private API.',
'allow(user.email == "user@example.com" && device.health_status == "healthy" && resource.name == "private-api")'
FROM tenants
WHERE domain = 'example.com';
