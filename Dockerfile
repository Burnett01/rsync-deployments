FROM alpine:3.23.4@sha256:5b10f432ef3da1b8d4c7eb6c487f2f5a8f096bc91145e68878dd4a5019afde11 AS base

# Build-stage for own rsync wrapper (shim), to preserve quoted arguments
# and invoke rsync without shell evaluation.
# This is the first step migrating the action to Rust in the next major,
# while keeping backwards compatibility to current versions.
FROM base AS build

RUN apk add --no-cache cargo rust gcc musl-dev

WORKDIR /build

COPY rsync-shim/Cargo.toml rsync-shim/Cargo.lock ./
COPY rsync-shim/src ./src

RUN cargo test --locked && cargo build --locked --release

FROM base AS deps

RUN apk update && apk add --no-cache --upgrade rsync openssh openssl busybox libgcc

RUN rm -rf /var/cache/apk/*

COPY docker-rsync/* /bin/
RUN chmod +x /bin/agent-* /bin/ssh-* /bin/hosts-*

FROM deps AS runtime

COPY --from=build /build/target/release/rsync-shim /usr/local/bin/rsync-shim

COPY entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh

ENTRYPOINT ["/entrypoint.sh"]
