#!/usr/bin/env bats

setup() {
    # Run the sourced deployment scripts with SSH and agent operations stubbed.
    for script in ssh-init hosts-init agent-start agent-stop hosts-clear; do
        echo ':' > "$BATS_TEST_TMPDIR/$script"
    done
    printf '%s\n' '#!/bin/sh' 'cat >/dev/null' > "$BATS_TEST_TMPDIR/agent-add"
    chmod +x "$BATS_TEST_TMPDIR/agent-add"

    # Create dummy rsync binary to capture its arguments
    printf '%s\n' '#!/bin/sh' 'echo "rsync $@"' > rsync
    chmod +x rsync

    PATH="$BATS_TEST_TMPDIR:$PWD:$PWD/docker-rsync:$PATH"
}

teardown() {
    rm -f rsync ssh-keyscan hosts-add
}

@test "fails if INPUT_REMOTE_PATH is empty" {
    export INPUT_REMOTE_PATH=" "
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 1 ]
    [[ "${output}" == *"can not be empty"* ]]
}

@test "includes legacy RSA switches when allowed" {
    export INPUT_LEGACY_ALLOW_RSA_HOSTKEYS="true"
    export INPUT_REMOTE_PATH="remote/"
    export INPUT_REMOTE_KEY="dummy"
    export INPUT_REMOTE_KEY_PASS="dummy"
    export GITHUB_ACTION="dummy"
    export INPUT_SWITCHES="-avz"
    export INPUT_REMOTE_PORT="22"
    export INPUT_RSH=""
    export INPUT_PATH=""
    export INPUT_REMOTE_USER="user"
    export INPUT_REMOTE_HOST="localhost.local"
    export GITHUB_WORKSPACE="/tmp"
    export DSN="user@localhost.local"
    export LOCAL_PATH="/tmp/"

    run busybox ash ./entrypoint.sh

    [[ "${output}" == *"rsync -avz -e ssh -o LogLevel=ERROR -o StrictHostKeyChecking=no -o HostKeyAlgorithms=+ssh-rsa -o PubkeyAcceptedKeyTypes=+ssh-rsa -p 22  -- /tmp/ user@localhost.local:remote/"* ]]
}

@test "does not include legacy RSA switches when not allowed" {
    export INPUT_LEGACY_ALLOW_RSA_HOSTKEYS="false"
    export INPUT_REMOTE_PATH="remote/"
    export INPUT_REMOTE_KEY="dummy"
    export INPUT_REMOTE_KEY_PASS="dummy"
    export GITHUB_ACTION="dummy"
    export INPUT_SWITCHES="-avz"
    export INPUT_REMOTE_PORT="22"
    export INPUT_RSH=""
    export INPUT_PATH=""
    export INPUT_REMOTE_USER="user"
    export INPUT_REMOTE_HOST="localhost.local"
    export GITHUB_WORKSPACE="/tmp"
    export DSN="user@localhost.local"
    export LOCAL_PATH="/tmp/"

    run busybox ash ./entrypoint.sh
    [[ "${output}" == *"rsync -avz -e ssh -o LogLevel=ERROR -o StrictHostKeyChecking=no  -p 22  -- /tmp/ user@localhost.local:remote/"* ]]
}

@test "includes STRICT_HOSTKEYS_CHECKING switches when allowed" {
    # Set a fake HOME dir
    local -r HOME="/tmp"

    export INPUT_LEGACY_ALLOW_RSA_HOSTKEYS="false"
    export INPUT_STRICT_HOSTKEYS_CHECKING="true"
    export INPUT_REMOTE_PATH="remote/"
    export INPUT_REMOTE_KEY="dummy"
    export INPUT_REMOTE_KEY_PASS="dummy"
    export GITHUB_ACTION="dummy"
    export INPUT_SWITCHES="-avz"
    export INPUT_REMOTE_PORT="22"
    export INPUT_RSH=""
    export INPUT_PATH=""
    export INPUT_REMOTE_USER="user"
    export INPUT_REMOTE_HOST="localhost.local"
    export GITHUB_WORKSPACE="/tmp"
    export DSN="user@localhost.local"
    export LOCAL_PATH="/tmp/"

    # Generate a mock key pair to test ssh-keyscan
    rm -f "$HOME/mockKeyPair" "$HOME/mockKeyPair.pub" \
    && ssh-keygen -t ed25519 -f "$HOME/mockKeyPair" -N '' -q -C '' \
    && mockPublicKey=$(< "$HOME/mockKeyPair.pub")

    # Create dummy ssh-keyscan binary to return $mockPublicKey
    echo "echo 'localhost.local $mockPublicKey #Mock 1'" > ssh-keyscan
    chmod +x ssh-keyscan

    # Create dummy hosts-add binary to capture its arguments
    echo 'echo "hosts-add $@"' > hosts-add
    chmod +x hosts-add
    
    run busybox ash ./entrypoint.sh

    [[ "${output}" == *"hosts-add localhost.local ssh-ed25519"* ]]
    [[ "${output}" == *"rsync -avz -e ssh -o LogLevel=ERROR -o UserKnownHostsFile=/tmp/.ssh/known_hosts -o StrictHostKeyChecking=yes  -p 22  -- /tmp/ user@localhost.local:remote/"* ]]
}

