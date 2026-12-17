FROM rust:1-slim-bookworm AS bangun
WORKDIR /src
COPY rust/Cargo.toml rust/Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && cargo build --release && rm -rf src
COPY rust/src ./src
RUN touch src/main.rs && cargo build --release

FROM node:22-slim AS vendor
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --omit=dev --ignore-scripts

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=bangun /src/target/release/linkku /usr/local/bin/linkku
COPY --from=vendor /app/node_modules/sortablejs node_modules/sortablejs
COPY --from=vendor /app/node_modules/chart.js/dist node_modules/chart.js/dist
COPY --from=vendor /app/node_modules/@fortawesome/fontawesome-free node_modules/@fortawesome/fontawesome-free
COPY package.json ./
COPY public ./public
ENV ASSETS_DIR=/app
CMD ["linkku"]
