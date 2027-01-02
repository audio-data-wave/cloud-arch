# Build: Node LTS (nodejs.org/dist/index.json -> v26.14.0, "Lithium").
FROM node:26.14.0-alpine@sha256:454d0b047f8c94058fee4e5c4c05c6ff84eb61989321c334cbb6f343f295a9eb AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build

# Serve: nginx stable (Docker Hub library/nginx -> 1.30.8).
FROM nginx:1.30.8-alpine@sha256:8eb04fe3b385090e9aa02961f77398ad09b6bf33ab07f6669a5bb7acce22c0d3

# Non-root nginx: it cannot write /run/nginx.pid, needs its own cache directory, and ignores `user`.
RUN addgroup -g 10001 app && \
    adduser -D -H -u 10001 -G app -s /sbin/nologin app && \
    sed -i -e '/^user /d' -e 's|^pid .*|pid /tmp/nginx.pid;|' /etc/nginx/nginx.conf && \
    chown -R 10001:10001 /var/cache/nginx /etc/nginx/conf.d

# Upstream defaults are for Docker Compose; Kubernetes overrides them (k8/kustomization.yaml)
ENV NGINX_ENTRYPOINT_LOCAL_RESOLVERS=1 \
    NGINX_ENVSUBST_FILTER="^(NGINX_LOCAL_RESOLVERS|HLS_UPSTREAM|CORE_UPSTREAM)$" \
    HLS_UPSTREAM=http://hls-server:8080 \
    CORE_UPSTREAM=http://core-backend:8080
COPY nginx.template.conf /etc/nginx/templates/default.conf.template
COPY --from=build /app/dist /usr/share/nginx/html

# Numeric UID: Kubernetes runAsNonRoot cannot verify a user name
USER 10001:10001

EXPOSE 80
