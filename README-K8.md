- project root:
```sh
export $(grep -v '^#' .env.k8 | xargs)
kompose convert -f docker-compose.server.yml -n server -o ./k8-manifests
```

> kompose convert -f docker-compose.yml -n `<namespace>` -o ./k8-manifests

- `./k8-manifests`:
```sh
kind create cluster --name cloud-arch
kubectl apply -f server-namespace.yaml
kubectl apply -f . -n server
```

## Mapping ports on local machine

```sh
kubectl port-forward svc/<service> 8080:80 -n <namespace> > /dev/null 2>&1 &

kubectl port-forward svc/frontend 4000:4000 -n server > /dev/null 2>&1 &
kubectl port-forward svc/rustfs 4000:4000 -n server > /dev/null 2>&1 &
kubectl port-forward svc/kafka-ui 4002:4002 -n server > /dev/null 2>&1 &
kubectl port-forward svc/core-backend 4003:4003 -n server > /dev/null 2>&1 &
kubectl port-forward svc/audio-gateway 4004:4004 -n server > /dev/null 2>&1 &
kubectl port-forward svc/hls-server 4005:4005 -n server > /dev/null 2>&1 &
```

## Commands for troubleshooting

```sh
kubectl apply -f server-namespace.yaml
kubectl get pods -n <namespace>
kubectl get services -n <namespace>

kubectl logs --follow svc/<service> -n <namespace>
```


## Tear down clean-up

```sh
kind delete cluster --name cloud-arch
```