# Security Policy

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | Yes |

## Reporting a vulnerability

Do not open a public issue for a security problem.
Use the **Report a vulnerability** button on the Security tab of
<https://github.com/CypherDev121/HyprlandCypher>, or email the maintainer listed on the
GitHub profile. Include the version, a description, and steps to reproduce.
You can expect an answer within 7 days.

## Security design

- The daemon listens on `127.0.0.1` only and checks the `Host` header.
- The IPC API accepts only whitelisted commands with validated arguments.
- The UI uses a strict Content Security Policy and never renders dynamic data as HTML.
- No secret is stored in the repository; VirusTotal uses the GitHub Actions secret
  `VT_API_KEY` only.

Read the full details in the wiki:
[Security and XSS](https://github.com/CypherDev121/HyprlandCypher/wiki/Security-and-XSS).
