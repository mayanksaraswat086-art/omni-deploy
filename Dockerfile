FROM rust:1.81-slim-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --package omni-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/omni-api /usr/local/bin/omni-api
COPY --from=builder /app/crates/omni-api/migrations /app/migrations
ENV CARGO_MANIFEST_DIR=/app
EXPOSE 3000 8080
CMD ["omni-api"]
