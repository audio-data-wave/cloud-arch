# Build: Node LTS (nodejs.org/dist/index.json -> v26.14.0, "Lithium").
FROM node:26.14.0-alpine AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build

# Serve: nginx stable (Docker Hub library/nginx -> 1.30.8).
FROM nginx:1.30.8-alpine

# Non-root nginx: it cannot write /run/nginx.pid, needs its own cache directory, and ignores `user`.
RUN addgroup -g 10001 app && \
    adduser -D -H -u 10001 -G app -s /sbin/nologin app && \
    sed -i -e '/^user /d' -e 's|^pid .*|pid /tmp/nginx.pid;|' /etc/nginx/nginx.conf && \
    chown -R 10001:10001 /var/cache/nginx

COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /app/dist /usr/share/nginx/html

# Numeric UID: Kubernetes runAsNonRoot cannot verify a user name
USER 10001:10001

EXPOSE 80
