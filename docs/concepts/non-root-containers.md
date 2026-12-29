# Non-root containers

> Concept note for the microservice images. Not a decision record.


## Why

A container runs as root unless its image or its runtime configuration sets another user. By default, that root
is the same user (UID 0) as root on the host. If an attacker takes over the application, running as non-root
limits what they can do next:

- **Inside the container**: they cannot install packages, change system files or replace the application binary.
- **Towards the host**: if they escape the container, they do not arrive on the host as root.
- **Towards the kernel**: the process normally holds no Linux capabilities (pieces of root's power, such as
  changing file ownership).

Kubernetes can also enforce it: with `runAsNonRoot: true`, it refuses to start a container that runs as root.

Running as non-root does not prevent the attack itself. The attacker still reaches everything the application can
reach, such as its credentials, database and network.


## In this project

The microservice images create a user with UID and GID `10001` and switch to it:

```dockerfile
USER 10001:10001
```

- **Why a number, not a name**: Kubernetes cannot verify from a name that the user is not root.
- **Why `10001`**: it is a convention, not a requirement. It is unlikely to match an existing user in the image or
  on the host.
- **Consequence**: the services cannot write to `/app`. A service that needs to write files must get a directory
  or volume that UID `10001` can write to.
