# rsync deployments

[![CI - Validating, Linting, Testing](https://github.com/Burnett01/rsync-deployments/actions/workflows/ci-validating-linting-testing.yml/badge.svg)](https://github.com/Burnett01/rsync-deployments/actions/workflows/ci-validating-linting-testing.yml) 
[![Snyk Docker Vulnerability Scan](https://github.com/Burnett01/rsync-deployments/actions/workflows/snyk-docker-vulnerability-scan.yml/badge.svg)](https://github.com/Burnett01/rsync-deployments/actions/workflows/snyk-docker-vulnerability-scan.yml) 
[![CodeQL](https://github.com/Burnett01/rsync-deployments/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/Burnett01/rsync-deployments/actions/workflows/github-code-scanning/codeql) 
[![Dependabot Updates](https://github.com/Burnett01/rsync-deployments/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/Burnett01/rsync-deployments/actions/workflows/dependabot/dependabot-updates)


This Rust cross-platform GitHub Action deploys local files located in [`path`](#inputs) (relative to  `GITHUB_WORKSPACE`),<br>to a remote folder via rsync over ssh. 

Use this action in a CI/CD workflow which leaves deployable code in `GITHUB_WORKSPACE`,
such [actions/checkout](https://github.com/actions/checkout).

The base/build-image of this action is very small and based on Alpine (no cache). 

The runtime-image is from scratch (no distro) which results in a safe non-shell environment.

Alpine version: [3.25.0](https://alpinelinux.org/posts/alpine-3.25.0-released/) | Rsync version: [3.5.2-r1](https://download.samba.org/pub/rsync/NEWS#3.5.2) | Rust version: 1.85

### Current Version: v27 (27.0.0-preview)

### Release channels:

| Version | Purpose          | Runtime  |  Docs  | Immutable  |
| ------- | ------------------ | ------------------ | ------------------ | ------------------ |
|**``@v27`` (``@latest``) (current LTS)** | **pointer to 27.MINOR.PATCH** | **Rust** | **x** | **no**|
| ``@27.0.0-preview``  | 27.MINOR.PATCH |  |  | yes |
| ``@v10`` (previous LTS)  | pointer to 10.MINOR.PATCH | Shell (ash) | x | no |
| ``@10.0.1``  | 10.MINOR.PATCH |  | | yes |
| ``@v9`` (maintenance) | pointer to 9.MINOR.PATCH | Shell (ash) | x | no |
| ``@9.0.5``  | 9.MINOR.PATCH | | | yes |
| ``@v8`` (ESU)  | pointer to 8.MINOR.PATCH | Shell (ash) | x | no |
| ``@8.0.6``  | 8.MINOR.PATCH | | | yes |

Check [SECURITY.md](SECURITY.md) for support cycles.

---

## Get started / How it works

This action needs secret variables for the ssh public host key, host, port, user and private key of your key pair. The public key part should be added to the authorized_keys file on the server that receives the deployment. The secret variables should be set in the Github secrets section of your org/repo.

> Always use secrets when dealing with sensitive inputs!

### 1. Install Rsync on your server, if not done yet.

**Ubuntu/Debian:**
```bash
sudo apt-get update && sudo apt-get install rsync
```

*[Learn more - Install Rsync](#missing-rsync-on-remote-host)*

### 2. Get the public host key of your ssh server:

```sh
cat /etc/ssh/ssh_host_ed25519_key.pub
# ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI... user@server
```

and store the output of the public host key in a Github secret (e.g. `REMOTE_HOST_KEYS`).

*[Learn more - Key Pinning](#pinning-trusted-host-keys-known_hosts)*

Also store the host, port, user and private key of your key pair in a Github secret (e.g. `REMOTE_HOST`, `REMOTE_PORT`, `REMOTE_USER`, `REMOTE_PRIVATE_KEY`).

*[Learn more - Key setup](#1-ssh-key-setup)*

### 3. Configure the action:

```yml
name: DEPLOY
on:
  push:
    branches:
    - master
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v7
    - name: Deployment
      uses: burnett01/rsync-deployments@v27
      with:
        switches: --archive --verbose --compress       # ex: --dry-run, --delete, ...
        path: src/                                     # ex: results in ${{ github.workspace }}/src/
        remote_path: ${{ secrets.REMOTE_PATH }}        # ex: /var/www/html/
        known_hosts: ${{ secrets.REMOTE_HOST_KEYS }}   # ex: example.com ssh-ed25519 AAAAC3NzaC1lZ...
        remote_host: ${{ secrets.REMOTE_HOST }}        # ex: example.com
        remote_port: ${{ secrets.REMOTE_PORT }}        # ex: 22
        remote_user: ${{ secrets.REMOTE_USER }}        # ex: ubuntu
        remote_key: ${{ secrets.REMOTE_PRIVATE_KEY }}  # ex: -----BEGIN OPENSSH PRIVATE KEY...
```

**Done.**

### Or Set up with an agent
<details>
<summary>Prompt for Claude, Codex, Cursor, Github Copilot</summary>

> Set up `Burnett01/rsync-deployments@v27` in my GitHub Actions workflow. Review my repository structure, identify the deployment directory, and configure secure SSH deployment using GitHub Secrets and pinned host keys. Follow the action’s README, ask me for any missing deployment details, and explain which secrets I need to configure.
</details>

---

## Inputs

| Input | Description | Default |
| --- | --- | --- |
| `switches`* | Rsync flags, eg: `-avzr --delete`, [Guide](#advanced-rsync-switchesflagsoptions) | — |
| `path` | The local source path, relative to `GITHUB_WORKSPACE`. | `''` (entire workspace) |
| `remote_path`* | The deployment target path, eg ``/var/www/`` | — |
| `known_hosts`** | Trusted SSH host keys, one per line. [Pinning guide](#pinning-trusted-host-keys-known_hosts) | `''` |
| `remote_host`* | The remote host | — |
| `remote_port` | The remote port. | `22` |
| `remote_user`* | The remote user | — |
| `remote_key`* | The remote ssh private key | — |
| `remote_key_pass` | The remote ssh private key passphrase (if any) | `''` |
| `allow_insecure_host_key` | Set to `true` to skip server verification when `known_hosts` is empty. A supplied pin always takes precedence. | `false` |
| `legacy_allow_rsa_hostkeys` | Enables support for legacy RSA host keys on OpenSSH 8.8+. ("true" / "false") | `false` |
| `rsh` | Custom remote shell SSH parameters via Rsync. | `''` |
| `log_level` | Sets the ssh log-level that is passed via the rsh switch. ("INFO", "ERROR", "FATAL", [more](https://linux.die.net/man/5/ssh_config)) | `ERROR` |
| `debug` | Whether to enable debug output. ("true" / "false"). If enabled, log_level is set to "DEBUG". | `false` |

``* = Required inputs``

``** = Required unless explicitly disabled via allow_insecure_host_key: true``

## Example usage

For simplicity, we are using `REMOTE_*` as the secret variables throughout the examples.

> Always use secrets when dealing with sensitive inputs!

**Simple:**

```yml
name: DEPLOY
on:
  push:
    branches:
    - master
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v7
    - name: Deployment
      uses: burnett01/rsync-deployments@v27
      with:
        switches: --archive --verbose --compress       # ex: --dry-run, --delete, ...
        path: src/                                     # ex: results in ${{ github.workspace }}/src/
        remote_path: ${{ secrets.REMOTE_PATH }}        # ex: /var/www/html/
        known_hosts: ${{ secrets.REMOTE_HOST_KEYS }}   # ex: example.com ssh-ed25519 AAAAC3NzaC1lZ...
        remote_host: ${{ secrets.REMOTE_HOST }}        # ex: example.com
        remote_port: ${{ secrets.REMOTE_PORT }}        # ex: 22
        remote_user: ${{ secrets.REMOTE_USER }}        # ex: ubuntu
        remote_key: ${{ secrets.REMOTE_PRIVATE_KEY }}  # ex: -----BEGIN OPENSSH PRIVATE KEY...
```

**Advanced (with filters etc) use ``switches``:**

See [here](#advanced-rsync-switchesflagsoptions) for available flags.

```yml
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v7
    - name: Deployment
      uses: burnett01/rsync-deployments@v27
      with:
        switches: --archive --verbose --compress --delete --exclude="" --include="" --filter=""
        [...redacted...]
```

**With Passphrase protected private key:**

```yml
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v7
    - name: Deployment
      uses: burnett01/rsync-deployments@v10
      with:
        [...redacted...]
        remote_key: ${{ secrets.REMOTE_PRIVATE_KEY }} # ex: -----BEGIN OPENSSH PRIVATE KEY...
        remote_key_pass: ${{ secrets.REMOTE_PRIVATE_KEY_PASS }} # ex: your_key_password
```

---

## Pinning trusted host keys (known_hosts)

The action checks the server against the keys you supply and fails if
they are missing or do not match.
Only use `allow_insecure_host_key: true` in isolated tests where you accept
the risk of connecting to an impersonated server.

Get the public host key on the server itself (not over the network):

```sh
cat /etc/ssh/ssh_host_ed25519_key.pub
# ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI... user@server
```

Store the output in a secret (e.g. `REMOTE_HOST_KEYS`) and pass it to the action:

```yml
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v7
    - name: Deployment
      uses: burnett01/rsync-deployments@v27
      with:
        [...redacted...]
        known_hosts: ${{ secrets.REMOTE_HOST_KEYS }}
```

Accepted formats, one entry per line (blank lines and lines starting with `#` are ignored):

- Bare key, e.g. `ssh-ed25519 AAAAC3...`. It is bound to `remote_host` (and `remote_port`, if not 22) automatically.
- Full known_hosts line, e.g. `example.com ssh-ed25519 AAAAC3...` or a hashed `|1|...` line. Used as is, so the host part must match `remote_host`.

Multiple keys (e.g. ed25519 and ecdsa) can be listed on separate lines.

---

## Legacy RSA Hostkeys support for OpenSSH Servers >= 8.8+

If your remote OpenSSH Server still uses RSA hostkeys, then you have to
manually enable legacy support for this by using ``legacy_allow_rsa_hostkeys: "true"``.

```yml
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v7
    - name: Deployment
      uses: burnett01/rsync-deployments@v27
      with:
        [...redacted...]
        legacy_allow_rsa_hostkeys: "true"
```

See [#49](https://github.com/Burnett01/rsync-deployments/issues/49) and [#24](https://github.com/Burnett01/rsync-deployments/issues/24) for more information.

**Note:** Only use this if necessary. It's recommended to upgrade your remote OpenSSH server instead.

---

## Advanced Rsync switches/flags/options

Use trusted workflow configuration for `switches` and `rsh`. Both allow options
that can run programs. Keep the destination, credentials, host keys and paths
under trusted control too.

**Never pass raw event metadata into a deployment!**

The action splits `switches` using shell-style quotes and escapes, then invokes
rsync directly. For example, `--filter="- build files/*"` stays one argument.
There is no local shell expansion of variables, globs or command substitutions.
Paths are passed literally to rsync. Remove any extra shell quotes embedded in
path values. Rsync and SSH still interpret their own options and remote syntax.

For advanced rsync configuration options and switches, refer to the [rsync manual](https://linux.die.net/man/1/rsync).

---

## Troubleshooting

### SSH Permission Denied Errors

If you encounter "Permission denied (publickey,password)" errors, here are the most common solutions:

#### 1. SSH Key Setup

Ensure your SSH key pair is correctly generated and configured:

```bash
# Generate a new SSH key pair (recommended: Ed25519 or RSA 4096-bit)
ssh-keygen -t ed25519 -C "deploy@yourproject" -f ~/.ssh/deploy_yourproject -N ""
# OR for RSA:
ssh-keygen -t rsa -b 4096 -C "deploy@yourproject" -f ~/.ssh/deploy_yourproject -N ""
```

**Important Steps:**
- Add the **public key** (`.pub` file) to your server's `~/.ssh/authorized_keys`
- Add the **private key** (without `.pub` extension) to GitHub Secrets as `REMOTE_PRIVATE_KEY`
- Ensure correct file permissions on your server:
  ```bash
  chmod 700 ~/.ssh
  chmod 600 ~/.ssh/authorized_keys
  ```

For detailed information on creating and managing SSH keys, see [GitHub's SSH Key Guide](https://docs.github.com/en/authentication/connecting-to-github-with-ssh/generating-a-new-ssh-key-and-adding-it-to-the-ssh-agent).

#### 2. ``remote_path`` permissions

Make sure the ``remote_user`` has write access to ``remote_path``.

See: https://github.com/Burnett01/rsync-deployments/issues/81#issuecomment-3308152891

#### 3. Firewall / GitHub Actions IP Restrictions

If your remote server has firewall restrictions:

- **Option A:** Whitelist [GitHub Actions IP ranges](https://docs.github.com/en/actions/using-github-hosted-runners/about-github-hosted-runners#ip-addresses) (Azure-based)
- **Option B:** Use self-hosted runners on your server (recommended for strict firewall environments)

### Excluding files/folders (eg .git) 

By default, rsync copies dot files and folder if present at ``path:``. To exclude them, you can use the ``--exclude`` switch:

```yml
switches: -avzr --delete --exclude='.git/'
```

Other common exclusions:
```yml
switches: -avzr --delete --exclude='.git/' --exclude='node_modules/' --exclude='.env'
```

More advanced examples:

- https://github.com/Burnett01/rsync-deployments/issues/5#issuecomment-667589874
- https://github.com/Burnett01/rsync-deployments/issues/16
- https://github.com/Burnett01/rsync-deployments/issues/71
- https://github.com/Burnett01/rsync-deployments/issues/52

### Missing rsync on Remote Host

If the action fails with "rsync: command not found" or similar errors, rsync is not installed on your remote server. Install it using your system's package manager:

**Ubuntu/Debian:**
```bash
sudo apt-get update && sudo apt-get install rsync
```

**CentOS/RHEL/Rocky/AlmaLinux:**
```bash
sudo yum install rsync
# OR on newer versions:
sudo dnf install rsync
```

**Alpine Linux:**
```bash
sudo apk add rsync
```

---

## Acknowledgements

+ From version v1 to v10 this project was a fork of [Contention/rsync-deployments](https://github.com/Contention/rsync-deployments)

+ From version v4 to v10 this project was using docker-rsync [JoshPiper/rsync-docker](https://github.com/JoshPiper/rsync-docker)

+ Special thanks to Willie Zhang ([@NotWeelee](https://github.com/NotWeelee)) for helping improve security.

---

## Media & Pingback

This action was featured in multiple blogs across the globe:

> Disclaimer: The author & co-authors are not responsible for the content of the site-links below.

- https://hosting.xyz/wiki/hosting/other/github-actions/

- https://www.alexander-palm.de/2025/07/22/sichere-rsync-deployments-mit-github-actions-und-rrsync/

- https://lab.uberspace.de/howto_automatic-deployment/

- https://blog.devops.dev/setting-up-an-ubuntu-instance-for-nodejs-apps-in-ovh-cloud-using-nginx-pm2-github-actions-7618c768d081

- https://elijahverdoorn.com/2020/04/14/automating-deployment-with-github-actions/

- https://www.vektor-inc.co.jp/post/github-actions-deploy/

- https://webpick.info/automatiser-avec-github-actions/

- https://matthias-andrasch.eu/blog/2021/tutorial-webseite-mittels-github-actions-deployment-zu-uberspace-uebertragen-rsync/

- https://jishuin.proginn.com/p/763bfbd38928

- https://cloud.tencent.com/developer/article/1786522

