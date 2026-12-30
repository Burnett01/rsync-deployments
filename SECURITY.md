# Security Policy

The Docker image and code quality are regularly checked for vulnerabilities and CVEs by Snyk and CodeQL.

Additionally, we run linter and BATS suite tests to ensure stable compatibility.

## Supported Versions

| Version | Status | Rsync  | Runtime   | Support | Security Updates | Feature Updates |
| ------- | ------- | ------- | ------- | ------- | ------- | ------- | 
| (``v27``) 27.0.0  | :white_check_mark: CURRENT LTS | >= 3.5.2-r1 | Rust 1.85 | Dec, 30th 2029 | Yes | Yes |
| (``v10``) 10.0.1  | :white_check_mark: PREVIOUS LTS | >= 3.5.2-r1 | Alpine 3.25.0 | Dec, 30th 2029 | Yes | Yes |
| 10.0.0  | ⚠️ SUPERSEDED *(by 10.0.1)* | >= 3.5.2-r1 | Alpine 3.25.0 | Dec, 30th 2029 | No | No |
| (``v9``) 9.0.5  | :white_check_mark: MAINTENANCE | >= 3.5.2-r1 | Alpine 3.24.4 | Jan, 8th 2028 | Yes | Yes |
| 9.0.4  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.5.2-r1 | Alpine 3.24.4 | Jan, 8th 2028 | No | No |
| 9.0.3  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.5.1-r0 | Alpine 3.24.3 | Jan, 8th 2028 | No | No |
| 9.0.2  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.5.1-r0 | Alpine 3.24.2 | Jan, 8th 2028 | No | No |
| 9.0.1  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.5.0-r0 | Alpine 3.24.1 | Jan, 8th 2028 | No | No |
| 9.0.0  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.4.3-r1 | Alpine 3.24.1 | Apr, 1st 2027 | No | No |
| (``v8``) 8.0.6  | ⚠️ ESU | >= 3.4.1-r1 | Alpine 3.23.4 | Apr, 1st 2027 ([esu notice](https://github.com/Burnett01/rsync-deployments/discussions/120)) | Yes | No |
| 8.0.5  | ⚠️ SUPERSEDED *(by 8.0.6)* | >= 3.4.1-r1 | Alpine 3.23.4 | Apr, 1st 2027 | No | No |
| 8.0.4  | :x: EOL | >= 3.4.1-r1 | Alpine 3.23.3 | † Dec, 6th 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/120)) | No | No |
| 8.0.3  | :x: EOL | >= 3.4.1-r1 | Alpine 3.23.2 | † Dec, 6th 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/120)) | No | No |
| 8.0.2  | :x: EOL | >= 3.4.1-r1 | Alpine 3.23.0 | † Dec, 6th 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/120)) | No | No |
| 8.0.1  | :x: EOL | >= 3.4.1-r1 | Alpine 3.23.0 | † Apr, 1st 2026 | No | No |
| 8.0.0  | :x: EOL (due to regression #90) | >= 3.4.1-r1 | Alpine 3.23.0 | † Dec, 6th 2025 | No | No |
| 7.1.0  | :x: EOL | >= 3.4.1-r0 | Alpine 3.22.1 | † June, 1st 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/96)) | No | No |
| 7.0.2   | :x: EOL | >= 3.4.0-r0 | Alpine 3.22.1 | † June, 1st 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/96)) | No | No |
| 7.0.1   | :x: EOL | < 3.4.0 | Alpine 3.22.1 | † Dec, 6th 2025 | No | No |
| 7.0.0   | :x: EOL | < 3.4.0| Alpine 3.19.1 | † Dec, 6th 2025 | No | No |
| 6.x   | :x: EOL |< 3.4.0| Alpine 3.17.2 | † 2024 | No | No |
| 5.x   | :x: EOL |< 3.4.0| Alpine 3.11 - 3.14.1 - 3.15 - 3.16 - 3.17.2 | † 2024 | No | No |
| 4.x   | :x: EOL |< 3.4.0| Alpine 3.11 |  † | No | No |
| 3.0   | :x: EOL |< 3.4.0| Alpine N/A | † | No | No |
| 2.0   | :x: EOL               |< 3.4.0| Ubuntu | † | No | No |
| 1.0   | :x: EOL               |< 3.4.0| Ubuntu | † | No | No |

### Terminology

CURRENT LTS = The latest long term supported version.

PREVIOUS LTS = The previous long term supported version.

MAINTENANCE = The version has reached maintenance.

DEPRECATED = The version is deprecated and receives support and security updates, but no feature updates.

SUPERSEDED = The version was replaced by a newer security patch version within the same major version (vX). It receives support, but no security and no feature updates. Do not use.

EOL = The version has reached end of life. It receives no support, no security updates and no feature updates. Do not use.

ESU = The version is passed end of life but deemed as extended support. It receives support and security updates, but no feature updates.

## Reporting a Vulnerability

You can report a vulnerability by creating an issue.
