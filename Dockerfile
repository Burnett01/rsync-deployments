FROM alpine:3.25.0@sha256:69447917796609cfd4bc55d0e4989e311549510ca3c5ee4eb768e25dce5f78bc AS base

# Build-stage for own rsync wrapper (shim), to preserve quoted arguments
# and invoke rsync without shell evaluation.
# This is the first step migrating the action to Rust in the next major,
# while keeping backwards compatibility to v9, v10.
FROM base AS build

RUN apk add --no-cache cargo rust gcc musl-dev

WORKDIR /build

COPY rsync-shim/Cargo.toml rsync-shim/Cargo.lock ./
COPY rsync-shim/src ./src

RUN cargo test --locked && cargo build --locked --release

FROM base AS deps

# Add Alpine edge branch as tagged repository for rsync.
RUN printf '%s\n' \
    '@edge https://dl-cdn.alpinelinux.org/alpine/edge/main' \
    '@edge https://dl-cdn.alpinelinux.org/alpine/edge/community' \
    >> /etc/apk/repositories

# Install rsync from Alpine edge branch for latest upstream security patches.
# Other packages are installed from Alpine 3.25.0 branch.
RUN apk update && apk add --no-cache --upgrade 'rsync@edge>=3.5.2-r1' 'openssh-client-default@edge>=10.6_p2-r1' openssl busybox libgcc

RUN rm -rf /var/cache/apk/*

COPY docker-rsync/* /bin/
RUN chmod +x /bin/agent-* /bin/ssh-* /bin/hosts-*

FROM deps AS runtime

COPY --from=build /build/target/release/rsync-shim /usr/local/bin/rsync-shim

COPY entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh

ENTRYPOINT ["/entrypoint.sh"]
