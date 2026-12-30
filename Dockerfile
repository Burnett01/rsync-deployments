# Base image.
FROM alpine:3.25.0@sha256:69447917796609cfd4bc55d0e4989e311549510ca3c5ee4eb768e25dce5f78bc AS base

# Build-stage.
FROM base AS build

RUN apk add --no-cache cargo rust gcc musl-dev

WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo test --locked && cargo build --locked --release

# Dependencies-stage.
FROM base AS deps

# Add Alpine edge branch as tagged repository for rsync.
RUN printf '%s\n' \
    '@edge https://dl-cdn.alpinelinux.org/alpine/edge/main' \
    '@edge https://dl-cdn.alpinelinux.org/alpine/edge/community' \
    >> /etc/apk/repositories

# Keep the release requirements from Alpine edge and use the base for other libraries.
RUN apk add --no-cache --upgrade \
    'rsync@edge>=3.5.2-r1' \
    'openssh-client-default@edge>=10.6_p2-r1' \
    libgcc

COPY --from=build /build/target/release/rsync-deploy /usr/local/bin/rsync-deploy

# Setup the required directories and users for the OpenSSH runtime.
# The Rust session creates its private files in /tmp.
RUN mkdir -p /runtime/etc /runtime/root /runtime/tmp && \
    chmod 700 /runtime/root && chmod 1777 /runtime/tmp && \
    echo 'root:x:0:0:root:/root:/sbin/nologin' > /runtime/etc/passwd && \
    echo 'root:x:0:' > /runtime/etc/group

# Collect the musl loader and shared libraries for this target architecture.
# Dereference symlinks so each requested library name works in the empty image.
RUN set -eu; \
    for file in /usr/local/bin/rsync-deploy /usr/bin/rsync \
                /usr/bin/ssh /usr/bin/ssh-agent /usr/bin/ssh-add; do \
        cp -L --parents "$file" /runtime; \
        ldd "$file" >> /tmp/linked; \
    done; \
    awk '$1 ~ /^\// {print $1} $3 ~ /^\// {print $3}' /tmp/linked > /tmp/libraries; \
    sort -u /tmp/libraries > /tmp/required; \
    test -s /tmp/required; \
    while read -r lib; do cp -L --parents "$lib" /runtime; done < /tmp/required

# Runtime-stage.
FROM scratch AS runtime

COPY --from=deps /runtime/ /

ENTRYPOINT ["/usr/local/bin/rsync-deploy"]
