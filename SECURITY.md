# Security

Please avoid posting vulnerabilities, credentials, device serial numbers, or unredacted logs in public issues. Once the repository has GitHub private vulnerability reporting enabled, use its Security tab to contact maintainers privately. If it is not enabled, contact a maintainer through the contact method published on the repository profile before sharing details.

The desktop app connects to the OpenRGB SDK on loopback. OpenRGB server configuration, device drivers, and operating-system permissions are managed separately. The optional tray action for restarting a Windows service requests elevation.

Optional boot recovery installs a separate LocalService process through Windows elevation. Its executable is administrator-protected; authenticated loopback IPC accepts a bounded set of lighting commands. Credentials remain in the protected local service configuration and must never be shared in diagnostics. The current Beta has one managing Windows account per PC. See [service architecture](docs/SERVICE.md) for data and permission boundaries.
