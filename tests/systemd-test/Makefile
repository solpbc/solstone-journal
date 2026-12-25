# Solstone install-integration test runner — see README.md for usage and
# operator runbook for the trade-off discussion.

IMAGE ?= solstone-systemd-test:latest
FEDORA_IMAGE ?= solstone-systemd-test:fedora
AFTER_LOGOUT_IMAGE ?= solstone-systemd-test:after-logout
CONTAINER_ENGINE ?= docker

.PHONY: build build-fedora build-after-logout smoke install after-logout after-logout-existing full local-thinking-install legacy-upgrade legacy-upgrade-v1022 release-crossover-v1022-deb release-crossover-v1022-rpm shell clean rebuild

build:
	$(CONTAINER_ENGINE) build -t $(IMAGE) .

build-fedora:
	docker build -f Dockerfile.fedora -t $(FEDORA_IMAGE) .

build-after-logout:
	$(CONTAINER_ENGINE) build -f Dockerfile.after-logout -t $(AFTER_LOGOUT_IMAGE) .

smoke: build
	IMAGE=$(IMAGE) ./run-test.sh smoke

install: build
	IMAGE=$(IMAGE) ./run-test.sh install

# Lingering starts off: a new journal outlives the login that installed it, and an
# account the system won't let choose is told what to run.
after-logout: build-after-logout
	IMAGE=$(AFTER_LOGOUT_IMAGE) CONTAINER_ENGINE=$(CONTAINER_ENGINE) ./run-after-logout.sh new
	IMAGE=$(AFTER_LOGOUT_IMAGE) CONTAINER_ENGINE=$(CONTAINER_ENGINE) ./run-after-logout.sh refused

# An update from PREVIOUS_DIST_DIR's journal, 2.0.121 or earlier, leaves the setting alone.
after-logout-existing: build-after-logout
	IMAGE=$(AFTER_LOGOUT_IMAGE) CONTAINER_ENGINE=$(CONTAINER_ENGINE) ./run-after-logout.sh existing

# Full path: also runs the model + Claude-skill installers. Slow.
full: build
	IMAGE=$(IMAGE) ./run-test.sh install full

# Portal-owned local-model installation through the resident user service.
# This is intentionally explicit: it downloads the full model/runtime payload.
local-thinking-install: build
	@test -n "$(LOCAL_THINKING_RECEIPT_DIR)" || { echo "LOCAL_THINKING_RECEIPT_DIR is required" >&2; exit 2; }
	IMAGE=$(IMAGE) LOCAL_THINKING_RECEIPT_DIR="$(LOCAL_THINKING_RECEIPT_DIR)" ./run-test.sh local-thinking-install

# Upgrade-over-legacy-state path: seed a legacy non-symlink wrapper, then
# assert solstone journal setup self-heals it through to a healthy service_identity.
legacy-upgrade: build
	IMAGE=$(IMAGE) ./run-test.sh legacy-upgrade

# Deterministic shaped-fixture proof of stop-before-publish ordering.
legacy-upgrade-v1022: build
	IMAGE=$(IMAGE) ./run-test.sh legacy-upgrade-v1022

# Public v1.0.22 wheels, native candidate package, real systemd service,
# failure/retry, lifecycle, downgrade, and teardown.
release-crossover-v1022-deb: build
	IMAGE=$(IMAGE) PACKAGE_FORMAT=deb ./run-release-crossover-v1022.sh

release-crossover-v1022-rpm: build-fedora
	IMAGE=$(FEDORA_IMAGE) PACKAGE_FORMAT=rpm ./run-release-crossover-v1022.sh

shell: build
	IMAGE=$(IMAGE) KEEP=1 ./run-test.sh shell

clean:
	-$(CONTAINER_ENGINE) rm -f solstone-systemd-test-run 2>/dev/null
	-docker rm -f solstone-systemd-v1022 2>/dev/null
	-$(CONTAINER_ENGINE) rmi $(IMAGE) 2>/dev/null
	-docker rmi $(FEDORA_IMAGE) 2>/dev/null
	-$(CONTAINER_ENGINE) rmi $(AFTER_LOGOUT_IMAGE) 2>/dev/null

rebuild: clean build
