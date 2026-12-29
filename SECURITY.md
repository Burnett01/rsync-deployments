# Security Policy

The Docker image and code quality are regularly checked for vulnerabilities and CVEs by Snyk and CodeQL.

Additionally, we run linter and BATS suite tests to ensure stable compatibility.

## Supported Versions

The following versions are currently being supported with security updates:

| Version | Supported          | Rsync version          | Alpine version          | Support Until  |
| ------- | ------------------ | ------------------ | ------------------ | ------------------ | 
| (``v10``) 10.0.1  | :white_check_mark: | >= 3.5.2-r1 | 3.25.0 | LTS Dec, 30th 2029 |
| 10.0.0  | ⚠️ SUPERSEDED *(by 10.0.1)* | >= 3.5.2-r1 | 3.25.0 | LTS Dec, 30th 2029 |
| (``v9``) 9.0.5  | :white_check_mark: | >= 3.5.2-r1 | 3.24.4 | Jan, 8th 2028 |
| 9.0.4  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.5.2-r1 | 3.24.4 | Jan, 8th 2028 |
| 9.0.3  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.5.1-r0 | 3.24.3 | Jan, 8th 2028 |
| 9.0.2  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.5.1-r0 | 3.24.2 | Jan, 8th 2028 |
| 9.0.1  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.5.0-r0 | 3.24.1 | Jan, 8th 2028 |
| 9.0.0  | ⚠️ SUPERSEDED *(by 9.0.5)* | >= 3.4.3-r1 | 3.24.1 | Apr, 1st 2027 |
| (``v8``) 8.0.6  | ⚠️ ESU | >= 3.4.1-r1 | 3.23.4 | Apr, 1st 2027 ([esu notice](https://github.com/Burnett01/rsync-deployments/discussions/120)) |
| 8.0.5  | ⚠️ SUPERSEDED *(by 8.0.6)* | >= 3.4.1-r1 | 3.23.4 | Apr, 1st 2027 |
| 8.0.4  | :x: EOL | >= 3.4.1-r1 | 3.23.3 | † Dec, 6th 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/120)) |
| 8.0.3  | :x: EOL | >= 3.4.1-r1 | 3.23.2 | † Dec, 6th 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/120)) |
| 8.0.2  | :x: EOL | >= 3.4.1-r1 | 3.23.0 | † Dec, 6th 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/120)) |
| 8.0.1  | :x: EOL | >= 3.4.1-r1 | 3.23.0 | † Apr, 1st 2026 |
| 8.0.0  | :x: EOL (due to regression #90) | >= 3.4.1-r1 | 3.23.0 | † Dec, 6th 2025 |
| 7.1.0  | :x: EOL | >= 3.4.1-r0 | 3.22.1 | † June, 1st 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/96)) |
| 7.0.2   | :x: EOL | >= 3.4.0-r0 | 3.22.1 | † June, 1st 2026 ([eol notice](https://github.com/Burnett01/rsync-deployments/discussions/96)) |
| 7.0.1   | :x: EOL | < 3.4.0 | 3.22.1 | † Dec, 6th 2025 |
| 7.0.0   | :x: EOL | < 3.4.0| 3.19.1 | † Dec, 6th 2025 |
| 6.x   | :x: EOL |< 3.4.0| 3.17.2 | † 2024 |
| 5.x   | :x: EOL |< 3.4.0| 3.11 - 3.14.1 - 3.15 - 3.16 - 3.17.2 | † 2024 |
| 4.x   | :x: EOL |< 3.4.0| 3.11 |  † |
| 3.0   | :x: EOL |< 3.4.0| N/A | † |
| 2.0   | :x: EOL               |< 3.4.0| Ubuntu | † |
| 1.0   | :x: EOL               |< 3.4.0| Ubuntu | † |

### Terminology

DEPRECATED = Close to EOL (support: yes | security: yes | new features: no)

SUPERSEDED = Replaced by a newer security patch version within the same major version (vX). (support: yes | security: no | new features: no)

EOL = End of life (support: no | security: no | new features: no)

ESU = Extended support (support: yes | security: yes | new features: no)

## Release cycles

Our aim is to follow the [Alpine Linux release cycles](https://alpinelinux.org/releases/).

Whenever a new Alpine version is released, we will release a new action version.

You can indicate the Alpine minor-version in our major-version number:

| Alpine Version | Action Version |
| ------- | ------------------ |
| 3.**24**.4  | **9**.0.4 |
| 3.**24**.3  | **9**.0.3 |

You can indicate the Alpine patch-version in our patch-version number:

| Alpine Version | Action Version |
| ------- | ------------------ |
| 3.24.**4**  | 9.0.**4** |
| 3.24.**3**  | 9.0.**3** |

If we release an OOB patch for a specific package update, our minor-version number increases:

| Alpine Version | Action Version |
| ------- | ------------------ |
| 3.24.4  | 9.**1**.4 |
| 3.24.3  | 9.**2**.3 |

**Note:** This is subject to change because we want to align our versioning with Alpines versioning.

## Reporting a Vulnerability

You can report a vulnerability by creating an issue.
