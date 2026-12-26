# Builds from the root of the repository, because the app uses the contract of
# the service:
#   docker build --file apps/web/Dockerfile --tag web .

FROM oven/bun:1.4.4-alpine@sha256:4cf82f5686b196504fe119db3fcd9185b191f82ece82c40680e597228ec6070a AS build
WORKDIR /repository
COPY . .
RUN bun install --frozen-lockfile --ignore-scripts
RUN bun run --cwd apps/web build
# A copied file keeps its permissions. Where only its owner may read the sources,
# as after `umask 077`, the user below could not read them in the image.
RUN chmod -R a+rX apps/web/dist

# The build holds everything the app needs, so nothing is installed here.
FROM oven/bun:1.4.4-alpine@sha256:4cf82f5686b196504fe119db3fcd9185b191f82ece82c40680e597228ec6070a
WORKDIR /app
COPY --from=build /repository/apps/web/dist ./
ENV HOST=0.0.0.0 PORT=3000
USER bun
EXPOSE 3000
CMD ["bun", "serve.js"]
