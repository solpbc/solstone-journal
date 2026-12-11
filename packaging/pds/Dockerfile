FROM rust:1.97-bookworm@sha256:0e2bcaef56d041a486784e54104a81aebe0da44bd03019bd70bc0401e42e4a97 AS engine
ENV CARGO_BUILD_JOBS=2
COPY REVISION /source-revision
COPY migrated-member.patch /migrated-member.patch
RUN set -eu; revision="$(cat /source-revision)"; git init /src; cd /src; \
    git fetch --depth=1 https://tangled.org/ngerakines.me/atproto-crates "$revision"; \
    git checkout --detach FETCH_HEAD; test "$(git rev-parse HEAD)" = "$revision"; \
    git apply /migrated-member.patch; \
    patch_digest="$(sha256sum /migrated-member.patch)"; \
    BUILD_REV="$revision.journal.${patch_digest%% *}" cargo build --locked --release -p atproto-pds --bin pds --features clap,smtp,hickory-dns; \
    mkdir /out; cp target/release/pds /out/pds; cp crates/atproto-pds/LICENSE /out/LICENSE

FROM ubuntu:24.04@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391
RUN apt-get update && apt-get install -y --no-install-recommends \
    age ca-certificates curl iproute2 jq libarchive-tools nftables openssl util-linux stunnel4 && rm -rf /var/lib/apt/lists/* \
    && install -d -o 65532 -g 65532 -m 700 /data
COPY --from=engine /out/ /opt/pds/
COPY REVISION manage network /opt/pds/
RUN chmod 0555 /opt/pds/manage /opt/pds/network && touch /data/unused && chown 65532:65532 /data/unused
USER 65532:65532
ENV PDS_BIND=0.0.0.0 PDS_PORT=4800 PDS_DATA_DIRECTORY=/data/state/store \
    PDS_PRODUCTION=true PDS_DURABILITY_PROFILE=sql PDS_INVITE_REQUIRED=true \
    PDS_ACCEPTING_MIGRATIONS=false PDS_DPOP_NONCE_REQUIRED=true PDS_TRUSTED_PROXY_HOPS=1 \
    PDS_RECOVERY_KEY_RESET=true PDS_DID_PLC_URL=https://plc.directory PDS_CRAWLERS=https://relay1.us-east.bsky.network,https://relay1.us-west.bsky.network \
    PDS_BSKY_APP_VIEW_DID=did:web:api.bsky.app PDS_BSKY_APP_VIEW_URL=https://api.bsky.app
HEALTHCHECK --interval=5s --timeout=3s --start-period=10s CMD ["/opt/pds/manage","health"]
ENTRYPOINT ["/opt/pds/manage"]
CMD ["serve"]
