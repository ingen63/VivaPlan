# #501: Web version as container: nginx without root and the static files of `make web`, nothing else.
# Build: make web-image (docs/WEBVERSION-BETRIEB.md; development: docs/ENTWICKLUNG.md).
#   build context        the folder of the web version (target/web)
#   context `container`  this folder
# The digest fixes the base image for all architectures. Renew both parts together: docs/ENTWICKLUNG.md.
FROM nginx/nginx-unprivileged:1.30.9-alpine-slim@sha256:724b24441f3c0fd23b91bfcdb046038729a8662826745c1ef6e450fea87573c9
# Fixes of Alpine that are newer than the base image. Runs as root during the build only.
USER root
RUN apk upgrade --no-cache
USER 101
COPY --from=container nginx.conf /etc/nginx/nginx.conf
COPY . /srv/vivaplan/
# Without the start script of the base image: it wants to change the configuration, which is read-only here.
ENTRYPOINT []
CMD ["nginx", "-e", "stderr"]
