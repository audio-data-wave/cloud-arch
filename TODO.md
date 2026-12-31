# Cloud-native project checklist



## Application
- [x] Frontend built by the team
- [x] At least one backend component built by the team (API, processing service)
- [x] At least one persistent storage system
- [x] Frontend and backend communicate (documented, e.g. HTTP)
- [x] Full flow: user input → processing → stored or displayed result
- [x] Frontend lets users enter or select data and see results
- [x] Frontend and backend have distinct, relevant responsibilities
- [ ] Separate containers and separate Kubernetes resources

Note: A complex business logic is not required.

Note: A purely static presentation page is not acceptable as a frontend.

Note: Extra components (async workers, processing services, messaging) are allowed but do not replace
the frontend.

Note: These do not count as team-built components: existing databases (PostgreSQL, MySQL, MongoDB),
messaging systems (Redis, RabbitMQ, Kafka), Prometheus, Grafana, Adminer, pgAdmin, Nginx or other
components without own logic, and open-source services without relevant changes.

Note: The lab app ticketing-api may be a reference or starting point, but unmodified or only
superficially extended it does not meet the requirements.

## Containers (each microservice)
- [x] Own Dockerfile
- [x] .dockerignore
- [x] Explicitly versioned image
- [x] Reproducible build
- [x] Non-root user
- [x] Smallest possible runtime image
- [x] Images in a registry the evaluator can access, or built locally by a documented command/script

Note: Using only the latest tag is not accepted.
Note: Multi-stage builds and minimal or distroless final images are recommended where the technology
allows.

## Kubernetes
- [x]  Dedicated namespace
- [x] Deployments for stateless components
- [x] StatefulSet or Deployment for stateful components
- [x] Services for internal communication
- [ ] Documented external access
- [ ] ConfigMap for non-sensitive config
- [x] Secret for credentials and sensitive data
- [x] PersistentVolumeClaim for data to keep
- [ ] Resource requests and limits
- [ ] Security context
- [ ] Readiness and liveness probes where relevant
- [ ] At least 2 replicas for one stateless component
- [ ] Rolling update strategy
- [ ] Rollback to a previous version

Note: Accepted for local demos: Ingress, NodePort, LoadBalancer (if the environment allows), or a
documented kubectl port-forward.
Note: No real passwords, tokens or personal credentials in the repository. Fake local credentials or
a documented way to supply them are fine.

## Helm
- [ ] Whole application installs from a Helm chart
- [ ] Chart.yaml and values.yaml
- [ ] Templates for all components
- [ ] Configurable images and tags
- [ ] Configurable replicas
- [ ] Configurable resources
- [ ] Configurable persistence
- [ ] Configurable probes
- [ ] Configurable observability components
- [ ] At least one extra values file
- [ ] End-to-end install with a short, reproducible set of commands

Note: Values that vary between installs must not be hardcoded in templates.
Note: Databases and other dependencies may be chart templates, Helm dependencies, or installed
separately if automated and clearly documented.
Note: Example extra files: values-demo.yaml, values-production.yaml, values-incident.yaml.

## Observability
- [ ] Own application metrics, at least 3 categories:
	- [ ] total requests
	- [ ] error rate
	- [ ] request duration
	- [ ] completed operations
	- [ ] processed
- [ ] Prometheus or equivalent collection
- [ ] ServiceMonitor or another documented integration
- [ ] Grafana dashboard with at least 3 relevant visualizations
- [ ] At least 1 SLI
- [ ] At least 1 SLO
- [ ] At least 1 alert rule
- [ ] PromQL (or equivalent) queries for SLI/SLO in the repository
- [ ] Traffic generator or load test script
- [ ] Logs clear enough to investigate an incident
- [ ] Chart installs ServiceMonitor, PrometheusRule and dashboard config

Note: A centralized log collection system is not mandatory.
Note: Kubernetes CPU and memory metrics are not enough on their own.
Note: Example metrics: total requests, error rate, request duration, completed operations, processed
or failed messages, queue size, active users or operations.
Note: Example SLO: during a controlled 5-minute test, at least 99% of requests succeed and p95 latency
stays below 500 ms.
Note: Prometheus and Grafana may be pre-installed in the cluster.

## Autoscaling
- [ ] HorizontalPodAutoscaler on at least one stateless component
- [ ] Resource requests set correctly (for CPU or memory based HPA)
- [ ] Show initial replica count
- [ ] Generate controlled load
- [ ] Show the tracked metric rising
- [ ] Show HPA activating
- [ ] Show replicas increasing
- [ ] Show recovery after load stops

Note: The live demo does not have to wait for the full default scale-down period. Recovery can be
explained from the configuration and observed metrics.

## Failure scenario
- [ ] One controlled, reproducible scenario from:
	- [ ] wrong readiness probe config
	- [ ] artificial latency
	- [ ] introduce error rate
	- [ ] overloading a microservice
	- [ ] temporary loss of communication between services
- [ ] Turned on and off by a script, extra Helm values file or a few documented commands
- [ ] Shows at least 2 of:
	- [ ] detection by metrics or alerts
	- [ ] faulty Pod removed from traffic
	- [ ] automatic Pod recreation
	- [ ] persistent data kept
	- [ ] service partly or fully available
	- [ ] return to working config
	- [ ] rollback to a stable version

Note: Large manual changes to code or infrastructure are not acceptable for switching the scenario.

## Repository docs
- [x] Architecture diagram
- [x] Responsibility of each component
- [ ] Demonstrated functional flow
- [ ] Justification of the communication method
- [ ] Persistent data description
- [ ] Build, install and test instructions
- [ ] Chosen SLI and SLO
- [ ] Failure scenario and expected behavior
- [ ] Each member's contribution

Note: README.md plus extra files in docs/ is enough. A separate report is not required.
Note: The recommended layout (services/, helm/, observability/, scripts/, docs/) may vary.

## Deliverables (deadline: 10 January 2027)
- [ ] Repository link
- [ ] Team member names
- [ ] Tag or release of the evaluated version
- [ ] Source code of own components
- [ ] Docker files
- [ ] Helm chart
- [ ] Build, test, load and incident scripts
- [ ] Dashboard and monitoring rules
- [ ] Complete documentation

Note: The evaluated version must stay available and unchanged during evaluation.

## Live demo (about 15 min + max 5 min questions)
- [ ] Before the demo: app not installed in the evaluation namespace
- [ ] Explain architecture and functional flow
- [ ] Run helm lint and helm template
- [ ] Install with Helm
- [ ] Show components, services and volumes
- [ ] Run a full functional flow
- [ ] Show app metrics and Grafana dashboard
- [ ] Show SLI, SLO and alert rule
- [ ] Generate traffic and trigger HPA
- [ ] Run the failure scenario and recovery
- [ ] Upgrade to a new version
- [ ] Check Helm history
- [ ] Roll back to the previous version
- [ ] Uninstall the app

Note: The Kubernetes cluster and Prometheus/Grafana may be prepared in advance.

Note: Screenshots or recordings are only a backup and do not fully replace the live demo.

Note: The assistant may ask any member to explain a component, interpret output or run a command.

Note: A feature that is in the repository but cannot be demonstrated may score for implementation,

but not fully for the demo.

Note: CI/CD, service mesh, public cloud deployment, complex authentication, public TLS and centralized
logging are not mandatory. They do not make up for missing mandatory requirements.
