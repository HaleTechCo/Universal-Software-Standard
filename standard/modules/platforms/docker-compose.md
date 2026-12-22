# Docker Compose

- **Prefix:** COMPOSE
- **Kind:** module
- **Applies when:** platform.docker-compose

This module covers projects that ship or document Docker Compose files: how a
file names its images, how each service is hardened, which ports it publishes
and where its secrets come from. Compose is the module's subject, so the module
names Compose attributes directly. It uses no vendor profile and names no tool
without one. The attributes were checked against the Compose Specification,
which carries no version number (read 2026-11-24), and against the Docker
Engine documentation and source of the same date. The hardening rules
(USS-COMPOSE-002 to USS-COMPOSE-005) and the shutdown rule (USS-COMPOSE-008)
judge each service that a command in a document for users starts (the README,
an install guide, or a deployment guide). They judge it in each Compose profile
that such a command turns on, whoever built its image, and also when the
document offers it for evaluation or a trial. A Compose file that only the
contributor guide names, for local development, is judged by USS-COMPOSE-001,
USS-COMPOSE-006 and USS-COMPOSE-007. Each rule is judged on the service
definitions that remain after Compose merges the files that the command names
(`-f` files, `include`, `extends` and the default override file). Dockerfiles
and `docker run` instructions are outside this module: the CIS Docker
Benchmark rules of the Deployment hardening area cover them (USS-HRD-001 and
USS-HRD-002). The core rules that this module does not refine apply as
written.

## Images

### USS-COMPOSE-001: Pin each third-party image by digest

- **Level:** MUST
- **Applies when:** uses-container-images
- **Category:** Safety
- **Refines:** USS-SUP-004
- **Verify:** In each Compose file in the repository, each service that has no
  `build` section and whose image is not one that the project's own build
  publishes has an `image` value that names a digest: `@sha256:` followed by 64
  hexadecimal digits, with or without a tag before the `@` (`redis@sha256:...`
  and `redis:7@sha256:...` pass). An image that the project builds itself (the
  service has a `build` section, or the repository's own build publishes the
  image) is outside this rule. A value with a tag only, or with neither a tag
  nor a digest, fails. An `image` value written with a variable passes only when
  the default in the variable names a digest (`${IMAGE:-redis@sha256:...}`); a
  variable with no default fails. A known-bad fixture (conventions section 8)
  is not judged.
- **References:** Compose Specification, services, `image` (read 2026-11-24)

Each third-party `image:` in a Compose file that is not a known-bad fixture MUST
name a digest (`@sha256:...`). A third-party image is one that the project does
not build.

**Rationale:** A tag names whatever image its owner last pushed to it, so the
same Compose file can start different software on two days. A digest names one
image, so the file starts the image that was reviewed.

## Hardening

### USS-COMPOSE-002: Harden each service

- **Level:** MUST
- **Applies when:** ships-container-image
- **Category:** Safety
- **Refines:** USS-HRD-002
- **Verify:** Take each service that a command in a document for users (the
  README, an install guide, or a deployment guide) starts, in each Compose
  profile that such a command turns on, whoever built its image, also when the
  document offers it for evaluation or a trial. A file that only the
  contributor guide names, for local development, is not judged here. Each of
  these holds, or the setting that breaks it is a needed right (USS-HRD-002). A
  service for which neither is true fails. A missing limit (7), or one of `-1`,
  is never a needed right.
  (1) Non-root: `user` is set and is neither `root` nor a UID of 0 (a name, a
  UID, or either followed by `:` and a group passes); or `user` is not set and
  the user that the image sets (`USER` in its Dockerfile, shown by `docker
  image inspect` as `Config.User`) is set and is neither `root` nor 0.
  (2) Capabilities dropped: `cap_drop` lists `ALL`.
  (3) Capabilities added with a reason: each entry of `cap_add` has a comment
  on its own line or on the line above it that says why the service needs that
  capability. An entry that Docker does not grant by default, such as
  `SYS_ADMIN` or `ALL`, is also a needed right. A service with no `cap_add`
  passes.
  (4) `security_opt` has the entry `no-new-privileges`, `no-new-privileges=true`
  or `no-new-privileges:true`.
  (5) `privileged` is not `true`.
  (6) `network_mode`, `pid` and `ipc` are not `host`.
  (7) Limits: the service has a memory limit (`mem_limit` or
  `deploy.resources.limits.memory`) and a PID limit (`pids_limit` or
  `deploy.resources.limits.pids`), and neither limit is `-1`.
- **References:** CIS Docker Benchmark v1.9.0, section 5, Level 1; Compose
  Specification, services, `user`, `cap_add`, `cap_drop`, `security_opt`,
  `privileged`, `network_mode`, `pid`, `ipc`, `mem_limit`, `pids_limit` and
  `deploy.resources` (read 2026-11-24); Docker Engine, `parseSecurityOpt` in
  `daemon/daemon_unix.go` (read 2026-11-24); Docker documentation, Running
  containers: Runtime privilege and Linux capabilities (read 2026-12-21);
  CWE-250

