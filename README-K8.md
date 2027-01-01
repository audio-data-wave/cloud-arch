- cluster: `audio-data-wave`
- namespace: `iot-platform`


> [!WARNING]
>
> Files inside `./k8-server/manifests/` are NOT intended to be edited by hand.
> If you manually uptdate them, you are doing something wrong.
> As all of them must be derived from `docker-compose.server.yml`

## Bootstrap


> Run everything from project root. All commands can be re-run.

- first time only: set the passwords in `.env.k8-secrets` and replace every `<...>` in `.env.kompose`
```sh
cp -n .env.k8-secrets.example .env.k8-secrets
```

- create cluster (skip if already created):
```sh
kind create cluster --name audio-data-wave
kubectl cluster-info --context kind-audio-data-wave
```

- doker compose -> K8 manifests (overwrites `k8-server/manifests/`, don't edit it by hand):
```sh
(rm k8-server/manifests/* && export $(grep -v '^#' .env.kompose | xargs) && kompose convert -f docker-compose.server.yml -n iot-platform -o ./k8-server/manifests)
```

> Service or volume added / removed in docker compose? Update `resources:` in `k8-server/kustomization.yaml`.
> Kompose doesn't delete old files, remove them by hand.

- create namespace:
```sh
kubectl apply -f ./k8-server/manifests/iot-platform-namespace.yaml
```

- secrets:
```sh
kubectl create secret generic app-secrets -n iot-platform \
  --from-env-file=.env.k8-secrets \
  --dry-run=client -o yaml | kubectl apply -f -
```

- deploy (`./k8-server/kustomization.yaml` maps the secrets to each service):
```sh
kubectl apply -k ./k8-server
```
```sh
kubectl get pods -n iot-platform
```

- only after changing a secret:
```sh
kubectl rollout restart deployment -n iot-platform
```

> Postgres reads `POSTGRES_PASSWORD` only when its volume is empty. Otherwise, also change it with `ALTER USER`.

## Mapping ports on local machine

```sh
kubectl port-forward svc/<service> 8080:80 -n <namespace> > /dev/null 2>&1 &

kubectl port-forward svc/frontend 4000:4000 -n iot-platform > /dev/null 2>&1 &
kubectl port-forward svc/rustfs 4001:4001 -n iot-platform > /dev/null 2>&1 &
kubectl port-forward svc/kafka-ui 4002:4002 -n iot-platform > /dev/null 2>&1 &
kubectl port-forward svc/audio-gateway 4003:4003 -n iot-platform > /dev/null 2>&1 &
kubectl port-forward svc/core-backend 4004:4004 -n iot-platform > /dev/null 2>&1 &
kubectl port-forward svc/hls-server 4005:4005 -n iot-platform > /dev/null 2>&1 &
```

## Testing on local stack

> Use K8 from images built locally with `docker-compose.develop.yml`

```sh
docker compose -f docker-compose.develop.yml build
kind load docker-image --name audio-data-wave \
  data-wave-audio-gateway:latest-debian \
  data-wave-core-backend:latest-debian \
  data-wave-audio-disk-saver:latest-debian \
  data-wave-hls-server:latest-debian \
  data-wave-frontend:latest
kubectl apply -k ./k8-local
```


## Commands for troubleshooting

```sh
kubectl apply -f ./k8-server/manifests/iot-platform-namespace.yaml
kubectl get pods -n <namespace>
kubectl get services -n <namespace>

kubectl logs --follow svc/<service> -n <namespace>

kubectl logs -f <pod-name-...> -n <namespace>

kubectl get deployments -n <namespace>
kubectl get deployments -n iot-platform
```



## Tear down clean-up

```sh
# Equivalent to `docker compose down` (data will NOT be deleted)
kubectl delete all --all -n <namespace>
kubectl delete all --all -n iot-platform


# Equivalent to `docker compose down -v`
kubectl delete namespace <namespace>
kubectl delete namespace iot-platform
```

```sh
kind delete cluster --name audio-data-wave
```


```sh
kubectl delete secret app-secrets -n iot-platform
```