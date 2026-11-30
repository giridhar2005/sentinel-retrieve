FROM rust:1.100 AS builder
WORKDIR /app
COPY . .
RUN cargo build --release -p sentinel-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/sentinel-server /usr/local/bin/sentinel-server
ENV RUST_LOG=sentinel_server=info
EXPOSE 8080
ENTRYPOINT ["sentinel-server"]
