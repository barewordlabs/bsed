# Security Policy

## Reporting a vulnerability

Carve parses and patches untrusted binary inputs. If you discover a security
issue (such as a parser crash, unbounded allocation/memory exhaustion, path
traversal during extraction or in-place patching, or symlink/TOCTOU bug),
please report it privately via GitHub Security Advisories:

https://github.com/barewordlabs/carve/security/advisories/new

Please include a minimal reproducer (command line, pattern/rule, and input
bytes) if possible. We will acknowledge reports promptly and coordinate a fix
before public disclosure.