@test "does not includes STRICT_HOSTKEYS_CHECKING switches when not allowed" {
    export INPUT_LEGACY_ALLOW_RSA_HOSTKEYS="false"
    export INPUT_STRICT_HOSTKEYS_CHECKING="false"
    export INPUT_REMOTE_PATH="remote/"
    export INPUT_REMOTE_KEY="dummy"
    export INPUT_REMOTE_KEY_PASS="dummy"
    export GITHUB_ACTION="dummy"
    export INPUT_SWITCHES="-avz"
    export INPUT_REMOTE_PORT="22"
    export INPUT_RSH=""
    export INPUT_PATH=""
    export INPUT_REMOTE_USER="user"
    export INPUT_REMOTE_HOST="localhost.local"
    export GITHUB_WORKSPACE="/tmp"
    export DSN="user@localhost.local"
    export LOCAL_PATH="/tmp/"
    
    run busybox ash ./entrypoint.sh

    [[ "${output}" == *"rsync -avz -e ssh -o LogLevel=ERROR -o StrictHostKeyChecking=no  -p 22  -- /tmp/ user@localhost.local:remote/"* ]]
}

setup_deployment_inputs() {
    export INPUT_DEBUG="false"
    export INPUT_LEGACY_ALLOW_RSA_HOSTKEYS="false"
    export INPUT_STRICT_HOSTKEYS_CHECKING="false"
    export INPUT_KNOWN_HOSTS=""
    unset INPUT_LOG_LEVEL
    export INPUT_REMOTE_PATH="remote/"
    export INPUT_REMOTE_KEY="dummy"
    export INPUT_REMOTE_KEY_PASS="dummy"
    export GITHUB_ACTION="dummy"
    export INPUT_SWITCHES="-avz"
    export INPUT_REMOTE_PORT="22"
    export INPUT_RSH=""
    export INPUT_PATH=""
    export INPUT_REMOTE_USER="user"
    export INPUT_REMOTE_HOST="localhost.local"
    export GITHUB_WORKSPACE="/tmp"
}

setup_known_hosts() {
    setup_deployment_inputs
    export HOME="$BATS_TEST_TMPDIR"
    export PATH="$HOME:$PATH"
    mkdir -p "$HOME/.ssh"
    cp docker-rsync/hosts-add "$HOME/hosts-add"
    echo 'touch "$HOME/keyscan-called"' > "$HOME/ssh-keyscan"
    chmod +x "$HOME/hosts-add" "$HOME/ssh-keyscan"

    ssh-keygen -t ed25519 -f "$HOME/host_key" -N '' -q -C 'test'
    export INPUT_KNOWN_HOSTS
    INPUT_KNOWN_HOSTS=$(< "$HOME/host_key.pub")
}

@test "known_hosts enables strict checking even when strict_hostkeys_checking is false" {
    setup_known_hosts
    export INPUT_REMOTE_PORT="2222"

    run busybox ash ./entrypoint.sh
    [ "$status" -eq 0 ]
    [ "$(cat "$HOME/.ssh/known_hosts")" = "[localhost.local]:2222 $INPUT_KNOWN_HOSTS" ]
    [[ "$output" == *"-o UserKnownHostsFile=$HOME/.ssh/known_hosts -o StrictHostKeyChecking=yes"* ]]
    [ ! -e "$HOME/keyscan-called" ]
}

@test "known_hosts takes precedence over deprecated strict_hostkeys_checking" {
    setup_known_hosts
    export INPUT_STRICT_HOSTKEYS_CHECKING="true"

    run busybox ash ./entrypoint.sh
    [ "$status" -eq 0 ]
    [ "$(cat "$HOME/.ssh/known_hosts")" = "localhost.local $INPUT_KNOWN_HOSTS" ]
    [[ "$output" == *"-o UserKnownHostsFile=$HOME/.ssh/known_hosts -o StrictHostKeyChecking=yes"* ]]
    [ ! -e "$HOME/keyscan-called" ]
}

@test "passes log_level to SSH" {
    setup_deployment_inputs
    export INPUT_LOG_LEVEL="INFO"
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 0 ]
    [[ "$output" == *"rsync -avz -e ssh -o LogLevel=INFO "* ]]
}

@test "debug overrides the configured log_level" {
    setup_deployment_inputs
    export INPUT_LOG_LEVEL="INFO"
    export INPUT_DEBUG="true"
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 0 ]
    [[ "$output" == *"rsync -avz -e ssh -o LogLevel=DEBUG "* ]]
}

