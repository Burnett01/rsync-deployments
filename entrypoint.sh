#!/bin/sh

set -eu

echo "::warning title=ESU-WARNING::Version 8.0.6 is in extended support until April 1, 2027. See https://github.com/Burnett01/rsync-deployments/security/policy"

# Validate action parameters.
source params-validate

# Isolate creds from child processes.
export -n INPUT_REMOTE_KEY INPUT_REMOTE_KEY_PASS

# Initialize SSH and known hosts.
source ssh-init
source hosts-init

# Trap to always cleanup on exit.
trap 'source agent-cleanup "$?"' EXIT

# Start the SSH agent and load key.
source agent-start "$GITHUB_ACTION"
echo "$INPUT_REMOTE_KEY" | SSH_PASS="$INPUT_REMOTE_KEY_PASS" agent-add
unset INPUT_REMOTE_KEY INPUT_REMOTE_KEY_PASS

if [ "${INPUT_DEBUG:-false}" = "true" ]; then
    set -x
fi

# Variables.
LEGACY_RSA_HOSTKEYS=""
if [ "${INPUT_LEGACY_ALLOW_RSA_HOSTKEYS:-false}" = "true" ]; then
    LEGACY_RSA_HOSTKEYS="-o HostKeyAlgorithms=+ssh-rsa -o PubkeyAcceptedKeyTypes=+ssh-rsa"
fi

STRICT_HOSTKEYS_CHECKING="-o StrictHostKeyChecking=no"
if [ "${INPUT_STRICT_HOSTKEYS_CHECKING:-false}" = "true" ]; then
    STRICT_HOSTKEYS_CHECKING="-o UserKnownHostsFile=$HOME/.ssh/known_hosts -o StrictHostKeyChecking=yes"

    key="$(ssh-keyscan -p "$INPUT_REMOTE_PORT" "$REMOTE_HOST" 2>/dev/null | sed '/^#/d')" || key=""
    if [ -n "$key" ]; then
        # fingerprint verification
        echo "$key" | ssh-keygen -lf -
        # add to known hosts
        echo "$key" | while IFS= read -r line; do hosts-add "$line"; done
    else
        echo "Warning: failed to fetch host key for $INPUT_REMOTE_HOST" >&2
        exit 1
    fi
fi

RSH="ssh $STRICT_HOSTKEYS_CHECKING $LEGACY_RSA_HOSTKEYS -p $INPUT_REMOTE_PORT $INPUT_RSH"
LOCAL_PATH="$GITHUB_WORKSPACE/$INPUT_PATH"
DSN="$INPUT_REMOTE_USER@$INPUT_REMOTE_HOST"

# Deploy.
rsync-shim "$RSH" "$LOCAL_PATH" "$DSN:$INPUT_REMOTE_PATH"
