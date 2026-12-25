# syntax=docker/dockerfile:1
# @flext-generated: full
# === SECTION: header (managed) ===
# Source: template (base/tests/fixtures/ci/docker/alpine.Dockerfile.j2)
# Free: no
# End SECTION: header
# Clean-machine proof: project bootstrap + canonical make verbs on Alpine. (musl, POSIX /bin/sh at runtime; bash installed for the project scripts).
FROM alpine:3.21

# === SECTION: base packages (managed) ===
# Source: template (distro-specific seed contract)
# The seed is the whole host contract: curl fetches mise, git is what uv shells
# out to for the flext-infra git+https requirement (uv embeds no git of its
# own), and make invokes the verbs. bash is for the project scripts.
# libstdc++ is musl-specific: node links against libstdc++.so.6 at
# runtime, so on Alpine it installs cleanly and then fails with "Error loading
# shared library". Glibc images ship it in the base system.
# The container user is declared once; every later reference, HOME included,
# derives from this ARG. Stages built FROM this one inherit it.
ARG RUNNER_USER=runner
RUN apk add --no-cache \
      bash build-base ca-certificates curl git make libstdc++ \
    && addgroup -S "${RUNNER_USER}" \
    && adduser -S -G "${RUNNER_USER}" "${RUNNER_USER}"
# End SECTION: base packages

# === SECTION: native mise bootstrap (managed) ===
# Source: template (clean-machine native mise provisioning)
# The image ships no mise: `make setup` acquires the pinned bootstrap release
# itself (the generated Makefile's official-installer acquisition, downloaded
# to a file over TLS 1.2+), then provisions the pinned github:jdx/mise release
# plus every tool from the committed mise.lock, all as the unprivileged
# RUNNER_USER that owns its data directory.
ENV HOME=/home/${RUNNER_USER}
ENV XDG_DATA_HOME=${HOME}/.local/share \
    XDG_CACHE_HOME=${HOME}/.cache \
    XDG_STATE_HOME=${HOME}/.local/state
ENV PATH="${XDG_DATA_HOME}/mise/shims:${PATH}"
WORKDIR /workspace
RUN --mount=type=bind,source=.,target=/source,ro \
    cp -R /source/. /workspace/ \
    && chown -R "${RUNNER_USER}:${RUNNER_USER}" /workspace
COPY --from=git --chown=${RUNNER_USER}:${RUNNER_USER} . /workspace/.git/
USER ${RUNNER_USER}
# Git metadata may arrive from a checkout or a committed bare snapshot.
# Bind its machine-local worktree path to this container; only the bare
# input needs an index and the files omitted by the Docker build context.
RUN metadata_bare="$(git --git-dir=/workspace/.git rev-parse --is-bare-repository)" \
    && git config --file /workspace/.git/config core.bare false \
    && git config --file /workspace/.git/config core.worktree /workspace \
    && if [ "$metadata_bare" = true ]; then \
         git read-tree HEAD \
         && git ls-files --deleted -z | git checkout-index -z --stdin; \
       fi
# End SECTION: native mise bootstrap

# === SECTION: bootstrap proof (managed) ===
# Source: template (clean-machine bootstrap through the canonical verb)
# The image exists to PROVE that a clean machine can bootstrap this project
# with nothing but the declared toolchain. It therefore runs the canonical
# setup verb directly: any non-zero status fails the build.
# The setup RUN receives GitHub's credential only through a BuildKit secret.
# Never persist build credentials in ARG, ENV, layers, or image configuration.
# The build forwards the runner's GITHUB_ACTIONS so the verb detects CI
# natively (ADR-037); no context parameter is passed.
ARG GITHUB_ACTIONS
RUN --mount=type=secret,id=github_token,env=GITHUB_TOKEN,required=true \
    make setup
# End SECTION: bootstrap proof

ENTRYPOINT []
CMD ["/bin/bash", "-lc", "make help"]