Each service that a command in a document for users starts MUST be hardened in
all of these ways: it runs as a non-root user; it drops all capabilities and
adds back only the capabilities it needs, each with a comment that gives the
reason; it sets `no-new-privileges`; it is not `privileged`; it uses no host
network, PID or IPC namespace; and it has finite memory and PID limits (a value
of `-1` means no limit). The one exception is a needed right (USS-HRD-002). An
added capability that Docker does not grant by default has to be one.

**Rationale:** A process that runs as root with every capability, or that
shares the host's namespaces, can do far more to the host after a flaw than a
process that has been given only what it needs. `no-new-privileges` stops a
program in the container from gaining rights through a set-user-ID file, and
the two limits keep one runaway service from taking the host's memory or
process table. A reason next to each added capability lets a reviewer judge
whether it is still needed. Some functions need more, such as a VPN that changes
the network of the host.

### USS-COMPOSE-003: Mount the root filesystem read-only

- **Level:** SHOULD
- **Applies when:** ships-container-image
- **Category:** Safety
- **Refines:** USS-HRD-003
- **Verify:** Take each service that a command in a document for users (the
  README, an install guide, or a deployment guide) starts, in each Compose
  profile that such a command turns on, whoever built its image, also when the
  document offers it for evaluation or a trial. A file that only the
  contributor guide names, for local development, is not judged here. Each sets
  `read_only: true`. Then start the service as the documentation says and use
  it for its documented tasks: it works, and each path that it writes to (found
  from the errors when a write fails) is a `tmpfs` entry or a volume of that
  service (a named volume or a bind mount). A service with a writable root
  filesystem, or one that writes to a path that is not declared, fails. A
  service is exempt when its writable root filesystem is a needed right
  (USS-HRD-002).
- **References:** Compose Specification, services, `read_only`, `tmpfs` and
  `volumes` (read 2026-11-24); Docker documentation, `docker container run`,
  `--read-only` (read 2026-11-24); CIS Docker Benchmark v1.9.0, section 5,
  Level 1

Each service that a command in a document for users starts SHOULD set
`read_only: true`, with a `tmpfs` or a volume for each path that it writes. A
service is exempt when its writable root filesystem is a needed right
(USS-HRD-002).

**Rationale:** An attacker who runs code in the container cannot change the
software or plant tools on a filesystem that is read-only. Listing each place
that the service writes also tells operators what to back up.

### USS-COMPOSE-004: Define a health check

- **Level:** MUST
- **Applies when:** ships-container-image and is-network-service
- **Category:** Reliability
- **Refines:** USS-OBS-003
- **Verify:** Take each service that a command in a document for users (the
  README, an install guide, or a deployment guide) starts, in each Compose
  profile that such a command turns on, whoever built its image, also when the
  document offers it for evaluation or a trial. A file that only the
  contributor guide names, for local development, is not judged here. A
  long-running service is one that keeps running to serve requests or do
  continuous work; a service that runs a task and exits (a migration or a
  set-up step, which the documentation or the file shows by `restart: "no"` or
  by a `depends_on` entry with `condition: service_completed_successfully` on
  it) is not. Each long-running service has a health check. That is a
  `healthcheck` attribute with a `test`, or a check that its image sets.
  `Config.Healthcheck` in `docker image inspect` shows the second, and a `Test`
  of `NONE` there is no check. A service with a `test` of `NONE`, or with
  `disable: true`, has no health check, whatever its image sets. A long-running
  service with no health check fails.
- **References:** Compose Specification, workload specification, `healthcheck`
  and `depends_on` (read 2026-12-21); Dockerfile reference, `HEALTHCHECK` (read
  2026-12-21)

Each long-running service that a command in a document for users starts MUST
have a health check. The service sets it with `healthcheck`, or its image sets
it and the service does not turn it off. A long-running service keeps running to
serve requests or do continuous work; a service that runs a task and exits is
not one.

**Rationale:** Compose reports the health of a service from its check, and
another service can wait for it with `depends_on` and `condition:
service_healthy`. A service with no check is reported as running even when it
hangs. The endpoints or commands that the check calls are USS-OBS-003. A check
in exec form (`["CMD", ...]`) that runs the software's own command needs no
shell in the image.

### USS-COMPOSE-005: Do not mount the Docker socket

- **Level:** MUST NOT
- **Applies when:** ships-container-image
- **Category:** Safety
- **Refines:** USS-HRD-002
- **Verify:** Take each service that a command in a document for users (the
  README, an install guide, or a deployment guide) starts, in each Compose
  profile that such a command turns on, whoever built its image, also when the
  document offers it for evaluation or a trial. A file that only the contributor
  guide names, for local development, is not judged here. Look at its `volumes`,
  in the short syntax (`source:target`) and in the long syntax (`type: bind`
  with a `source`). No source is a path whose last part is `docker.sock` (the
  daemon's default socket is `/var/run/docker.sock`). No source is a directory
  that holds the socket: `/`, `/var/run`, or `/run`. The service does not set
  `use_api_socket: true`. A service that does either passes only when that
  setting is a needed right (USS-HRD-002). Its comment names control of the host
  as the risk. A filter between the service and the socket is not needed. Any
  other service that does either fails.
- **References:** CIS Docker Benchmark v1.9.0, section 5, Level 1; Compose
  Specification, services, `volumes` and `use_api_socket` (read 2026-11-24);
  Docker documentation, `dockerd`, daemon socket (read 2026-11-24); OWASP
  Docker Security Cheat Sheet, Rule #1 (read 2026-12-21); CWE-250

A service that a command in a document for users starts MUST NOT mount the
Docker daemon's socket, with a volume (of the socket or of a directory that
holds it) or with `use_api_socket`. The one exception is such a setting that is
a needed right (USS-HRD-002). For example, a product that finds containers by
itself needs the socket. A proxy with fixed routes does not.