@test "debug traces deployment without logging the SSH key or passphrase" {
    setup_deployment_inputs
    export INPUT_DEBUG="true"
    export INPUT_REMOTE_KEY=$'first-key-line\nsecond-key-line'
    export INPUT_REMOTE_KEY_PASS="test-passphrase"

    run busybox ash ./entrypoint.sh
    [ "$status" -eq 0 ]
    [[ "$output" != *"first-key-line"* ]]
    [[ "$output" != *"second-key-line"* ]]
    [[ "$output" != *"$INPUT_REMOTE_KEY_PASS"* ]]
    [[ "$output" == *"+ rsync-shim "* ]]
}

@test "preserves quoted filters and literal paths as individual arguments" {
    setup_deployment_inputs
    export INPUT_SWITCHES="-az --exclude='.git/' --filter='- build files/*'"
    export INPUT_PATH='release folder/$(unused);*.js'
    export INPUT_REMOTE_PATH='release folder/$HOME/'
    cat > rsync <<'STUB'
#!/bin/sh
printf '<%s>\n' "$@"
STUB
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 0 ]
    [[ "$output" == *$'<-az>\n<--exclude=.git/>\n<--filter=- build files/*>\n<-e>'* ]]
    [[ "$output" == *$'<-->\n</tmp/release folder/$(unused);*.js>\n<user@localhost.local:release folder/$HOME/>'* ]]
}

@test "rejects malformed switch quoting before running rsync" {
    setup_deployment_inputs
    export INPUT_SWITCHES="--exclude='unfinished"
    run busybox ash ./entrypoint.sh
    [ "$status" -ne 0 ]
    [[ "$output" == *"invalid quoting in switches"* ]]
    [[ "$output" != *"rsync -"* ]]
}

@test "rejects invalid ports before agent setup" {
    setup_deployment_inputs
    for port in '' 0 65536 '22 23' '22x'; do
        export INPUT_REMOTE_PORT="$port"
        run busybox ash ./entrypoint.sh
        [ "$status" -eq 1 ]
        [[ "$output" == "Invalid remote_port" ]]
    done
}

@test "propagates the rsync exit code" {
    setup_deployment_inputs
    printf '%s\n' '#!/bin/sh' 'exit 23' > rsync
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 23 ]
}

@test "rejects ambiguous destinations before loading credentials" {
    setup_deployment_inputs
    for host in '-o' 'host:dir' 'user@host' 'one two'; do
        export INPUT_REMOTE_HOST="$host"
        run busybox ash ./entrypoint.sh
        [ "$status" -eq 1 ]
        [ "$output" = "Invalid remote_host" ]
    done
    export INPUT_REMOTE_HOST=localhost INPUT_REMOTE_USER='user:other'
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 1 ]
    [ "$output" = "Invalid remote_user" ]
}

@test "preserves @ in the remote username" {
    setup_deployment_inputs
    export INPUT_REMOTE_USER='user@example.com'
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 0 ]
    [[ "$output" == *"user@example.com@localhost.local:remote/"* ]]
}

@test "rsync does not inherit credentials" {
    setup_deployment_inputs
    cat > rsync <<'STUB'
#!/bin/sh
test -z "${INPUT_REMOTE_KEY+x}${INPUT_REMOTE_KEY_PASS+x}${SSH_PASS+x}"
STUB
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 0 ]
}

@test "startup failure clears hosts and only stops an agent with a PID" {
    setup_deployment_inputs
    unset SSH_AGENT_PID
    echo 'echo stop; exit 0' > "$BATS_TEST_TMPDIR/agent-stop"
    echo 'echo clear; exit 9' > "$BATS_TEST_TMPDIR/hosts-clear"
    echo 'exit 7' > "$BATS_TEST_TMPDIR/agent-start"
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 7 ]
    [ "$output" = clear ]

    echo 'SSH_AGENT_PID=123; exit 7' > "$BATS_TEST_TMPDIR/agent-start"
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 7 ]
    [ "$output" = $'stop\nclear' ]
}

@test "agent shutdown failure still clears hosts and fails a successful deployment" {
    setup_deployment_inputs
    echo 'export SSH_AGENT_PID=123' > "$BATS_TEST_TMPDIR/agent-start"
    cp docker-rsync/agent-stop "$BATS_TEST_TMPDIR/agent-stop"
    printf '%s\n' '#!/bin/sh' 'exit 8' > "$BATS_TEST_TMPDIR/ssh-agent"
    chmod +x "$BATS_TEST_TMPDIR/ssh-agent"
    echo 'echo clear' > "$BATS_TEST_TMPDIR/hosts-clear"
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 8 ]
    [[ "$output" == *clear ]]
}

@test "host cleanup failure only determines the status when deployment succeeded" {
    setup_deployment_inputs
    echo 'exit 9' > "$BATS_TEST_TMPDIR/hosts-clear"
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 9 ]

    printf '%s\n' '#!/bin/sh' 'exit 23' > rsync
    run busybox ash ./entrypoint.sh
    [ "$status" -eq 23 ]
}
