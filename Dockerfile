# syntax=docker/dockerfile:1

# ---- build ----
FROM rust:1.91-bookworm AS build
WORKDIR /app
COPY . .
# Cache mounts keep downloaded crates and compiled deps between builds.
# target/ lives in the cache, so the binary is copied out in the same step.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release -p graphmap-server \
    && cp target/release/graphmap-server /usr/local/bin/

# ---- runtime ----
FROM debian:bookworm-slim
RUN useradd --system --no-create-home graphmap
COPY --from=build /usr/local/bin/graphmap-server /usr/local/bin/
USER graphmap

# Graph CSVs are not baked in: mount them at /data.
ENV GRAPHMAP_DATA=/data \
    GRAPHMAP_ADDR=0.0.0.0:3000
EXPOSE 3000
CMD ["graphmap-server"]