```yaml
services:
  proxy:
    volumes:
      # The product gives each new container a route, so it reads the Docker
      # API. Risk: an attacker in this container controls the host.
      - /var/run/docker.sock:/var/run/docker.sock:ro
```

**Rationale:** Whoever can write to the daemon's socket can start a container
that mounts the host's filesystem, so a service with the socket has the rights
of root on the host. A read-only mount does not change that, because the service
can still send every command to the daemon. The daemon's own documentation says
that access to the default socket needs root or membership of the `docker`
group.

## Secrets and ports

### USS-COMPOSE-006: Keep secrets out of Compose files

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SEC-004
- **Verify:** Read each Compose file in the repository, and each file that it
  names in `env_file` or in a `file` source of a top-level `secrets` entry when
  the repository holds that file. None holds a secret value, judged as
  USS-SEC-004 judges a secret. Look at `environment`, `env_file` files,
  `build.args`, `command`, `entrypoint`, `labels` and the `secrets` entries. A
  value taken from the environment of the host (`${DB_PASSWORD}`, or a `secrets`
  entry with `environment` or `external`), from a `secrets` entry whose `file`
  the repository does not hold, or from an environment file that the repository
  does not hold passes.
- **References:** Compose Specification, services, `env_file` and `secrets`,
  and the top-level `secrets` element (read 2026-11-24); CWE-798

A Compose file in the repository MUST NOT hold a secret value. Secrets come
from Compose `secrets` or from an environment file that the repository does not
hold.

**Rationale:** A Compose file is committed and copied with the repository, so a
password in it reaches everyone who can read the repository and stays in its
history. The Compose `secrets` element hands a secret to the service as a file
from a source outside the file.

### USS-COMPOSE-007: Bind each published port to a stated address

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SEC-002
- **Verify:** In each Compose file in the repository, each entry of `ports` of
  each service names a host address. In the short syntax
  (`[HOST:]CONTAINER[/PROTOCOL]`), `HOST` has an address before the port:
  `127.0.0.1:8001:8001`, `[::1]:6001:6001` and `0.0.0.0:8080:80` pass, and
  `"3000"` and `"8000:8000"` fail. In the long syntax, `host_ip` is set. A value
  written with a variable passes only when the default in the variable is an
  address (`${BIND_ADDR:-127.0.0.1}:8080:80`); a variable with no default
  fails. An entry under `expose` is not a published port and is not judged. A
  known-bad fixture (conventions section 8) is not judged.
- **References:** Compose Specification, services, `ports` (read 2026-11-24);
  Docker documentation, Port publishing and mapping (read 2026-11-24); Docker
  documentation, Packet filtering and firewalls (read 2026-11-24)

Each published port MUST name the host address that it binds to, such as
`127.0.0.1:5432:5432`. An address of `0.0.0.0` states the choice too.

**Rationale:** Docker publishes a port on all host addresses when the entry
names none, and a published port is reachable from outside the host, past the
rules of a host firewall such as ufw. The file then opens a service to the
network without anyone having chosen it. Naming the address makes each exposed
port a decision that a reviewer can see.

## Shutdown

### USS-COMPOSE-008: Stop each service within its grace period

- **Level:** MUST
- **Applies when:** is-network-service
- **Category:** Reliability
- **Refines:** USS-OBS-006
- **Verify:** Take each service that runs the project's own software and that
  a command in a document for users (the README, an install guide, or a
  deployment guide) starts, in each Compose profile that such a command turns
  on, whoever built its image, also when the document offers it for evaluation
  or a trial. A file that only the contributor guide names, for local
  development, is not judged here. A long-running service is one that keeps
  running to serve requests or do continuous work; a service that runs a task
  and exits (a migration or a set-up step, which the documentation or the file
  shows by `restart: "no"` or by a `depends_on` entry with `condition:
  service_completed_successfully` on it) is not. Each long-running service has
  a `stop_grace_period` (10 seconds when it is not set) that is longer than the
  shutdown time limit that the documentation gives (USS-OBS-006). A grace
  period that is not longer than the time limit fails.
- **References:** Compose Specification, services, `stop_grace_period` (read
  2026-12-07)

Each long-running service that runs the project's own software and that a
command in a document for users starts MUST have a stop grace period longer
than the software's shutdown time limit.

**Rationale:** When the grace period ends, the container engine kills the
process. A drain that takes longer than the grace period is cut off, and the
requests in flight are lost, which USS-OBS-006 is there to prevent.
